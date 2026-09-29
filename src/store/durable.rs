//! D-D1 — the durable store (§2–§2.15 of `docs/specs/durable-store-spec.md`).
//!
//! This module owns the unit's whole priced surface (§3.1): the configuration
//! value (`StoreConfig`/`StoreMode`/`ProviderIdentity`), the open taxonomy
//! (`OpenError`), the commit-failure type (`CommitFailure`), the derived
//! artifacts' validation key and its six mismatch classes
//! (`DerivedMismatch`/`DerivedLoadOutcome`), the **only** durable constructor
//! (`open_store`), and the **lib-visible load seam**
//! (`load_derived_artifacts`).
//!
//! ## The format this implementation chose (the layout is the design's, §2.3)
//!
//! A durable store is a **directory** (§2.9: "the path is the store's own
//! directory; the format chooses its file names inside it") holding two
//! self-describing, versioned artifacts:
//!
//! * `<dir>/gnosis-store.json` — the **authoritative** artifact: the header
//!   `GNOSIS-STORE\x00<version>\n` followed by the serialized authoritative
//!   corpus (§2.3's corpus clause) + the journal + the **retention floor**,
//!   which is persisted with the checkpoint it belongs to and never recomputed
//!   from a possibly-trimmed journal (§2.15 clause 1a pin 3).
//! * `<dir>/gnosis-derived.json` — the **validated cache** (§2.12): the vector
//!   index + the `embedding_cache` + the three-term validation key. It is never
//!   authoritative; a mismatch costs a rebuild, never a refused boot.
//! * `<dir>/<artifact>.tmp` — the **temporary artifact** of §2.4.1's
//!   temp → `fsync` → `rename` discipline. A stray one left by a crash is
//!   ignored and **removed** by `open` (§2.3's temp/torn-tail rule).
//!
//! ## The commit discipline (§2.4.1, §2.8)
//!
//! `Store::durable_commit` is called from inside the mutation's existing
//! critical section, **after** the `journal` edge and as the **leaf** edge of the
//! documented order (`reference_lock → shard → sidecar → journal → durability`):
//! it takes no lock the store does not already take, and it adds no second
//! snapshot-install site (the boot's single `swap_snapshot` call is untouched).
//!
//! The staged-mutation rule that makes a failed commit move **nothing**
//! observable (§2.4.2's absolute state rule): the commit's caller performs the
//! state change and calls this module **before** releasing the critical section,
//! and the in-memory change is restored on failure. The commit itself pushes the
//! journal entry and advances `epoch()` **only after** the durable artifact is
//! safely renamed into place — so a `seq` observed by `epoch()` is a `seq` that is
//! durable (§2.4.1), and a failed commit leaves `epoch()`/`journal_len()`
//! untouched by construction.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::{
    build_boot_vector_index, iso_now, AppendScope, Authorship, Community, CommunityId,
    CommunityState, Document, DocumentId, EdgeIdRef, JournalEntry, NodeId, Store, StoreError, Wiki,
    WikiId,
};

// ---------------------------------------------------------------------------
// §3.1 — the configuration value, its mode, and the identity term
// ---------------------------------------------------------------------------

/// §2.9 — the store's **configured** write path. A configuration value is an
/// **input**: building one never touches the filesystem, and no constructor
/// returns a `Result` (§3.1's pinned constructor set).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreMode {
    /// No durable write path: the store is the in-memory store, exactly as
    /// before this unit (§2.9's unset-knob semantics).
    InMemory,
    /// A durable store at this directory (§2.9: the path is the store's own
    /// directory; the format chooses its file names inside it).
    Durable { path: PathBuf },
}

/// §2.12's identity clause (a)/(b) — the validation key's **third term** as a
/// value: the *configured* provider kind + model string. A test/launch-time
/// input, never an environment read and never a value read from the provider
/// object; the base-URL host is deliberately not a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderIdentity {
    pub kind: String,
    pub model: String,
}

/// §3.1 — the configuration value: the configured write path plus the
/// **configured** provider identity (the §2.12 validation key's third term).
///
/// The three constructors are the only pinned way to build one, and all three
/// are **total**: none returns a `Result` and none touches the filesystem or the
/// environment — §2.9's validation happens in [`open_store`], so
/// `StoreConfig::durable("")` constructs and `open_store` then answers
/// `Err(OpenError::ConfigInvalid(_))` (F-3/F-4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreConfig {
    mode: StoreMode,
    provider_identity: Option<ProviderIdentity>,
}

impl StoreConfig {
    /// V-1's config: no durable write path.
    pub fn in_memory() -> StoreConfig {
        StoreConfig {
            mode: StoreMode::InMemory,
            provider_identity: None,
        }
    }

    /// V-2's config: a durable store at `path` (an empty/whitespace-only path is
    /// legal **here** and rejected by `open_store`, §3.1's pinned constructor
    /// note).
    pub fn durable(path: impl AsRef<Path>) -> StoreConfig {
        StoreConfig {
            mode: StoreMode::Durable {
                path: path.as_ref().to_path_buf(),
            },
            provider_identity: None,
        }
    }

    /// Add the **configured** provider identity (§2.12 (a)): `("ollama", model)`.
    /// Total; on an in-memory config it is inert (no index can be installed).
    pub fn with_provider_identity(mut self, kind: &str, model: &str) -> StoreConfig {
        self.provider_identity = Some(ProviderIdentity {
            kind: kind.to_string(),
            model: model.to_string(),
        });
        self
    }

    /// The configured mode.
    pub fn store_mode(&self) -> StoreMode {
        self.mode.clone()
    }

    /// The configured provider identity, if any (`None` is the `Absent` boot).
    pub fn provider_identity(&self) -> Option<&ProviderIdentity> {
        self.provider_identity.as_ref()
    }

    /// The configured durable write path, if any.
    pub fn durable_path(&self) -> Option<&Path> {
        match &self.mode {
            StoreMode::InMemory => None,
            StoreMode::Durable { path } => Some(path.as_path()),
        }
    }
}

/// §2.11 — the three-valued durability projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreDurability {
    /// No durable write path is configured.
    InMemory,
    /// A durable write path is configured and the durable handle is healthy.
    Durable,
    /// A durable write path is configured but the handle is unavailable (its
    /// last commit failed).
    Disabled,
}

impl StoreDurability {
    /// §2.11 — the value the `HealthReport` carries: the lowercase strings
    /// `"in-memory"` | `"durable"` | `"disabled"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            StoreDurability::InMemory => "in-memory",
            StoreDurability::Durable => "durable",
            StoreDurability::Disabled => "disabled",
        }
    }
}

// ---------------------------------------------------------------------------
// §3.1 — the open and commit taxonomies
// ---------------------------------------------------------------------------

/// §2.3/§2.9 — the open-time failure taxonomy. **Not** a `StoreError`: it never
/// crosses the wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// I/O: an unusable path (§2.9's F-4 class).
    Io(String),
    /// Corruption or internal inconsistency (F-1/F-5), or a wrong-magic artifact.
    Corrupt(String),
    /// A format version this build does not understand (§2.3's F-2 class).
    FormatMismatch { found: u32, expected: u32 },
    /// An invalid configuration value: empty/whitespace-only (§2.9's F-3).
    ConfigInvalid(String),
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenError::Io(m) => write!(f, "store I/O error: {m}"),
            OpenError::Corrupt(m) => write!(f, "store artifact is corrupt: {m}"),
            OpenError::FormatMismatch { found, expected } => write!(
                f,
                "store format version {found} is not the expected version {expected}"
            ),
            OpenError::ConfigInvalid(m) => write!(f, "store configuration is invalid: {m}"),
        }
    }
}

impl std::error::Error for OpenError {}

/// §2.4.2 — the commit-time failure. A distinct type; the wire-facing projection
/// is §2.14's dedicated outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitFailure {
    /// The temp-write / `fsync` / `rename` sequence failed.
    Io(String),
    /// The journal's critical section was poisoned.
    Poisoned,
}

impl From<CommitFailure> for StoreError {
    /// §3.1 — the **total** projection to §2.14's dedicated outcome (never the
    /// pre-fold `EngineError`).
    fn from(_: CommitFailure) -> StoreError {
        StoreError::PersistenceUnavailable
    }
}

// ---------------------------------------------------------------------------
// §2.12 — the persisted derived artifacts, the validation key, its six classes
// ---------------------------------------------------------------------------

/// §3.1 — the six mismatch classes of §2.12's table, in the contract's own
/// `M-<n>` order. Totality is pinned: exactly six variants and no seventh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivedMismatch {
    /// M-1 — the persisted artifact's format identifier/version.
    M1,
    /// M-2 — the corpus identity (`epoch`).
    M2,
    /// M-3 — the provider/model identity.
    M3,
    /// M-4 — the artifact is absent.
    M4,
    /// M-5 — the artifact is present but structurally invalid/partial.
    M5,
    /// M-6 — the key matched but the load itself failed.
    M6,
}

/// §3.1/§5.8(i) — which path the load took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivedLoadOutcome {
    /// The persisted index validated against the key and is installed.
    Loaded,
    /// A rebuild ran (the mismatch class is named).
    Rebuilt { class: DerivedMismatch },
    /// No identity is configured and/or no rebuild can run: nothing installed.
    Absent,
}

// ---------------------------------------------------------------------------
// §2.3 — the artifact format: identifier, version, headers
// ---------------------------------------------------------------------------

/// The authoritative artifact's format identifier (§2.3's self-description rule).
const STORE_MAGIC: &[u8] = b"GNOSIS-STORE";
/// The derived (cache) artifact's format identifier.
const DERIVED_MAGIC: &[u8] = b"GNOSIS-DERIVED";
/// The format version this build writes and reads (§2.3). **A1 (§5.2 item 1) —
/// bumped `1 ⇒ 2`** in the same unit that added the three `authorship` carriers:
/// a v1 artifact carries no provenance, and `A1`'s pinned behaviour is **REFUSE,
/// NOT MIGRATE** — the existing `FormatMismatch { found, expected }` path, with
/// the bin's non-zero exit before the bind. A v1 artifact is never read, never
/// partially read and never silently given a minted provenance.
const FORMAT_VERSION: u32 = 2;
/// The authoritative artifact's file name inside the store directory.
const STORE_FILE: &str = "gnosis-store.json";
/// The derived cache's file name inside the store directory.
const DERIVED_FILE: &str = "gnosis-derived.json";

/// **D-D2 (§2.15.A A.1 pins 1/2)** — **the format's retention bound**: the
/// maximum number of journal entries a durable store retains. It is a
/// **format-internal named constant** beside the format's own header constants,
/// never a configuration read, never an env var and never a launch parameter
/// (A.1 pin 6: the bin's closed read set stays **five**), and it is a
/// **maximum, never a target** (A.1 pin 4) — a store may retain fewer entries.
///
/// A.2's `TRIM_MAX` ("the bound in force for THAT store") is this constant for
/// every store A.3's **O-8** seam was not called on, and the O-8-supplied
/// per-store value where a test supplied one; there is no second constant and no
/// second value.
pub(crate) const DURABLE_JOURNAL_RETENTION_MAX_ENTRIES: u64 = 256;

/// A versioned artifact's header: `<magic>\x00<version>\n`.
fn header(magic: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(magic.len() + 4);
    out.extend_from_slice(magic);
    out.push(0);
    out.extend_from_slice(FORMAT_VERSION.to_string().as_bytes());
    out.push(b'\n');
    out
}

/// Parse a header: `Ok((version, body))`, `Err(Corrupt)` for a wrong/absent
/// magic, `Err(FormatMismatch)` for a version this build does not understand.
fn parse_header<'a>(magic: &[u8], bytes: &'a [u8]) -> Result<(u32, &'a [u8]), OpenError> {
    if bytes.len() <= magic.len() || &bytes[..magic.len()] != magic {
        return Err(OpenError::Corrupt(format!(
            "artifact does not carry the {} identifier",
            String::from_utf8_lossy(magic)
        )));
    }
    if bytes[magic.len()] != 0 {
        return Err(OpenError::Corrupt(
            "artifact header is missing its terminator".to_string(),
        ));
    }
    let rest = &bytes[magic.len() + 1..];
    let nl = rest
        .iter()
        .position(|b| *b == b'\n')
        .ok_or_else(|| OpenError::Corrupt("artifact header is truncated".to_string()))?;
    let version: u32 = std::str::from_utf8(&rest[..nl])
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| OpenError::Corrupt("artifact version is not a decimal".to_string()))?;
    if version != FORMAT_VERSION {
        return Err(OpenError::FormatMismatch {
            found: version,
            expected: FORMAT_VERSION,
        });
    }
    Ok((version, &rest[nl + 1..]))
}

// ---------------------------------------------------------------------------
// The serialized authoritative corpus (§2.3's corpus clause)
// ---------------------------------------------------------------------------

/// The persisted journal entry. `JournalEntry.op` is a `&'static str` (U4's
/// wire-visible `kind`), so the persisted shape carries the token as a `String`
/// and the load restores it from the closed 20-token set.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct JournalRecord {
    seq: u64,
    op: String,
    base_revision: u64,
    timestamp: String,
    #[serde(default)]
    wiki_id: Option<WikiId>,
    #[serde(default)]
    node_ids: Vec<NodeId>,
    #[serde(default)]
    edge_ids: Vec<EdgeIdRecord>,
}

/// The persisted structural edge identity (`EdgeIdRef`'s six terms).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct EdgeIdRecord {
    source_document_id: DocumentId,
    source_node_id: NodeId,
    target_document_id: DocumentId,
    target_node_id: NodeId,
    kind: String,
    relation_type: Option<String>,
}

/// The closed 20-token journal `kind` set (`u4-cursor-paged-reads.md` §3.6).
/// The restore maps a persisted token back to the site's own `&'static str`.
const JOURNAL_KINDS: [&str; 20] = [
    "create_document",
    "update_document",
    "delete_document",
    "publish_document",
    "unpublish_document",
    "archive_document",
    "create_wiki",
    "add_triple",
    "declare_community",
    "update_community_summary",
    "set_reference_state",
    "resolve_entities",
    "merge_facts",
    "create_fact",
    "update_fact",
    "propose_candidate_fact",
    "re_sync_embed",
    "re_derive_community",
    "propagate_fact_staleness",
    "propagate_archived_target",
];

impl EdgeIdRecord {
    fn of(r: &EdgeIdRef) -> EdgeIdRecord {
        EdgeIdRecord {
            source_document_id: r.source_document_id.clone(),
            source_node_id: r.source_node_id.clone(),
            target_document_id: r.target_document_id.clone(),
            target_node_id: r.target_node_id.clone(),
            kind: format!("{:?}", r.kind),
            relation_type: r.relation_type.clone(),
        }
    }

    fn into_edge_id_ref(self) -> Result<EdgeIdRef, OpenError> {
        let kind = edge_kind_from_wire(&self.kind).ok_or_else(|| {
            OpenError::Corrupt(format!("unknown edge kind {:?} in the journal", self.kind))
        })?;
        Ok(EdgeIdRef {
            source_document_id: self.source_document_id,
            source_node_id: self.source_node_id,
            target_document_id: self.target_document_id,
            target_node_id: self.target_node_id,
            kind,
            relation_type: self.relation_type,
        })
    }
}

/// The whole persisted authoritative state (§2.3's corpus clause).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Corpus {
    /// Every document, grouped by shard (the shard partition is a runtime
    /// storage detail, so the load re-shards by `Store::shard_for`).
    shards: Vec<Vec<Document>>,
    wikis: Vec<Wiki>,
    /// §2.7's persisted allocation counter (the half that protects a
    /// burned-but-unrecorded number).
    next_id: u64,
    /// §2.3 — the restored `epoch` (`head`): the journal's highest committed
    /// `seq`, which is `max(seq)` on an untrimmed store and `≥ max(seq)` on a
    /// trimmed one (the trimmed entries are gone by definition).
    epoch: u64,
    /// §2.3/§2.15 clause 1a pin 3 — the **retention floor**, persisted with the
    /// checkpoint it belongs to and never recomputed on load.
    retention_floor: u64,
    journal: Vec<JournalRecord>,
    communities: Vec<Community>,
    community_states: Vec<(CommunityId, CommunityState)>,
    facts: Vec<(WikiId, Vec<super::Fact>)>,
    state_annotations: Vec<(DocumentId, Vec<u64>)>,
    entity_resolution: Vec<((DocumentId, NodeId), (DocumentId, NodeId))>,
    /// **A1 (§2.1 note 3, §5.1 item 1)** — the recorded entity provenance, the
    /// second sidecar beside `entity_resolution`: `entity_canonical_authorship`'s
    /// whole state. A **list-of-records** form rather than a map, because
    /// `serde_json` cannot serialize a `(DocumentId, NodeId)` tuple as an object
    /// key — the same constraint `DerivedVectorEntry` records below. Decoded
    /// straight back into the live map, so it is **never a second source of
    /// truth** (§4.2.7.2).
    ///
    /// **No `#[serde(default)]` here, and none on the two record fields
    /// (`Community.authorship`, `Fact.authorship`):** §5.3 pins the omission as a
    /// `serde_json` parse error (→ `OpenError::Corrupt`, fail closed), so a
    /// hand-edited v2 artifact that drops an `authorship` key can never mint an
    /// empty provenance. The `Default` this *type* has (via the struct's derive)
    /// is the honest empty — what a fresh store genuinely holds — and produces no
    /// *record*, only an empty list.
    entity_authorship: Vec<((DocumentId, NodeId), Authorship)>,
}

/// The authoritative artifact's own shape: the corpus plus its self-description.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct StoreArtifact {
    /// §2.3 — the format identifier recorded in the artifact's own body (the
    /// header carries the version; this term is part of the validation key).
    format_identifier: String,
    corpus: Corpus,
}

/// The persisted shape of one `VectorIndex` entry. **GATE-4 FIX PASS (finding 3,
/// discovered while landing it):** the index's live key is the tuple
/// `(DocumentId, NodeId, FieldType)`, which **`serde_json` cannot serialize as an
/// object key** — so the derived cache was never writable at all (the failure was
/// inside `serde_json::to_vec`, silently swallowed by the best-effort write). The
/// persisted shape is therefore the same list-of-records form the authoritative
/// corpus already uses for its own keyed maps (never a second source of truth: it
/// is decoded straight back into the index the rebuild would produce).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DerivedVectorEntry {
    document_id: DocumentId,
    node_id: NodeId,
    kind: String,
    vector: Vec<f32>,
}

impl DerivedVectorEntry {
    fn of(
        (document_id, node_id, field): &(DocumentId, NodeId, super::FieldType),
        vector: &[f32],
    ) -> DerivedVectorEntry {
        DerivedVectorEntry {
            document_id: document_id.clone(),
            node_id: node_id.clone(),
            kind: format!("{field:?}"),
            vector: vector.to_vec(),
        }
    }

    fn into_terms(self) -> Option<((DocumentId, NodeId, super::FieldType), Vec<f32>)> {
        let field = match self.kind.as_str() {
            "Full" => super::FieldType::Full,
            "Binary" => super::FieldType::Binary,
            _ => return None,
        };
        Some(((self.document_id, self.node_id, field), self.vector))
    }
}

/// §2.12 — the persisted derived artifacts + their three-term validation key.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DerivedArtifact {
    /// The validation key's first term: the artifact's format identifier.
    format_identifier: String,
    /// The validation key's first term: the artifact's format version.
    format_version: u32,
    /// The validation key's second term: the corpus identity = the store's
    /// `epoch()` — **never** `journal_len()` (§2.15 clause 1a pin 4).
    corpus_epoch: u64,
    /// The validation key's third term: the **configured** provider identity.
    provider_kind: String,
    provider_model: String,
    /// The cache payload: the vector index (`DerivedIndexes.vectors`), persisted
    /// in the list-of-records form `serde_json` can actually represent.
    vectors: Option<Vec<DerivedVectorEntry>>,
    /// The cache payload: the store's `embedding_cache` (§2.12's second
    /// artifact).
    embedding_cache: Vec<(String, Vec<f32>)>,
}

// ---------------------------------------------------------------------------
// Path handling and the atomic write (§2.4.1's discipline)
// ---------------------------------------------------------------------------

/// The authoritative artifact's path inside the store directory.
fn store_file(dir: &Path) -> PathBuf {
    dir.join(STORE_FILE)
}

/// The derived cache's path inside the store directory.
fn derived_file(dir: &Path) -> PathBuf {
    dir.join(DERIVED_FILE)
}

/// `Some(reason)` when the value is empty or whitespace-only (§2.9's F-3).
fn blank_path_reason(value: &str) -> Option<String> {
    if value.trim().is_empty() {
        Some(format!(
            "the store path is empty or whitespace-only ({value:?})"
        ))
    } else {
        None
    }
}

/// §2.9's validation, fail-closed: an empty/whitespace value ⇒ `ConfigInvalid`;
/// a path that resolves to an existing non-directory, or whose parent does not
/// exist / is not writable ⇒ `Io`.
fn validate_store_dir(dir: &Path) -> Result<(), OpenError> {
    if dir.exists() {
        let meta = fs::metadata(dir).map_err(|e| OpenError::Io(e.to_string()))?;
        if !meta.is_dir() {
            return Err(OpenError::Io(format!(
                "{} exists and is not a directory",
                dir.display()
            )));
        }
        return Ok(());
    }
    // §2.9: **only the target directory being absent is the permitted fail-open
    // case** (first boot, §2.3) — and it is created with the *single-level*
    // `create_dir`, never `create_dir_all`: the contract pins that a path whose
    // **parent does not exist** is the fail-closed `Io( )` case (`F-4`), so a
    // missing intermediate chain is an error, not a silent mkdir -p. A parent
    // that exists but is not writable fails here too, with the OS's own error
    // (the same fail-closed class). A path that already exists as a **file** is
    // the non-directory case above.
    fs::create_dir(dir).map_err(|e| {
        OpenError::Io(format!(
            "cannot create the store directory {}: {e}",
            dir.display()
        ))
    })
}

/// §2.3/§2.4 — ignore **and remove** a stray temporary artifact left by a crash
/// between the temp-write and the `rename`. Its presence must not change the
/// outcome of recovery, and the removal happens **before** the live artifacts are
/// read (so a hostile `.tmp` can never be mistaken for the live artifact).
fn remove_stray_temps(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_temp = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.ends_with(".tmp"))
            .unwrap_or(false);
        if is_temp {
            let _ = fs::remove_file(&path);
        }
    }
}

/// §2.4.1 — **the atomic commit vehicle**: write the temp artifact, `fsync` it,
/// `rename` it over the live artifact, then sync the directory entry. The live
/// artifact is never written in place.
fn write_atomic(live: &Path, bytes: &[u8]) -> Result<(), CommitFailure> {
    let file_name = live.file_name().and_then(|n| n.to_str()).unwrap_or("store");
    let temp = live.with_file_name(format!("{file_name}.tmp"));
    let write = || -> std::io::Result<()> {
        let mut f = fs::File::create(&temp)?;
        f.write_all(bytes)?;
        f.flush()?;
        f.sync_all()?;
        Ok(())
    };
    if let Err(e) = write() {
        let _ = fs::remove_file(&temp);
        return Err(CommitFailure::Io(format!(
            "the temporary artifact {} could not be written: {e}",
            temp.display()
        )));
    }
    if let Err(e) = fs::rename(&temp, live) {
        let _ = fs::remove_file(&temp);
        return Err(CommitFailure::Io(format!(
            "the temporary artifact could not be renamed over {}: {e}",
            live.display()
        )));
    }
    if let Some(dir) = live.parent() {
        if let Ok(handle) = fs::File::open(dir) {
            let _ = handle.sync_all();
        }
    }
    Ok(())
}

/// §2.6.1/§2.15 — the `doc-{N}`/`wiki-{N}` families' numeric suffix, parsed only
/// for the §2.7 max-of-restored-ids term.
fn id_number(id: &str) -> Option<u64> {
    id.rsplit('-').next()?.parse().ok()
}

// ---------------------------------------------------------------------------
// The snapshot the commit persists
// ---------------------------------------------------------------------------

/// The authoritative snapshot a durable commit persists. Gathered while the
/// mutation's critical section is still held, so the artifact and the in-memory
/// state agree at the commit point.
struct Snapshot {
    artifact: StoreArtifact,
}

/// Gather every shard. `locked` carries the caller's own shard write guard (a
/// shard-index + shard-data pair) so the mutation's **own** shard is read through
/// the guard it already holds (re-locking it would deadlock); every other shard
/// is read with `try_read`, so a concurrent writer is reported rather than
/// blocked on while this thread holds a shard lock.
fn gather_shards(
    store: &Store,
    locked: Option<(usize, &super::StoreShard)>,
) -> Result<Vec<Vec<Document>>, CommitFailure> {
    let mut shards: Vec<Vec<Document>> = Vec::with_capacity(store.shards.len());
    for (i, shard) in store.shards.iter().enumerate() {
        let docs: Vec<Document> = if Some(i) == locked.map(|(idx, _)| idx) {
            match locked {
                Some((_, data)) => data.snapshot_docs(),
                None => Vec::new(),
            }
        } else {
            match shard.try_read() {
                Ok(guard) => guard.snapshot_docs(),
                Err(_) => {
                    return Err(CommitFailure::Io(
                        "a concurrent writer held an unrelated shard during the commit".to_string(),
                    ))
                }
            }
        };
        shards.push(docs);
    }
    Ok(shards)
}

impl Store {
    /// The store directory configured for this handle, if durable.
    pub(super) fn durable_dir(&self) -> Option<PathBuf> {
        let guard = self.durable_path.read().ok()?;
        (*guard).map(|p| p.to_path_buf())
    }

    /// GATE-4 FIX PASS (finding 3) — the **configured** provider identity this
    /// handle was opened with (§2.12's identity clause (a): an input, never a
    /// probe outcome). `None` is the `Absent` boot. Read by the boot's
    /// persist-the-cache step and by the composition seam, so neither has to be
    /// handed a second copy of a value the handle already carries.
    pub(super) fn provider_identity(&self) -> Option<ProviderIdentity> {
        self.provider_identity.read().ok().and_then(|i| i.clone())
    }

    /// §2.11 — whether the durable handle is healthy (its last commit did not
    /// fail). Never a stored mask: a read-time projection input.
    pub(super) fn durable_healthy(&self) -> bool {
        self.durable_healthy.load(Ordering::Acquire)
    }

    /// **GATE-4 HOST-FIX PASS (H1)** — is the retained journal **over its window**,
    /// i.e. is some entry at or below `floor` still held? The window is `(floor,
    /// head]` and `head == epoch()` (§2.15 clause 1a pin 2), so the over-window
    /// predicate is `len > epoch() − floor` — computed with `len` as the caller's
    /// own count of the journal it holds (both call sites call this while holding
    /// the journal lock or a `&mut` borrow of the journal, so no second read races
    /// the count). A **failed trim** is the only state that produces it (A.2 clause
    /// 4A), and it is exactly the state a trim must repair even when the trim's
    /// target has not moved: this predicate is why the no-op branch cannot be
    /// `target == current` alone.
    pub(super) fn journal_over_window(&self, journal_len: usize, floor: u64) -> bool {
        (journal_len as u64) > self.epoch().saturating_sub(floor)
    }

    /// Gather the authoritative snapshot. Called from inside the mutation's
    /// critical section: `locked` carries the caller's own shard write guard.
    fn gather_snapshot(
        &self,
        locked: Option<(usize, &super::StoreShard)>,
        journal: &[JournalEntry],
    ) -> Result<Snapshot, CommitFailure> {
        let shards = gather_shards(self, locked)?;
        let wikis = self
            .wikis
            .read()
            .map_err(|_| CommitFailure::Poisoned)?
            .values()
            .cloned()
            .collect();
        let communities = self
            .communities
            .read()
            .map_err(|_| CommitFailure::Poisoned)?
            .values()
            .cloned()
            .collect();
        let community_states = self
            .community_states
            .read()
            .map_err(|_| CommitFailure::Poisoned)?
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        let facts = self
            .fact_store
            .read()
            .map_err(|_| CommitFailure::Poisoned)?
            .iter()
            .map(|(w, m)| (w.clone(), m.values().cloned().collect()))
            .collect();
        let state_annotations = self
            .state_annotations
            .read()
            .map_err(|_| CommitFailure::Poisoned)?
            .iter()
            .map(|(d, s)| (d.clone(), s.iter().copied().collect()))
            .collect();
        let entity_resolution = self
            .entity_resolution
            .read()
            .map_err(|_| CommitFailure::Poisoned)?
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        // **A1 (§5.1 item 2)** — the second sidecar's gather, beside the
        // `entity_resolution` one: the whole authoritative `entity_authorship`
        // map, in the list-of-records form the corpus uses for every keyed map.
        // Read here (and released before the commit's leaf edge) exactly as the
        // first sidecar is — §6.1 note 4's pinned lock order.
        let entity_authorship = self
            .entity_authorship
            .read()
            .map_err(|_| CommitFailure::Poisoned)?
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        Ok(Snapshot {
            artifact: StoreArtifact {
                format_identifier: String::from_utf8_lossy(STORE_MAGIC).into_owned(),
                corpus: Corpus {
                    shards,
                    wikis,
                    next_id: self.next_id.load(Ordering::Acquire),
                    epoch: self.epoch(),
                    retention_floor: self.retention_floor(),
                    journal: journal.iter().map(journal_record).collect(),
                    communities,
                    community_states,
                    facts,
                    state_annotations,
                    entity_resolution,
                    entity_authorship,
                },
            },
        })
    }

    /// §2.12 — persist the derived cache with its validation key, beside the
    /// authoritative artifact. Best-effort: a cache write failure costs a rebuild
    /// at the next boot, never a failed commit (§2.12's M-5 role split).
    ///
    /// `vectors`/`embedding_cache` are handed in rather than read off the live
    /// snapshot, so the boot's own persist step (finding 3) can write the cache it
    /// just composed without depending on a swap having already happened, while
    /// the floor-advance path keeps passing the store's own derived state.
    fn persist_derived_cache_payload(
        &self,
        epoch: u64,
        identity: Option<&ProviderIdentity>,
        vectors: Option<super::VectorIndex>,
        embedding_cache: Vec<(String, Vec<f32>)>,
    ) {
        let Some(dir) = self.durable_dir() else {
            return;
        };
        let Some(identity) = identity else {
            return;
        };
        if vectors.is_none() {
            // Nothing was built: persisting an empty cache would be a false
            // "validated" claim at the next boot, so nothing is written.
            return;
        }
        let vectors = match vectors {
            Some(index) => {
                let mut entries: Vec<DerivedVectorEntry> = index
                    .entries
                    .iter()
                    .map(|(key, vector)| DerivedVectorEntry::of(key, vector))
                    .collect();
                // A deterministic persisted order (the live map has none), so a
                // byte-comparison of two writes of the same index is stable.
                entries.sort_by(|a, b| {
                    (
                        a.document_id.0.as_str(),
                        a.node_id.0.as_str(),
                        a.kind.as_str(),
                    )
                        .cmp(&(
                            b.document_id.0.as_str(),
                            b.node_id.0.as_str(),
                            b.kind.as_str(),
                        ))
                });
                Some(entries)
            }
            None => None,
        };
        let artifact = DerivedArtifact {
            format_identifier: String::from_utf8_lossy(DERIVED_MAGIC).into_owned(),
            format_version: FORMAT_VERSION,
            corpus_epoch: epoch,
            provider_kind: identity.kind.clone(),
            provider_model: identity.model.clone(),
            vectors,
            embedding_cache,
        };
        if let Ok(bytes) = serde_json::to_vec(&artifact) {
            let mut buf = header(DERIVED_MAGIC);
            buf.extend_from_slice(&bytes);
            let _ = write_atomic(&derived_file(&dir), &buf);
        }
    }

    /// The store's own derived state (the `snapshot()` index + the
    /// `embedding_cache`) persisted under the given epoch/identity.
    fn persist_derived_cache(&self, epoch: u64, identity: Option<&ProviderIdentity>) {
        let vectors = self.snapshot().vectors.clone();
        let embedding_cache = self
            .embedding_cache
            .read()
            .map(|c| c.entries())
            .unwrap_or_default();
        self.persist_derived_cache_payload(epoch, identity, vectors, embedding_cache);
    }

    /// GATE-4 FIX PASS (findings 3/4) — **the production writer for
    /// `gnosis-derived.json`**: persist the composed derived state under the
    /// store's current `epoch` (§2.12's validation key's corpus term is
    /// `epoch()`, never `journal_len()`). Called by the boot immediately after
    /// the index is composed; a no-op when no identity is configured (`Absent`)
    /// or nothing was built.
    pub fn persist_boot_derived_cache(&self) {
        let identity = self.provider_identity();
        self.persist_derived_cache(self.epoch(), identity.as_ref());
    }
}

/// The persisted shape of one journal entry.
fn journal_record(e: &JournalEntry) -> JournalRecord {
    JournalRecord {
        seq: e.seq,
        op: e.op.to_string(),
        base_revision: e.base_revision,
        timestamp: e.timestamp.clone(),
        wiki_id: e.wiki_id.clone(),
        node_ids: e.node_ids.clone(),
        edge_ids: e.edge_ids.iter().map(EdgeIdRecord::of).collect(),
    }
}

/// Restore a persisted journal entry (the `op` token comes from the closed set).
fn journal_entry(r: JournalRecord) -> Result<JournalEntry, OpenError> {
    let op = JOURNAL_KINDS
        .iter()
        .find(|k| **k == r.op)
        .copied()
        .ok_or_else(|| OpenError::Corrupt(format!("unknown journal kind {:?}", r.op)))?;
    let mut edge_ids = Vec::with_capacity(r.edge_ids.len());
    for e in r.edge_ids {
        edge_ids.push(e.into_edge_id_ref()?);
    }
    Ok(JournalEntry {
        seq: r.seq,
        op,
        base_revision: r.base_revision,
        timestamp: r.timestamp,
        wiki_id: r.wiki_id,
        node_ids: r.node_ids,
        edge_ids,
    })
}

/// The reverse of the journal's `EdgeKind` token (the enum's own serde token).
fn edge_kind_from_wire(token: &str) -> Option<super::EdgeKind> {
    use super::EdgeKind::*;
    Some(match token {
        "Link" => Link,
        "Embed" => Embed,
        "Crosslink" => Crosslink,
        "DocHead" => DocHead,
        "NextSection" => NextSection,
        "DocEnd" => DocEnd,
        "DocChild" => DocChild,
        "Relation" => Relation,
        "Member" => Member,
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// The commit + floor-advance entry points on `Store`
// ---------------------------------------------------------------------------

impl Store {
    /// §2.4.1 — **the durable write inside the mutation's critical section**. The
    /// caller (`Store::append_journal`) holds the `journal` write lock and has
    /// staged nothing yet; this method derives the commit's `seq` **here**, in
    /// that critical section, and writes the snapshot those bytes describe,
    /// temp → `fsync` → `rename`. **On success only** does it install the entry
    /// and advance the epoch, so a failed write leaves `epoch()`/`journal_len()`
    /// and the artifact as they were (§2.4.2's state rule).
    ///
    /// **GATE-4 FIX PASS (finding 1 — the commit-ordering race).** The `seq`/head
    /// is read **after** the journal lock is held, and the snapshot is gathered
    /// while that same lock is held, so the journal entry, the in-memory state
    /// and the durable artifact are **one ordered event**: the head this commit
    /// records is the head its own snapshot carries, and no other commit can
    /// interleave between the read and the artifact write. Deriving `seq` before
    /// the lock (or gathering before it) is what let two commits race.
    ///
    /// **GATE-4 RE-CHECK FIX PASS (H-1).** The head is derived from the **journal
    /// this call holds** — its last entry's `seq` (or, for a journal empty because
    /// the whole window was trimmed, `retention_floor() + 1`) — never from the
    /// `epoch` atomic, which the *previous* commit publishes at the end of its own
    /// critical section. With the derivation and the publication both inside the
    /// journal lock, the seq and the head can no longer disagree, so two
    /// `locked: None` commits cannot both compute `head + 1` (the duplicate-`seq`
    /// artifact the contiguity check then refuses on the next boot).
    pub(super) fn durable_write(
        &self,
        journal: &mut Vec<JournalEntry>,
        kind: &'static str,
        base_revision: u64,
        scope: AppendScope,
        locked: Option<(usize, &super::StoreShard)>,
    ) -> Result<(), CommitFailure> {
        // §2.4.1 / H-1 — the head, derived from the journal held by this commit's
        // own critical section. `retention_floor() + 1` is the same value when the
        // retained window is empty (the floor is the head then).
        let seq = journal
            .last()
            .map_or_else(|| self.retention_floor() + 1, |e| e.seq + 1);
        let mut staged = journal.clone();
        staged.push(JournalEntry {
            seq,
            op: kind,
            base_revision,
            timestamp: iso_now(),
            wiki_id: scope.wiki_id,
            node_ids: scope.node_ids,
            edge_ids: scope.edge_ids,
        });
        // **GATE-4 RE-CHECK FIX PASS (H-4).** Every failure on this commit's write
        // path leaves the durable handle unavailable (§2.11's `"disabled"`), and
        // that is decided in **one** place: the `?`'s three separate arms (the
        // unrelated-shard `try_read` contention class of `gather_shards`, the
        // poisoned-sidecar arms inside the gather, an unserializable snapshot, a
        // vanished directory, the failed `write_atomic`) all return through here.
        let mut snapshot = match self.gather_snapshot(locked, &staged) {
            Ok(snapshot) => snapshot,
            Err(failure) => {
                self.durable_healthy.store(false, Ordering::Release);
                return Err(failure);
            }
        };
        // The corpus identity is this commit's own head — exactly what `epoch()`
        // reports once the commit lands.
        snapshot.artifact.corpus.epoch = seq;
        let mut buf = header(STORE_MAGIC);
        let bytes = match serde_json::to_vec(&snapshot.artifact) {
            Ok(b) => b,
            Err(e) => {
                // GATE-4 (finding 15): the commit did not land, so the durable
                // handle is not writable — §2.11's `"disabled"`.
                self.durable_healthy.store(false, Ordering::Release);
                return Err(CommitFailure::Io(format!(
                    "the store artifact does not serialize: {e}"
                )));
            }
        };
        buf.extend_from_slice(&bytes);
        let Some(dir) = self.durable_dir() else {
            self.durable_healthy.store(false, Ordering::Release);
            return Err(CommitFailure::Poisoned);
        };
        if let Err(e) = write_atomic(&store_file(&dir), &buf) {
            self.durable_healthy.store(false, Ordering::Release);
            return Err(e);
        }
        *journal = staged;
        self.durable_healthy.store(true, Ordering::Release);
        Ok(())
    }

    /// §2.15 clause 1a pin 2/3 — advance the retention floor, trim the retained
    /// window to `(floor, head]`, and persist the floor with the checkpoint it
    /// belongs to. Durable stores trim; an **in-memory** store never trims (§2.15
    /// clause 1a pin 1), so its `epoch() == journal_len()` always holds.
    ///
    /// Returns the effective floor. A failed durable write leaves the floor, the
    /// journal and the artifact as they were (the floor is a high-water mark that
    /// never moves backwards, §2.15 clause 1a pin 3).
    ///
    /// **D-D2 (§2.15.A A.2's "when it runs" bullet, MUST-FIX 1).** This remains the
    /// **test-only floor seam's** vehicle (A.3's O-9) and it adds **no second trim
    /// vehicle**: the trim's target-application body is lifted into
    /// [`Store::durable_floor_advance_no_lock`] so the **commit path** can apply a
    /// target under the journal write guard it already holds (re-taking the journal
    /// lock there is the deadlock class the clause forbids). This method takes its
    /// own journal lock and delegates to that body with no caller-held shard guard;
    /// on the **durable** instance the retained-journal tail of the body shortens
    /// the window, and the derived cache is persisted afterwards (the durable
    /// half's landed behaviour), while the **commit-path** trim writes the store
    /// artifact ONLY (A.2 (c)).
    ///
    /// **GATE-4 HOST-FIX PASS (H1) — this seam trims whenever the journal is over
    /// its window, not only when `input` raises the floor.** A failed commit-path
    /// trim (A.2 clause 4A) leaves one retained entry more than `head − floor`, and
    /// this seam is the floor writer that can be driven to a target the next
    /// commit's trim would itself target (`min(input, epoch())`): with the trim
    /// body taken only on a floor **move**, the stale entry at `seq == floor` would
    /// outlive the advance and falsify §2.15 clause 1a pin 2/3 (see
    /// [`Store::journal_over_window`]).
    pub(super) fn durable_floor_advance(&self, input: u64) -> u64 {
        let current = self.retention_floor();
        let target = current.max(input.min(self.epoch()));
        if self.durable_dir().is_none() {
            // In-memory: no trim, no artifact, no floor persistence (pin 1).
            self.retention_floor.store(target, Ordering::Release);
            return target;
        }
        let Ok(mut journal) = self.journal.write() else {
            self.durable_healthy.store(false, Ordering::Release);
            return current;
        };
        // **GATE-4 HOST-FIX PASS (H1) — the no-op branch is conditioned on the
        // WINDOW, not on `target == current` alone.** A **failed trim** leaves the
        // journal at `head + 1` retained entries for the floor it kept (A.2 clause
        // 4A's licensed state), and this seam is the one floor writer a test can
        // drive past the next commit's target (the clamp is `min(input, epoch())`);
        // with the early return taken on `target == current`, a target at or below
        // the current floor would leave that over-window tail in place, falsifying
        // §2.15 clause 1a pin 2's `journal_len() == head − floor` and pin 3's *"the
        // floor is the highest DISCARDED `seq`"*. A floor **raise** that lands on
        // `current` is still a no-op (§2.15.A A.3's O-9: monotone **toward** the
        // argument, no-op at or below it) — its journal is unchanged and no
        // artifact read/write decision moves.
        if target == current && !self.journal_over_window(journal.len(), current) {
            return current;
        }
        if self
            .durable_floor_advance_no_lock(&mut journal, target, None)
            .is_err()
        {
            return current;
        }
        drop(journal);
        let identity = self.provider_identity.read().ok().and_then(|i| i.clone());
        self.persist_derived_cache(self.epoch(), identity.as_ref());
        target
    }

    /// **D-D2 (§2.15.A A.2's journal-HOLDING variant, MUST-FIX 1)** — the trim's
    /// **target-application body**: discard every journal entry the newest
    /// committed checkpoint already covers (`seq <= target`), re-stamp the artifact
    /// with the advanced floor and the retained window, and write it atomically
    /// (`temp → fsync → rename`) — the **store artifact ONLY** (A.2 (c)): the
    /// derived-cache write is **not** on this path, because a trim never moves
    /// `epoch()` and so has nothing new to persist (§2.15 clause 1a pin 4, §2.12).
    ///
    /// **The shape is the contract's, the spelling the Implementer's (§3's naming
    /// discipline):** the **journal arrives as the argument** and this method
    /// **takes no lock at all** — a trim that re-acquired the journal lock is the
    /// deadlock class A.2 forbids. `locked` is the caller's **already-held** shard
    /// guard (the same term [`Store::durable_write`] takes), handed over so the
    /// checkpoint's corpus gather reads the mutation's own shard through the guard
    /// already held instead of reporting this very thread as a concurrent writer
    /// ([`gather_shards`]'s discipline). It is **not** a public API item, **not** a
    /// §3.1 row, **not** one of A.3's two seam classes, and **not** a second trim
    /// vehicle; `durable_floor_advance` remains the seam's vehicle and delegates
    /// here after it takes its own lock.
    ///
    /// On **any** failure the floor, the journal and the artifact are exactly as
    /// they were and the failure is returned as the same `CommitFailure` family the
    /// commit's own write returns — the **caller** owns the class decision (§2.15.A
    /// A.2 clause 4A: a failed **trim** after a successful commit reports the
    /// mutation as LANDED). The health cell follows the **failure's own class**
    /// (GATE-4 HOST-FIX PASS, H4): a failed **checkpoint write** marks the handle
    /// unavailable (§2.11's `"disabled"`, the clause-4A class), while a
    /// **snapshot-gather** failure — the only arm that writes nothing at all —
    /// leaves the cell as the commit's own successful write set it.
    ///
    /// **When the callers take this body (GATE-4 HOST-FIX PASS, H1):** whenever the
    /// journal is **over its window** (`journal.len() > epoch() − current_floor`),
    /// **or** the target raises the floor. Both call sites compute that same
    /// disjunction; this body itself applies exactly the target it is given and
    /// never derives one, so a caller that hands it a target at the current floor
    /// gets the window filter's own repair (entries `seq <= floor` discarded, the
    /// floor stamped unchanged — §2.15 clause 1a pin 2/3).
    pub(super) fn durable_floor_advance_no_lock(
        &self,
        journal: &mut Vec<JournalEntry>,
        target: u64,
        locked: Option<(usize, &super::StoreShard)>,
    ) -> Result<(), CommitFailure> {
        let Some(dir) = self.durable_dir() else {
            self.durable_healthy.store(false, Ordering::Release);
            return Err(CommitFailure::Poisoned);
        };
        // The retained window is exactly `(target, head]` (§2.15 clause 1a pin 2):
        // only entries the checkpoint already covers are discarded, the newest
        // committed entry (`seq == head`, `target <= head`) is always retained, and
        // no entry above the target is touched.
        let retained: Vec<JournalEntry> =
            journal.iter().filter(|e| e.seq > target).cloned().collect();
        // **GATE-4 HOST-FIX PASS (H4) — a `gather_snapshot` failure on the TRIM's
        // path does NOT clear the health cell.** The class this arm belongs to is
        // *the snapshot could not be gathered* (an unrelated shard held by another
        // writer — `gather_shards`' `try_read` contention class) and, on the trim's
        // path, it is the only failure that makes **no write at all**: the trim
        // wrote nothing, so the artifact on disk is still the one this commit's own
        // successful write left, exactly as durable and as readable as it was, and
        // no operator action follows from it. Marking the handle unavailable here
        // would render a **landed** mutation's `durability` as `"disabled"` for a
        // contention cause, while A.2 clause 4A's split — the authority for the
        // failed-trim instance's value, whose reader list is `{A.3's O-10, §3.4's
        // F-6, A.4 item 2, §5.4.A item 1}` — is about the **checkpoint write**. The
        // checkpoint-write failure arms below (the serialization arm, the injected
        // one-shot, `write_atomic`) keep their health write unchanged: those are the
        // clause-4A class and they are what `"disabled"` reports. The floor and the
        // journal are untouched here either way (this arm returns before both
        // stamps), so nothing observable moves but the health cell.
        let mut snapshot = self.gather_snapshot(locked, &retained)?;
        snapshot.artifact.corpus.retention_floor = target;
        // The head is the store's current `epoch()` — on the commit path the head
        // this commit just PUBLISHED (`publish_commit_head`), never a pre-commit
        // read (A.2 (a)).
        snapshot.artifact.corpus.epoch = self.epoch();
        let mut buf = header(STORE_MAGIC);
        let bytes = match serde_json::to_vec(&snapshot.artifact) {
            Ok(b) => b,
            Err(e) => {
                self.durable_healthy.store(false, Ordering::Release);
                return Err(CommitFailure::Io(format!(
                    "the store artifact does not serialize: {e}"
                )));
            }
        };
        buf.extend_from_slice(&bytes);
        // **A.3's O-10 (test-only, one-shot)** — the injected failure is consulted
        // here and ONLY here: the trim's checkpoint write, after the commit's own
        // write has already returned `Ok`. It is consumed by the attempt it fails
        // (arming it twice arms no second failure), it returns the real write
        // path's class (`CommitFailure::Io`), and it is never a panic and never a
        // skipped write. No commit-path write, no boot, no read path and no
        // in-memory path consults it (an in-memory store reaches no trim at all).
        if self.trim_write_fail.swap(false, Ordering::AcqRel) {
            self.durable_healthy.store(false, Ordering::Release);
            return Err(CommitFailure::Io(
                "the trim's checkpoint write failed".to_string(),
            ));
        }
        if let Err(e) = write_atomic(&store_file(&dir), &buf) {
            self.durable_healthy.store(false, Ordering::Release);
            return Err(e);
        }
        *journal = retained;
        // The floor advances only with the checkpoint that carries it (§2.15 clause
        // 1a pin 3): it is stamped here, on the success arm, never before the write.
        self.retention_floor.store(target, Ordering::Release);
        self.durable_healthy.store(true, Ordering::Release);
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// The durable constructor (§2.5) and the lib-visible load seam (§2.12)
// ---------------------------------------------------------------------------

/// §2.5/§3.1 — **the ONLY durable constructor**: resolve and validate the
/// configuration → recover-or-refuse → construct the store from the recovered
/// state → restore → determine the derived load outcome. One call, one store,
/// one reported outcome; the restore happens **internally** (no `restore_into`
/// seam, no partial construction).
pub fn open_store(config: &StoreConfig) -> Result<(Store, DerivedLoadOutcome), OpenError> {
    match config.store_mode() {
        StoreMode::InMemory => {
            let store = Store::new();
            Ok((store, DerivedLoadOutcome::Absent))
        }
        StoreMode::Durable { path } => {
            if let Some(reason) = blank_path_reason(&path.to_string_lossy()) {
                return Err(OpenError::ConfigInvalid(reason));
            }
            validate_store_dir(&path)?;
            // §2.3's temp/torn-tail rule: a stray temporary artifact is ignored
            // AND REMOVED, before the live artifacts are read.
            remove_stray_temps(&path);
            let store = match fs::read(store_file(&path)) {
                Ok(bytes) => {
                    let corpus = load_corpus(&bytes)?;
                    Store::from_corpus(corpus)?
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    let store = Store::new();
                    // §2.3's one permitted fail-open case: an absent path is
                    // first boot — a valid artifact with `epoch = 0`, an empty
                    // journal and no documents is written now.
                    let mut buf = header(STORE_MAGIC);
                    let artifact = StoreArtifact {
                        format_identifier: String::from_utf8_lossy(STORE_MAGIC).into_owned(),
                        corpus: Corpus::default(),
                    };
                    let bytes = serde_json::to_vec(&artifact).map_err(|e| {
                        OpenError::Io(format!("the fresh store artifact does not serialize: {e}"))
                    })?;
                    buf.extend_from_slice(&bytes);
                    write_atomic(&store_file(&path), &buf).map_err(|e| match e {
                        CommitFailure::Io(m) => OpenError::Io(m),
                        CommitFailure::Poisoned => {
                            OpenError::Io("the fresh store artifact write was poisoned".into())
                        }
                    })?;
                    store
                }
                Err(e) => return Err(OpenError::Io(e.to_string())),
            };
            // The handle's configured write path + the configured provider
            // identity (§2.12's (a)/(b): an input, never a probe).
            store.configure_durable(path.clone(), config.provider_identity().cloned());
            // **GATE-4 FIX PASS (finding 4)** — `open_store` **installs no
            // snapshot** (§2.12/§5.8(i)): the seam below is **pure-report** (it
            // returns the decision and installs nothing), so this call is a
            // *report*, not a second installer. The derived load-or-rebuild step's
            // own composition and its ONE `swap_snapshot` site are the boot's
            // (`compose_boot_indexes`).
            let outcome = load_derived_artifacts(&store, config)?;
            Ok((store, outcome))
        }
    }
}

/// The outcome of the §2.12 validate-and-load step, **before** it is reported (or
/// acted on): the persisted payload when every key term matched, the mismatch
/// class when one did not, and `Absent` when nothing can be validated at all.
enum ValidatedCache {
    /// M-3's `Absent` column: no identity is configured (nothing installable).
    Absent,
    /// A mismatch class fired (the class is reported, never installed).
    Mismatch(DerivedMismatch),
    /// Every key term matched: the payload is installable. **`U5-INSTALL-SEAM-EPOCH`
    /// M4** — the corpus epoch the M-2 term validated the artifact against is carried
    /// out of this call, so the caller's stamp and its verify-before-install compare
    /// against **that** value and never against a later re-read (§2.2(i)).
    Ready {
        vectors: super::VectorIndex,
        embedding_cache: Vec<(String, Vec<f32>)>,
        epoch: u64,
    },
}

/// §2.12's validate-and-load step: read the persisted derived artifact, compute
/// the three-term validation key against the restored store, and report what the
/// step found. **It installs nothing** (§3.1's pin: the seam does not call
/// `swap_snapshot`; the composition and the install are the boot's).
fn load_validated_cache(store: &Store, config: &StoreConfig) -> Result<ValidatedCache, OpenError> {
    let Some(identity) = config.provider_identity() else {
        // M-3's `Absent` column: no identity is configured, so no artifact can be
        // validated and nothing is installed (`vectors: None`).
        return Ok(ValidatedCache::Absent);
    };
    let Some(dir) = config.durable_path().map(|p| p.to_path_buf()) else {
        return Ok(ValidatedCache::Absent);
    };
    let bytes = match fs::read(derived_file(&dir)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // M-4 — no persisted artifact: a rebuild is the accepted one-time
            // cost of the first boot after the upgrade.
            return Ok(ValidatedCache::Mismatch(DerivedMismatch::M4));
        }
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            return Ok(ValidatedCache::Mismatch(DerivedMismatch::M5));
        }
        Err(_) => {
            // **RESIDUAL SRC PASS (item 1)** — M-6, and the ROLE decides it, never
            // the error kind (§2.12's M-5 row: *"the split is by artifact role, not
            // by corruption kind"*; §2.3/§6.3's P-TP-7 fold note: *"cache
            // corruption never fails a boot"*). An artifact **this process cannot
            // read at all** (e.g. `EACCES`/mode `000`) is an **I/O error reading
            // the cache** — M-6's own class — so it costs a **rebuild**: the boot
            // proceeds, the head is intact and no index is installed on this
            // report. Refusing here was the defect: it made an unreadable **cache**
            // fail closed exactly as only a corrupt **store artifact** may (§2.3).
            return Ok(ValidatedCache::Mismatch(DerivedMismatch::M6));
        }
    };
    // M-1: the artifact's own format identifier/version (the body is still
    // readable, so a header mismatch is the class, not corruption).
    let (version, body) = match parse_header(DERIVED_MAGIC, &bytes) {
        Ok(v) => v,
        Err(OpenError::FormatMismatch { .. }) => {
            return Ok(ValidatedCache::Mismatch(DerivedMismatch::M1))
        }
        Err(OpenError::Corrupt(_)) => return Ok(ValidatedCache::Mismatch(DerivedMismatch::M5)),
        Err(e) => return Err(e),
    };
    let artifact: DerivedArtifact = match serde_json::from_slice(body) {
        Ok(a) => a,
        Err(_) => return Ok(ValidatedCache::Mismatch(DerivedMismatch::M5)),
    };
    if artifact.format_identifier != String::from_utf8_lossy(DERIVED_MAGIC)
        || artifact.format_version != version
    {
        return Ok(ValidatedCache::Mismatch(DerivedMismatch::M1));
    }
    // M-2: the corpus identity. The term is the store's `epoch()`, never
    // `journal_len()` (§2.15 clause 1a pin 4). **`U5-INSTALL-SEAM-EPOCH` M4** — the
    // read is bound here and the comparison below uses the binding, so the value the
    // M-2 term validated against is the value carried out in `Ready` (a second read
    // is the wrong implementation, §2.2(i)).
    let epoch = store.epoch();
    if artifact.corpus_epoch != epoch {
        return Ok(ValidatedCache::Mismatch(DerivedMismatch::M2));
    }
    // M-3: the configured provider/model identity.
    if artifact.provider_kind != identity.kind || artifact.provider_model != identity.model {
        return Ok(ValidatedCache::Mismatch(DerivedMismatch::M3));
    }
    // The key matches: the persisted cache is installable. Every term of §2.12's
    // key has matched, so a load that cannot run is M-6 (rebuild where one can
    // run, `Absent` where it cannot — no provider is wired on this path).
    let Some(vectors) = artifact.vectors else {
        return Ok(ValidatedCache::Mismatch(DerivedMismatch::M6));
    };
    let mut entries: HashMap<(DocumentId, NodeId, super::FieldType), Vec<f32>> = HashMap::new();
    for record in vectors {
        // §2.12's M-5 row: a structurally incoherent artifact is a mismatch, never
        // a partial install — an unknown field token invalidates the whole cache.
        let Some((key, vector)) = record.into_terms() else {
            return Ok(ValidatedCache::Mismatch(DerivedMismatch::M5));
        };
        entries.insert(key, vector);
    }
    Ok(ValidatedCache::Ready {
        vectors: super::VectorIndex { entries },
        embedding_cache: artifact.embedding_cache,
        epoch,
    })
}

/// §3.1/§5.8(i) — **the lib-visible load seam**: run the boot's load step
/// in-process and return the trichotomy.
///
/// Three pins (§3.1): it does **not** install a snapshot (the boot's one
/// `swap_snapshot` site is untouched); it takes the provider identity from
/// `config` and never probes; and the class→outcome mapping is §2.12's own table
/// with the fail-closed/store-side boundary preserved — a cache mismatch is never
/// an `Err` (M-5's role split).
///
/// **GATE-4 FIX PASS (finding 4).** The seam is **pure-report**: it returns the
/// decision and nothing else. It previously also installed a snapshot (through
/// `install_validated_cache` → `swap_snapshot`), which contradicted §2.12/§3.1's
/// *"`open_store` does not install a snapshot"* and §3.1's *"it does NOT call
/// `swap_snapshot`"*. Installation now happens at exactly one site — the boot's
/// own composition step ([`compose_boot_indexes`]).
///
/// ***(RESIDUAL SRC PASS (item 3), 2026-09-22 — the pre-fix text read *"and
/// `open_store` no longer calls this seam at all"*, which this tree contradicts;
/// the landed shape is stated here.)*** `open_store` **does** call this seam —
/// once, at its own report step (the `load_derived_artifacts` call inside
/// `open_store`) — and that call is the *pure-report* one §2.12/§5.8(i) pins: it
/// produces the outcome `open_store` returns as its second result term and
/// installs nothing. There is no second installer anywhere on this path.
pub fn load_derived_artifacts(
    store: &Store,
    config: &StoreConfig,
) -> Result<DerivedLoadOutcome, OpenError> {
    Ok(match load_validated_cache(store, config)? {
        ValidatedCache::Absent => DerivedLoadOutcome::Absent,
        ValidatedCache::Mismatch(class) => DerivedLoadOutcome::Rebuilt { class },
        ValidatedCache::Ready { .. } => DerivedLoadOutcome::Loaded,
    })
}

/// **GATE-4 FIX PASS (findings 2/3/4)** — §2.5's boot step *"validate-and-load-or-
/// rebuild the derived artifacts → compose the snapshot"*, as one callable step:
///
/// 1. run §2.12's load step (the same validate-or-mismatch decision
///    [`load_derived_artifacts`] reports) **without installing anything**;
/// 2. on a full key match, **install** the persisted payload (the validated cache)
///    and return its vectors — **no** `build_boot_vector_index` call is made, so a
///    validated-load boot does not re-embed the corpus;
/// 3. on any mismatch, **rebuild** — `build_boot_vector_index` is the fallback,
///    exactly as §2.5 pins — install the freshly built index in the store's own
///    derived snapshot and return its vectors;
/// 4. a build failure propagates to the caller (the boot's own `Err` branch, whose
///    diagnostic and degradation are unchanged), and **no index is installed**.
///
/// The composition of the boot's own `DerivedIndexes` (with the `store.epoch()`
/// term U6's `P-IM-18` pins) and the **one** `swap_snapshot` call stay the boot's
/// (§2.5's single-site pin): this step makes the derived state
/// *installable-and-persistable* (§2.12's cache writer reads the store's own
/// derived state), while the value the boot installs remains bound to this call's
/// result. Returned as `Result<Option<VectorIndex>, StoreError>` so it is total in
/// the same **four** values the seam can produce (**`U5-INSTALL-SEAM-EPOCH` M5** —
/// the fourth cause is this unit's discard): `Ok(None)` ⇒ no provider ⇒ nothing to
/// install; `Ok(Some(vi))` ⇒ the composed index (loaded or rebuilt);
/// `Err(EmbeddingUnavailable)` ⇒ a `Reachable` provider whose rebuild failed; and
/// `Ok(None)` ⇒ **the store moved and the index was discarded** — the verify-before-
/// install found `store.epoch() != derived_epoch`, so nothing was installed and the
/// store's snapshot is untouched (§2.2(iii)/(iv)). **The `Ok(None)` *value* is shared
/// with the no-provider cause; only the fourth cause is new** (§2.3). The discard is
/// **silent**: no diagnostic, no `Err`, no state change (§2.2(iii)).
pub async fn compose_boot_indexes(
    store: &Store,
    provider: Option<&Arc<dyn super::EmbeddingProvider>>,
) -> Result<Option<super::VectorIndex>, StoreError> {
    let config = match store.provider_identity() {
        Some(identity) => StoreConfig::durable(store.durable_dir().unwrap_or_default())
            .with_provider_identity(&identity.kind, &identity.model),
        None => StoreConfig::in_memory(),
    };
    // The load branch's own capture is **the M-2 read itself**, carried out of
    // `load_validated_cache` in the private `Ready` (§2.2(i)) — never a second read.
    if let Ok(ValidatedCache::Ready {
        vectors,
        embedding_cache,
        epoch,
    }) = load_validated_cache(store, &config)
    {
        // §2.2(iii) — VERIFY BEFORE THE INSTALL: the loaded index is installable only
        // while the store still sits on the epoch M-2 validated its `corpus_epoch`
        // against. On a mismatch the discarded load is **not installed at all**, so
        // the store's snapshot (and its `Arc` identity) is untouched (§2.2(iv)).
        if store.epoch() != epoch {
            return Ok(None);
        }
        // §2.8's epoch re-stamp: the loaded snapshot's `epoch` is the derived epoch
        // M-2 validated against, so U6's freshness predicate holds on the loaded path
        // exactly as it does on the rebuilt one.
        store.install_validated_cache(vectors.clone(), embedding_cache, epoch);
        return Ok(Some(vectors));
    }
    // The mismatch path — and §2.12's M-6 row (the cache bytes could not be read
    // at all, so the load itself failed): REBUILD is the fallback, derived from the
    // corpus the capture immediately below identifies (§2.2(i)).
    // §2.2(i) — the rebuild branch's CAPTURE: the epoch of the corpus this rebuild
    // derives its index from, read **immediately before** `build_boot_vector_index`
    // — the landed order is capture → build → re-read → mismatch `Ok(None)` (before
    // the install call) → install (§2.2(iii)). It is this branch's OWN capture,
    // never the load branch's: that branch's verify compares against the M-2 epoch
    // it carries out of `load_validated_cache` in `Ready`, so the load path can
    // never borrow this read (§2.2(i), §5.1 limb 3(b)'s per-branch pairing).
    let derived_epoch = store.epoch();
    let built = build_boot_vector_index(store, provider).await?;
    if let Some(vectors) = built.as_ref() {
        // §2.2(iii) — VERIFY BEFORE THE INSTALL: the walk is non-atomic, so a commit
        // that landed inside it is not in this index. The arm returns `Ok(None)`
        // **without reaching the install call below** — no install, no
        // `swap_snapshot`, no cache load — leaving the store's snapshot untouched
        // (§2.2(iv)).
        if store.epoch() != derived_epoch {
            return Ok(None);
        }
        // The rebuilt index is installed into the store's derived snapshot (the
        // §2.12 cache's second consumer), so the boot's own persist step can write
        // it: a cache that is built but never installable is never persisted, and
        // the next boot could only ever rebuild again (§2.8's fold). The stamp is the
        // **pre-walk** epoch (§2.2(ii)).
        let embedding_cache = store
            .embedding_cache
            .read()
            .map(|c| c.entries())
            .unwrap_or_default();
        store.install_validated_cache(vectors.clone(), embedding_cache, derived_epoch);
    }
    Ok(built)
}

/// `U5-INDEX-AVAILABILITY` M1 — **the operator-triggered re-derivation**: the
/// runtime repair's entry point, defined beside [`compose_boot_indexes`] and
/// re-exported at the crate root.
///
/// It runs the closed unit's order **itself**, and it **builds directly**:
///
/// 1. **capture** — `let derived_epoch = store.epoch();`, a `let`-binding taken
///    **immediately before** the build call (the entry point's OWN capture, never
///    a fresh re-read wearing the persisted claim's clothes);
/// 2. **build** — [`build_boot_vector_index`] (the same build the seam's rebuild
///    branch calls, byte-unchanged), with the store's **wired** provider read once
///    ([`Store::embedding_provider`]) and **no** configuration reconstruction and
///    **no** cache read;
/// 3. **verify before the install** — a re-read of `store.epoch()` compared against
///    that capture; on a move, `Ok(false)` with nothing installed, nothing
///    persisted and **no diagnostic** (the discard is silent);
/// 4. **install** — through the private [`Store::install_validated_cache`], the
///    file's ONLY `swap_snapshot` site (this call is the one piece the entry
///    point takes from the seam; the seam itself is **not** called, so its load
///    branch is unreachable from here);
/// 5. **persist — only after the install and only while the store still sits at the
///    captured epoch** — through the **payload-taking** crate-private writer
///    [`Store::persist_derived_cache_payload`], whose epoch argument is the SAME
///    identifier step 3 compared against and whose payload comes from ONE
///    post-install read-and-test of the snapshot (the pair-binding condition).
///    `persist_derived_cache` — the snapshot-reading sibling — is never called
///    here.
///
/// # Returned outcome
///
/// * `Ok(true)` — the index is installed **and** the store still sat at the epoch
///   it was derived from at the pair-binding read;
/// * `Ok(false)` — **nothing was installed**: the no-provider cause and the
///   raced-and-discarded cause share this value (`Ok(false)` alone is therefore
///   never a success claim — the honest observable is the flag plus the refusing
///   leg plus the refusal class);
/// * `Err(StoreError::EmbeddingUnavailable)` — a wired provider whose rebuild
///   failed; nothing partial is published and no state changes.
///
/// **A call on an already-fresh index is a FULL REBUILD, not a no-op** — there is
/// no "already fresh ⇒ skip" arm and no freshness short-circuit here.
pub async fn rebuild_vector_index(store: &Store) -> Result<bool, StoreError> {
    let provider = store.embedding_provider();
    // (1) THE ENTRY POINT'S OWN CAPTURE — a `let`, before the build call.
    let derived_epoch = store.epoch();
    // (2) BUILD DIRECTLY (no config reconstruction, no cache read, no seam).
    let built = build_boot_vector_index(store, provider.as_ref()).await?;
    let Some(vectors) = built else {
        // No provider wired: nothing is installed and nothing may be persisted.
        return Ok(false);
    };
    // (3) RE-READ AND VERIFY — no install on a move; the discard is silent.
    if store.epoch() != derived_epoch {
        return Ok(false);
    }
    // (4) THE ONE DELEGATED STEP: the install, through the private site. It is handed
    // the cache clone read here (the install's own read, NOT a pre-install one taken
    // before the snapshot's post-install pair-binding read below), and the persist
    // receives the IDENTICAL clone — ONE cache read binds both terms, so the value
    // installed and the value persisted cannot diverge (§2.2(b)(1)(iii)). The
    // `let snap = store.snapshot();` in (5) stays AFTER the install: bound before it,
    // the snapshot carries `vectors: None`/`epoch: 0` and the persist is silently
    // skipped (measured; `P-SM-15` clause (c) reddens).
    let embedding_cache = store
        .embedding_cache
        .read()
        .map(|c| c.entries())
        .unwrap_or_default();
    store.install_validated_cache(vectors, embedding_cache.clone(), derived_epoch);
    // (5) PERSIST — after the install, under the CAPTURED epoch, skipped when the
    // store has moved. `snap` is step 4/5's POST-INSTALL pair-binding read: it is
    // bound AFTER the install (a pre-install `snap` binds `vectors: None` and
    // silently skips the persist — `P-SM-15` (c) measures exactly that), and the
    // `embedding_cache` handed to the writer below is the same single read the
    // install was handed. The epoch argument is the captured identifier, never the
    // value just read.
    let snap = store.snapshot();
    if store.epoch() == derived_epoch {
        if let Some(vectors) = snap.vectors.clone() {
            let identity = store.provider_identity();
            store.persist_derived_cache_payload(
                derived_epoch,
                identity.as_ref(),
                Some(vectors),
                embedding_cache,
            );
        }
    }
    Ok(true)
}

/// Load the authoritative artifact's bytes into a `Corpus` (§2.3's fail-closed
/// policy, plus the internal-consistency checks of F-5 and §2.15 clause 1a).
fn load_corpus(bytes: &[u8]) -> Result<Corpus, OpenError> {
    let (_version, body) = parse_header(STORE_MAGIC, bytes)?;
    let artifact: StoreArtifact = serde_json::from_slice(body)
        .map_err(|e| OpenError::Corrupt(format!("the store artifact does not parse: {e}")))?;
    if artifact.format_identifier != String::from_utf8_lossy(STORE_MAGIC) {
        return Err(OpenError::Corrupt(
            "the store artifact's format identifier does not match its header".to_string(),
        ));
    }
    let corpus = artifact.corpus;
    // §2.3 — `epoch` is the journal's highest `seq`. On an **untrimmed** store
    // (`floor == 0`) the two agree exactly; on a trimmed one the discarded
    // entries are gone by definition, so the head is only bounded below. The
    // check is `epoch` vs `max(seq)`, **never** `epoch` vs `journal_len()`.
    let max_seq = corpus.journal.iter().map(|e| e.seq).max().unwrap_or(0);
    if corpus.retention_floor == 0 && corpus.epoch != max_seq {
        return Err(OpenError::Corrupt(format!(
            "the store artifact's epoch {} does not equal its journal's highest seq {max_seq}",
            corpus.epoch
        )));
    }
    if corpus.epoch < max_seq {
        return Err(OpenError::Corrupt(format!(
            "the store artifact's epoch {} is below its journal's highest seq {max_seq}",
            corpus.epoch
        )));
    }
    if corpus.retention_floor > corpus.epoch {
        return Err(OpenError::Corrupt(format!(
            "the store artifact's retention floor {} is above its head {}",
            corpus.retention_floor, corpus.epoch
        )));
    }
    // §2.15 clause 1a pin 2 — the retained entries are exactly the contiguous
    // window `(floor, head]`, so a torn/partial journal is corruption (F-5).
    let mut seqs: Vec<u64> = corpus.journal.iter().map(|e| e.seq).collect();
    seqs.sort_unstable();
    for pair in seqs.windows(2) {
        if pair[1] != pair[0] + 1 {
            return Err(OpenError::Corrupt(format!(
                "the retained journal is not contiguous: {} then {}",
                pair[0], pair[1]
            )));
        }
    }
    if let Some(first) = seqs.first() {
        if *first != corpus.retention_floor + 1 {
            return Err(OpenError::Corrupt(format!(
                "the retained journal starts at {} but the floor is {}",
                first, corpus.retention_floor
            )));
        }
    } else if corpus.retention_floor != 0 && corpus.retention_floor != corpus.epoch {
        return Err(OpenError::Corrupt(
            "a trimmed store with no retained entries must have floor == head".to_string(),
        ));
    }
    Ok(corpus)
}

impl Store {
    /// §2.5's constructor discipline — construct the handle **from the recovered
    /// state**, reading it into the private fields at construction time.
    fn from_corpus(corpus: Corpus) -> Result<Store, OpenError> {
        let store = Store::new();
        // §2.7 — the counter is restored from the **maximum of** the persisted
        // allocation counter and the highest numeric id among the restored
        // documents and wikis (the persisted half protects a burned number), so
        // it is bound strictly above every id the restored store holds.
        let mut highest_restored = 0u64;
        for docs in &corpus.shards {
            for doc in docs {
                highest_restored = highest_restored.max(id_number(&doc.document_id.0).unwrap_or(0));
            }
        }
        for wiki in &corpus.wikis {
            highest_restored = highest_restored.max(id_number(&wiki.wiki_id.0).unwrap_or(0));
        }
        store.next_id.store(
            corpus.next_id.max(highest_restored.saturating_add(1)),
            Ordering::Release,
        );
        // The authoritative shards (re-sharded by `shard_for`, the runtime
        // partition being a storage detail, not part of the corpus).
        for docs in corpus.shards {
            for doc in docs {
                let id = doc.document_id.clone();
                let shard = store.shard_for(&id);
                let mut guard = shard
                    .write()
                    .map_err(|_| OpenError::Corrupt("a store shard lock was poisoned".into()))?;
                guard.docs.insert(id, std::sync::Arc::new(doc));
            }
        }
        {
            let mut wikis = store
                .wikis
                .write()
                .map_err(|_| OpenError::Corrupt("the wiki lock was poisoned".into()))?;
            for w in corpus.wikis {
                wikis.insert(w.wiki_id.clone(), w);
            }
        }
        {
            let mut communities = store
                .communities
                .write()
                .map_err(|_| OpenError::Corrupt("the community lock was poisoned".into()))?;
            for c in corpus.communities {
                communities.insert(c.community_id.clone(), c);
            }
        }
        {
            let mut states = store
                .community_states
                .write()
                .map_err(|_| OpenError::Corrupt("the community-state lock was poisoned".into()))?;
            for (id, state) in corpus.community_states {
                states.insert(id, state);
            }
        }
        {
            let mut facts = store
                .fact_store
                .write()
                .map_err(|_| OpenError::Corrupt("the fact lock was poisoned".into()))?;
            for (wiki, list) in corpus.facts {
                let table = facts.entry(wiki).or_default();
                for f in list {
                    table.insert(f.fact_key.clone(), f);
                }
            }
        }
        {
            let mut anns = store
                .state_annotations
                .write()
                .map_err(|_| OpenError::Corrupt("the annotation lock was poisoned".into()))?;
            for (doc, seqs) in corpus.state_annotations {
                anns.insert(doc, seqs.into_iter().collect::<HashSet<u64>>());
            }
        }
        {
            let mut resolved = store
                .entity_resolution
                .write()
                .map_err(|_| OpenError::Corrupt("the resolution lock was poisoned".into()))?;
            for (k, v) in corpus.entity_resolution {
                resolved.insert(k, v);
            }
        }
        // **A1 (§5.1 item 2)** — the second sidecar's restore loop, the exact shape
        // of the `entity_resolution` loop directly above: the persisted
        // list-of-records decodes straight back into the live map, so the corpus
        // term is never a second source of truth (§4.2.7.2).
        {
            let mut recorded = store
                .entity_authorship
                .write()
                .map_err(|_| OpenError::Corrupt("the authorship lock was poisoned".into()))?;
            for (k, v) in corpus.entity_authorship {
                recorded.insert(k, v);
            }
        }
        // The `known_nodes` sidecar is a fold of the restored graphs (its only
        // writer is `remember_nodes`), so it is re-derived here exactly as the
        // mutation paths would have left it — never a second source of truth.
        {
            let mut known: HashMap<DocumentId, HashSet<NodeId>> = HashMap::new();
            for shard in store.shards.iter() {
                let guard = shard
                    .read()
                    .map_err(|_| OpenError::Corrupt("a store shard lock was poisoned".into()))?;
                for (id, doc) in guard.docs.iter() {
                    let entry = known.entry(id.clone()).or_default();
                    for n in &doc.graph.nodes {
                        entry.insert(n.node_id.clone());
                    }
                }
            }
            if let Ok(mut live) = store.known_nodes.write() {
                *live = known;
            }
        }
        // §2.1's residue clause: the `triple_store` provenance cache is NOT
        // persisted — it is reconciled to the restored graph (the same rule
        // `open` applies), so a stale record can never resurface.
        for shard in store.shards.iter() {
            let graphs: Vec<super::Graph> = match shard.read() {
                Ok(guard) => guard.docs.values().map(|d| d.graph.clone()).collect(),
                Err(_) => continue,
            };
            for graph in graphs {
                store.reconcile_triple_store(&graph);
            }
        }
        // §2.3/§2.15 clause 1a pin 3 — the restored epoch and the **persisted**
        // floor (never recomputed from the trimmed journal).
        //
        // **D-D2 (§2.15 clause 1a pin 2's in-force recovery-time filter, §2.15.A
        // A.2 (b) for the bound term)** — `open` **KEEPS only** the restored entries
        // with `seq > floor`, and the floor is **RE-DERIVED** as
        // `max(restored_floor, head − DURABLE_JOURNAL_RETENTION_MAX_ENTRIES)`, so
        // `journal_len() == head − floor` and the bound hold after ANY rewind — e.g.
        // after a **failed trim** left the artifact with a window over the bound
        // (§2.15.A clause 4A). The direction is pinned: a **raise** is conformant,
        // a **lowering** is forbidden (pin 3) — and `max` is the whole rule. This is
        // **filtering, never compaction**: `open` is recover, never trim (§2.5/A.2
        // (ii)); it writes nothing.
        let head = corpus.epoch;
        let floor = corpus
            .retention_floor
            .max(head.saturating_sub(DURABLE_JOURNAL_RETENTION_MAX_ENTRIES));
        store.epoch.store(head, Ordering::Release);
        store.retention_floor.store(floor, Ordering::Release);
        {
            let mut journal = store
                .journal
                .write()
                .map_err(|_| OpenError::Corrupt("the journal lock was poisoned".into()))?;
            for record in corpus.journal {
                if record.seq <= floor {
                    // Out of the retained window `(floor, head]`: discarded by the
                    // filter, exactly as a trim would have discarded it.
                    continue;
                }
                journal.push(journal_entry(record)?);
            }
        }
        Ok(store)
    }

    /// Bind the configured write path + provider identity on a freshly opened
    /// durable handle (the constructor's own configuration step).
    fn configure_durable(&self, path: PathBuf, identity: Option<ProviderIdentity>) {
        if let Ok(mut slot) = self.durable_path.write() {
            // Interned once per open: the configured path is an input and never
            // changes for this handle, so `durable_write_path()` can hand back
            // the `&Path` the contract pins.
            *slot = Some(&*Box::leak(path.into_boxed_path()));
        }
        if let Ok(mut slot) = self.provider_identity.write() {
            *slot = identity;
        }
        self.durable_healthy.store(true, Ordering::Release);
    }

    /// §2.12's validated-load install: every key term matched, so the persisted
    /// cache is installed as the store's derived snapshot — stamped with the
    /// **derived epoch** the caller passes in (§2.8's re-stamp, and
    /// **`U5-INSTALL-SEAM-EPOCH` M1**: the stamp is **never** a fresh `self.epoch()`
    /// read taken after the build it installs — that read was the defect's own
    /// spelling, and it made an index derived from an older corpus read **fresh**).
    /// The caller has already verified that `store.epoch()` still equals
    /// `derived_epoch` (§2.2(iii)), so the installed snapshot is honest at every
    /// instant.
    fn install_validated_cache(
        &self,
        vectors: super::VectorIndex,
        embedding_cache: Vec<(String, Vec<f32>)>,
        derived_epoch: u64,
    ) {
        let mut snapshot = (*self.snapshot()).clone();
        snapshot.vectors = Some(vectors);
        snapshot.epoch = derived_epoch;
        self.swap_snapshot(snapshot);
        if let Ok(cache) = self.embedding_cache.write() {
            cache.load_entries(embedding_cache);
        }
    }
}
