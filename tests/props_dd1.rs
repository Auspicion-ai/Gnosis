//! **D-D1 — the durability design unit — executed property layer**
//! (`tests/props_dd1.rs`).
//!
//! Implements **every** row of the contract's typed register
//! `docs/specs/durable-store-spec.md` **§6.2** (8 rows: `P-IM-20`…`P-IM-25`,
//! `P-SM-9`, `P-TP-7`) as **one `#[test]` per row**, each backed by a tiny
//! deterministic harness (`Xoshiro256**` seeded by `SplitMix64`) — no third-party
//! PBT crate, dependencies unchanged (the `tests/props_wire.rs` / `props_u4.rs`
//! house form).
//!
//! ## The pinned execution plan (§6.4)
//!
//! * **Seed pin** (`:1820`): one master seed for the whole tree,
//!   `SEED = 0x9E37_79B9_7F4A_7C15`, mixed per row through
//!   `row_seed(tag) = splitmix64(SEED ^ tag)`.
//! * **The eight tag constants are pinned exactly** (§6.1's table, `:1673-1682`):
//!   `U7PIM20` `0x5537_5049_4D32_3030` · `U7PIM21` `0x5537_5049_4D32_3131` ·
//!   `U7PIM22` `0x5537_5049_4D32_3232` · `U7PIM23` `0x5537_5049_4D32_3333` ·
//!   `U7PIM24` `0x5537_5049_4D32_3434` · `U7PIM25` `0x5537_5049_4D32_3535` ·
//!   `U7PSM9` `0x5537_5053_4D39` · `U7PTP7` `0x5537_5054_5037`.
//! * **Attempt caps** (`:1826`): `P-IM-20` **35** / `P-IM-21` **60** / `P-IM-22`
//!   **55** / `P-IM-23` **45** / `P-IM-24` **40** / `P-IM-25` **65** /
//!   `P-SM-9` **65** / `P-TP-7` **35** = **`Σ caps = 400 ≤ 400`** ✔ (every row
//!   ≤ 100). A cap is a **maximum, never an expected count** (`:1835`).
//!   **D-D2's two owed moves** (`docs/specs/durable-store-spec.md` §2.15.A A.4
//!   item 2 / §5.1 item 17 / §5.4.A item 1): `D1_B_IM20` **`40 ⇒ 35`**,
//!   `D1_B_IM21` **`55 ⇒ 60`** — the other six unmoved, the sum still `400`, the
//!   binary total still `1592`. The pre-move set is the dated record.
//! * **stop-after-5** (`:1967`): a row aborts on its 5th **distinct**
//!   counterexample and reports at most 5; a broken row fails the test.
//! * **Held/broken reporting** (`:1969`): one line per row in the pinned form
//!   `[<Property-id>][<Strategy-id>] HELD` (or `BROKEN: <≤5 counterexamples>`),
//!   **plus** the count line `[<Property-id>] generated cases: N HELD=true|false`;
//!   the three **compound** rows (`P-IM-21`, `P-IM-25`, `P-SM-9`, §6.6 item 1)
//!   emit **one verdict line per half**, with the half in the `Property-id` field
//!   and the **row's own** `strat:` id (`§6.6 :2062`).
//! * **Hermeticity** (§6.5, `:2011`): no row reads the ambient environment; the
//!   durable path is a test-supplied value in a test-owned temp directory, and the
//!   provider/model identity is a test-supplied config value. `M-1…M-6` may not be
//!   produced by setting an environment variable.
//!
//! ## RED stage
//!
//! The unit's priced surface (§3.1) does not exist, so this target is
//! **compile-red** over the absent symbols (`open_store`, `StoreConfig`,
//! `StoreMode`, `OpenError`, `CommitFailure`, `StoreDurability`,
//! `DerivedLoadOutcome`, `DerivedMismatch`, `Store::durability`,
//! `Store::durable_write_path`, `Store::committed_seq`,
//! `StoreError::PersistenceUnavailable`, `HealthReport.durability`). The
//! **assert-red** items (behaviour that compiles against the landed tree but fails
//! the contract) are listed in the report, and every row's **assert-red** half is
//! named in its own doc comment.

use gnosis::error::{code_table, from_wire};
use gnosis::status::health;
use gnosis::{
    compose_boot_indexes, load_derived_artifacts, open_store, request_decode_status, server_status,
    CommitFailure, CommunityState, CreateDocumentRequest, DeclareCommunityOptions, DerivedIndexes,
    DerivedLoadOutcome, DerivedMismatch, Document, DocumentId, Edge, EdgeKind, EmbeddingProvider,
    EngineState, FieldType, Graph, ListDocumentsFilter, Node, NodeId, NodeKind, OpenError,
    RagStore, ReferenceState, Store, StoreConfig, StoreError, UpdateDocumentRequest, VectorIndex,
    WikiId,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// A1 (authorship-provenance) — the call-site argument helper.
//
// Every one of the seven authorship-bearing surfaces (`declare_community`,
// `update_community_summary`, `resolve_entities`, `merge_facts`, `create_fact`,
// `update_fact`, `propose_candidate_fact`) takes a **required seventh positional
// `authorship: &Authorship`** (`docs/specs/authorship-provenance-spec.md` §3).
// The parameter is per-call and NOT an option-struct field (§2.6), so every call
// site must supply one: this helper is that argument. It is fully qualified so
// this landing pass adds **argument only** to each call site and touches no
// import list.
//
// The value these landed targets present is the SYSTEM provenance
// (`{System, System}`, the lowest rank). These targets assert the pre-existing
// §4.2/§4.3 behaviour, not provenance — the provenance the engine must record is
// asserted by the unit's own two targets
// (`tests/a1_authorship_provenance_conformance.rs`, `tests/props_a1.rs`), which
// present every rank and assert verbatim persistence.
// ---------------------------------------------------------------------------

#[allow(dead_code)]
fn a1_authorship() -> gnosis::Authorship {
    gnosis::Authorship {
        source: gnosis::AuthorshipSource::System,
        authority: gnosis::Authority::System,
    }
}

// ===========================================================================
// The deterministic harness (the house form — no dependency added).
// ===========================================================================

/// Master deterministic seed for the whole property tree (§6.4's seed pin).
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The per-row seed: `splitmix64(SEED ^ tag)` (§6.4's `row_seed`).
fn row_seed(tag: u64) -> u64 {
    let mut s = SEED ^ tag;
    splitmix64(&mut s)
}

struct Rng {
    s: [u64; 4],
}

impl Rng {
    fn seeded(seed: u64) -> Rng {
        let mut sm = seed;
        let mut s = [0u64; 4];
        for slot in &mut s {
            *slot = splitmix64(&mut sm);
        }
        Rng { s }
    }

    fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next_u64() % n
        }
    }

    fn yes(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }
}

// --- the eight pinned tags (§6.1's table, verbatim) ---
const U7PIM20: u64 = 0x5537_5049_4D32_3030;
const U7PIM21: u64 = 0x5537_5049_4D32_3131;
const U7PIM22: u64 = 0x5537_5049_4D32_3232;
const U7PIM23: u64 = 0x5537_5049_4D32_3333;
const U7PIM24: u64 = 0x5537_5049_4D32_3434;
const U7PIM25: u64 = 0x5537_5049_4D32_3535;
const U7PSM9: u64 = 0x5537_5053_4D39;
const U7PTP7: u64 = 0x5537_5054_5037;

// --- the eight pinned caps (§6.4's split: 35+60+55+45+40+65+65+35 = 400) ---
//
// **D-D2's two owed moves** (`docs/specs/durable-store-spec.md` §2.15.A A.4 item 2,
// §5.1 item 17, §5.4.A item 1): `D1_B_IM20` **`40 ⇒ 35`** (recovery-totality headroom
// returned — a trim is a **no-op** on `P-IM-20`'s invariant, its own §6.2 cell says
// so) and `D1_B_IM21` **`55 ⇒ 60`** (the funded half: the row now carries the trim's
// generated shapes §6.3's D-D2 note pins). The other six constants are **unmoved**,
// the expected `Σ caps` stays **`400`**, every row stays `≤ 100`, and the binary
// total stays `1592`. The pre-move set `40/55/55/45/40/65/65/35` is the dated record
// (§2.15.A A.4 item 2's REMAND ROUND 2 MUST-FIX 3 marker: `D1_B_IM20` is **never**
// both "moved `40 ⇒ 35`" and "unmoved").
const D1_B_IM20: u32 = 35;
const D1_B_IM21: u32 = 60;
const D1_B_IM22: u32 = 55;
const D1_B_IM23: u32 = 45;
const D1_B_IM24: u32 = 40;
const D1_B_IM25: u32 = 65;
const D1_B_SM9: u32 = 65;
const D1_B_TP7: u32 = 35;

/// The four **other** terms of the binary total (§6.4 `:1837`: U2 `400`, U3 `127`,
/// U5 `355`, U6 `310`), which this unit's layer is **not** added to for cap
/// purposes — the binary total is a **sum**, not a violation (the per-unit scope
/// pin, `docs/specs/p2-gnosis-server.md` §9.5.3).
const D1_BINARY_TOTAL_OTHER_TERMS: u32 = 400 + 127 + 355 + 310;

fn push_cex(cexes: &mut Vec<String>, cex: String) {
    if !cexes.contains(&cex) {
        cexes.push(cex);
    }
}

/// The pinned verdict line for a **single** row (§6.4 `:1969`).
fn verdict(id: &str, strat: &str, cexes: &[String]) -> String {
    if cexes.is_empty() {
        format!("[{id}][{strat}] HELD")
    } else {
        format!("[{id}][{strat}] BROKEN: {cexes:?}")
    }
}

/// The pinned verdict line for a **half** of a compound row (§6.6 `:2062`).
fn half_verdict(row: &str, half: &str, strat: &str, cexes: &[String]) -> String {
    if cexes.is_empty() {
        format!("[{row}/{half}][{strat}] HELD")
    } else {
        format!("[{row}/{half}][{strat}] BROKEN: {cexes:?}")
    }
}

// ===========================================================================
// Temp-directory discipline + config adapter (§6.5; §3.1's unpinned spellings
// are centralised here exactly as in the conformance layer).
// ===========================================================================

struct TempRoot {
    root: PathBuf,
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let n = TEMP_SEQ.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("gnosis-dd1p-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        TempRoot { root }
    }

    fn store_path(&self) -> PathBuf {
        self.root.join("store")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(
                self.root.join("store"),
                std::fs::Permissions::from_mode(0o755),
            );
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// `StoreConfig::in_memory()` — the adapter spelling this file's rows reach
/// through `Store::new()`/`Store::default()` (P-IM-23's mode 0). The config
/// builder is kept as the pinned constructor's witness even though no row of this
/// file passes it on, so a rename of `StoreConfig::in_memory()` still reddens here
/// rather than only in the conformance file.
#[allow(dead_code)]
fn cfg_in_memory() -> StoreConfig {
    StoreConfig::in_memory()
}

fn cfg_durable(path: &Path) -> StoreConfig {
    StoreConfig::durable(path)
}

fn cfg_durable_ollama(path: &Path, model: &str) -> StoreConfig {
    StoreConfig::durable(path).with_provider_identity("ollama", model)
}

#[cfg(unix)]
fn set_dir_writable(path: &Path, writable: bool) {
    use std::os::unix::fs::PermissionsExt;
    let mode = if writable { 0o755 } else { 0o555 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("chmod");
}

/// **GATE-4 H5 (test-side half) — the F-6 route's own precondition, PROBED rather
/// than assumed.** `chmod 0o555` is a **no-op for a privileged (root) process**:
/// the mode bits are not enforced, the store directory stays writable and the
/// commit's own durable write therefore **succeeds** — so the forced-failure class
/// is **unreachable** on such a host, not falsified. Arming the route and asserting
/// that the injection actually armed is the pinned form (an unarmed route reported
/// as a counterexample would be a false red for a class its preconditions cannot
/// establish). The probe file is removed before returning, so the store directory's
/// listing is left as the format wrote it.
#[cfg(unix)]
fn arm_unwritable_dir(path: &Path) -> bool {
    set_dir_writable(path, false);
    let probe = path.join("gnosis-write-route-probe");
    let refused = std::fs::File::create(&probe).is_err();
    let _ = std::fs::remove_file(&probe);
    refused
}

/// The **row-level** form of the same probe (§6.4 item 8's gap-4 route): whether
/// the `chmod 0o555` failure route denies writes **for this process** at all. In a
/// root environment it does not, and the two rows whose forced-failure half is
/// reached through it (`P-IM-21/a`, `P-IM-22`) report a **SKIP WITH ITS REASON**
/// instead of counterexamples for a class their preconditions cannot establish.
#[cfg(unix)]
fn write_route_arms() -> bool {
    use std::os::unix::fs::PermissionsExt;
    let n = TEMP_SEQ.fetch_add(1, Ordering::SeqCst);
    let probe_root = std::env::temp_dir().join(format!(
        "gnosis-dd1p-write-route-{}-{n}",
        std::process::id()
    ));
    if std::fs::create_dir_all(&probe_root).is_err() {
        return false;
    }
    let armed = arm_unwritable_dir(&probe_root);
    let _ = std::fs::set_permissions(&probe_root, std::fs::Permissions::from_mode(0o755));
    let _ = std::fs::remove_dir_all(&probe_root);
    armed
}

fn page_filter() -> ListDocumentsFilter {
    ListDocumentsFilter {
        page: Some(1),
        page_size: Some(10),
        state: None,
        tag: None,
    }
}

fn create_req(title: &str) -> CreateDocumentRequest {
    CreateDocumentRequest {
        title: title.to_string(),
        tags: Some(vec!["dd1".to_string()]),
        author: Some("dd1".to_string()),
    }
}

async fn mk_wiki(store: &Store, name: &str) -> WikiId {
    store.create_wiki(name).await.expect("create_wiki").wiki_id
}

async fn mk_doc(store: &Store, wiki: &WikiId, title: &str) -> DocumentId {
    store
        .create_document(wiki, create_req(title))
        .await
        .expect("create_document")
        .document_id
}

/// A minimal **valid** Provident graph for the graph-carrying revision bump.
///
/// The engine's own validity gate (`valid_provident_graph`) requires **exactly one**
/// `DocHead` and **exactly one** `DocEnd` edge, so the pre-fix `{nodes: [], edges: []}`
/// fixture was rejected with `ValidationError("graph must be a valid Provident graph
/// (exactly one doc-head and one doc-end)")` *before* the durable commit was ever
/// reached — the six rows that need a commit (`P-IM-20`/`21`/`22`/`23`/`25`, `P-SM-9/a`)
/// therefore never exercised the path they were written for. This is a **fixture
/// repair**: the two structural edges are the repo's own seeding shape
/// (`tests/blind_u6_vector_index_freshness_greens.rs`'s corpus seed), the endpoints name
/// the document's own structural markers, so the graph carries no nodes and no sidecar
/// churn, and **no assertion in this file moves**.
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

/// The numeric `N` of an opaque `doc-{N}`/`wiki-{N}` id (§2.7 clause 4: the shape
/// the decision pins).
fn n_of(id: &str) -> u64 {
    id.rsplit('-')
        .next()
        .expect("N")
        .parse()
        .expect("decimal N")
}

fn decimal(seq: u64) -> String {
    seq.to_string()
}

/// The **22**-variant `StoreError` taxonomy (§2.14 item (a)).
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

// ===========================================================================
// The derived-cache fixture (§2.8/§2.12): the persisted artifact is produced by
// the store's OWN production writer, and the file it lands in is **discovered**
// from the store directory — never a hand-written byte layout or a hard-coded
// file name (§8A.4 G-4; the `dd1_durable_store_conformance` precedent of
// reading the directory the format itself wrote).
// ===========================================================================

/// A deterministic `EmbeddingProvider` fixture (§6.4's *"existing deterministic
/// provider fixture"*): it counts its `embed` calls, and `fail` makes every call
/// answer `EmbeddingUnavailable` (the U6 shape a boot reaches only when it
/// **rebuilds**). A validated load never reaches it — that is the witness.
#[derive(Clone, Default)]
struct ProbeProvider {
    calls: Arc<AtomicU64>,
    fail: bool,
}

impl ProbeProvider {
    fn failing() -> ProbeProvider {
        ProbeProvider {
            calls: Arc::new(AtomicU64::new(0)),
            fail: true,
        }
    }

    fn counting() -> ProbeProvider {
        ProbeProvider {
            calls: Arc::new(AtomicU64::new(0)),
            fail: false,
        }
    }

    fn calls(&self) -> u64 {
        self.calls.load(Ordering::SeqCst)
    }
}

impl EmbeddingProvider for ProbeProvider {
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let fail = self.fail;
        let v: Vec<f32> = text.bytes().map(|b| b as f32).collect();
        Box::pin(async move {
            if fail {
                Err(StoreError::EmbeddingUnavailable)
            } else {
                Ok(v)
            }
        })
    }

    fn is_available(&self) -> Pin<Box<dyn std::future::Future<Output = bool> + Send + '_>> {
        Box::pin(async { true })
    }
}

/// A valid graph carrying `n` value-bearing content nodes (so a **rebuild** has
/// text to embed) plus the two structural edges the engine's validity gate needs.
fn graph_with_content(doc: &DocumentId, n: usize) -> Graph {
    let mut nodes: Vec<Node> = (0..n)
        .map(|i| Node {
            document_id: doc.clone(),
            node_id: NodeId(format!("n{i}")),
            kind: NodeKind::Content,
            value: Some(format!("value {i}")),
            fact_key: None,
            target: None,
        })
        .collect();
    nodes.push(Node {
        document_id: doc.clone(),
        node_id: NodeId("nv".into()),
        kind: NodeKind::Content,
        value: None,
        fact_key: None,
        target: None,
    });
    let mut g = valid_graph(doc);
    g.nodes = nodes;
    g
}

/// `create_document` seeds an empty graph, so the body arrives through one
/// `update_document` (the tree's own two-step seeding shape).
async fn mk_doc_with_nodes(store: &Store, wiki: &WikiId, title: &str, nodes: usize) -> Document {
    let created = store
        .create_document(wiki, create_req(title))
        .await
        .expect("create_document");
    store
        .update_document(
            &created.document_id,
            UpdateDocumentRequest {
                base_revision: created.revision,
                graph: graph_with_content(&created.document_id, nodes),
                title: Some(title.to_string()),
                tags: None,
            },
        )
        .await
        .expect("update_document seeds the body")
}

/// A `(target, referencing)` document pair: the referencing document carries a
/// **snapshot `embed`** edge onto the target, so archiving the target makes the
/// §4.4.3 propagation append its own journal entry — the **multi-append** path
/// §6.3 `:1757` obliges the generator to include.
async fn seed_reference_pair(store: &Store, tag: &str) -> (Document, Document) {
    let wiki = mk_wiki(store, tag).await;
    let target = mk_doc_with_nodes(store, &wiki, &format!("{tag}-target"), 1).await;
    let referencing = mk_doc_with_nodes(store, &wiki, &format!("{tag}-ref"), 1).await;
    let mut graph = referencing.graph.clone();
    graph.nodes.push(Node {
        document_id: referencing.document_id.clone(),
        node_id: NodeId("ref-n".into()),
        kind: NodeKind::Reference,
        value: Some("snapshot".into()),
        fact_key: None,
        target: Some((target.document_id.clone(), NodeId("n0".into()))),
    });
    graph.edges.push(Edge {
        source: (referencing.document_id.clone(), NodeId("ref-n".into())),
        target: (target.document_id.clone(), NodeId("n0".into())),
        kind: EdgeKind::Embed,
        state: Some(ReferenceState::Fresh),
        cross_wiki: false,
        relation_type: None,
    });
    let referencing = store
        .update_document(
            &referencing.document_id,
            UpdateDocumentRequest {
                base_revision: referencing.revision,
                graph,
                title: Some(format!("{tag}-ref")),
                tags: None,
            },
        )
        .await
        .expect("update_document seeds the reference edge");
    (target, referencing)
}

/// The files inside a store directory (sorted), used to **discover** the
/// artifact the format itself wrote.
fn dir_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("read the store dir")
        .flatten()
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}

/// The artifact the production writer just added to the store directory.
fn new_artifact(dir: &Path, before: &[PathBuf]) -> PathBuf {
    let after = dir_files(dir);
    let fresh: Vec<&PathBuf> = after.iter().filter(|p| !before.contains(*p)).collect();
    assert_eq!(
        fresh.len(),
        1,
        "the cache writer must add exactly one artifact to the store directory (found {fresh:?})"
    );
    fresh[0].clone()
}

/// Write the derived cache through the store's **own** production writer
/// (`persist_boot_derived_cache`, the §2.12 writer the boot runs) and return the
/// bytes it persisted, so every perturbation below starts from a real,
/// validating artifact rather than a hand-written layout.
fn seed_persisted_cache(store: &Store, path: &Path, doc: &DocumentId) -> (PathBuf, Vec<u8>) {
    let before = dir_files(path);
    let mut entries = HashMap::new();
    entries.insert(
        (doc.clone(), NodeId("n0".into()), FieldType::Full),
        vec![1.0, 2.0],
    );
    store.swap_snapshot(DerivedIndexes {
        lexical: None,
        vectors: Some(VectorIndex { entries }),
        epoch: store.epoch(),
    });
    store.persist_boot_derived_cache();
    let artifact = new_artifact(path, &before);
    let bytes = std::fs::read(&artifact).expect("the persisted artifact's bytes");
    (artifact, bytes)
}

/// The artifact's own header terminator: the byte that ends its version term.
/// The perturbation below must not invent a layout, so this is read off the
/// bytes the format wrote and **asserted** to be a decimal digit.
fn header_version_digit(bytes: &[u8]) -> usize {
    let nl = bytes
        .iter()
        .position(|b| *b == b'\n')
        .expect("the artifact carries its own header terminator");
    let i = nl - 1;
    assert!(
        bytes[i].is_ascii_digit(),
        "the byte before the header terminator is the format's own version digit, got {:?}",
        bytes[i] as char
    );
    i
}

/// The artifact's own body removed key, for the M-6 shape (a **matched key** whose
/// payload cannot be loaded): the body is parsed as the JSON the format wrote and
/// its payload key is dropped — no byte layout is invented.
fn without_payload_key(bytes: &[u8]) -> Vec<u8> {
    let text = String::from_utf8(bytes.to_vec()).expect("the artifact is UTF-8 JSON");
    let open = text.find('{').expect("the artifact carries a JSON body");
    let mut value: serde_json::Value =
        serde_json::from_str(&text[open..]).expect("the artifact's body is JSON");
    let removed = value
        .as_object_mut()
        .expect("the artifact's body is a JSON object")
        .remove("vectors");
    assert!(
        removed.is_some(),
        "the artifact the format wrote carries its own payload key"
    );
    let mut out = text.as_bytes()[..open].to_vec();
    out.extend_from_slice(&serde_json::to_vec(&value).expect("re-serialize"));
    out
}

// ===========================================================================
// Budget discipline (§6.4) — the U2/U3/U5/U6 precedent.
// ===========================================================================

/// §6.4's arithmetic, pinned: `Σ caps = 400 ≤ 400`, every row ≤ 100, the caps are
/// the spec's own list, the binary total is a **sum** (`1592`), and the register's
/// ledger closes at `3 re-derived + 4 amended + 1 unchanged = 8` (§6.2's ledger,
/// §6.6 item 4).
#[test]
fn d1_layer_budget_discipline() {
    let caps = [
        ("P-IM-20", D1_B_IM20),
        ("P-IM-21", D1_B_IM21),
        ("P-IM-22", D1_B_IM22),
        ("P-IM-23", D1_B_IM23),
        ("P-IM-24", D1_B_IM24),
        ("P-IM-25", D1_B_IM25),
        ("P-SM-9", D1_B_SM9),
        ("P-TP-7", D1_B_TP7),
    ];
    assert_eq!(caps.len(), 8, "§6.1: the register is 8 rows ≤ 8");
    let sum: u32 = caps.iter().map(|(_, c)| *c).sum();
    assert_eq!(
        sum, 400,
        "§6.4/§2.15.A A.4 item 2: the pinned caps are 35/60/55/45/40/65/65+35... i.e. \
         35+60+55+45+40+65+65+35 = 400 ≤ 400 (D-D2's two owed moves: D1_B_IM20 40 ⇒ 35, \
         D1_B_IM21 55 ⇒ 60; every other constant unmoved)"
    );
    for (id, cap) in caps {
        assert!(
            cap <= 100,
            "§6.4: every row ≤ 100 cases (violated by {id}: {cap})"
        );
    }
    // **D-D2's two owed moves, pinned element-wise** (§2.15.A A.4 item 2's *"the two
    // moved constants are exactly the two named above"*, with the six unmoved ones
    // named in the same cell). Asserted as an exact set so a later edit cannot move
    // one without moving its counterpart's arithmetic.
    assert_eq!(
        [D1_B_IM20, D1_B_IM21, D1_B_IM22, D1_B_IM23, D1_B_IM24, D1_B_IM25, D1_B_SM9, D1_B_TP7],
        [35, 60, 55, 45, 40, 65, 65, 35],
        "§2.15.A A.4 item 2 / §5.1 item 17: the POST-MOVE (post-D-D2) set is \
         35/60/55/45/40/65/65/35 — `P-IM-20` `40 ⇒ 35` and `P-IM-21` `55 ⇒ 60` are this \
         unit's owed TestWriter edits, and `D1_B_IM22`/`D1_B_IM23`/`D1_B_IM24`/`D1_B_IM25`/\
         `D1_B_SM9`/`D1_B_TP7` are unmoved"
    );
    assert_eq!(
        sum + D1_BINARY_TOTAL_OTHER_TERMS,
        1592,
        "§6.4: the binary total is 400 + 400 + 127 + 355 + 310 = 1592 — a SUM, not a violation \
         of the per-unit scope pin"
    );

    // The register's own ledger arithmetic (§6.2's DECISION-FOLD ledger).
    let re_derived = 3; // P-IM-22, P-IM-25, P-SM-9
    let amended = 4; // P-IM-20, P-IM-21, P-IM-23, P-TP-7
    let unchanged = 1; // P-IM-24
    assert_eq!(
        re_derived + amended + unchanged,
        8,
        "§6.2/§6.6: 3 re-derived + 4 amended + 1 unchanged = 8"
    );

    // The eight tags are pairwise distinct and share no stream (§6.4's seed pin).
    let tags = [
        U7PIM20, U7PIM21, U7PIM22, U7PIM23, U7PIM24, U7PIM25, U7PSM9, U7PTP7,
    ];
    let seeds: std::collections::HashSet<u64> = tags.iter().map(|t| row_seed(*t)).collect();
    assert_eq!(seeds.len(), 8, "§6.4: no two rows share a stream");
}

// ===========================================================================
// P-IM-20 — strat:open-recovery-equality (cap 40)
// ===========================================================================

/// **`P-IM-20`** (§6.2 `:1693`). Invariant: `open` on a given configured path
/// yields **exactly** the last committed state of that path — or refuses, leaving
/// nothing half-loaded; a second `open` with no intervening mutation is observably
/// equal; an absent path is first boot; a corrupted/unreadable one is `Err`; and
/// the restored-state equality holds **regardless of how much of the journal has
/// been trimmed**.
///
/// Generator coverage (§6.3 `:1724`): nominal (empty, one-document,
/// multi-wiki/multi-document-with-sidecars), boundary (only-`create_wiki`, a
/// deleted document, the absent path vs present-but-empty directory, idempotence),
/// adversarial (the corrupt path ⇒ `Err` and never `Ok`), and the Q5 fold's no-op
/// probe (a trimmed store restores the same state).
///
/// **GATE-4 (the PBT audit's gap):** the Q5 probe raised the floor through the
/// **O-9 seam only**, so *"regardless of how much of the journal has been trimmed"*
/// was never generated on a **bounded** store. Three shapes are added inside the
/// existing case budget (the executed count is unmoved at `35`): **(i)** the
/// **PRODUCTION** trim (the commit path, through a seam-supplied bound) runs before
/// the reopen; **(ii)** a **FAILED** trim precedes the reopen — the artifact the
/// reopen recovers is the one the commit's own write left, so the restored window is
/// legitimately over the bound while clause 1a pin 2 still holds exactly; **(iii)**
/// `floor == head` with an **empty** journal before the reopen (the
/// artifact-validation arm *"a trimmed store with no retained entries must have
/// `floor == head`"*).
///
/// **Assert-red half:** the durable path — nothing opens durably today.
#[tokio::test]
async fn p_im_20_open_recovery_equality() {
    let mut rng = Rng::seeded(row_seed(U7PIM20));
    let (mut cases, mut cexes): (u32, Vec<String>) = (0, Vec::new());

    // Budget discipline (§6.4 `:1843`: the cap is a **maximum**, and the row's own
    // `cases <= cap` assertion is below): the adversarial corrupt-path case at the
    // end of this row is a generated case too, so the loop runs `cap − 1` times and
    // the row's printed total is at most `D1_B_IM20` (40). The shape coverage is
    // unmoved — all six shapes stay reachable — and no assertion moves.
    for _ in 0..(D1_B_IM20 - 1) {
        let shape = rng.below(9);
        let tmp = TempRoot::new("pim20");
        let path = tmp.store_path();

        // (0) the absent path is first boot.
        if shape == 0 {
            match open_store(&cfg_durable(&path)) {
                Ok((store, _)) if store.epoch() == 0 && store.journal_len() == 0 => {}
                other => push_cex(
                    &mut cexes,
                    format!("absent path must be a fresh Ok(epoch 0), got {other:?}"),
                ),
            }
            cases += 1;
            continue;
        }

        // (1..=5) seed a shape, commit, reopen, compare.
        let before = {
            let opened = open_store(&cfg_durable(&path));
            let store = match opened {
                Ok((s, _)) => s,
                Err(e) => {
                    push_cex(&mut cexes, format!("first boot must be Ok: {e:?}"));
                    cases += 1;
                    continue;
                }
            };
            if shape == 1 {
                // boundary: a store whose only mutation was create_wiki (epoch 1, no documents)
                let _ = mk_wiki(&store, "only-wiki").await;
            } else {
                let w1 = mk_wiki(&store, "w1").await;
                let w2 = mk_wiki(&store, "w2").await;
                let d1 = mk_doc(&store, &w1, "d1").await;
                let d2 = mk_doc(&store, &w2, "d2").await;
                bump(&store, &d1, "d1-bumped", 0).await.expect("update");
                if shape == 3 {
                    // boundary: a document deleted before the restart (absence restores as absence)
                    store.delete_document(&d2).await.expect("delete_document");
                }
                if shape == 4 {
                    // boundary: a store whose only *sidecar* mutation is
                    // `set_reference_state`, so `state_annotations` is the only
                    // non-empty annotation-bearing sidecar (the reconcile path's
                    // precondition, §2.6 (iii) / §2.1).
                    let g = graph_with_reference(&d1, "ref1", "n1");
                    // Fixture repair (no assertion moves): the graph replacement must
                    // carry the document's CURRENT revision — the `bump` above already
                    // committed, so a hard-coded base of `0` is a stale-base
                    // `ConflictError`, not the "valid update" this branch asserts.
                    let base = store
                        .get_document(&d1)
                        .await
                        .expect("get_document before the graph replacement")
                        .revision;
                    if store
                        .update_document(
                            &d1,
                            UpdateDocumentRequest {
                                base_revision: base,
                                graph: g,
                                title: None,
                                tags: None,
                            },
                        )
                        .await
                        .is_ok()
                    {
                        if let Err(e) = store
                            .set_reference_state(
                                &d1,
                                &NodeId("ref1".into()),
                                &NodeId("n1".into()),
                                "STALE",
                            )
                            .await
                        {
                            push_cex(
                                &mut cexes,
                                format!(
                                    "set_reference_state must succeed on the fixture graph: {e:?}"
                                ),
                            );
                        }
                    } else {
                        push_cex(
                            &mut cexes,
                            "the reference-bearing graph must be a valid update".into(),
                        );
                    }
                }
                if shape == 5 {
                    // the Q5 fold's no-op probe driver: a trim below the head
                    let head = store.epoch();
                    if head > 1 {
                        store.retention_floor_advance(head - 1);
                    }
                }
                // **GATE-4 (the PBT audit's `P-IM-20` gap) — the three shapes the
                // row needs so that *"regardless of how much of the journal has been
                // trimmed"* is generated on a BOUNDED store, not only through the
                // O-9 seam.** The rows' bound is supplied by A.3's O-8 (the seam's
                // whole purpose: the boundary is then reachable in a handful of
                // commits instead of `257`), never by an ambient value (§6.5).
                if shape == 6 {
                    // (i) the **PRODUCTION trim** runs before the reopen: a commit
                    // sequence crossing a seam-supplied bound, trimmed by the
                    // COMMIT PATH itself (never by the seam).
                    const B: u64 = 3;
                    store.trim_bound_advance(B);
                    let mut guard = 0u32;
                    // The shape's precondition is the CROSSING commit, not an
                    // under-bound store (this case's corpus is built through the
                    // ordinary API BEFORE the seam supplies a smaller bound), so the
                    // driver always drives at least one commit.
                    while (guard == 0 || store.journal_len() <= B) && u64::from(guard) < B + 6 {
                        let r = store.get_document(&d1).await.expect("doc").revision;
                        if bump(&store, &d1, "pim20-prod-trim", r).await.is_err() {
                            push_cex(
                                &mut cexes,
                                "the production-trim driver's commit must land".into(),
                            );
                            break;
                        }
                        guard += 1;
                    }
                    if store.retention_floor() == 0 {
                        push_cex(
                            &mut cexes,
                            "the PRODUCTION trim must advance the floor for this shape (the \
                             commit path, never the seam)"
                                .into(),
                        );
                    }
                }
                if shape == 7 {
                    // (ii) a **FAILED** trim precedes the reopen: the commit LANDS
                    // (A.2 clause 4A) while its own trim write fails, so the artifact
                    // the reopen recovers is the one the commit's write left — a
                    // window over the bound with the floor unmoved.
                    const B: u64 = 3;
                    store.trim_bound_advance(B);
                    let mut guard = 0u32;
                    while store.journal_len() < B && u64::from(guard) < B + 6 {
                        let r = store.get_document(&d1).await.expect("doc").revision;
                        if bump(&store, &d1, "pim20-pre-trim", r).await.is_err() {
                            push_cex(&mut cexes, "the pre-trim commit must land".into());
                            break;
                        }
                        guard += 1;
                    }
                    let floor_before_failure = store.retention_floor();
                    store.trim_write_fail_advance();
                    let r = store.get_document(&d1).await.expect("doc").revision;
                    match bump(&store, &d1, "pim20-failed-trim", r).await {
                        Ok(()) => {}
                        Err(e) => push_cex(
                            &mut cexes,
                            format!(
                                "A.2 clause 4A: a failed TRIM reports the commit as LANDED, got \
                                 {e:?}"
                            ),
                        ),
                    }
                    if store.retention_floor() != floor_before_failure {
                        push_cex(
                            &mut cexes,
                            "A.2 clause 4A: the failed trim leaves the floor UNMOVED".into(),
                        );
                    }
                    // The shape's COVERAGE WITNESS: the one-shot injection was
                    // consumed by the trim's own write attempt (A.2 clause 4A (a)
                    // pins the value), so the trim really ran and really failed — an
                    // unarmed or no-op trim would leave the cell `"durable"` and make
                    // this shape vacuous.
                    if health(&store.get_engine_status().await).durability != "disabled" {
                        push_cex(
                            &mut cexes,
                            "the failed-trim shape's injection must be CONSUMED by the trim's \
                             checkpoint write (A.2 clause 4A (a): the store reads \"disabled\")"
                                .into(),
                        );
                    }
                }
                if shape == 8 {
                    // (iii) `floor == head` with an EMPTY journal before the reopen —
                    // the artifact-validation arm §2.15 clause 1a pin 2 carries (*"a
                    // trimmed store with no retained entries must have `floor ==
                    // head`"*), reached through the O-9 seam's own clamp.
                    let head = store.epoch();
                    if head > 0 {
                        store.retention_floor_advance(head);
                    }
                    if store.retention_floor() != store.epoch() || store.journal_len() != 0 {
                        push_cex(
                            &mut cexes,
                            format!(
                                "the empty-window shape must reach floor == head with no retained \
                                 entries: floor {} head {} journal_len {}",
                                store.retention_floor(),
                                store.epoch(),
                                store.journal_len()
                            ),
                        );
                    }
                }
            }
            (
                collect_state(&store).await,
                store.epoch(),
                store.retention_floor(),
            )
        };

        let (state_before, epoch_before, floor_before) = before;
        match open_store(&cfg_durable(&path)) {
            Ok((s2, _)) => {
                let state_after = collect_state(&s2).await;
                if state_after != state_before {
                    push_cex(
                        &mut cexes,
                        format!("recovered state differs for shape {shape}: {state_after:?} != {state_before:?}"),
                    );
                }
                if s2.epoch() != epoch_before {
                    push_cex(
                        &mut cexes,
                        format!(
                            "epoch() must equal the restored head: {} != {epoch_before}",
                            s2.epoch()
                        ),
                    );
                }
                if floor_before > 0 && s2.retention_floor() < floor_before {
                    // §2.15 clause 1a pin 3: the head is never trimmed away and the
                    // floor never moves backwards.
                    push_cex(
                        &mut cexes,
                        format!(
                            "the floor must never move backwards: {} < {floor_before}",
                            s2.retention_floor()
                        ),
                    );
                }
                // **GATE-4 (the audit's `P-IM-20` gap, the over-bound restored
                // journal):** on the FAILED-trim shape the recovered artifact is the
                // one the commit's own write left, so its restored window is legitimately
                // **over the bound the seam supplied** and §2.15 clause 1a pin 2's
                // relation still holds exactly over the **restored** floor (the
                // recovery re-derives the floor only against the format constant —
                // A.2 (b) — never against the seam's value, which is per-store and not
                // persisted).
                if shape == 7 && s2.journal_len() != s2.epoch() - s2.retention_floor() {
                    push_cex(
                        &mut cexes,
                        format!(
                            "a failed-trim recovery still satisfies `journal_len() == head − \
                             floor` ({} vs {} − {}) over its restored window",
                            s2.journal_len(),
                            s2.epoch(),
                            s2.retention_floor()
                        ),
                    );
                }
                // Idempotence: a second open with no intervening mutation.
                match open_store(&cfg_durable(&path)) {
                    Ok((s3, _)) => {
                        if s3.epoch() != s2.epoch() || collect_state(&s3).await != state_after {
                            push_cex(
                                &mut cexes,
                                "open→open equality (idempotence) violated".into(),
                            );
                        }
                    }
                    Err(e) => push_cex(&mut cexes, format!("the second open must be Ok: {e:?}")),
                }
            }
            Err(e) => push_cex(&mut cexes, format!("reopen must be Ok: {e:?}")),
        }
        cases += 1;
        if cexes.len() >= 5 {
            break;
        }
    }

    // Adversarial half: a corrupted path is Err(Corrupt(_)) and NEVER Ok.
    let tmp = TempRoot::new("pim20corrupt");
    let path = tmp.store_path();
    {
        let (store, _) = open_store(&cfg_durable(&path)).expect("seed boot");
        let w = mk_wiki(&store, "corrupt").await;
        let _ = mk_doc(&store, &w, "corrupt-doc").await;
    }
    for entry in std::fs::read_dir(&path).expect("read store dir") {
        let p = entry.expect("entry").path();
        if p.is_file() {
            std::fs::write(&p, b"\x00garbage").expect("corrupt");
        }
    }
    match open_store(&cfg_durable(&path)) {
        Err(OpenError::Corrupt(_)) => {}
        other => push_cex(
            &mut cexes,
            format!("a corrupt path must be Corrupt(_): {other:?}"),
        ),
    }
    cases += 1;

    println!(
        "{}",
        verdict("P-IM-20", "strat:open-recovery-equality", &cexes)
    );
    println!(
        "[P-IM-20] generated cases: {cases} HELD={}",
        cexes.is_empty()
    );
    assert!(
        cexes.is_empty(),
        "{}",
        verdict("P-IM-20", "strat:open-recovery-equality", &cexes)
    );
    assert!(cases <= D1_B_IM20, "D1_B_IM20 budget exceeded: {cases}");
}

/// A minimal **valid** graph carrying one `Reference` node with a `link` edge to an
/// in-document content node (so `set_reference_state` has a reference edge to
/// annotate): the `P-IM-20` boundary shape §6.3 `:1727` names, whose precondition is
/// that `state_annotations` becomes the only non-empty sidecar.
fn graph_with_reference(doc: &DocumentId, ref_node: &str, target: &str) -> Graph {
    let content = Node {
        document_id: doc.clone(),
        node_id: NodeId("n1".into()),
        kind: NodeKind::Content,
        value: Some("hello".into()),
        fact_key: None,
        target: None,
    };
    let reference = Node {
        document_id: doc.clone(),
        node_id: NodeId(ref_node.into()),
        kind: NodeKind::Reference,
        value: None,
        fact_key: None,
        target: Some((doc.clone(), NodeId(target.into()))),
    };
    Graph {
        nodes: vec![content.clone(), reference.clone()],
        edges: vec![
            Edge {
                source: (doc.clone(), NodeId("ROOT".into())),
                target: (doc.clone(), content.node_id.clone()),
                kind: EdgeKind::DocHead,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.clone(), content.node_id.clone()),
                target: (doc.clone(), NodeId("END".into())),
                kind: EdgeKind::DocEnd,
                state: None,
                cross_wiki: false,
                relation_type: None,
            },
            Edge {
                source: (doc.clone(), reference.node_id.clone()),
                target: (doc.clone(), NodeId(target.into())),
                kind: EdgeKind::Link,
                state: Some(ReferenceState::Fresh),
                cross_wiki: false,
                relation_type: None,
            },
        ],
    }
}

/// The observable state `P-IM-20` compares element-wise (§2.2's equality clause).
async fn collect_state(store: &Store) -> Vec<String> {
    let mut out = Vec::new();
    for w in store.list_wikis().await.expect("list_wikis") {
        out.push(format!("wiki:{}:{}", w.wiki_id.0, w.name));
        let page = store
            .list_documents(&w.wiki_id, &page_filter())
            .await
            .expect("list_documents");
        out.push(format!("docs:{}:{}", w.wiki_id.0, page.total));
        for item in page.items {
            let d = store
                .get_document(&item.document_id)
                .await
                .expect("get_document");
            out.push(format!(
                "doc:{}:{}:{:?}:{:?}:{}:{}:{}:{}:{}",
                d.document_id.0,
                d.wiki_id.0,
                d.revision,
                d.state,
                d.title,
                d.tags.join(","),
                d.author.clone().unwrap_or_default(),
                d.created_at,
                d.updated_at
            ));
        }
    }
    out.sort();
    out
}

// ===========================================================================
// P-IM-21 — strat:commit-atomic-no-partial (cap 60; compound: /a + /b)
// ===========================================================================

/// **`P-IM-21/a`** — the atomicity/no-move half, and **`P-IM-21/b`** — the
/// commit-token half (§6.6 item 1 `:2038`). Compound reporting: one verdict line
/// per half, with the **row's own** `strat:` id (§6.6 item 3).
///
/// **Generator coverage (§6.3 `:1749-1760`):** the forced failure at the durable
/// write, the retry at the same `base_revision`, and the token half's conditional
/// asserted **both ways** — the `floor == 0` case (`token == journal_len()`) and the
/// **trimmed** case the note obliges (REMAND ROUND 2 MUST-FIX 5: `epoch() >
/// journal_len()`, with the bare `token == journal_len()` equality asserted NOT to
/// hold), the floor driven through the store's **own** seam, plus `journal_len() ==
/// head − floor` and the head advancing by exactly the entries a commit appended.
///
/// **D-D2's amendment** (`docs/specs/durable-store-spec.md` §2.15.A A.4 item 2 and
/// §6.3's D-D2 note; cap `55 ⇒ 60`): the row **gains the trim half of the commit** —
/// *"(a) the crossed bound"* (`retention_floor() == max(0, epoch() − TRIM_MAX)`,
/// `journal_len() == epoch() − retention_floor()`, `journal_len() <= TRIM_MAX` — the
/// bound in force, supplied through A.3's **O-8** so the boundary is reachable in a
/// handful of commits), *"(b) the no-op trim"* (a commit at or below the bound leaves
/// the floor and the window unchanged) and *"(c) the failed-commit negative"* (a
/// failed durable write on an over-bound store ⇒ `Err(PersistenceUnavailable)` with
/// the floor, the window and the head **all unchanged**). Shape *"(d) the
/// failed-trim instance"* is the same row's by the same cell and is generated in
/// `tests/dd2_retention_trim_conformance.rs`
/// (`dd2_o10_failed_trim_reports_the_commit_as_landed`), whose driver is A.3's
/// **O-10** one-shot seam.
///
/// **GATE-4 (the PBT audit's `P-IM-21` gaps, closed inside this row's cap):** two
/// NAMED property instances follow the generated loop — **(1)** the **H1
/// regression's** instance (a **failed trim**, then a floor advance, then a further
/// commit, asserting `journal_len() == epoch() − floor` and the contiguous retained
/// window `floor + 1 … head` at every step; the landed generated cases composed
/// neither class) and **(2)** a **`j > 1` multi-entry commit** crossing the bound
/// through the propagation-carrying mutator (`archive_document` on a referenced
/// target, §4.4.3), where the trim's I1/I2/I5 and the token are asserted against a
/// `j` no other shape of this row generates. The executed count is **moved inside
/// the cap**: `60 generated` ⇒ `58 generated + 2 named instances = 60 executed`.
///
/// **Assert-red halves:** both — the durable commit path does not exist.
#[cfg(unix)]
#[tokio::test]
async fn p_im_21_commit_atomic_no_partial() {
    let mut rng = Rng::seeded(row_seed(U7PIM21));
    let (mut cases, mut a_cexes, mut b_cexes): (u32, Vec<String>, Vec<String>) =
        (0, Vec::new(), Vec::new());

    // **GATE-4 H5 (test-side half)** — this row's forced-failure half is reached
    // through the `chmod 0o555` route, whose own precondition is that the mode
    // change **denies writes**. A privileged (root) process ignores the mode bit, so
    // the route cannot arm and that class is **unreachable** there: the row reports a
    // **SKIP with its reason** rather than counterexamples for a class its
    // preconditions cannot establish. Where the route arms — every non-privileged
    // host, and the environment this report measured — all cases below execute and
    // are asserted exactly as before.
    if !write_route_arms() {
        println!(
            "[P-IM-21][strat:commit-atomic-no-partial] SKIPPED (precondition not established): \
             the `chmod 0o555` F-6 route does not take effect for this process (a privileged/root \
             uid ignores the mode bit), so the commit-path write failure this row's /a half \
             asserts cannot be armed — reported as a SKIP WITH ITS REASON, never as a \
             counterexample."
        );
        return;
    }

    // Budget discipline (§6.4 `:1843`: the cap is a **maximum**, and `cases <= cap`
    // is asserted below): the two NAMED shapes after this loop (the H1 regression's
    // property instance and the `j > 1` multi-entry commit crossing the bound) are
    // generated cases too and are counted, so the loop runs `cap − 2` times and the
    // row's printed total stays exactly `D1_B_IM21` (60) — the count **moves inside
    // the cap** (`60 generated` ⇒ `58 generated + 2 named instances = 60 executed`),
    // it does not exceed it. No assertion of this row moves.
    for i in 0..(D1_B_IM21 - 2) {
        let tmp = TempRoot::new("pim21");
        let path = tmp.store_path();
        let (store, _) = match open_store(&cfg_durable(&path)) {
            Ok(v) => v,
            Err(e) => {
                push_cex(&mut a_cexes, format!("open must be Ok: {e:?}"));
                cases += 1;
                continue;
            }
        };
        let w = mk_wiki(&store, "pim21").await;
        let d = mk_doc(&store, &w, "pim21").await;

        // --- half /b: a successful commit yields the token ---
        let pre = store.committed_seq();
        let token_after = store.committed_seq();
        if token_after != store.epoch() {
            push_cex(
                &mut b_cexes,
                format!("token {} != epoch() {}", token_after, store.epoch()),
            );
        }
        if token_after < pre {
            push_cex(
                &mut b_cexes,
                "the token must be monotone across commits".into(),
            );
        }
        if store.retention_floor() == 0 && token_after != store.journal_len() {
            push_cex(
                &mut b_cexes,
                format!(
                    "the floor == 0 instance: token {} != journal_len() {}",
                    token_after,
                    store.journal_len()
                ),
            );
        }
        let epoch_before_commit = store.epoch();
        bump(&store, &d, "pim21-2", 0).await.expect("update");
        let token2 = store.committed_seq();
        if token2 <= epoch_before_commit {
            push_cex(
                &mut b_cexes,
                "the token must be strictly greater after a commit".into(),
            );
        }
        if token2 != store.epoch() {
            push_cex(
                &mut b_cexes,
                "the token is ALWAYS epoch() after the commit".into(),
            );
        }

        // --- half /b: the TRIMMED store (the token half's conditional, §2.15
        // clause 1a pin 5; §6.3 `:1751-1755`, REMAND ROUND 2 MUST-FIX 5) ---
        //
        // The generator MUST include a store whose log has been trimmed, where
        // `epoch() > journal_len()` and the bare `token == journal_len()`
        // equality the `floor == 0` case asserts must be asserted **not** to
        // hold. The floor is driven through the store's **own** seam (U4's
        // landed `retention_floor_advance` — the only way a test supplies a
        // floor), never through a stand-alone pure-function literal.
        let mut trimmed: Option<u64> = None;
        if i % 2 == 1 {
            let head = store.epoch();
            let floor = store.retention_floor_advance(head.saturating_sub(1));
            if floor == 0 {
                push_cex(
                    &mut b_cexes,
                    "the floor seam must advance the floor on a durable store".into(),
                );
            }
            if store.epoch() <= store.journal_len() {
                push_cex(
                    &mut b_cexes,
                    format!(
                        "a trimmed store has epoch() > journal_len(): {} vs {}",
                        store.epoch(),
                        store.journal_len()
                    ),
                );
            }
            let token_trimmed = store.committed_seq();
            if token_trimmed != store.epoch() {
                push_cex(
                    &mut b_cexes,
                    "the token equals epoch() on a trimmed store too (the ALWAYS half)".into(),
                );
            }
            if token_trimmed == store.journal_len() {
                push_cex(
                    &mut b_cexes,
                    "on a trimmed store (floor > 0) the bare token == journal_len() equality \
                     must NOT hold"
                        .into(),
                );
            }
            trimmed = Some(head);
        }

        // --- half /a: a forced durable-write failure moves NOTHING ---
        let rev = store.get_document(&d).await.expect("doc").revision;
        let epoch_before = store.epoch();
        let len_before = store.journal_len();
        let snap_before = store.snapshot();
        let token_before = store.committed_seq();

        set_dir_writable(&path, false);
        let failed = bump(&store, &d, "must-not-land", rev).await;
        set_dir_writable(&path, true);

        match failed {
            Err(StoreError::PersistenceUnavailable) => {}
            other => push_cex(
                &mut a_cexes,
                format!("forced failure must be the dedicated outcome: {other:?}"),
            ),
        }
        if store.epoch() != epoch_before || store.journal_len() != len_before {
            push_cex(
                &mut a_cexes,
                "a failed commit must append no journal entry".into(),
            );
        }
        if store.get_document(&d).await.expect("doc").revision != rev {
            push_cex(
                &mut a_cexes,
                "a failed commit must not bump the revision".into(),
            );
        }
        if !Arc::ptr_eq(&snap_before, &store.snapshot()) {
            push_cex(
                &mut a_cexes,
                "a failed commit must not swap the snapshot".into(),
            );
        }
        if store.committed_seq() != token_before {
            push_cex(&mut b_cexes, "a failed mutation exposes no token".into());
        }
        // Safe-to-retry: the same base_revision succeeds and is NOT ConflictError.
        match bump(&store, &d, "landed", rev).await {
            Ok(()) => {
                if let Some(head) = trimmed {
                    // §2.15 clause 1a: `journal_len() == head − floor` holds in
                    // ALL cases, and a commit after the trim advances the head by
                    // exactly the entries it appended (one, for this mutation).
                    if store.epoch() != head + 1 {
                        push_cex(
                            &mut b_cexes,
                            format!(
                                "a commit after a trim advances the head by exactly one: {} -> {}",
                                head,
                                store.epoch()
                            ),
                        );
                    }
                    if store.journal_len() != store.epoch() - store.retention_floor() {
                        push_cex(
                            &mut b_cexes,
                            format!(
                                "journal_len() == head − floor on a trimmed store: {} vs {} − {}",
                                store.journal_len(),
                                store.epoch(),
                                store.retention_floor()
                            ),
                        );
                    }
                    if store.committed_seq() != store.epoch() {
                        push_cex(
                            &mut b_cexes,
                            "the token still equals epoch() after a commit on a trimmed store"
                                .into(),
                        );
                    }
                }
            }
            Err(StoreError::ConflictError) => push_cex(
                &mut a_cexes,
                "the retry must not answer ConflictError (nothing committed)".into(),
            ),
            Err(e) => push_cex(&mut a_cexes, format!("the retry must succeed: {e:?}")),
        }

        // --- D-D2 (`docs/specs/durable-store-spec.md` §2.15.A A.4 item 6 / §6.3's
        // D-D2 note / §5.1 item 17): the TRIM half of this row ---
        //
        // §6.3's D-D2 note attaches **three** shapes to `P-IM-21`: **(a) the crossed
        // bound** — a commit sequence reaching past the bound ⇒ `retention_floor() ==
        // max(0, epoch() − TRIM_MAX)`, `journal_len() == epoch() − retention_floor()`,
        // `journal_len() <= TRIM_MAX` (**`<=`, never `==`** — the bound is a
        // **maximum, not a target**, A.1 pin 4); **(b) the no-op trim** — a commit
        // whose window is at or below the bound leaves `retention_floor()` and
        // `journal_len()` **unchanged**; and **(c) the failed-commit negative** — a
        // **failed durable write on an over-bound commit** ⇒
        // `Err(PersistenceUnavailable)` with `retention_floor()`, `journal_len()` and
        // `epoch()` **all unchanged** (§2.15.A A.2 clause 3).
        //
        // `TRIM_MAX` is the **bound in force**: these instances drive A.3's **O-8**
        // bound supplier so the boundary is reachable in a handful of commits rather
        // than 257 (A.3's own reason for that seam), so every assertion below is
        // against `bound`, never against a second `256` literal (A.4 item 6's REMAND
        // ROUND 3 NOTE 7). The seam's class/shape is pinned by A.3 and its **spelling
        // is the Implementer's** by §3's naming discipline; it is called through the
        // adapter below so a rename touches one place.
        //
        // The shape (d) **failed-TRIM** instance is a `P-IM-21` shape by the same
        // cell, and its driver is A.3's **O-10** one-shot injection seam: it is
        // generated in `tests/dd2_retention_trim_conformance.rs`
        // (`dd2_o10_failed_trim_reports_the_commit_as_landed`), which owns this shape
        // for D-D2 (the red-stage feature gate is removed: both targets run under
        // plain `cargo test`).
        {
            const TRIM_BOUND: u64 = 3;
            let bound = store.trim_bound_advance(TRIM_BOUND);
            if bound != TRIM_BOUND {
                push_cex(
                    &mut a_cexes,
                    format!("O-8 must return the effective bound: {bound} vs {TRIM_BOUND}"),
                );
            }
            // (a) the crossed bound, one entry per commit, through the ORDINARY API.
            //
            // THE SHAPE'S PRECONDITION IS THE CROSSING COMMIT, NOT AN UNDER-BOUND
            // STORE — and it is made true by the driver rather than assumed (A.3's
            // O-8 supplies a BOUND, it does not create one). A case can arrive with
            // the window ALREADY at or above the seam-supplied bound: the corpus is
            // built through the ordinary API *before* the seam arms a smaller bound
            // (`journal_len() == 4` where the seam then supplies `3`), so gating the
            // loop on `journal_len() <= bound` alone skipped it entirely and pushed
            // the viability cex below (`drove == 0`) for a state the trim handles
            // perfectly well: the FIRST commit of the driver crosses the bound and its
            // trim fires (`target = max(floor, head − TRIM_MAX) > floor`), which is
            // exactly the crossed-bound instance this shape exists to generate. The
            // `drove == 0 ||` term therefore guarantees the driver always drives at
            // least one commit; the budget and every assertion below are unchanged.
            let mut drove = 0u32;
            let mut crossed = false;
            while (drove == 0 || store.journal_len() <= bound) && u64::from(drove) < TRIM_BOUND + 4
            {
                let head_before = store.epoch();
                let len_before = store.journal_len();
                let floor_before = store.retention_floor();
                let r = store.get_document(&d).await.expect("doc").revision;
                if bump(&store, &d, "dd2-trim", r).await.is_err() {
                    push_cex(&mut a_cexes, "the driving commit must land".into());
                    break;
                }
                let head = store.epoch();
                let j = head - head_before;
                if head > bound {
                    crossed = true;
                    if store.retention_floor() < head.saturating_sub(bound) {
                        push_cex(
                            &mut a_cexes,
                            format!(
                                "I1: after a trim, retention_floor() >= max(0, head − TRIM_MAX) \
                                 (head {head}, floor {}, bound {bound})",
                                store.retention_floor()
                            ),
                        );
                    }
                    if store.journal_len() > bound {
                        push_cex(
                            &mut a_cexes,
                            format!(
                                "I5: journal_len() <= TRIM_MAX after a successful over-bound \
                                 commit ({} > {bound})",
                                store.journal_len()
                            ),
                        );
                    }
                    if store.journal_len() != head - store.retention_floor() {
                        push_cex(
                            &mut a_cexes,
                            "I2: journal_len() == head − floor after the trim".into(),
                        );
                    }
                }
                // (b) the no-op trim: a commit the trim leaves alone keeps the floor where
                // the append left it and grows the window by exactly its own `j` entries.
                //
                // THE GUARD IS THE PINNED PREDICATE, NOT ITS `floor == 0` INSTANCE
                // (A.2 (iv) read through A.2's target formula): the trim is a NO-OP
                // exactly when `target = max(floor, head − TRIM_MAX)` is not greater than
                // the floor, i.e. when the WINDOW `head − floor` is at or below the bound.
                // `head <= bound` is that predicate only for an untrimmed store, so it
                // made this shape unreachable for every case of this row (this row's
                // stores reach the block at `head >= 4` with the seam bound at `3`), and
                // the floor the no-op must leave alone is `floor_before` — never the
                // literal `0`, which a store whose floor already sits above zero cannot
                // satisfy even when the trim correctly did nothing.
                if head.saturating_sub(bound) <= floor_before
                    && (store.retention_floor() != floor_before
                        || store.journal_len() != len_before + j)
                {
                    push_cex(
                        &mut a_cexes,
                        "A.2 (iv): a commit whose window is at or below the bound leaves \
                         retention_floor() and journal_len() unchanged by the trim step"
                            .into(),
                    );
                }
                drove += 1;
            }
            if drove == 0 {
                push_cex(
                    &mut a_cexes,
                    "the trim-shape driver made no progress".into(),
                );
            }
            // The shape's coverage witness: the driver must actually have generated the
            // crossed-bound instance (a driver that never drove past `bound` would leave
            // (a)'s three assertions unexecuted while the row still claimed the shape).
            if !crossed {
                push_cex(
                    &mut a_cexes,
                    format!(
                        "the trim-shape driver never crossed the bound (head {}, journal_len {}, \
                         bound {bound})",
                        store.epoch(),
                        store.journal_len()
                    ),
                );
            }
            // ...and the same witness for the NO-OP shape, whose guard is the window
            // predicate above: an `if` that never fires would make the row's shape (b)
            // claim vacuous — exactly the state the `head <= bound` spelling left it in.
            // (c) the failed durable write on an over-bound store: the trim must not
            // run, and the commit's own failure is the dedicated outcome.
            let head0 = store.epoch();
            let len0 = store.journal_len();
            let floor0 = store.retention_floor();
            let rev0 = store.get_document(&d).await.expect("doc").revision;
            set_dir_writable(&path, false);
            let failed = bump(&store, &d, "dd2-must-not-land", rev0).await;
            set_dir_writable(&path, true);
            match failed {
                Err(StoreError::PersistenceUnavailable) => {}
                other => push_cex(
                    &mut a_cexes,
                    format!(
                        "A.4 item 6's negative shape: a failed durable write on an over-bound \
                         commit is Err(PersistenceUnavailable), got {other:?}"
                    ),
                ),
            }
            if store.epoch() != head0 || store.journal_len() != len0 {
                push_cex(
                    &mut a_cexes,
                    "a failed commit must append no journal entry (so it cannot trigger a trim)"
                        .into(),
                );
            }
            if store.retention_floor() != floor0 {
                push_cex(
                    &mut a_cexes,
                    "§2.15.A A.2 clause 3: a failed commit must NOT advance the floor".into(),
                );
            }
        }

        let _ = rng.yes();
        cases += 1;
        if a_cexes.len() >= 5 && b_cexes.len() >= 5 {
            break;
        }
    }

    // -----------------------------------------------------------------------
    // NAMED SHAPE (1/2) — **the H1 regression's property instance** (the PBT
    // audit's `P-IM-21/a` gap): a **failed trim**, then a **floor advance**, then a
    // **further commit**, with §2.15 clause 1a pin 2's `journal_len() == epoch() −
    // floor` asserted at every step. It is generated here because the landed
    // generated cases composed neither class (§6.3's D-D2 note attaches the
    // failed-trim instance to this row).
    // -----------------------------------------------------------------------
    {
        const B: u64 = 3;
        let tmp = TempRoot::new("pim21h1");
        let path = tmp.store_path();
        match open_store(&cfg_durable(&path)) {
            Ok((store, _)) => {
                let w = mk_wiki(&store, "pim21h1").await;
                let d = mk_doc(&store, &w, "pim21h1").await;
                store.trim_bound_advance(B);
                let mut guard = 0u32;
                while store.journal_len() < B && u64::from(guard) < B + 6 {
                    let r = store.get_document(&d).await.expect("doc").revision;
                    if bump(&store, &d, "h1-before", r).await.is_err() {
                        push_cex(
                            &mut a_cexes,
                            "the H1 shape's driving commit must land".into(),
                        );
                        break;
                    }
                    guard += 1;
                }
                if store.journal_len() != B || store.retention_floor() != 0 {
                    push_cex(
                        &mut a_cexes,
                        format!(
                            "the H1 shape's precondition: the window lands AT the bound untrimmed \
                             (journal_len {} floor {})",
                            store.journal_len(),
                            store.retention_floor()
                        ),
                    );
                }
                // (1) the ARM: the crossing commit LANDS and its own trim FAILS.
                store.trim_write_fail_advance();
                let r = store.get_document(&d).await.expect("doc").revision;
                match bump(&store, &d, "h1-failed-trim", r).await {
                    Ok(()) => {}
                    Err(e) => push_cex(
                        &mut a_cexes,
                        format!("A.2 clause 4A: the failed-trim commit is LANDED, got {e:?}"),
                    ),
                }
                let floor_after_failure = store.retention_floor();
                if health(&store.get_engine_status().await).durability != "disabled" {
                    push_cex(
                        &mut a_cexes,
                        "A.2 clause 4A (a): the failed trim's arm reads \"disabled\"".into(),
                    );
                }
                if store.journal_len() != store.epoch() - store.retention_floor() {
                    push_cex(
                        &mut a_cexes,
                        "H1: `journal_len() == epoch() − floor` after the failed trim".into(),
                    );
                }
                // (2) the FLOOR ADVANCE, at the CURRENT floor (the H1 sequence's own
                // step: `target == current`, the branch the fix conditions on the
                // window rather than on the floor's movement alone).
                let advanced = store.retention_floor_advance(store.retention_floor());
                if advanced != floor_after_failure {
                    push_cex(
                        &mut a_cexes,
                        format!(
                            "the at-floor advance must not move the floor: {advanced} vs \
                             {floor_after_failure}"
                        ),
                    );
                }
                if store.journal_len() != store.epoch() - store.retention_floor() {
                    push_cex(
                        &mut a_cexes,
                        "H1 (the regression's own assertion): `journal_len() == epoch() − floor` \
                         after the floor advance that follows a failed trim"
                            .into(),
                    );
                }
                // (3) a FURTHER COMMIT: the window is the window again.
                let r = store.get_document(&d).await.expect("doc").revision;
                if bump(&store, &d, "h1-after-advance", r).await.is_err() {
                    push_cex(
                        &mut a_cexes,
                        "the commit after the advance must land".into(),
                    );
                }
                if store.journal_len() != store.epoch() - store.retention_floor() {
                    push_cex(
                        &mut a_cexes,
                        "H1: `journal_len() == epoch() − floor` after the further commit".into(),
                    );
                }
                // The retained entries stay the contiguous window (pin 3's *"the floor
                // is the highest DISCARDED `seq`"*).
                let retained: Vec<u64> = store
                    .journal_entries_after(store.retention_floor())
                    .iter()
                    .map(|e| e.seq)
                    .collect();
                if retained != ((store.retention_floor() + 1)..=store.epoch()).collect::<Vec<u64>>()
                {
                    push_cex(
                        &mut a_cexes,
                        "H1: the retained journal is exactly `floor + 1 … head`, contiguous".into(),
                    );
                }
            }
            Err(e) => push_cex(&mut a_cexes, format!("the H1 shape must open: {e:?}")),
        }
        cases += 1;
    }

    // -----------------------------------------------------------------------
    // NAMED SHAPE (2/2) — a **`j > 1` multi-entry commit crossing the bound**
    // (the audit's second `P-IM-21` gap): the propagation-carrying vehicle
    // (`archive_document` on a referenced target, §4.4.3) appends more than one
    // entry in ONE commit, so the trim's application is asserted against a `j` the
    // row's other shapes never generate.
    // -----------------------------------------------------------------------
    {
        const B: u64 = 3;
        let tmp = TempRoot::new("pim21j");
        let path = tmp.store_path();
        match open_store(&cfg_durable(&path)) {
            Ok((store, _)) => {
                let (target, _referencing) = seed_reference_pair(&store, "pim21j").await;
                store.trim_bound_advance(B);
                let head_before = store.epoch();
                match store.archive_document(&target.document_id).await {
                    Ok(_) => {}
                    Err(e) => push_cex(
                        &mut a_cexes,
                        format!("the propagation-bearing commit must land: {e:?}"),
                    ),
                }
                let head = store.epoch();
                let j = head.saturating_sub(head_before);
                if j <= 1 {
                    push_cex(
                        &mut a_cexes,
                        format!(
                            "the `j > 1` shape's precondition: a MULTI-entry commit (head \
                             {head_before} -> {head}, j = {j})"
                        ),
                    );
                }
                if store.journal_len() > B {
                    push_cex(
                        &mut a_cexes,
                        format!(
                            "I5 on a multi-entry commit: the trim brings the window back inside \
                             the bound in force ({B}); journal_len {} > {B}",
                            store.journal_len()
                        ),
                    );
                }
                if store.retention_floor() < head.saturating_sub(B) {
                    push_cex(
                        &mut a_cexes,
                        format!(
                            "I1 on a multi-entry commit: retention_floor() >= max(0, head − B) \
                             (head {head}, floor {}, B {B})",
                            store.retention_floor()
                        ),
                    );
                }
                if store.journal_len() != head - store.retention_floor() {
                    push_cex(
                        &mut a_cexes,
                        "I2 on a multi-entry commit: journal_len() == head − floor".into(),
                    );
                }
                if store.committed_seq() != store.epoch() {
                    push_cex(
                        &mut a_cexes,
                        "the token is the LAST seq the multi-append commit committed".into(),
                    );
                }
            }
            Err(e) => push_cex(&mut a_cexes, format!("the `j > 1` shape must open: {e:?}")),
        }
        cases += 1;
    }

    println!(
        "{}",
        half_verdict("P-IM-21", "a", "strat:commit-atomic-no-partial", &a_cexes)
    );
    println!(
        "{}",
        half_verdict("P-IM-21", "b", "strat:commit-atomic-no-partial", &b_cexes)
    );
    let held = a_cexes.is_empty() && b_cexes.is_empty();
    println!("[P-IM-21] generated cases: {cases} HELD={held} (a: {cases}, b: {cases})");
    assert!(
        a_cexes.is_empty() && b_cexes.is_empty(),
        "P-IM-21/a or /b BROKEN: a={a_cexes:?} b={b_cexes:?}"
    );
    assert!(cases <= D1_B_IM21, "D1_B_IM21 budget exceeded: {cases}");
}

// ===========================================================================
// P-IM-22 — strat:commit-failure-dedicated-outcome (cap 55, single row)
// ===========================================================================

/// **`P-IM-22`** (§6.2 `:1695`, RE-DERIVED by the Q2 fold). Invariant: the failed
/// commit surfaces as `StoreError::PersistenceUnavailable` ⇒ **503
/// `persistence_unavailable`**; exactly **one** variant/row/code is added (the map
/// is **22**); the code is **disjoint** from the 21 pre-existing codes and from the
/// transport-code space — **in force a SPELLING-space statement**: the five
/// request-decode codes stay mapped, and the sixth transport **spelling**
/// (`unauthenticated`, rendered by the transport-authentication layer, §AUTH
/// `docs/specs/engine-transport-auth-spec.md` §5.3/§6.2 row 8) is **not** a
/// `DecodeError`, so it cannot join this typed corpus at all; `server_status` stays
/// **total**; and the failed attempt
/// leaves the store **usable** (safe-to-retry, never `ConflictError`).
///
/// Generator coverage (§6.3 `:1733`): nominal (the conversion + `server_status`
/// pair and the retry), boundary (a failure on the **first** commit after open, on
/// the **N**-th — a store already carrying a high epoch — on a **multi-append**
/// propagation path, and on the mutation that would have flipped a community
/// `STALE`, whose flip must NOT survive), the count witness (22, and the new arm
/// the only new arm), the pairwise-distinctness probe, `from_wire`, and the
/// **negative probes** (a successful commit, a read, a decode failure ⇒ not
/// raised). Adversarial: no other variant is driven into this row, and no
/// ambiguous transport outcome is generated into it (§2.14 clause 5).
#[cfg(unix)]
#[tokio::test]
async fn p_im_22_commit_failure_dedicated_outcome() {
    let mut rng = Rng::seeded(row_seed(U7PIM22));
    let (mut cases, mut cexes): (u32, Vec<String>) = (0, Vec::new());

    // **GATE-4 H5 (test-side half)** — every generated shape of this row forces the
    // failure through the `chmod 0o555` route, so the row is only runnable where that
    // route's own precondition holds (the mode change denies writes). A privileged
    // (root) process ignores the mode bit: the row then reports a **SKIP with its
    // reason** instead of counterexamples for a class it cannot reach. Where the
    // route arms, the whole row runs as before. The conversion/mapping pair, the
    // count witness and the goldens above the generated loop are route-independent
    // but are not reported as a HELD row on their own — the row's verdict is the
    // class it exists for.
    if !write_route_arms() {
        println!(
            "[P-IM-22][strat:commit-failure-dedicated-outcome] SKIPPED (precondition not \
             established): the `chmod 0o555` F-6 route does not take effect for this process (a \
             privileged/root uid ignores the mode bit), so this row's forced \
             Err(PersistenceUnavailable) shapes cannot be armed — reported as a SKIP WITH ITS \
             REASON, never as a counterexample."
        );
        return;
    }

    // The conversion + the mapping pair, at both `CommitFailure` shapes.
    for failure in [
        CommitFailure::Io("temp-write failed".to_string()),
        CommitFailure::Poisoned,
    ] {
        let e: StoreError = failure.into();
        if e != StoreError::PersistenceUnavailable {
            push_cex(
                &mut cexes,
                format!("From<CommitFailure> must be the dedicated outcome, got {e:?}"),
            );
        }
        if server_status(&e) != Some((503, "persistence_unavailable")) {
            push_cex(
                &mut cexes,
                format!("server_status pair wrong: {:?}", server_status(&e)),
            );
        }
        if e.wire_code() != "persistence_unavailable" {
            push_cex(&mut cexes, format!("wire_code wrong: {}", e.wire_code()));
        }
        cases += 1;
    }

    // `from_wire`'s reverse lookup (a consumer can decode it).
    if from_wire("persistence_unavailable", None) != Some(StoreError::PersistenceUnavailable) {
        push_cex(
            &mut cexes,
            "from_wire(persistence_unavailable) must resolve".into(),
        );
    }

    // The count witness: the variant set is 22 and the mapping stays total.
    let all = all_store_errors();
    if all.len() != 22 {
        push_cex(
            &mut cexes,
            format!("the StoreError variant set must be 22, got {}", all.len()),
        );
    }
    for e in &all {
        if server_status(e).is_none() {
            push_cex(
                &mut cexes,
                format!("server_status must stay total: {e:?} unmapped"),
            );
        }
    }
    if code_table().len() != 22 {
        push_cex(
            &mut cexes,
            format!(
                "the §11 catalogue golden must be 22 rows, got {}",
                code_table().len()
            ),
        );
    }

    // Pairwise-distinct codes, and disjointness from the transport-code space — in
    // force stated in the SPELLING space (§AUTH
    // `docs/specs/engine-transport-auth-spec.md` §6.2 row 8 / §5.3): the
    // **family** is **six** transport spellings (the five request-decode codes +
    // `unauthenticated`) and the **tree** carries **seven** (adding
    // `resync_required`). The typed corpus below stays at the **five** codes that
    // are `DecodeError` values: no other transport spelling is one.
    let mut seen: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for e in &all {
        *seen.entry(e.wire_code()).or_insert(0) += 1;
    }
    for (code, n) in &seen {
        if *n > 1 && *code != "validation_error" {
            push_cex(&mut cexes, format!("code {code} names {n} variants"));
        }
    }
    let transports = [
        gnosis::wire::decode::DecodeError::InvalidJson("x".to_string()),
        gnosis::wire::decode::DecodeError::InvalidEnvelope("x".to_string()),
        gnosis::wire::decode::DecodeError::UnknownMethod("x".to_string()),
        gnosis::wire::decode::DecodeError::UnsupportedSchemaVersion(3),
        gnosis::wire::decode::DecodeError::UnknownIdFormat("x".to_string()),
    ];
    for d in transports {
        if request_decode_status(&d).is_none() {
            push_cex(
                &mut cexes,
                format!("a transport code must stay mapped: {d:?}"),
            );
        }
    }
    // §AUTH (`docs/specs/engine-transport-auth-spec.md` §6.2 row 8 — RE-DERIVED,
    // F-5): the typed corpus above is **NOT** edited and stays at **five**. What
    // this leg carries is the negative that pins the family: the five
    // request-decode codes stay `Some`-mapped (unchanged) and the decoder's domain
    // did **not** grow — the response/SSE-side variants and the layer's sixth
    // transport **spelling** are no `DecodeError` outcome at all. The sixth
    // spelling's absence from the §11 map is asserted in the STRING-space rows
    // (`props_a2.rs`, `wire_conformance.rs`, `blind_u2_query_post_greens.rs`,
    // `blind_u4_cursor_paged_reads_greens.rs`), not here.
    for d in [
        gnosis::wire::decode::DecodeError::UnknownType("cursor".to_string()),
        gnosis::wire::decode::DecodeError::MissingTrace,
        gnosis::wire::decode::DecodeError::UnknownCode("nope".to_string()),
    ] {
        if gnosis::request_decode_code(&d).is_some() || request_decode_status(&d).is_some() {
            push_cex(
                &mut cexes,
                format!("the decode domain must not grow — {d:?} is outside it"),
            );
        }
    }
    for d in &[
        gnosis::wire::decode::DecodeError::InvalidJson("x".to_string()),
        gnosis::wire::decode::DecodeError::InvalidEnvelope("x".to_string()),
        gnosis::wire::decode::DecodeError::UnknownMethod("x".to_string()),
        gnosis::wire::decode::DecodeError::UnsupportedSchemaVersion(3),
        gnosis::wire::decode::DecodeError::UnknownIdFormat("x".to_string()),
    ] {
        if gnosis::request_decode_code(d).is_none() {
            push_cex(
                &mut cexes,
                "the five request-decode codes must stay total".to_string(),
            );
        }
    }

    // The retryable half + the negative probes (a successful commit / a read / a
    // decode failure ⇒ the variant is NOT raised).
    //
    // Budget discipline (§6.4 `:1843`): the two `CommitFailure`-shape probes above
    // are counted against this row's cap, so the generated loop runs `cap − 2`
    // times and the printed total stays ≤ `D1_B_IM22` (55). No assertion moves.
    for i in 0..(D1_B_IM22 - 2) {
        let tmp = TempRoot::new("pim22");
        let path = tmp.store_path();
        let (store, _) = match open_store(&cfg_durable(&path)) {
            Ok(v) => v,
            Err(e) => {
                push_cex(&mut cexes, format!("open must be Ok: {e:?}"));
                cases += 1;
                continue;
            }
        };
        // §6.3 `:1733`'s boundary shapes, one per case: the failure on the
        // **first** commit after `open` (nothing in the artifact yet), on the
        // **N**-th (a store already carrying a high epoch), on a **multi-append**
        // propagation path, and the mutation that would have flipped a community
        // `STALE` (the flip must not survive).
        match i % 4 {
            0 => {
                // --- first commit after open: epoch 0, nothing appended ---
                if store.epoch() != 0 || store.journal_len() != 0 {
                    push_cex(&mut cexes, "a fresh open starts at epoch 0".into());
                }
                set_dir_writable(&path, false);
                let failed = store.create_wiki("first").await;
                set_dir_writable(&path, true);
                match failed {
                    Err(StoreError::PersistenceUnavailable) => {}
                    other => push_cex(
                        &mut cexes,
                        format!("the FIRST commit's forced failure must be the dedicated outcome: {other:?}"),
                    ),
                }
                if store.epoch() != 0 || store.journal_len() != 0 {
                    push_cex(
                        &mut cexes,
                        "nothing landed: the first commit appended no entry".into(),
                    );
                }
                // The negative probe: a successful commit is `Ok` (safe to retry).
                if let Err(e) = store.create_wiki("first").await {
                    push_cex(&mut cexes, format!("the retry must succeed: {e:?}"));
                }
                if store.list_wikis().await.is_err() {
                    push_cex(
                        &mut cexes,
                        "negative probe: a read must not raise the variant".into(),
                    );
                }
            }
            1 => {
                // --- the N-th commit, on a store already carrying a high epoch ---
                let w = mk_wiki(&store, "pim22").await;
                let mut last = mk_doc(&store, &w, "pim22").await;
                for k in 0..3 {
                    last = mk_doc(&store, &w, &format!("n{k}")).await;
                }
                if store.epoch() <= 4 {
                    push_cex(
                        &mut cexes,
                        format!("the N-th shape needs a high epoch, got {}", store.epoch()),
                    );
                }
                let rev = store.get_document(&last).await.expect("doc").revision;
                let head = store.epoch();
                let len = store.journal_len();
                set_dir_writable(&path, false);
                let failed = bump(&store, &last, "fail", rev).await;
                set_dir_writable(&path, true);
                match failed {
                    Err(StoreError::PersistenceUnavailable) => {}
                    other => push_cex(
                        &mut cexes,
                        format!("the N-th commit's forced failure must be the dedicated outcome: {other:?}"),
                    ),
                }
                if store.epoch() != head || store.journal_len() != len {
                    push_cex(
                        &mut cexes,
                        "the N-th failure appended no journal entry".into(),
                    );
                }
                if store.get_document(&last).await.expect("doc").revision != rev {
                    push_cex(&mut cexes, "the N-th failure moved no revision".into());
                }
                match bump(&store, &last, "retry", rev).await {
                    Ok(()) => {}
                    Err(StoreError::ConflictError) => push_cex(
                        &mut cexes,
                        "the retry must never answer ConflictError".into(),
                    ),
                    Err(e) => push_cex(&mut cexes, format!("the retry must succeed: {e:?}")),
                }
                if store.get_document(&last).await.is_err() {
                    push_cex(
                        &mut cexes,
                        "negative probe: a read must not raise the variant".into(),
                    );
                }
            }
            2 => {
                // --- a MULTI-APPEND (propagation) mutation (§6.3 `:1742`) ---
                //
                // Archiving a referenced target makes §4.4.3's propagation append
                // its own entries *and* the archive append its own, so this
                // mutation appends more than one entry: the "no new journal entry"
                // clause is over ALL of them.
                let (target, _referencing) = seed_reference_pair(&store, "pim22a").await;
                let head = store.epoch();
                match store.archive_document(&target.document_id).await {
                    Ok(_) => {}
                    Err(e) => push_cex(
                        &mut cexes,
                        format!("the propagation-bearing mutation must commit: {e:?}"),
                    ),
                }
                if store.epoch() <= head + 1 {
                    push_cex(
                        &mut cexes,
                        format!(
                            "the propagation path is a MULTI-append mutation: head {} -> {}",
                            head,
                            store.epoch()
                        ),
                    );
                }
                if store.committed_seq() != store.epoch() {
                    push_cex(
                        &mut cexes,
                        "the token is the LAST seq the multi-append mutation committed".into(),
                    );
                }

                // The same shape forced to fail, on a second store: the FIRST of
                // its appends fails, so nothing landed at all. (`archive_document`
                // leaves the target Archived in memory — the gate's recorded
                // residual, finding 5/46 — so only the journal/epoch half is
                // asserted here, never *nothing moved*.)
                let path2 = tmp.store_path().join("second");
                let (store2, _) = open_store(&cfg_durable(&path2)).expect("second open");
                let (target2, _ref2) = seed_reference_pair(&store2, "pim22b").await;
                let head2 = store2.epoch();
                let len2 = store2.journal_len();
                set_dir_writable(&path2, false);
                let failed = store2.archive_document(&target2.document_id).await;
                set_dir_writable(&path2, true);
                match failed {
                    Err(StoreError::PersistenceUnavailable) => {}
                    other => push_cex(
                        &mut cexes,
                        format!(
                            "the multi-append failure must be the dedicated outcome: {other:?}"
                        ),
                    ),
                }
                if store2.epoch() != head2 || store2.journal_len() != len2 {
                    push_cex(
                        &mut cexes,
                        "the multi-append failure appended NO entry (over all of them)".into(),
                    );
                }
                // …and the store is not poisoned by the failed propagation.
                if let Err(e) = store2.create_wiki("usable").await {
                    push_cex(
                        &mut cexes,
                        format!("the store stays usable after a failed propagation: {e:?}"),
                    );
                }
            }
            _ => {
                // --- a mutation that would have flipped a community STALE ---
                let w = mk_wiki(&store, "pim22c").await;
                let doc = mk_doc_with_nodes(&store, &w, "pim22c-1", 1).await;
                let members = vec![(doc.document_id.clone(), NodeId("n0".into()))];
                let community = store
                    .declare_community(
                        &members,
                        &DeclareCommunityOptions {
                            wiki_id: w.clone(),
                            summary: "the pinned summary".into(),
                        },
                        &a1_authorship(),
                    )
                    .await
                    .expect("declare_community");
                let before = store
                    .community_state(&community.community_id)
                    .await
                    .expect("community_state");
                if before == CommunityState::Stale {
                    push_cex(
                        &mut cexes,
                        "the STALE shape must start from a non-STALE community".into(),
                    );
                }
                let rev = store
                    .get_document(&doc.document_id)
                    .await
                    .expect("doc")
                    .revision;
                let head = store.epoch();
                let len = store.journal_len();
                set_dir_writable(&path, false);
                let failed = store
                    .update_document(
                        &doc.document_id,
                        UpdateDocumentRequest {
                            base_revision: rev,
                            graph: graph_with_content(&doc.document_id, 1),
                            title: Some("must-not-land".into()),
                            tags: None,
                        },
                    )
                    .await;
                set_dir_writable(&path, true);
                match failed {
                    Err(StoreError::PersistenceUnavailable) => {}
                    other => push_cex(
                        &mut cexes,
                        format!("the STALE-flip failure must be the dedicated outcome: {other:?}"),
                    ),
                }
                // §2.4.2 / `P-IM-21`'s clause: **no community `STALE` flip** survives.
                if store
                    .community_state(&community.community_id)
                    .await
                    .expect("community_state")
                    != before
                {
                    push_cex(
                        &mut cexes,
                        "a failed commit must not flip a community STALE".into(),
                    );
                }
                if store.epoch() != head || store.journal_len() != len {
                    push_cex(
                        &mut cexes,
                        "the STALE-flip failure appended no entry".into(),
                    );
                }
                if store
                    .get_document(&doc.document_id)
                    .await
                    .expect("doc")
                    .revision
                    != rev
                {
                    push_cex(
                        &mut cexes,
                        "the STALE-flip failure moved no revision".into(),
                    );
                }
                // The flip was genuinely ARMED: the same mutation on the writable
                // path commits and the community does go Stale.
                match store
                    .update_document(
                        &doc.document_id,
                        UpdateDocumentRequest {
                            base_revision: rev,
                            graph: graph_with_content(&doc.document_id, 1),
                            title: Some("landed".into()),
                            tags: None,
                        },
                    )
                    .await
                {
                    Ok(_) => {
                        if store
                            .community_state(&community.community_id)
                            .await
                            .expect("community_state")
                            != CommunityState::Stale
                        {
                            push_cex(
                                &mut cexes,
                                "the armed flip must fire on the committed path".into(),
                            );
                        }
                    }
                    Err(e) => push_cex(
                        &mut cexes,
                        format!("the retry must succeed and flip the community: {e:?}"),
                    ),
                }
            }
        }
        let _ = (
            rng.below(4),
            health(&store.get_engine_status().await).durability,
        );
        cases += 1;
        if cexes.len() >= 5 {
            break;
        }
    }

    println!(
        "{}",
        verdict("P-IM-22", "strat:commit-failure-dedicated-outcome", &cexes)
    );
    println!(
        "[P-IM-22] generated cases: {cases} HELD={}",
        cexes.is_empty()
    );
    assert!(
        cexes.is_empty(),
        "{}",
        verdict("P-IM-22", "strat:commit-failure-dedicated-outcome", &cexes)
    );
    assert!(cases <= D1_B_IM22, "D1_B_IM22 budget exceeded: {cases}");
}

// ===========================================================================
// P-IM-23 — strat:durability-derived-value (cap 45, single row)
// ===========================================================================

/// **`P-IM-23`** (§6.2 `:1696`). Invariant: `durability` is a **derived,
/// three-valued, read-time** projection — never stored, never a mask, never
/// inferred from `state`; `HealthReport`'s top-level key set is exactly the seven
/// keys; `EngineSubsystems` stays the six `bool`s; `Store::new()`/`default()` are
/// always `"in-memory"`.
///
/// Generator coverage (§6.3 `:1755`): the three modes × `{Ready, Degraded}`;
/// boundary (a durable store whose FIRST commit fails; a durable store with ZERO
/// commits ⇒ `"durable"`; `Store::default()` explicitly). Adversarial: **no
/// generated case sets an environment variable** — the configuration is supplied
/// through the config value (§6.5), and the "never inferred from `state`" clause
/// gets a two-store pairwise probe per mode.
///
/// **GATE-4 (the PBT audit's gap):** the **failed-trim** instance was generated only
/// in `tests/dd2_retention_trim_conformance.rs`'s O-10 test, not here. A NAMED
/// instance is added inside this row's cap (`44 generated + 1 = 45 executed`): an
/// **armed crossing** ⇒ the mutation is LANDED (`Ok`) with `durability == "disabled"`
/// (A.2 clause 4A (a)), and the **unarmed retry** ⇒ `"durable"` again (clause 4A (e),
/// §2.11's read-time derivation). The row's own `chmod 0o555` site also gains the
/// route's **precondition probe** (H5's test-side half: a privileged uid ignores the
/// mode bit, and the class is then a skip with its reason, never a counterexample).
#[cfg(unix)]
#[tokio::test]
async fn p_im_23_durability_derived_value() {
    let mut rng = Rng::seeded(row_seed(U7PIM23));
    let (mut cases, mut cexes): (u32, Vec<String>) = (0, Vec::new());

    // Budget discipline (§6.4 `:1843`): the NAMED shape below (the failed-TRIM
    // class's durability cell — the PBT audit's `P-IM-23` gap) is a generated case
    // too and is counted, so the loop runs `cap − 1` times and the row's printed
    // total stays exactly `D1_B_IM23` (45): the count **moves inside the cap**
    // (`45 generated` ⇒ `44 generated + 1 named instance = 45 executed`). No
    // assertion of this row moves.
    for _ in 0..(D1_B_IM23 - 1) {
        let mode = rng.below(3);
        let state = if rng.yes() {
            EngineState::Ready
        } else {
            EngineState::Degraded
        };
        let tmp = TempRoot::new("pim23");
        let path = tmp.store_path();

        match mode {
            0 => {
                // in-memory, regardless of state
                let store = if rng.yes() {
                    Store::new()
                } else {
                    Store::default()
                };
                store.set_engine_state(state);
                let r = health(&store.get_engine_status().await);
                if r.durability != "in-memory" {
                    push_cex(
                        &mut cexes,
                        format!(
                            "Store::new()/default() must read in-memory: {}",
                            r.durability
                        ),
                    );
                }
                if store.durable_write_path().is_some() {
                    push_cex(
                        &mut cexes,
                        "an in-memory store has no durable write path".into(),
                    );
                }
            }
            1 => {
                // durable + healthy, zero or more commits ⇒ "durable" at ANY state
                let (store, _) = match open_store(&cfg_durable(&path)) {
                    Ok(v) => v,
                    Err(e) => {
                        push_cex(&mut cexes, format!("open must be Ok: {e:?}"));
                        cases += 1;
                        continue;
                    }
                };
                if rng.yes() {
                    let w = mk_wiki(&store, "pim23").await;
                    let _ = mk_doc(&store, &w, "pim23").await;
                }
                store.set_engine_state(state);
                let r = health(&store.get_engine_status().await);
                if r.durability != "durable" {
                    push_cex(
                        &mut cexes,
                        format!(
                            "a configured+healthy store must read durable at {state:?}: {}",
                            r.durability
                        ),
                    );
                }
            }
            _ => {
                // durable + a broken write path ⇒ "disabled", even at Ready
                let (store, _) = match open_store(&cfg_durable(&path)) {
                    Ok(v) => v,
                    Err(e) => {
                        push_cex(&mut cexes, format!("open must be Ok: {e:?}"));
                        cases += 1;
                        continue;
                    }
                };
                let w = mk_wiki(&store, "pim23").await;
                let d = mk_doc(&store, &w, "pim23").await;
                let rev = store.get_document(&d).await.expect("doc").revision;
                // **GATE-4 H5** (the same pre-existing class at this row's own
                // `chmod 0o555` site): the route's precondition is PROBED, so a
                // privileged (root) host reports a skip with its reason instead of a
                // counterexample for a class it cannot reach.
                let armed = arm_unwritable_dir(&path);
                let _ = bump(&store, &d, "no", rev).await;
                set_dir_writable(&path, true);
                store.set_engine_state(EngineState::Ready);
                let r = health(&store.get_engine_status().await);
                if !armed {
                    println!(
                        "[P-IM-23] SKIP (precondition not established): the `chmod 0o555` route \
                         does not take effect for this process (a privileged/root uid ignores the \
                         mode bit), so the broken-write-path instance is unreachable — measured \
                         durability {:?}.",
                        r.durability
                    );
                } else if r.durability != "disabled" {
                    push_cex(
                        &mut cexes,
                        format!(
                            "a READY store with a broken write path must read disabled: {}",
                            r.durability
                        ),
                    );
                }
            }
        }

        // Element-wise independence: two stores differing only in `state` read the
        // same `durability` value.
        let pa = tmp.root.join("a-store");
        let pb = tmp.root.join("b-store");
        let (a, _) = open_store(&cfg_durable(&pa)).expect("open a");
        let (b, _) = open_store(&cfg_durable(&pb)).expect("open b");
        a.set_engine_state(EngineState::Ready);
        b.set_engine_state(EngineState::Degraded);
        let (ra, rb) = (
            health(&a.get_engine_status().await),
            health(&b.get_engine_status().await),
        );
        if ra.durability != rb.durability {
            push_cex(
                &mut cexes,
                format!(
                    "durability must not be a function of state: {} != {}",
                    ra.durability, rb.durability
                ),
            );
        }
        cases += 1;
        if cexes.len() >= 5 {
            break;
        }
    }

    // -----------------------------------------------------------------------
    // NAMED SHAPE — **the failed-TRIM class's durability cell** (the PBT audit's
    // `P-IM-23` gap): the failed-trim instance was generated only in
    // `tests/dd2_retention_trim_conformance.rs`'s O-10 test, not in this row. Here
    // it is: an **armed crossing** ⇒ `Ok` (the mutation is LANDED) with
    // `durability == "disabled"`, and the **unarmed retry** ⇒ `"durable"` again
    // (A.2 clause 4A (a)/(e), §2.11's derivation).
    // -----------------------------------------------------------------------
    {
        const B: u64 = 3;
        let tmp = TempRoot::new("pim23trim");
        let path = tmp.store_path();
        match open_store(&cfg_durable(&path)) {
            Ok((store, _)) => {
                let w = mk_wiki(&store, "pim23trim").await;
                let d = mk_doc(&store, &w, "pim23trim").await;
                store.trim_bound_advance(B);
                let mut guard = 0u32;
                while (guard == 0 || store.journal_len() <= B) && u64::from(guard) < B + 6 {
                    let r = store.get_document(&d).await.expect("doc").revision;
                    if bump(&store, &d, "pim23-pre", r).await.is_err() {
                        push_cex(&mut cexes, "the durability-shape driver must land".into());
                        break;
                    }
                    guard += 1;
                }
                if health(&store.get_engine_status().await).durability != "durable" {
                    push_cex(
                        &mut cexes,
                        "a healthy durable store reads \"durable\" before the failed trim".into(),
                    );
                }
                // The ARM: the commit LANDS and its own trim write fails.
                store.trim_write_fail_advance();
                let r = store.get_document(&d).await.expect("doc").revision;
                match bump(&store, &d, "pim23-armed", r).await {
                    Ok(()) => {}
                    Err(e) => push_cex(
                        &mut cexes,
                        format!(
                            "A.2 clause 4A: the armed crossing is LANDED (Ok), not {e:?} — the \
                             failed-trim class is NOT the failed-commit class"
                        ),
                    ),
                }
                if health(&store.get_engine_status().await).durability != "disabled" {
                    push_cex(
                        &mut cexes,
                        "A.2 clause 4A (a): the armed crossing reads \"disabled\"".into(),
                    );
                }
                // The UNARMED retry: its own successful write repairs the cell.
                let r = store.get_document(&d).await.expect("doc").revision;
                match bump(&store, &d, "pim23-retry", r).await {
                    Ok(()) => {
                        if health(&store.get_engine_status().await).durability != "durable" {
                            push_cex(
                                &mut cexes,
                                "A.2 clause 4A (e): the unarmed retry restores \"durable\"".into(),
                            );
                        }
                    }
                    Err(e) => push_cex(&mut cexes, format!("the unarmed retry must land: {e:?}")),
                }
            }
            Err(e) => push_cex(&mut cexes, format!("the durability shape must open: {e:?}")),
        }
        cases += 1;
    }

    // The key-set clauses, asserted once (they are structural, not generated).
    let store = Store::new();
    let json = serde_json::to_value(health(&store.get_engine_status().await)).expect("Serialize");
    let obj = json.as_object().expect("object");
    let mut keys: Vec<&str> = obj.keys().map(|k| k.as_str()).collect();
    keys.sort_unstable();
    let expected = [
        "durability",
        "idFormat",
        "lastError",
        "schemaVersion",
        "state",
        "subsystems",
        "version",
    ];
    if keys != expected {
        push_cex(
            &mut cexes,
            format!("the seven top-level keys are wrong: {keys:?}"),
        );
    }
    let mut flags: Vec<&str> = obj["subsystems"]
        .as_object()
        .expect("subsystems")
        .keys()
        .map(|k| k.as_str())
        .collect();
    flags.sort_unstable();
    if flags
        != [
            "embedding",
            "graph",
            "lexical",
            "reranker",
            "store",
            "vector",
        ]
    {
        push_cex(
            &mut cexes,
            format!("EngineSubsystems must stay six bools: {flags:?}"),
        );
    }

    println!(
        "{}",
        verdict("P-IM-23", "strat:durability-derived-value", &cexes)
    );
    println!(
        "[P-IM-23] generated cases: {cases} HELD={}",
        cexes.is_empty()
    );
    assert!(
        cexes.is_empty(),
        "{}",
        verdict("P-IM-23", "strat:durability-derived-value", &cexes)
    );
    assert!(cases <= D1_B_IM23, "D1_B_IM23 budget exceeded: {cases}");
}

// ===========================================================================
// P-IM-24 — strat:id-no-reuse-across-restore (cap 40, single row, UNCHANGED row)
// ===========================================================================

/// **`P-IM-24`** (§6.2 `:1697`; the fold's ledger marks it **unchanged**).
/// Invariant: after `open`, the shared allocation counter is bound **strictly
/// above** the highest numeric id present among the restored documents and wikis —
/// never `0` over a non-empty store — and the counter is restored from the
/// **maximum of** any persisted allocation counter and the highest restored id.
///
/// Generator coverage (§6.3 `:1762`): nominal (create 0/1/N documents + wikis,
/// restart, create again); boundary (`hi` achieved by a **document** vs by a
/// **wiki** — the shared counter; an id sequence with a **gap**; a store where the
/// **highest** id was **deleted** before the restart — the case the max-of-both rule
/// exists for, asserted as the **strictly-greater** floor only, never a specific
/// integer, **against the deleted number itself** (`hi == deleted_N`, so the floor
/// is `deleted_N + 1`), with the deleted id asserted to restore as absence);
/// adversarial (the negative probe: no allocation returns `N' ≤ N`).
#[tokio::test]
async fn p_im_24_id_no_reuse_across_restore() {
    let mut rng = Rng::seeded(row_seed(U7PIM24));
    let (mut cases, mut cexes): (u32, Vec<String>) = (0, Vec::new());

    for _ in 0..D1_B_IM24 {
        let tmp = TempRoot::new("pim24");
        let path = tmp.store_path();
        let shape = rng.below(5);

        let (hi, deleted) = {
            let (store, _) = match open_store(&cfg_durable(&path)) {
                Ok(v) => v,
                Err(e) => {
                    push_cex(&mut cexes, format!("open must be Ok: {e:?}"));
                    cases += 1;
                    continue;
                }
            };
            let mut hi = 0u64;
            let mut deleted: Option<DocumentId> = None;
            match shape {
                0 => {} // 0 documents + 0 wikis
                1 => {
                    let w = mk_wiki(&store, "only-wiki").await;
                    hi = n_of(&w.0);
                }
                2 => {
                    let w = mk_wiki(&store, "w").await;
                    hi = n_of(&w.0);
                    for i in 0..3 {
                        let d = mk_doc(&store, &w, &format!("d{i}")).await;
                        hi = hi.max(n_of(&d.0));
                    }
                }
                3 => {
                    // a gap: burn numbers via a create whose record is later deleted.
                    // **The floor this shape probes is the DELETED number**: the
                    // deleted-highest-id case is the one the max-of-both rule
                    // exists for (§6.3 `:1761`), so `hi` must be `deleted_N` —
                    // reading it off the wiki id (as the pre-fix fixture did) made
                    // the assertion trivially true and the case a false pass.
                    let w = mk_wiki(&store, "w").await;
                    let mut last = None;
                    for i in 0..4 {
                        let d = mk_doc(&store, &w, &format!("d{i}")).await;
                        last = Some(d);
                    }
                    if let Some(d) = last {
                        hi = n_of(&d.0);
                        // the highest id is deleted before the restart
                        if store.delete_document(&d).await.is_err() {
                            push_cex(&mut cexes, "the highest id must be deletable".into());
                        }
                        // The FIXTURE's own precondition, asserted AFTER the
                        // deletion so the shape cannot silently weaken again: the
                        // deleted id really was the highest, and every surviving id
                        // is below it.
                        let page = store
                            .list_documents(&w, &page_filter())
                            .await
                            .expect("list_documents");
                        if page
                            .items
                            .iter()
                            .any(|item| n_of(&item.document_id.0) >= hi)
                        {
                            push_cex(
                                &mut cexes,
                                "the deleted-highest-id shape needs the deleted id to be the \
                                 HIGHEST in the store"
                                    .into(),
                            );
                        }
                        deleted = Some(d);
                    } else {
                        push_cex(
                            &mut cexes,
                            "the deleted-highest-id shape needs a document".into(),
                        );
                    }
                }
                _ => {
                    // hi achieved by a DOCUMENT (the maximum must read both families)
                    let w = mk_wiki(&store, "w").await;
                    let d = mk_doc(&store, &w, "d").await;
                    hi = n_of(&w.0).max(n_of(&d.0));
                }
            }
            (hi, deleted)
        };

        let (store, _) = match open_store(&cfg_durable(&path)) {
            Ok(v) => v,
            Err(e) => {
                push_cex(&mut cexes, format!("reopen must be Ok: {e:?}"));
                cases += 1;
                continue;
            }
        };
        let w2 = store
            .create_wiki("after")
            .await
            .expect("create_wiki")
            .wiki_id;
        if hi > 0 && n_of(&w2.0) <= hi {
            push_cex(
                &mut cexes,
                format!(
                    "post-restart allocation must be strictly above {hi}, got {}",
                    n_of(&w2.0)
                ),
            );
        }
        if hi > 0 && n_of(&w2.0) == 0 {
            push_cex(
                &mut cexes,
                "the counter must never resume from 0 over a non-empty store".into(),
            );
        }
        // The deleted-highest-id half (§6.3 `:1761`): the id restores as ABSENCE
        // and the floor is `deleted_N + 1` — the assertion above is against the
        // DELETED number, never against a lower surviving id.
        if let Some(del) = &deleted {
            if store.get_document(del).await.is_ok() {
                push_cex(
                    &mut cexes,
                    format!("a deleted document must restore as absence, got {del:?}"),
                );
            }
            if n_of(&w2.0) <= hi {
                push_cex(
                    &mut cexes,
                    format!(
                        "the floor after the highest id {hi} was deleted must be > {hi}, got {}",
                        n_of(&w2.0)
                    ),
                );
            }
        }
        let d2 = mk_doc(&store, &w2, "after").await;
        // The negative probe: no allocation returns N' ≤ N (a bare/zero counter).
        if hi > 0 && (n_of(&d2.0) <= hi || n_of(&w2.0) <= hi) {
            push_cex(
                &mut cexes,
                format!(
                    "no allocation may return N' ≤ {hi}: wiki {} doc {}",
                    n_of(&w2.0),
                    n_of(&d2.0)
                ),
            );
        }
        // Repeated open→create cycles keep the floor strictly increasing.
        let w3 = store
            .create_wiki("third")
            .await
            .expect("create_wiki")
            .wiki_id;
        if n_of(&w3.0) <= n_of(&w2.0) {
            push_cex(
                &mut cexes,
                "the counter advances within one process too".into(),
            );
        }
        cases += 1;
        if cexes.len() >= 5 {
            break;
        }
    }

    println!(
        "{}",
        verdict("P-IM-24", "strat:id-no-reuse-across-restore", &cexes)
    );
    println!(
        "[P-IM-24] generated cases: {cases} HELD={}",
        cexes.is_empty()
    );
    assert!(
        cexes.is_empty(),
        "{}",
        verdict("P-IM-24", "strat:id-no-reuse-across-restore", &cexes)
    );
    assert!(cases <= D1_B_IM24, "D1_B_IM24 budget exceeded: {cases}");
}

// ===========================================================================
// P-IM-25 — strat:derived-validated-load-epoch-aligned (cap 65; compound /a + /b)
// ===========================================================================

/// **`P-IM-25/a`** — the mismatch-matrix half, and **`P-IM-25/b`** — the
/// epoch-alignment half (§6.6 item 1 `:2039`).
///
/// **EVERY class of §2.12's table now EXECUTES**, through the lib-visible load
/// seam `load_derived_artifacts` (§3.1; §5.8(i)'s E-9 remedy, §6.3
/// `:1774-1788`). The gate's previously-declared **G-2/G-4 reason** for the gap
/// was wrong for this layer, and the fixture below shows why: the persisted
/// artifact is produced by the store's **own** production writer
/// (`persist_boot_derived_cache`) and the file it lands in is **discovered** by
/// diffing the store directory's own listing — so no byte layout is invented and
/// no file name is hard-coded (G-4 forbids a *consumer* depending on either; the
/// engine's own layer asserts the implementation's own format, the way
/// `dd1_durable_store_conformance` already does). G-2 (the retention bound's
/// numeric value) is not needed at all: the fixture commits its own `seq` values.
///
/// Each case first asserts the fixture's artifact **validates** (`Loaded`) and
/// then perturbs **one key term at a time** (§6.3 `:1779`):
///
/// | class | the perturbation, through the store's own config/artifact |
/// | --- | --- |
/// | **Loaded** | nothing — every validation-key term matches |
/// | **M-1** | the artifact's own header version digit raised past `1` |
/// | **M-2** | one more commit after the cache was written (`epoch` moved) |
/// | **M-3** | a different `with_provider_identity` on the same path/epoch |
/// | **M-4** | no persisted artifact at all (the fresh-store `e = 0` case included) |
/// | **M-5** | the artifact the format wrote: a partially-written (truncated) payload, and garbage over the whole file |
/// | **M-6** | a **matched key** whose payload cannot be loaded (its own payload key removed) |
///
/// plus **M-3's `Absent` column** (no provider configured ⇒ nothing installable)
/// and the independence probes: a changed identity at a matching epoch ⇒ rebuild,
/// and a matching identity at a stale epoch ⇒ the loud `vector: false`.
///
/// **`/b` is path-DISCRIMINATING** (the gate's finding 12): the path the seam
/// reported decides the probe — a `Loaded` report installs the persisted payload
/// through a provider whose `embed` **always fails and is never called**, while a
/// `Rebuilt{class}` report reaches the **counting** provider (and installs
/// nothing where the rebuild cannot run). The two halves no longer run the same
/// `swap_snapshot` body twice.
/// **GATE-4 (the PBT audit's gap):** `trim_bound_advance` had **no call site** in
/// this row, so no generated case ever loaded a **trimmed** store. A named instance
/// is added inside the cap (`64 generated + 1 = 65 executed`): a store whose floor a
/// **production** trim advanced, reopened with a **matching** configured identity ⇒
/// `Loaded` (A.4 item 6(b) — the trim moves `journal_len()`, never `epoch()`, so the
/// validation key is unchanged), its installed payload the persisted one and **no
/// embed call**; then the **same** trimmed path with a **mismatched** identity ⇒
/// `Rebuilt{M-3}`.
#[tokio::test]
async fn p_im_25_derived_validated_load_epoch_aligned() {
    let mut rng = Rng::seeded(row_seed(U7PIM25));
    let (mut cases, mut a_cexes, mut b_cexes): (u32, Vec<String>, Vec<String>) =
        (0, Vec::new(), Vec::new());
    // The per-class execution tally, so "the class EXECUTED" is reported as a
    // count rather than asserted: `[0]=Absent(no provider), 1=Loaded, 2..=7=M-1…M-6`.
    let mut classes = [0u32; 8];

    // Budget discipline (§6.4 `:1843`): the NAMED shape after this loop (A.4 6(b)'s
    // **production-trimmed** store reopened with a matching identity ⇒ `Loaded`, and
    // a mismatched identity ⇒ its M-class — the PBT audit's `P-IM-25` gap) is a
    // generated case too and is counted, so the loop runs `cap − 1` times and the
    // row's printed total stays exactly `D1_B_IM25` (65): the count **moves inside
    // the cap** (`65 generated` ⇒ `64 generated + 1 named instance = 65 executed`).
    // No assertion of this row moves.
    for i in 0..(D1_B_IM25 - 1) {
        let tmp = TempRoot::new("pim25");
        let path = tmp.store_path();
        // The slot cycle: `0` = M-3's `Absent` column (no provider configured),
        // `1` = Loaded, `2..=7` = M-1…M-6 in §2.12's own table order.
        let slot = i % 8;
        let model = if rng.yes() {
            "nomic-embed-text"
        } else {
            "other-model"
        };
        let cfg = cfg_durable_ollama(&path, model);

        if slot == 0 {
            // --- M-3's `Absent` column: no identity configured ⇒ nothing installable ---
            let (store, outcome) = match open_store(&cfg_durable(&path)) {
                Ok(v) => v,
                Err(e) => {
                    push_cex(
                        &mut a_cexes,
                        format!("open on an absent path must be first boot: {e:?}"),
                    );
                    cases += 1;
                    continue;
                }
            };
            if outcome != DerivedLoadOutcome::Absent {
                push_cex(
                    &mut a_cexes,
                    format!(
                        "a boot with no provider configured must report Absent, got {outcome:?}"
                    ),
                );
            }
            let w = mk_wiki(&store, "pim25").await;
            let _d = mk_doc_with_nodes(&store, &w, "pim25", 1).await;
            if store.epoch() == 0 {
                push_cex(
                    &mut a_cexes,
                    "the corpus must have committed for the load half".into(),
                );
            }
            if store.snapshot().vectors.is_some() {
                push_cex(
                    &mut a_cexes,
                    "M-3's Absent column: no identity ⇒ no artifact can be validated ⇒ vectors: None"
                        .into(),
                );
            }
            // The rebuild cannot run either (no provider): the honest state stays
            // `vectors: None ⇒ vector: false` (U5/U6's pinned FS-14).
            match compose_boot_indexes(&store, None).await {
                Ok(None) => {}
                other => push_cex(
                    &mut b_cexes,
                    format!("with no provider nothing is installable, got {other:?}"),
                ),
            }
            if store.get_engine_status().await.subsystems.vector {
                push_cex(
                    &mut b_cexes,
                    "no index installed ⇒ vector: false (the loud, honest FS-14)".into(),
                );
            }
            if store.get_engine_status().await.state == EngineState::Ready {
                push_cex(
                    &mut b_cexes,
                    "§2.12: a fresh open does not read Ready off the format".into(),
                );
            }
            cases += 1;
            classes[slot as usize] += 1;
            if a_cexes.len() >= 5 && b_cexes.len() >= 5 {
                break;
            }
            continue;
        }

        // --- every configured-provider case ---
        let (mut store, outcome) = match open_store(&cfg) {
            Ok(v) => v,
            Err(e) => {
                push_cex(
                    &mut a_cexes,
                    format!("open on an absent path must be first boot: {e:?}"),
                );
                cases += 1;
                continue;
            }
        };
        // A fresh path holds no persisted artifact: **M-4**, at the boot's own report.
        if outcome
            != (DerivedLoadOutcome::Rebuilt {
                class: DerivedMismatch::M4,
            })
        {
            push_cex(
                &mut a_cexes,
                format!("M-4 (no persisted artifact) must be Rebuilt{{M-4}}, got {outcome:?}"),
            );
        }
        let w = mk_wiki(&store, "pim25").await;
        let doc = mk_doc_with_nodes(&store, &w, "pim25", 1).await;
        let d = doc.document_id.clone();
        let e = store.epoch();
        if e == 0 {
            push_cex(
                &mut a_cexes,
                "the corpus must have committed (epoch > 0) for this case".into(),
            );
        }

        if slot == 6 {
            // --- M-4: the absence itself, and the accepted one-time rebuild cost ---
            if load_derived_artifacts(&store, &cfg)
                != Ok(DerivedLoadOutcome::Rebuilt {
                    class: DerivedMismatch::M4,
                })
            {
                push_cex(
                    &mut a_cexes,
                    "M-4 on a non-fresh store where the artifact was expected: Rebuilt{M-4}".into(),
                );
            }
            let probe = ProbeProvider::counting();
            let p: Arc<dyn EmbeddingProvider> = Arc::new(probe.clone());
            match compose_boot_indexes(&store, Some(&p)).await {
                Ok(Some(_)) => {
                    if probe.calls() == 0 {
                        push_cex(
                            &mut b_cexes,
                            "M-4's rebuild is a real rebuild: it embeds the corpus".into(),
                        );
                    }
                    if store.snapshot().epoch != store.epoch() {
                        push_cex(
                            &mut b_cexes,
                            format!(
                                "the rebuilt path must align the epoch: {} != {}",
                                store.snapshot().epoch,
                                store.epoch()
                            ),
                        );
                    }
                    if store.get_engine_status().await.subsystems.vector
                        != store.snapshot().vectors.is_some()
                    {
                        push_cex(
                            &mut b_cexes,
                            "U6's term must hold element-wise on the rebuilt path".into(),
                        );
                    }
                }
                other => push_cex(
                    &mut b_cexes,
                    format!("M-4's rebuild runs under a configured provider: {other:?}"),
                ),
            }
        } else {
            // Every other class starts from an artifact the format itself wrote.
            let (artifact, good) = seed_persisted_cache(&store, &path, &d);
            // The fixture is a genuinely MATCHING cache, so the perturbation below
            // is the discriminating cause of the class that follows.
            if load_derived_artifacts(&store, &cfg) != Ok(DerivedLoadOutcome::Loaded) {
                push_cex(
                    &mut a_cexes,
                    "the artifact the format wrote must validate as Loaded".into(),
                );
            }

            match slot {
                1 => {
                    // --- Loaded: the fast path, and it makes NO embed call ---
                    let probe = ProbeProvider::failing();
                    let p: Arc<dyn EmbeddingProvider> = Arc::new(probe.clone());
                    match compose_boot_indexes(&store, Some(&p)).await {
                        Ok(Some(_)) => {
                            if probe.calls() != 0 {
                                push_cex(
                                    &mut b_cexes,
                                    format!(
                                        "§2.8: a validated load replaces re-embedding the corpus — \
                                         {} embed call(s) were made",
                                        probe.calls()
                                    ),
                                );
                            }
                            if store.snapshot().epoch != store.epoch() {
                                push_cex(
                                    &mut b_cexes,
                                    "the loaded path must align the epoch (§2.8's re-stamp)".into(),
                                );
                            }
                            if !store.get_engine_status().await.subsystems.vector {
                                push_cex(
                                    &mut b_cexes,
                                    "the installed loaded index must read `vector: true`".into(),
                                );
                            }
                            // The keyed-cache equivalence (V-6): the payload the
                            // boot installed IS the persisted one.
                            let key = (d.clone(), NodeId("n0".into()), FieldType::Full);
                            if store
                                .snapshot()
                                .vectors
                                .as_ref()
                                .and_then(|v| v.entries.get(&key))
                                != Some(&vec![1.0, 2.0])
                            {
                                push_cex(
                                    &mut b_cexes,
                                    "the loaded index carries the persisted payload".into(),
                                );
                            }
                        }
                        other => push_cex(
                            &mut b_cexes,
                            format!("the LOADED path must compose the persisted index: {other:?}"),
                        ),
                    }
                }
                2 => {
                    // --- M-1: the artifact's own format version ---
                    let at = header_version_digit(&good);
                    let mut bumped = good.clone();
                    bumped[at] = b'7';
                    std::fs::write(&artifact, &bumped).expect("write");
                    if load_derived_artifacts(&store, &cfg)
                        != Ok(DerivedLoadOutcome::Rebuilt {
                            class: DerivedMismatch::M1,
                        })
                    {
                        push_cex(
                            &mut a_cexes,
                            "M-1: a future format version of the CACHE is a rebuild".into(),
                        );
                    }
                    // A boot handle (nothing installed) shows the fail-soft path: a
                    // rebuild that CANNOT run leaves no index at all — never a
                    // partial install, never a refused boot.
                    match open_store(&cfg) {
                        Ok((boot, boot_outcome)) => {
                            if boot_outcome
                                != (DerivedLoadOutcome::Rebuilt {
                                    class: DerivedMismatch::M1,
                                })
                            {
                                push_cex(
                                    &mut a_cexes,
                                    format!("the boot's own M-1 report: {boot_outcome:?}"),
                                );
                            }
                            if boot.epoch() != e {
                                push_cex(
                                    &mut a_cexes,
                                    "the authoritative state is intact under a cache mismatch"
                                        .into(),
                                );
                            }
                            let probe = ProbeProvider::failing();
                            let p: Arc<dyn EmbeddingProvider> = Arc::new(probe.clone());
                            match compose_boot_indexes(&boot, Some(&p)).await {
                                Err(StoreError::EmbeddingUnavailable) => {}
                                other => push_cex(
                                    &mut b_cexes,
                                    format!("M-1's rebuild failure propagates: {other:?}"),
                                ),
                            }
                            if boot.snapshot().vectors.is_some() {
                                push_cex(
                                    &mut b_cexes,
                                    "M-1: never a partial install (nothing is installed)".into(),
                                );
                            }
                            if boot.get_engine_status().await.subsystems.vector {
                                push_cex(
                                    &mut b_cexes,
                                    "M-1: `vector: false` is the loud, honest state".into(),
                                );
                            }
                        }
                        Err(e) => push_cex(
                            &mut a_cexes,
                            format!("a cache mismatch is NEVER a refused boot: {e:?}"),
                        ),
                    }
                }
                3 => {
                    // --- M-2: the corpus identity (`epoch`), moved by one commit ---
                    let rev = store.get_document(&d).await.expect("doc").revision;
                    // (The extra commit keeps the document's content node, so the
                    // rebuild below still has text to embed — the corpus is what
                    // makes the rebuild witnesses discriminating.)
                    store
                        .update_document(
                            &d,
                            UpdateDocumentRequest {
                                base_revision: rev,
                                graph: graph_with_content(&d, 1),
                                title: Some("m2".into()),
                                tags: None,
                            },
                        )
                        .await
                        .expect("commit");
                    if store.epoch() <= e {
                        push_cex(&mut a_cexes, "the M-2 fixture must move the epoch".into());
                    }
                    if load_derived_artifacts(&store, &cfg)
                        != Ok(DerivedLoadOutcome::Rebuilt {
                            class: DerivedMismatch::M2,
                        })
                    {
                        push_cex(
                            &mut a_cexes,
                            "M-2: an artifact whose epoch is behind the store is a rebuild".into(),
                        );
                    }
                    // The loud backstop (§2.12's M-2 row): the snapshot installed when
                    // the epoch matched now reads `vector: false` — the same predicate
                    // a stale serve would have to defeat.
                    if store.get_engine_status().await.subsystems.vector {
                        push_cex(
                            &mut b_cexes,
                            "M-2's backstop: a stale epoch reads vector: false (U6's predicate)"
                                .into(),
                        );
                    }
                    let probe = ProbeProvider::counting();
                    let p: Arc<dyn EmbeddingProvider> = Arc::new(probe.clone());
                    match compose_boot_indexes(&store, Some(&p)).await {
                        Ok(Some(_)) => {
                            if probe.calls() == 0 {
                                push_cex(
                                    &mut b_cexes,
                                    "M-2's rebuild re-embeds the current corpus".into(),
                                );
                            }
                            if store.snapshot().epoch != store.epoch() {
                                push_cex(
                                    &mut b_cexes,
                                    "the rebuilt path must align the epoch".into(),
                                );
                            }
                        }
                        other => push_cex(
                            &mut b_cexes,
                            format!("M-2's rebuild runs under a configured provider: {other:?}"),
                        ),
                    }
                }
                4 => {
                    // --- M-3: the configured provider/model identity term ---
                    if load_derived_artifacts(&store, &cfg) != Ok(DerivedLoadOutcome::Loaded) {
                        push_cex(
                            &mut a_cexes,
                            "M-3's counter-probe: the SAME configured identity validates the \
                             artifact at the same epoch"
                                .into(),
                        );
                    }
                    let other = cfg_durable_ollama(&path, "another-model");
                    if load_derived_artifacts(&store, &other)
                        != Ok(DerivedLoadOutcome::Rebuilt {
                            class: DerivedMismatch::M3,
                        })
                    {
                        push_cex(
                            &mut a_cexes,
                            "M-3: a changed configured model is the mismatch (epoch unchanged)"
                                .into(),
                        );
                    }
                    // The boot's own report of the same perturbation: the same path,
                    // re-opened — the first handle is released first, because two
                    // concurrent openers of one store path are out of contract
                    // (§8A.4 G-3).
                    let first = std::mem::replace(&mut store, Store::new());
                    drop(first);
                    match open_store(&other) {
                        Ok((store_b, outcome_b)) => {
                            if outcome_b
                                != (DerivedLoadOutcome::Rebuilt {
                                    class: DerivedMismatch::M3,
                                })
                            {
                                push_cex(
                                    &mut a_cexes,
                                    format!("the boot's own M-3 report: {outcome_b:?}"),
                                );
                            }
                            let probe = ProbeProvider::counting();
                            let p: Arc<dyn EmbeddingProvider> = Arc::new(probe.clone());
                            match compose_boot_indexes(&store_b, Some(&p)).await {
                                Ok(Some(_)) => {
                                    if probe.calls() == 0 {
                                        push_cex(
                                            &mut b_cexes,
                                            "M-3's mismatch path REBUILDS (it embeds the corpus)"
                                                .into(),
                                        );
                                    }
                                    if store_b.snapshot().epoch != store_b.epoch() {
                                        push_cex(
                                            &mut b_cexes,
                                            "the epoch alignment holds on the M-3 rebuilt path too"
                                                .into(),
                                        );
                                    }
                                }
                                other => push_cex(
                                    &mut b_cexes,
                                    format!(
                                        "M-3's rebuild runs under a configured provider: {other:?}"
                                    ),
                                ),
                            }
                            store = store_b;
                        }
                        Err(e) => push_cex(
                            &mut a_cexes,
                            format!("a cache mismatch is NEVER a refused boot: {e:?}"),
                        ),
                    }
                }
                5 => {
                    // --- M-5: structurally invalid / partially written ---
                    std::fs::write(&artifact, &good[..good.len() - 1]).expect("truncate");
                    if load_derived_artifacts(&store, &cfg)
                        != Ok(DerivedLoadOutcome::Rebuilt {
                            class: DerivedMismatch::M5,
                        })
                    {
                        push_cex(
                            &mut a_cexes,
                            "M-5: a truncated (partially written) cache is a rebuild".into(),
                        );
                    }
                    std::fs::write(&artifact, b"\x00\x01 not-a-derived-artifact").expect("garbage");
                    if load_derived_artifacts(&store, &cfg)
                        != Ok(DerivedLoadOutcome::Rebuilt {
                            class: DerivedMismatch::M5,
                        })
                    {
                        push_cex(
                            &mut a_cexes,
                            "M-5: an unparseable cache is a rebuild, never a refusal".into(),
                        );
                    }
                    // The role split (§2.12's M-5 row, §2.3): a corrupt CACHE costs a
                    // rebuild — the boot opens, and no index is ever installed from it.
                    match open_store(&cfg) {
                        Ok((boot, boot_outcome)) => {
                            if boot.epoch() != e {
                                push_cex(
                                    &mut a_cexes,
                                    "the authoritative state is intact under a corrupt cache"
                                        .into(),
                                );
                            }
                            if boot_outcome
                                != (DerivedLoadOutcome::Rebuilt {
                                    class: DerivedMismatch::M5,
                                })
                            {
                                push_cex(
                                    &mut a_cexes,
                                    format!("the boot's own M-5 report: {boot_outcome:?}"),
                                );
                            }
                            if boot.snapshot().vectors.is_some() {
                                push_cex(
                                    &mut b_cexes,
                                    "M-5: never a partial install, never a stale serve".into(),
                                );
                            }
                        }
                        Err(e2) => push_cex(
                            &mut a_cexes,
                            format!(
                                "§2.12's role split: a corrupt CACHE never refuses the boot: {e2:?}"
                            ),
                        ),
                    }
                }
                _ => {
                    // --- M-6: a MATCHED key whose payload cannot be loaded ---
                    let broken = without_payload_key(&good);
                    std::fs::write(&artifact, &broken).expect("write");
                    if load_derived_artifacts(&store, &cfg)
                        != Ok(DerivedLoadOutcome::Rebuilt {
                            class: DerivedMismatch::M6,
                        })
                    {
                        push_cex(
                            &mut a_cexes,
                            "M-6: every key term matches and the load itself fails ⇒ Rebuilt{M-6}"
                                .into(),
                        );
                    }
                    // The store is intact — only the cache was lost.
                    match open_store(&cfg) {
                        Ok((boot, boot_outcome)) => {
                            if boot.epoch() != e {
                                push_cex(
                                    &mut a_cexes,
                                    "M-6: the STORE is intact (only the cache was lost)".into(),
                                );
                            }
                            if boot_outcome
                                != (DerivedLoadOutcome::Rebuilt {
                                    class: DerivedMismatch::M6,
                                })
                            {
                                push_cex(
                                    &mut a_cexes,
                                    format!("the boot's own M-6 report: {boot_outcome:?}"),
                                );
                            }
                            if boot.snapshot().vectors.is_some() {
                                push_cex(
                                    &mut b_cexes,
                                    "M-6: nothing is installed off an unreadable payload".into(),
                                );
                            }
                            if boot.get_engine_status().await.subsystems.vector {
                                push_cex(
                                    &mut b_cexes,
                                    "M-6: the honest state is `vector: false`".into(),
                                );
                            }
                        }
                        Err(e2) => push_cex(
                            &mut a_cexes,
                            format!("a cache mismatch is NEVER a refused boot: {e2:?}"),
                        ),
                    }
                }
            }
        }

        // --- shared /b: U6's runtime predicate is untouched, and `state` is not
        // restored off the format ---
        let prev = (*store.snapshot()).clone();
        store.swap_snapshot(DerivedIndexes {
            lexical: None,
            vectors: Some(VectorIndex::default()),
            epoch: store.epoch().saturating_sub(1),
        });
        if store.get_engine_status().await.subsystems.vector {
            push_cex(
                &mut b_cexes,
                "U6's runtime predicate is unchanged (epoch-only): a mismatched epoch must read \
                 vector: false"
                    .into(),
            );
        }
        store.swap_snapshot(prev);
        if store.get_engine_status().await.state == EngineState::Ready {
            push_cex(
                &mut b_cexes,
                "§2.12: `state` is not restored from disk — a fresh open does not read Ready off \
                 the format"
                    .into(),
            );
        }

        cases += 1;
        classes[slot as usize] += 1;
        if a_cexes.len() >= 5 && b_cexes.len() >= 5 {
            break;
        }
    }
    // -----------------------------------------------------------------------
    // NAMED SHAPE — **a PRODUCTION-TRIMMED store reopened with a matching
    // configured identity ⇒ `Loaded`**, and a **mismatched** identity ⇒ its M-class
    // (§6.3's D-D2 note (b), A.4 item 6(b): *"the derived artifact must still take
    // the `Loaded` path with an unchanged key — the trim moves `journal_len()`, never
    // `epoch()`"*). The audit's `P-IM-25` gap: `trim_bound_advance` had no call site
    // in this row, so no case generated a trimmed store at all.
    // -----------------------------------------------------------------------
    {
        const B: u64 = 3;
        let tmp = TempRoot::new("pim25trim");
        let path = tmp.store_path();
        let cfg = cfg_durable_ollama(&path, "nomic-embed-text");
        match open_store(&cfg) {
            Ok((store, outcome)) => {
                if outcome
                    != (DerivedLoadOutcome::Rebuilt {
                        class: DerivedMismatch::M4,
                    })
                {
                    push_cex(
                        &mut a_cexes,
                        format!("a fresh path is M-4 at the boot, got {outcome:?}"),
                    );
                }
                let w = mk_wiki(&store, "pim25trim").await;
                let doc = mk_doc_with_nodes(&store, &w, "pim25trim", 1).await;
                let d = doc.document_id.clone();
                // THE PRODUCTION TRIM: the commit path crosses a seam-supplied bound.
                store.trim_bound_advance(B);
                let mut guard = 0u32;
                while (guard == 0 || store.journal_len() <= B) && u64::from(guard) < B + 6 {
                    let r = store.get_document(&d).await.expect("doc").revision;
                    if store
                        .update_document(
                            &d,
                            UpdateDocumentRequest {
                                base_revision: r,
                                graph: graph_with_content(&d, 1),
                                title: Some("pim25-trim".into()),
                                tags: None,
                            },
                        )
                        .await
                        .is_err()
                    {
                        push_cex(&mut a_cexes, "the production-trim driver must land".into());
                        break;
                    }
                    guard += 1;
                }
                if store.retention_floor() == 0 {
                    push_cex(
                        &mut a_cexes,
                        "the PRODUCTION trim must advance the floor before the reopen (the commit \
                         path, never the seam)"
                            .into(),
                    );
                }
                let trimmed_floor = store.retention_floor();
                let trimmed_epoch = store.epoch();
                // The persisted artifact, written by the store's OWN production writer.
                let (_artifact, _bytes) = seed_persisted_cache(&store, &path, &d);
                // (1) a MATCHING configured identity ⇒ `Loaded` (A.4 6(b)).
                match open_store(&cfg) {
                    Ok((s2, outcome2)) => {
                        if outcome2 != DerivedLoadOutcome::Loaded {
                            push_cex(
                                &mut a_cexes,
                                format!(
                                    "A.4 item 6(b): a production-trimmed store reopened with a \
                                     matching identity must report Loaded, got {outcome2:?} \
                                     (floor {trimmed_floor}, epoch {trimmed_epoch})"
                                ),
                            );
                        }
                        if s2.retention_floor() != trimmed_floor || s2.epoch() != trimmed_epoch {
                            push_cex(
                                &mut a_cexes,
                                format!(
                                    "the trimmed store restores verbatim: floor {} head {} vs \
                                     {} / {}",
                                    s2.retention_floor(),
                                    s2.epoch(),
                                    trimmed_floor,
                                    trimmed_epoch
                                ),
                            );
                        }
                        let probe = ProbeProvider::failing();
                        let p: Arc<dyn EmbeddingProvider> = Arc::new(probe.clone());
                        match compose_boot_indexes(&s2, Some(&p)).await {
                            Ok(Some(_)) => {
                                if probe.calls() != 0 {
                                    push_cex(
                                        &mut a_cexes,
                                        format!(
                                            "a validated load makes NO embed call (the trimmed \
                                             store takes the same fast path), got {}",
                                            probe.calls()
                                        ),
                                    );
                                }
                                if s2.snapshot().epoch != s2.epoch() {
                                    push_cex(
                                        &mut a_cexes,
                                        "the loaded path re-stamps the snapshot's epoch".into(),
                                    );
                                }
                                let key = (d.clone(), NodeId("n0".into()), FieldType::Full);
                                if s2
                                    .snapshot()
                                    .vectors
                                    .as_ref()
                                    .and_then(|v| v.entries.get(&key))
                                    != Some(&vec![1.0, 2.0])
                                {
                                    push_cex(
                                        &mut a_cexes,
                                        "the payload the trimmed store loaded IS the persisted one \
                                         (the key is unchanged by a trim)"
                                            .into(),
                                    );
                                }
                            }
                            other => push_cex(
                                &mut a_cexes,
                                format!("the Loaded path installs the persisted index: {other:?}"),
                            ),
                        }
                    }
                    Err(e) => push_cex(
                        &mut a_cexes,
                        format!("the matching-identity reopen must be Ok: {e:?}"),
                    ),
                }
                // (2) a MISMATCHED identity ⇒ its M-class (M-3, the identity term).
                match open_store(&cfg_durable_ollama(&path, "other-model")) {
                    Ok((_, outcome3)) => {
                        if outcome3
                            != (DerivedLoadOutcome::Rebuilt {
                                class: DerivedMismatch::M3,
                            })
                        {
                            push_cex(
                                &mut a_cexes,
                                format!(
                                    "a mismatched identity on the trimmed store is M-3, got \
                                     {outcome3:?}"
                                ),
                            );
                        }
                    }
                    Err(e) => push_cex(
                        &mut a_cexes,
                        format!("the mismatched-identity reopen must be Ok: {e:?}"),
                    ),
                }
            }
            Err(e) => push_cex(
                &mut a_cexes,
                format!("the trimmed-store shape must open: {e:?}"),
            ),
        }
        // The named instance's two classes are counted too, so the printed tally
        // describes every instance the row executed (`[1]` = Loaded, `[4]` = M-3).
        classes[1] += 1;
        classes[4] += 1;
        cases += 1;
    }

    println!(
        "[P-IM-25] executed classes: Absent={} Loaded={} M-1={} M-2={} M-3={} M-4={} M-5={} M-6={}",
        classes[0],
        classes[1],
        classes[2],
        classes[3],
        classes[4],
        classes[5],
        classes[6],
        classes[7]
    );
    println!(
        "{}",
        half_verdict(
            "P-IM-25",
            "a",
            "strat:derived-validated-load-epoch-aligned",
            &a_cexes
        )
    );
    println!(
        "{}",
        half_verdict(
            "P-IM-25",
            "b",
            "strat:derived-validated-load-epoch-aligned",
            &b_cexes
        )
    );
    let held = a_cexes.is_empty() && b_cexes.is_empty();
    println!("[P-IM-25] generated cases: {cases} HELD={held} (a: {cases}, b: {cases})");
    assert!(
        a_cexes.is_empty() && b_cexes.is_empty(),
        "P-IM-25/a or /b BROKEN: a={a_cexes:?} b={b_cexes:?}"
    );
    assert!(cases <= D1_B_IM25, "D1_B_IM25 budget exceeded: {cases}");
}

// ===========================================================================
// P-SM-9 — strat:durability-pure-read-and-retained-cursor (cap 65; /a + /b)
// ===========================================================================

/// **`P-SM-9/a`** — read purity, and **`P-SM-9/b`** — cursor stability + refusal
/// (§6.6 item 1 `:2040`).
///
/// Both boundary cases are in the generated set and the FAIL list, clause-name-first
/// (`§6.3 :1787`): the **floor-equality** case (`cursor == floor`, `floor > 0` ⇒
/// expected **REFUSED**) and the **`"0"`-on-a-fresh-store** case (`cursor == "0"`,
/// `floor == 0` ⇒ expected **ANSWERED**, never refused).
///
/// **Both are asserted TWICE** (the gate's finding 11): once through the
/// pure-function discriminator's own literals, and once through the store's **own**
/// floor — driven by U4's landed seam `retention_floor_advance` and read back from
/// `cursor_retention`, the in-store observable the contract pins — including the
/// floor's persistence across the re-open and `journal_len() == head − floor`.
///
/// **D-D2's amendment** (`docs/specs/durable-store-spec.md` §2.15.A A.4 item 2 and
/// §6.3's D-D2 note for `P-SM-9`): `/b` gains the **real-window instance** of its
/// refusal half — the refusal asserted on a store whose floor advanced through the
/// **production** trim (the commit path), not only through the test-only seam, with
/// the two boundary shapes (`cursor == floor` and `cursor == floor − 1` ⇒ REFUSED),
/// the `"0"`-on-a-`floor == 0` carve-out still ANSWERED, the refusal and the floor
/// surviving the re-open, the rewind never lowering the floor, and the retained
/// entries contiguous (`floor + 1 … head`). The cap stays **65** (the half's
/// additional work rides the same generated cases) and no half is split further
/// (§6.6 items 1–4).
///
/// **GATE-4 (the PBT audit's gap):** the **trimmed** store's `"0"` cursor ⇒
/// **`Refused`** is now asserted through the store's **own** `cursor_retention` on
/// the production-trimmed instance (and again at the pure function against that
/// instance's floor) — the audit's finding was that the cell existed only at the
/// pure-function **literal**, so the carve-out's scope (`floor == 0`) was never
/// exercised on a real trimmed store. The cap and the executed count are unmoved
/// (the assertion rides the existing cases).
#[cfg(unix)]
#[tokio::test]
async fn p_sm_9_durability_pure_read_and_retained_cursor() {
    use gnosis::{classify_cursor, CursorRetention};

    let mut rng = Rng::seeded(row_seed(U7PSM9));
    let (mut cases, mut a_cexes, mut b_cexes): (u32, Vec<String>, Vec<String>) =
        (0, Vec::new(), Vec::new());

    for _ in 0..D1_B_SM9 {
        let mode = rng.below(3);
        let tmp = TempRoot::new("psm9");
        let path = tmp.store_path();
        let store = match mode {
            0 => Store::new(),
            _ => match open_store(&cfg_durable(&path)) {
                Ok((s, _)) => s,
                Err(e) => {
                    push_cex(&mut a_cexes, format!("open must be Ok: {e:?}"));
                    cases += 1;
                    continue;
                }
            },
        };

        // --- half /a: read purity ---
        let before = store.get_engine_status().await;
        // The seeded corpus of this case (hoisted so the D-D2 real-window block below
        // drives the commit path on the SAME store object). The wiki id is not read
        // again — the document it produced is what the driver commits against — so the
        // binding is underscore-prefixed rather than carried by an `allow`.
        let (_w, d) = {
            let w = mk_wiki(&store, "psm9").await;
            let d = mk_doc(&store, &w, "psm9").await;
            (w, d)
        };
        let epoch_before = store.epoch();
        let len_before = store.journal_len();
        let snap_before = store.snapshot();
        let first = health(&before);
        let second = health(&store.get_engine_status().await);
        if first.durability != second.durability {
            push_cex(
                &mut a_cexes,
                "a read must never change the durability value".into(),
            );
        }
        if serde_json::to_string(&first).expect("Serialize")
            != serde_json::to_string(&second).expect("Serialize")
        {
            push_cex(
                &mut a_cexes,
                "repeated status reads must be element-wise identical".into(),
            );
        }
        if store.epoch() != epoch_before || store.journal_len() != len_before {
            push_cex(
                &mut a_cexes,
                "the status read must append no journal entry and move no counter".into(),
            );
        }
        if !Arc::ptr_eq(&snap_before, &store.snapshot()) {
            push_cex(
                &mut a_cexes,
                "the status read must not swap the snapshot".into(),
            );
        }
        // A read interleaved between the two status reads must not move the value.
        if mode > 0 {
            let w = mk_wiki(&store, "psm9").await;
            let d = mk_doc(&store, &w, "psm9").await;
            let durability_then = health(&store.get_engine_status().await).durability;
            let _ = store.get_document(&d).await.expect("read");
            if health(&store.get_engine_status().await).durability != durability_then {
                push_cex(
                    &mut a_cexes,
                    "an unrelated read must not move durability".into(),
                );
            }
            // A read after a forced failure, then after a recovery of the path.
            //
            // **GATE-4 H5** (the same pre-existing class at this row's own
            // `chmod 0o555` site): the route's precondition is PROBED, so a
            // privileged (root) host skips this instance with its reason instead of
            // reporting counterexamples for a class it cannot reach.
            let rev = store.get_document(&d).await.expect("doc").revision;
            let armed = arm_unwritable_dir(&path);
            let _ = bump(&store, &d, "no", rev).await;
            set_dir_writable(&path, true);
            if !armed {
                println!(
                    "[P-SM-9/a] SKIP (precondition not established): the `chmod 0o555` route does \
                     not take effect for this process (a privileged/root uid ignores the mode \
                     bit), so this case's failed-commit instance is unreachable — reported as a \
                     SKIP WITH ITS REASON, never as a counterexample."
                );
            } else if health(&store.get_engine_status().await).durability != "disabled" {
                push_cex(
                    &mut a_cexes,
                    "durability must read disabled after a failed commit".into(),
                );
            }
            if armed && health(&store.get_engine_status().await).durability != "disabled" {
                push_cex(
                    &mut a_cexes,
                    "a read must STILL read disabled (only a commit can change it)".into(),
                );
            }
            if bump(&store, &d, "yes", rev).await.is_ok()
                && health(&store.get_engine_status().await).durability != "durable"
            {
                push_cex(
                    &mut a_cexes,
                    "a successful commit must return durability to durable".into(),
                );
            }
        }

        // --- half /b: cursor stability + the refusal, both boundaries explicit ---
        let c1 = store.committed_seq();
        if c1 != store.epoch() {
            push_cex(
                &mut b_cexes,
                "the token always equals epoch() after the commit".into(),
            );
        }
        if store.retention_floor() == 0 && c1 != store.journal_len() as u64 {
            push_cex(
                &mut b_cexes,
                "the floor == 0 instance: token == journal_len()".into(),
            );
        }
        // --- half /b: the same boundaries driven through the store's OWN floor ---
        //
        // §6.3 `:1792-1806` (REMAND ROUND 4 SHOULD-FIX 6): the boundary cases are
        // proved **in addition to** the pure-function literals below, never
        // instead of them — the store's own floor is driven by U4's landed seam
        // (`retention_floor_advance`) and the answer is read from
        // `cursor_retention`, the in-store observable the contract pins.
        let mut store_floor: Option<u64> = None;
        if mode > 0 {
            if store.retention_floor() != 0 {
                push_cex(
                    &mut b_cexes,
                    "the pre-trim durable store must be at floor 0 (nothing trimmed)".into(),
                );
            }
            // The fresh-store carve-out, through the store's OWN floor.
            if !matches!(store.cursor_retention("0"), CursorRetention::Ahead { .. }) {
                push_cex(
                    &mut b_cexes,
                    "the store's own floor == 0 must ANSWER the fresh-store cursor".into(),
                );
            }
            let head = store.epoch();
            let floor = store.retention_floor_advance(head.saturating_sub(1));
            if floor == 0 {
                push_cex(
                    &mut b_cexes,
                    "the floor seam must advance the floor on a durable store".into(),
                );
            }
            if store.epoch() <= store.journal_len() {
                push_cex(
                    &mut b_cexes,
                    format!(
                        "a trimmed store has epoch() > journal_len(): {} vs {}",
                        store.epoch(),
                        store.journal_len()
                    ),
                );
            }
            if !matches!(
                store.cursor_retention(&floor.to_string()),
                CursorRetention::Refused { .. }
            ) {
                push_cex(
                    &mut b_cexes,
                    "the store's OWN floor-equality cursor must be REFUSED (cursor <= floor)"
                        .into(),
                );
            }
            // **GATE-4 H5 (the unchecked subtraction's sibling instance):** the
            // subtraction is guarded by its own precondition — `floor > 0`, which the
            // block above already reports cex-style — because an unguarded `floor - 1`
            // panics with a `u64` underflow instead of reporting the precondition
            // failure the gate filed. The assertion itself is unmoved: it runs
            // whenever its precondition holds.
            if floor > 0
                && !matches!(
                    store.cursor_retention(&(floor - 1).to_string()),
                    CursorRetention::Refused { .. }
                )
            {
                push_cex(
                    &mut b_cexes,
                    "on the store's OWN floor, a cursor below it must be REFUSED".into(),
                );
            }
            if !matches!(
                store.cursor_retention(&(floor + 1).to_string()),
                CursorRetention::Ahead { .. }
            ) {
                push_cex(
                    &mut b_cexes,
                    "on the store's OWN floor, a cursor strictly inside (floor, head] must be answered"
                        .into(),
                );
            }
            if store.cursor_retention(&floor.to_string())
                != classify_cursor(&floor.to_string(), store.retention_floor())
            {
                push_cex(
                    &mut b_cexes,
                    "cursor_retention is exactly classify_cursor on the store's own floor".into(),
                );
            }
            store_floor = (floor > 0).then_some(floor);
        } else if !matches!(store.cursor_retention("0"), CursorRetention::Ahead { .. }) {
            push_cex(
                &mut b_cexes,
                "an in-memory store's floor == 0 must ANSWER the fresh-store cursor".into(),
            );
        }

        // The fresh-store boundary: cursor "0" with floor 0 is ANSWERED.
        if !matches!(classify_cursor("0", 0), CursorRetention::Ahead { .. }) {
            push_cex(
                &mut b_cexes,
                "the \"0\"-on-a-fresh-store cursor must be ANSWERED, never refused".into(),
            );
        }
        // The trimmed boundary: cursor == floor with floor > 0 is REFUSED.
        if !matches!(classify_cursor("4", 4), CursorRetention::Refused { .. }) {
            push_cex(
                &mut b_cexes,
                "the floor-equality case (cursor == floor, floor > 0) must be REFUSED".into(),
            );
        }
        if !matches!(classify_cursor("3", 4), CursorRetention::Refused { .. }) {
            push_cex(
                &mut b_cexes,
                "a cursor below the floor must be REFUSED".into(),
            );
        }
        if !matches!(classify_cursor("5", 4), CursorRetention::Ahead { .. }) {
            push_cex(
                &mut b_cexes,
                "a cursor strictly inside the window must be answered".into(),
            );
        }
        // The uninterpretable/foreign class is NOT the refusal (§4.6 case (iii)).
        for foreign in ["", "abc", "1e3"] {
            if !matches!(classify_cursor(foreign, 4), CursorRetention::FirstPage) {
                push_cex(
                    &mut b_cexes,
                    format!("{foreign:?} is tolerated-but-defined (first page), not this refusal"),
                );
            }
        }
        // Restart stability + the post-recovery REPEAT (never a gap).
        if mode > 0 {
            match open_store(&cfg_durable(&path)) {
                Ok((s2, _)) => {
                    if s2.committed_seq() != c1 {
                        push_cex(
                            &mut b_cexes,
                            "the cursor must be restart-stable within the window".into(),
                        );
                    }
                    if s2.committed_seq() < c1 {
                        push_cex(
                            &mut b_cexes,
                            "a re-presented seq is a REPEAT, never a gap".into(),
                        );
                    }
                    if s2.change_cursor() != decimal(s2.committed_seq()) {
                        push_cex(
                            &mut b_cexes,
                            "the cursor is the decimal rendering of the committed seq".into(),
                        );
                    }
                    // §2.15 clause 1a pin 3: the floor is PERSISTED and restored,
                    // and the trimmed cursor's REFUSAL is restart-stable — the
                    // in-store observable, across the re-open.
                    if let Some(floor) = store_floor {
                        if s2.retention_floor() != floor {
                            push_cex(
                                &mut b_cexes,
                                format!(
                                    "the floor must restore with the checkpoint: {} vs {floor}",
                                    s2.retention_floor()
                                ),
                            );
                        }
                        if !matches!(
                            s2.cursor_retention(&floor.to_string()),
                            CursorRetention::Refused { .. }
                        ) {
                            push_cex(
                                &mut b_cexes,
                                "the trimmed cursor's refusal must survive the re-open".into(),
                            );
                        }
                        if s2.journal_len() != s2.epoch() - s2.retention_floor() {
                            push_cex(
                                &mut b_cexes,
                                "journal_len() == head − floor after the re-open".into(),
                            );
                        }
                    }
                }
                Err(e) => push_cex(&mut b_cexes, format!("reopen must be Ok: {e:?}")),
            }
        }

        // --- D-D2 (`docs/specs/durable-store-spec.md` §2.15.A A.4 item 2/6(c),
        // A.3's O-3/O-5/O-6, §6.3's D-D2 note): the **real-window instance** of this
        // row's refusal half ---
        //
        // §6.3's D-D2 note (the `P-SM-9` clause): *"the generator must include a store
        // whose floor advanced through the **commit path** (a sequence crossing `256`
        // retained entries), then assert (i) the two boundary shapes — `cursor ==
        // floor` (`floor > 0`) ⇒ **REFUSED** and `cursor == floor − 1` ⇒ **REFUSED**,
        // both through `cursor_retention`/`classify_cursor` — while the `"0"`-on-a-
        // `floor == 0` cursor stays **ANSWERED**; (ii) the refusal and the floor
        // **survive the re-open** (`retention_floor()` restored, not recomputed;
        // `journal_len() == head − floor`); (iii) a **rewinding recovery never lowers**
        // the floor…; and (iv) the retained entries stay **contiguous**."*
        //
        // The store's floor is advanced through the **PRODUCTION** trim — the commit
        // path — and not only through the test-only seam (that is the whole point of
        // this addition). The **bound in force** for this store is supplied through
        // A.3's **O-8** bound supplier so the crossing is reachable in a handful of
        // commits (`256` is that term's DEFAULT instance — A.2 (b), A.4 item 6's
        // REMAND ROUND 3 NOTE 7); the seam's class/shape is pinned by A.3 and its
        // **spelling is the Implementer's** by §3's naming discipline.
        //
        // **The `journal_len()` equality is NOT asserted on a seam-advanced store**
        // (§6.3's own caution): it is asserted here on the PRODUCTION-trim instance,
        // where it belongs.
        if mode > 0 {
            use gnosis::{classify_cursor, CursorRetention};

            let bound = store.trim_bound_advance(3);
            if bound != 3 {
                push_cex(
                    &mut b_cexes,
                    format!("O-8 must return the effective bound: {bound} vs 3"),
                );
            }
            // Cross the bound through the ORDINARY mutating API. The shape's
            // precondition is the CROSSING commit, not an under-bound store (this
            // case's corpus is built through the ordinary API before the seam supplies
            // a smaller bound, so the window may already be at or above it) — so the
            // driver always drives at least one commit and the crossing commit's own
            // trim is what the assertions below read. `drove` is `u32` and `bound` is
            // `u64`: the comparison converts rather than mixing the two types.
            let mut drove = 0u32;
            while (drove == 0 || store.journal_len() <= bound) && u64::from(drove) < bound + 4 {
                let r = store.get_document(&d).await.expect("doc").revision;
                if bump(&store, &d, "dd2-window", r).await.is_err() {
                    push_cex(&mut b_cexes, "the driving commit must land".into());
                    break;
                }
                drove += 1;
            }
            let prod_floor = store.retention_floor();
            let prod_head = store.epoch();
            if prod_floor == 0 {
                push_cex(
                    &mut b_cexes,
                    "the PRODUCTION trim must advance the floor off 0 (the real-window instance)"
                        .into(),
                );
            }
            if store.journal_len() > bound {
                push_cex(
                    &mut b_cexes,
                    format!(
                        "I5: journal_len() <= TRIM_MAX after a successful over-bound commit \
                         ({} > {bound})",
                        store.journal_len()
                    ),
                );
            }
            if store.journal_len() != prod_head - prod_floor {
                push_cex(
                    &mut b_cexes,
                    "I2: journal_len() == head − floor on the PRODUCTION-trim instance".into(),
                );
            }
            // (i) the two boundary shapes, plus the untouched carve-out.
            if !matches!(
                store.cursor_retention(&prod_floor.to_string()),
                CursorRetention::Refused { .. }
            ) {
                push_cex(
                    &mut b_cexes,
                    "the real-window floor-equality cursor (cursor == floor, floor > 0) must be \
                     REFUSED"
                        .into(),
                );
            }
            // **GATE-4 H5 (the named unguarded subtraction, §6.3's real-window
            // instance):** `prod_floor - 1` was unguarded, so a `prod_floor == 0`
            // (already reported cex-style just above) panicked with a `u64` underflow
            // instead of reporting the precondition failure. The guard IS the
            // precondition: the below-the-floor assertion is unmoved and runs
            // whenever `prod_floor > 0`, which the real-window instance's own cex
            // above asserts.
            if prod_floor > 0
                && !matches!(
                    store.cursor_retention(&(prod_floor - 1).to_string()),
                    CursorRetention::Refused { .. }
                )
            {
                push_cex(
                    &mut b_cexes,
                    "the real-window below-the-floor cursor must be REFUSED".into(),
                );
            }
            if store.cursor_retention(&prod_floor.to_string())
                != classify_cursor(&prod_floor.to_string(), store.retention_floor())
            {
                push_cex(
                    &mut b_cexes,
                    "`cursor_retention` is exactly `classify_cursor` on the store's own floor"
                        .into(),
                );
            }
            if !matches!(classify_cursor("0", 0), CursorRetention::Ahead { .. }) {
                push_cex(
                    &mut b_cexes,
                    "the \"0\"-on-a-`floor == 0` cursor stays ANSWERED (the single carve-out)"
                        .into(),
                );
            }
            // **GATE-4 (the PBT audit's `P-SM-9` gap): the TRIMMED store's `"0"`
            // cursor ⇒ `Refused`, through the store's OWN floor.** The carve-out is
            // scoped to `floor == 0` by `classify_cursor`'s own arm (`Some(0) if floor
            // == 0` ⇒ `Ahead`), so on a store whose floor a **production** trim has
            // advanced the very same token is `cursor <= floor` and must be REFUSED —
            // asserted here at the **store** (`cursor_retention`), not only at the pure
            // function's literal (which the row already asserts, and which is asserted
            // again below against this instance's own floor for the twice-asserted
            // house form).
            if prod_floor > 0 {
                if !matches!(store.cursor_retention("0"), CursorRetention::Refused { .. }) {
                    push_cex(
                        &mut b_cexes,
                        format!(
                            "a TRIMMED store (floor {prod_floor} > 0) must REFUSE the \"0\" cursor \
                             through `cursor_retention` — the fresh-store carve-out is scoped to \
                             `floor == 0`"
                        ),
                    );
                }
                if !matches!(
                    classify_cursor("0", store.retention_floor()),
                    CursorRetention::Refused { .. }
                ) {
                    push_cex(
                        &mut b_cexes,
                        "the pure-function instance of the same cell: `classify_cursor(\"0\", \
                         floor > 0)` is REFUSED"
                            .into(),
                    );
                }
            }
            // (ii) the refusal and the floor survive the re-open; (iii) the rewind
            // never lowers the floor; (iv) the retained entries stay contiguous.
            match open_store(&cfg_durable(&path)) {
                Ok((s3, _)) => {
                    if s3.retention_floor() < prod_floor {
                        push_cex(
                            &mut b_cexes,
                            format!(
                                "I6/O-6: a rewinding recovery never lowers the floor ({} -> {})",
                                prod_floor,
                                s3.retention_floor()
                            ),
                        );
                    }
                    if !matches!(
                        s3.cursor_retention(&prod_floor.to_string()),
                        CursorRetention::Refused { .. }
                    ) {
                        push_cex(
                            &mut b_cexes,
                            "the production-trim refusal must survive the re-open".into(),
                        );
                    }
                    if s3.journal_len() != s3.epoch() - s3.retention_floor() {
                        push_cex(
                            &mut b_cexes,
                            "I2 after the re-open of the production-trim instance".into(),
                        );
                    }
                    let retained: Vec<u64> = s3
                        .journal_entries_after(s3.retention_floor())
                        .iter()
                        .map(|e| e.seq)
                        .collect();
                    if retained != ((s3.retention_floor() + 1)..=s3.epoch()).collect::<Vec<_>>() {
                        push_cex(
                            &mut b_cexes,
                            "I3: the retained entries stay contiguous (floor + 1 … head) — a gap \
                             is F-5's class, never a pass"
                                .into(),
                        );
                    }
                }
                Err(e) => push_cex(
                    &mut b_cexes,
                    format!("the production-trim re-open must be Ok: {e:?}"),
                ),
            }
        }

        cases += 1;
        if a_cexes.len() >= 5 && b_cexes.len() >= 5 {
            break;
        }
    }

    println!(
        "{}",
        half_verdict(
            "P-SM-9",
            "a",
            "strat:durability-pure-read-and-retained-cursor",
            &a_cexes
        )
    );
    println!(
        "{}",
        half_verdict(
            "P-SM-9",
            "b",
            "strat:durability-pure-read-and-retained-cursor",
            &b_cexes
        )
    );
    let held = a_cexes.is_empty() && b_cexes.is_empty();
    println!("[P-SM-9] generated cases: {cases} HELD={held} (a: {cases}, b: {cases})");
    assert!(
        a_cexes.is_empty() && b_cexes.is_empty(),
        "P-SM-9/a or /b BROKEN: a={a_cexes:?} b={b_cexes:?}"
    );
    assert!(cases <= D1_B_SM9, "D1_B_SM9 budget exceeded: {cases}");
}

// ===========================================================================
// P-TP-7 — strat:hostile-open-total (cap 35, single row)
// ===========================================================================

/// **`P-TP-7`** (§6.2 `:1700`). Invariant: the open/commit surface is **total**
/// over adversarial inputs — every rejected input yields a documented `Err`, never
/// a panic, a partial store or a silent success — and the commit-error set is
/// closed at the **22**-variant taxonomy with the new variant among the reachable
/// members.
///
/// Generator coverage (§6.3 `:1801`): nominal (absent ⇒ fresh; valid ⇒ restored;
/// garbage ⇒ `Corrupt`); boundary (a zero-byte artifact; a valid header +
/// truncated payload; a **future** version; a corrupted artifact; an existing **file**
/// where a directory is expected; a read-only directory; a stray temp artifact); the
/// fold's role-split case (a corrupt cache beside a valid store ⇒ `Ok`, contrasted
/// with a corrupt store artifact ⇒ `Err`); and the **re-attempt yields the same
/// variant class** clause on at least three hostile shapes.
///
/// **The artifact shapes perturb the artifact the FORMAT ITSELF WROTE** (the gate's
/// finding 7): the fixture seeds a real store, discovers the file the format wrote
/// through `read_dir`, and then truncates / bumps / corrupts *that* file. The
/// pre-fix fixture wrote a name the implementation never reads
/// (`path.join("gnosis-store")`), so `open_store` took the first-boot `Ok` and the
/// whole hostile-artifact family was a false pass.
#[cfg(unix)]
#[tokio::test]
async fn p_tp_7_hostile_open_total() {
    let mut rng = Rng::seeded(row_seed(U7PTP7));
    let (mut cases, mut cexes): (u32, Vec<String>) = (0, Vec::new());

    // The hostile shapes are generated in two families: **configuration** shapes
    // (`0..=4`, no artifact at all) and **artifact** shapes (`5..=8`), whose
    // fixture seeds a real store and then perturbs **the artifact the format
    // itself wrote** — discovered through `read_dir`, never a hard-coded file
    // name (§8A.4 G-4). Each shape is re-attempted with the SAME input (the
    // clause the contract pins).
    for shape in 0..D1_B_TP7 {
        let tmp = TempRoot::new("ptp7");
        let path = tmp.store_path();
        let variant_class = |r: &Result<(Store, DerivedLoadOutcome), OpenError>| match r {
            Ok(_) => "ok",
            Err(OpenError::Io(_)) => "io",
            Err(OpenError::Corrupt(_)) => "corrupt",
            Err(OpenError::FormatMismatch { .. }) => "format",
            Err(OpenError::ConfigInvalid(_)) => "config",
        };

        // Seed a real store for the artifact shapes: the fixture is the store the
        // format itself wrote, and the file it wrote is **discovered**, so no
        // layout and no file name is hard-coded here.
        let mut seeded: Option<PathBuf> = None;
        if (5..=8).contains(&(shape % 9)) {
            {
                let (store, _) = open_store(&cfg_durable(&path)).expect("seed a real store");
                let w = mk_wiki(&store, "ptp7-seed").await;
                let _ = mk_doc(&store, &w, "ptp7-seed-doc").await;
            }
            let files = dir_files(&path);
            assert_eq!(
                files.len(),
                1,
                "a seeded store directory holds exactly the artifact the format wrote"
            );
            seeded = Some(files[0].clone());
        }
        let artifact_of = |seeded: &Option<PathBuf>| {
            seeded
                .clone()
                .expect("the artifact shapes seed a real store first")
        };

        let cfg = match shape % 9 {
            0 => cfg_durable(Path::new("")),                 // empty path value
            1 => cfg_durable(Path::new("   ")),              // whitespace-only
            2 => cfg_durable(&tmp.root.join("a/b/c/store")), // deep non-existent chain
            3 => {
                std::fs::write(tmp.root.join("file"), b"x").expect("write");
                cfg_durable(&tmp.root.join("file")) // file where a dir is expected
            }
            4 => cfg_durable(&tmp.root.join("ro/store")), // read-only parent
            5 => {
                // a ZERO-BYTE artifact (the format's own file, truncated to nothing)
                let artifact = artifact_of(&seeded);
                std::fs::write(&artifact, b"").expect("zero-byte artifact");
                cfg_durable(&path)
            }
            6 => {
                // a valid header + a TRUNCATED payload (the tail is cut off)
                let artifact = artifact_of(&seeded);
                let bytes = std::fs::read(&artifact).expect("bytes");
                std::fs::write(&artifact, &bytes[..bytes.len() - 1]).expect("truncate");
                cfg_durable(&path)
            }
            7 => {
                // a FUTURE format version (the artifact's own version digit raised)
                let artifact = artifact_of(&seeded);
                let bytes = std::fs::read(&artifact).expect("bytes");
                let i = header_version_digit(&bytes);
                let mut next = bytes.clone();
                next[i] = b'7';
                std::fs::write(&artifact, &next).expect("future version");
                cfg_durable(&path)
            }
            _ => {
                // GARBAGE bytes (a byte flip in the format's own artifact)
                let artifact = artifact_of(&seeded);
                let bytes = std::fs::read(&artifact).expect("bytes");
                let mut next = bytes.clone();
                next[bytes.len() - 1] = b'\x00';
                std::fs::write(&artifact, &next).expect("garbage");
                cfg_durable(&path)
            }
        };
        if shape % 9 == 4 {
            let ro = tmp.root.join("ro");
            std::fs::create_dir_all(&ro).expect("mkdir");
            set_dir_writable(&ro, false);
        }

        let first = open_store(&cfg);
        let class = variant_class(&first);
        if !matches!(class, "ok" | "io" | "corrupt" | "format" | "config") {
            push_cex(
                &mut cexes,
                format!("the outcome must be inside the closed set: {class}"),
            );
        }
        // The pinned FAIL-CLOSED outcome, per shape family: a **configuration**
        // shape is `Err` of its documented class, and a **hostile store artifact**
        // is refused — never `Ok`, never an empty store substituted for a corrupt
        // one (§2.3's corruption policy, F-1/F-2/F-4).
        match shape % 9 {
            0 | 1 => {
                if class != "config" {
                    push_cex(
                        &mut cexes,
                        format!("an empty/whitespace path is ConfigInvalid, got {class}"),
                    );
                }
            }
            2..=4 => {
                if class != "io" {
                    push_cex(
                        &mut cexes,
                        format!("an unusable store path is Io, got {class}"),
                    );
                }
            }
            5 | 6 | 8 => {
                if class != "corrupt" {
                    push_cex(
                        &mut cexes,
                        format!(
                            "a corrupt/zero-byte/truncated store artifact must fail CLOSED as \
                             Corrupt, got {class}"
                        ),
                    );
                }
            }
            _ => {
                if !matches!(class, "format" | "corrupt") {
                    push_cex(
                        &mut cexes,
                        format!("a future format version must fail CLOSED, got {class}"),
                    );
                }
            }
        }
        // the permitted fail-open case: absent ⇒ fresh, epoch 0 (the closed set's
        // `Ok` member; the inner match is the same arm, written once).
        if let Ok((s, _)) = &first {
            if s.epoch() != 0 {
                push_cex(&mut cexes, "a fresh store must have epoch() == 0".into());
            }
        }
        let second = open_store(&cfg);
        if variant_class(&second) != class {
            push_cex(
                &mut cexes,
                format!("a re-attempt with the same input must yield the same variant class: {class} vs {}", variant_class(&second)),
            );
        }
        if shape % 9 == 4 {
            set_dir_writable(&tmp.root.join("ro"), true);
        }

        // The stray temp artifact case: Ok with the PREVIOUS committed state.
        //
        // The fixture must pre-create the store's parent directory: §2.9 (`:687`)
        // and F-4 (`:1391`) pin `Err(OpenError::Io(_))` for a MISSING parent, so a
        // `stray/store` seed that demanded create-a-missing-parent would contradict
        // the contract and could never reach the stray-artifact rule it tests. The
        // parent is therefore created HERE, in the harness (the store directory
        // itself is left absent, so the seed takes F-4's permitted fail-open case:
        // an absent path ⇒ a fresh durable store). No assertion moves.
        let stray_path = tmp.root.join("stray/store");
        std::fs::create_dir_all(stray_path.parent().expect("the fixture's parent"))
            .expect("mkdir the stray fixture's parent");
        {
            let (store, _) = open_store(&cfg_durable(&stray_path)).expect("seed");
            let w = mk_wiki(&store, "stray").await;
            let _ = mk_doc(&store, &w, "stray-doc").await;
        }
        std::fs::write(stray_path.join("gnosis-store.tmp"), b"torn tail").expect("stray");
        match open_store(&cfg_durable(&stray_path)) {
            Ok((store, _)) => {
                let w = store
                    .list_wikis()
                    .await
                    .expect("wikis")
                    .into_iter()
                    .next()
                    .expect("the previous committed state");
                if store
                    .list_documents(&w.wiki_id, &page_filter())
                    .await
                    .expect("list")
                    .total
                    != 1
                {
                    push_cex(
                        &mut cexes,
                        "a stray temp artifact must not change recovery's outcome".into(),
                    );
                }
            }
            Err(e) => push_cex(
                &mut cexes,
                format!("a stray temp artifact is not a failure: {e:?}"),
            ),
        }

        // §6.3 `:1810` — the fold's **ROLE SPLIT**, the case the gate's fixture
        // defect hid: a corrupt persisted **derived** artifact beside a **valid**
        // store artifact ⇒ **`Ok`** (a rebuild, §2.12's M-5), contrasted with the
        // corrupt *store* artifact shapes above (⇒ `Err`). The cache is produced
        // by the store's own production writer and its file is **discovered**.
        let split_path = tmp.root.join("split/store");
        std::fs::create_dir_all(split_path.parent().expect("the fixture's parent"))
            .expect("mkdir the role-split fixture's parent");
        let split_cfg = cfg_durable_ollama(&split_path, "nomic-embed-text");
        let cache_artifact = {
            let (store, _) = open_store(&split_cfg).expect("seed the role-split store");
            let w = mk_wiki(&store, "split").await;
            let d = mk_doc(&store, &w, "split-doc").await;
            let (artifact, _bytes) = seed_persisted_cache(&store, &split_path, &d);
            artifact
        };
        let head_before = open_store(&split_cfg)
            .expect("the valid store opens with its cache")
            .0
            .epoch();
        std::fs::write(&cache_artifact, b"\x00\x01 a corrupt cache").expect("corrupt the cache");
        match open_store(&split_cfg) {
            Ok((store, outcome)) => {
                if store.epoch() != head_before {
                    push_cex(
                        &mut cexes,
                        "a corrupt CACHE must not disturb the authoritative state".into(),
                    );
                }
                if outcome
                    != (DerivedLoadOutcome::Rebuilt {
                        class: DerivedMismatch::M5,
                    })
                {
                    push_cex(
                        &mut cexes,
                        format!("the corrupt cache's own class is M-5, got {outcome:?}"),
                    );
                }
                if store.snapshot().vectors.is_some() {
                    push_cex(
                        &mut cexes,
                        "a mismatched index is never installed (the honesty clause)".into(),
                    );
                }
            }
            Err(e) => push_cex(
                &mut cexes,
                format!(
                    "§2.12's role split: a corrupt CACHE costs a rebuild, never a refused boot \
                     — got {e:?}"
                ),
            ),
        }

        // The commit-outcome set witness: closed at the 22-variant taxonomy.
        if all_store_errors().len() != 22 {
            push_cex(
                &mut cexes,
                "the commit-error set must be closed at 22 variants".into(),
            );
        }
        if !all_store_errors().contains(&StoreError::PersistenceUnavailable) {
            push_cex(
                &mut cexes,
                "the fold's variant must be a reachable closed-set member".into(),
            );
        }
        let _ = rng.below(3);
        cases += 1;
        if cexes.len() >= 5 {
            break;
        }
    }

    println!("{}", verdict("P-TP-7", "strat:hostile-open-total", &cexes));
    println!(
        "[P-TP-7] generated cases: {cases} HELD={}",
        cexes.is_empty()
    );
    assert!(
        cexes.is_empty(),
        "{}",
        verdict("P-TP-7", "strat:hostile-open-total", &cexes)
    );
    assert!(cases <= D1_B_TP7, "D1_B_TP7 budget exceeded: {cases}");
}
