//! Phase 1 (D-4): the **document-shaped adapter** over the spike engine.
//!
//! Slice 1: wikis, documents (metadata, revision, state), content/reference
//! nodes, edges (with the reference-state derivation), the publish gate and the
//! consistency report — returning the **landed** `gnosis` types so a parity test
//! compares the two stores field by field.
//!
//! Not here yet (phase 2): facts/citations, communities, entity resolution,
//! authorship, triples, `resolve_references`, the wire layer, durability modes.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::ontology::{
    annotation_label, constraint_name, is_reserved_property_name, is_reserved_type_name,
    legacy_constraint_name, normalize_property_value, parse_scoped_annotation_label,
    validate_property_name, wiki_annotation_label, wiki_compile_constraint_cypher,
    wiki_constraint_content_hash, wiki_constraint_name, wiki_property_content_hash, wiki_term,
    wiki_type_content_hash, OntologyConstraintDeclaration, OntologyConstraintDrop,
    OntologyConstraintDropOutcome, OntologyConstraintKind, OntologyConstraintRename,
    OntologyEntity, OntologyIdentity, OntologyInstance, OntologyIntegrityReport,
    OntologyMigrationKind, OntologyMigrationRecord, OntologyMigrationRemovals,
    OntologyMigrationRename, OntologyMigrationWikiScope, OntologyOrphan,
    OntologyPropertyDeclaration, OntologyStatus, OntologyTypeDeclaration, OntologyValueType,
    OntologyVersionEntry, OntologyWikiForkRecord, OntologyWikiScopeHashes, OntologyWikiScopeLabels,
    OntologyWikiSummary, OntologyWikiTermRecord, REGISTRY_CONSTRAINTS_FIELD, REGISTRY_META_NAME,
    REGISTRY_MIGRATIONS_FIELD, REGISTRY_PROPERTIES_FIELD, REGISTRY_SCHEMA_VERSION_CURRENT,
    REGISTRY_SCHEMA_VERSION_LEGACY, REGISTRY_SCHEMA_VERSION_MIGRATED, REGISTRY_TYPES_FIELD,
    REGISTRY_VERSIONS_FIELD, REGISTRY_WIKI_META_NAME,
};
use crate::{
    Alias, Attestation, AttestationCoordinate, Authority, Authorship, AuthorshipSource, BlockedBy,
    CandidateFact, Community, CommunityContext, CommunityId, CommunityState,
    ConsistencyReferenceReport, DeclareCommunityOptions, DocState, Document, DocumentId,
    DocumentList, DocumentSummary, Edge, EdgeIdRef, EdgeKind, EmbeddingProvider, EngineState,
    EngineStatus, EngineSubsystems, EntityPair, Fact, FactList, GetTriplesFilter, Graph,
    GraphTraceStep, HybridTrace, ListDocumentsFilter, ListFactsFilter, MergeFactsOptions, Node,
    NodeId, NodeKind, ProfileSummary, ProposalOutcome, QueryAuditEntry, QueryAuditFilters,
    QueryMode, QueryTriplesOptions, RagChunk, RagQueryOptions, RagResult, RagResultItem, RagStream,
    RagTrace, ReferenceState, Rejection, ResolutionResult, ResolveEntitiesOptions, ResolveOptions,
    ResolvedFact, Source, StoreError, TraceDescriptor, Triple, TripleDirection, TriplePattern,
    UpdateFactRequest, Wiki, WikiId,
};
use relate::Value;

/// **C-1 test seam** — milliseconds added to a fork's measured `tookMs` in this
/// process, so the `> FORK_WALL_CLOCK_CEILING` warning path (and its non-refusal)
/// is reachable without a 5 s sleep. Production never sets it; it can only add
/// to the *recorded* value, never change the fork's outcome.
static FORK_SLOW_FOR_TEST_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
use time::OffsetDateTime;

use crate::relate::incomplete::{self, IncompletePage, IncompleteQuery};
use crate::relate::settings::{
    settings_content_hash, validate_new_setting, validate_setting_key, NewSetting, SettingsCounts,
    SettingsIntegrity, SettingsPage, SettingsWriteOutcome, WikiSetting, WikiSettingView,
    SETTINGS_MAX_LIVE,
};
use crate::relate::should::{
    rule_content_hash, validate_new_rule, validate_new_waiver, validate_rule_key,
    waiver_content_hash, Integrity, NewRule, NewWaiver, RetireStamp, RuleArm, RuleCounts, RulePage,
    RuleSubject, RuleView, ShouldRegistry, ShouldRule, ShouldWaiver, ShouldWriteOutcome,
    WaiverCounts, WaiverPage, WaiverView, SHOULD_BUILTIN_NODE_TOKENS, SHOULD_MAX_LIVE_RULES,
    SHOULD_SEVERITY,
};
use crate::relate::{rrf, RelateEngine, SpikeError, SpikeResult};

use crate::relate::export::{
    ExportCounts, ExportItem, ExportOntology, ExportPage, ExportQuery, EXPORT_FORMAT,
    EXPORT_FORMAT_VERSION, EXPORT_SNAPSHOT_ATTEMPTS,
};
use crate::relate::import::{
    counter_suffix, ImportDerived, ImportDropped, ImportProvenance, ImportRefusal, ImportReport,
    ImportRequest, ImportSkipped, ImportSource, ImportedRecord, ImportedWiki,
};

/// The serde JSON value the store's record columns carry (`params`,
/// `properties`).
use serde_json::Value as JsonValue;

/// The one `:Doc` scan's two products (`ONTOLOGY-SHOULD-HAVE` U2's L-3 merge):
/// `documentId → tags` and the set-valued `factKey → bound documentIds`.
type DocScan = (
    HashMap<String, Vec<String>>,
    HashMap<String, BTreeSet<String>>,
);

type GraphQueryOutcome = (
    Vec<RagResultItem>,
    Vec<GraphTraceStep>,
    Vec<(DocumentId, NodeId)>,
    Option<Vec<BlockedBy>>,
);

/// A per-query read snapshot of the graph leg's inputs, loaded once (two scans)
/// instead of re-querying each reference node on every hop. The graph walk is a
/// pure function of this view, so building it once per `ragQuery` (and reusing it
/// across every multi-query variant / hybrid leg) removes the per-leg-per-variant
/// O(roots × hops) scan the determinism fixture exposed.
struct GraphSnapshot {
    nodes: HashMap<(String, String), SnapshotNode>,
    edges: HashMap<(String, String), Vec<SnapshotEdge>>,
}

struct SnapshotNode {
    kind: NodeKind,
    value: Option<String>,
    target: Option<(DocumentId, NodeId)>,
}

struct SnapshotEdge {
    target: (DocumentId, NodeId),
    kind: EdgeKind,
    state: Option<ReferenceState>,
}

/// A `RagStore`-shaped facade over [`RelateEngine`].
pub struct RelateStore {
    engine: RelateEngine,
    durable: bool,
    /// Per-document revisions produced by `set_reference_state` (state
    /// annotations), so a concurrent `update_document` with a base that differs
    /// only by annotations reconciles instead of conflicting.
    annotations: std::sync::Mutex<HashMap<String, HashSet<u64>>>,
    /// The number of `:Change` rows to retain (0 = unbounded).
    change_retention: std::sync::atomic::AtomicU64,
    /// The highest change sequence discarded by retention (the floor).
    change_floor: std::sync::atomic::AtomicU64,
    /// The latest recorded change sequence (the landed `epoch()` analogue): a
    /// cheap wake check for an open subscription, never a substitute for the
    /// tail read that advances its cursor.
    change_epoch: std::sync::atomic::AtomicU64,
    /// U2b (C-3): serializes change-aware mutations so the predicted commit
    /// sequence stamped into the `:Change` row is the transaction's own
    /// bookmark (the served path is one writer).
    change_lock: std::sync::Mutex<()>,
    /// A per-store unique id for a change row, so a post-commit mismatch can
    /// repair **the** row it wrote (never another writer's).
    change_uid: std::sync::atomic::AtomicU64,
    /// One-shot test seam: fail the next explicit commit with relate's
    /// `Error::Storage`, so the fenced-handle / 503 path is reachable
    /// deterministically without a filesystem race.
    fail_next_commit: std::sync::atomic::AtomicBool,
    /// **M4 (B2)** — one-shot test seam: make the next citation-wiki lookup
    /// return an **empty map** (the degraded "projection input absent" shape),
    /// so a committed mutation's response can be proven to carry its token even
    /// when the citation wikis cannot be resolved.
    force_empty_citation_wikis: std::sync::atomic::AtomicBool,
    /// **M4 (C4b)** — one-shot seam: fail the `n`th **lexical** post-commit
    /// effect (1-based; `0` is disabled). The graph transaction has already
    /// committed, so the refusal exercises the `applied:true` path and its op
    /// attribution without changing production semantics.
    lexical_fail_at: std::sync::atomic::AtomicUsize,
    /// **`WIKI-EXPORT` E1b (H-3)** — the retry seam: the next `n` export
    /// **attempts** (`0` disables) have their **second** watermark read answered
    /// one higher than the first, so "the store moved under this page" (WX-3/WX-7)
    /// is reachable deterministically instead of by racing a writer. Production
    /// never sets it.
    export_window_move_attempts: std::sync::atomic::AtomicU32,
    /// **`WIKI-EXPORT` OW-S2b (AR2-01)** — the second-token seam: the next `n`
    /// export attempts (`0` disables) have their **second** ontology-version read
    /// answered one higher than the first, standing where an annotation write
    /// would commit after the instance content was read. The page must retry
    /// (bounded by [`EXPORT_SNAPSHOT_ATTEMPTS`]), never pair the stale `items`
    /// with the new token. The bump is a *reading*, not a commit; production
    /// never sets it.
    export_ontology_move_attempts: std::sync::atomic::AtomicU32,
    /// **`WIKI-EXPORT` E1b (H-1/H-3)** — the in-window-delete seam: the next `n`
    /// export attempts (`0` disables) find the first item of their window
    /// **absent**, exactly the shape a served delete leaves between the ordered
    /// id-list read and the item body read. The page must treat that as "the
    /// window moved" (retry), never as an unreadable row (502).
    export_row_vanish_attempts: std::sync::atomic::AtomicU32,
    /// **`WIKI-EXPORT` E1b (H-3)** — the attempts the **last**
    /// [`Self::export_wiki_page`] call spent, so a cell can prove the bounded
    /// retry loop actually re-ran (and stopped at its bound) rather than
    /// returning on the first pass.
    export_page_attempts: std::sync::atomic::AtomicU32,
    /// The transport sets this when a NON-CORE subsystem (the embedding
    /// provider) is configured but unreachable: the landed `Degraded` state,
    /// distinct from `Unavailable` (nothing configured).
    status_degraded: std::sync::atomic::AtomicBool,
    /// U13b / R-3 — the **additive** `Degraded` cause: the provider answered
    /// the wiring probe but cannot produce usable embeddings (the boot's
    /// capability probe failed). Kept distinct from `status_degraded` so the
    /// two causes carry their own fixed `lastError` literal; a derived flag,
    /// never data (the `durability` shape, `P-SM-16`).
    status_unusable: std::sync::atomic::AtomicBool,
    /// **D-41 — the fourth, additive `Degraded` cause:** the store's persisted
    /// vector width differs from the provider's measured width (the wire
    /// `embedding_dimension_mismatch`, 503). One-way for the process: a width
    /// mismatch is a structural fact (the index is created once), so a later
    /// successful embed never clears it — only re-provisioning the store or the
    /// provider at the other width can. A derived flag, never data.
    status_incompatible: std::sync::atomic::AtomicBool,
    /// O1 — the ontology registry's `ontologyVersion` (0 until a declaration
    /// lands in O2). Loaded from the `:Meta` registry node at open, so the read
    /// surface never scans the graph.
    ontology_version: std::sync::atomic::AtomicU64,
    /// **`ONTOLOGY-WIKI-SCOPED` OW-1/§4.3** — each loaded scope's own
    /// `ontologyVersion`, keyed by wiki id. The per-wiki read serves the wiki's
    /// own number; the store-level read serves the maximum.
    ontology_wiki_versions: std::sync::Mutex<BTreeMap<String, u64>>,
    /// O1 — the boot validation's error list (`valid` is `errors.is_empty()`).
    /// A readable-but-unsupported record is data inconsistency (`valid:false`);
    /// an unreadable one refuses the open (spec §6.4).
    ontology_errors: std::sync::Mutex<Vec<String>>,
    /// O5 — the §6.4 data-consistency findings from the durable open (orphans,
    /// undeclared columns, missing required values, undeclared annotation
    /// labels). Kept apart from the record-level `ontology_errors` so a
    /// declaration can re-run validation and clear a repaired finding without
    /// losing the record's own error. `valid` is both lists empty.
    ontology_validation_errors: std::sync::Mutex<BTreeMap<String, Vec<String>>>,
    /// **H-3** — wikis holding more than one `ontology_registry_wiki` record.
    /// The duplicate is reported per wiki and makes that wiki invalid (writes
    /// 503) without refusing the store; C-4's premise is that it is detected.
    ontology_duplicate_wikis: std::sync::Mutex<BTreeSet<String>>,
    /// **A2-R1b (H1b)** — a mutation that can change the §6.4 findings (an
    /// instance write or a document delete/rewrite) sets this flag after its
    /// commit. The next validity read (`GET /ontology`, the status producer, the
    /// instance-write guard, the integrity read) recomputes once and clears it,
    /// so `valid:false` can never keep reading `Ready` in a window without a
    /// reopen. Declarations/migrations revalidate inline (they already hold
    /// `ontology_lock`); the flag coalesces the higher-frequency data writes.
    ontology_dirty: std::sync::atomic::AtomicBool,
    /// O2 — the accepted custom-type declarations, loaded from the registry's
    /// `types` JSON-text field at open and refreshed after each committed
    /// declaration. The read surface never scans the graph (spec §2.6/§3.1).
    ontology_types: std::sync::Mutex<Vec<OntologyTypeDeclaration>>,
    /// O3 — the accepted custom-property declarations, loaded from the
    /// registry's `properties` JSON-text field at open and refreshed after each
    /// committed declaration. The registry remains the one declaration source
    /// (spec §2.7/§4.2).
    ontology_properties: std::sync::Mutex<Vec<OntologyPropertyDeclaration>>,
    /// O4 — the accepted custom-constraint declarations, loaded from the
    /// registry's `constraints` JSON-text field at open and refreshed after each
    /// committed declaration. The registry remains the one declaration source
    /// (spec §2.7/§5.3).
    ontology_constraints: std::sync::Mutex<Vec<OntologyConstraintDeclaration>>,
    /// O2 — the append-only version log, loaded/refreshed with the declarations
    /// (spec §6.1).
    ontology_versions: std::sync::Mutex<Vec<OntologyVersionEntry>>,
    /// M1 — the store's own recorded record format (§6.1/§6.3): the format the
    /// record was created with — [`REGISTRY_SCHEMA_VERSION_CURRENT`] for every
    /// store this build creates (R9, in-memory and fresh durable alike) — and
    /// the migration target after a legacy store is advanced. Loaded from the
    /// registry node and served as `GET /ontology`'s `registrySchemaVersion`, so
    /// the read reflects the store, not the build.
    ontology_schema_version: std::sync::atomic::AtomicU32,
    /// M1 — the append-only migration log (§6.3), loaded at open and appended by
    /// a committed hard remove. A store-level operator record: no wire key and
    /// no route, read through [`Self::ontology_migrations`].
    ontology_migrations: std::sync::Mutex<Vec<OntologyMigrationRecord>>,
    /// O2 — serializes declaration writers in this process so the cache update
    /// after a commit is ordered; the read-modify-write itself is one relate
    /// transaction, which is what maps a cross-thread race to `409 conflict`.
    ontology_lock: std::sync::Mutex<()>,
    /// **R8c — the fact/home serialization point** (finding
    /// `R8B-CREATE-DELETE-DANGLE`, `P-TP-17`). The fact write paths
    /// (`create_fact_inner`, `try_update_fact`, `update_fact_changed`) take this
    /// lock across the whole transaction **including its commit**, and so do the
    /// two document paths that can remove a fact's home or a cited node
    /// (`delete_document_inner`'s committed-fact gate and
    /// `try_update_document_meta`'s rewrite gate). The pre-transaction home check
    /// and the delete's fact scan can therefore no longer straddle one another:
    /// whichever wins, the loser sees the committed winner. The create
    /// additionally re-checks the home **inside** its own transaction (the
    /// legacy `reference_lock` + in-write re-verify shape). Order under
    /// `change_lock`: `change_lock` → `fact_home_lock`, never the reverse.
    ///
    /// **R9 (2026-12-18) — the residual members.** `R8c` deliberately left
    /// `delete_fact` and the two merge paths outside the lock, noting neither can
    /// create a dangling home. That holds, but a `delete_fact` racing a
    /// `delete_document` could still make the delete's fact scan refuse
    /// `DocumentInUse` over a fact that was gone by the time that scan's
    /// transaction committed — a **spurious refusal** the caller cannot tell from
    /// the true one. So `delete_fact` (which deletes a committed `:Fact` row the
    /// document gates scan) and both merge paths (`merge_facts`,
    /// `merge_facts_checked` — they rewrite the canonical row's `citations`
    /// column, the very column the delete/rewrite gates scan, and the unchecked
    /// form holds no `change_lock` at all) take the lock too. Every path that
    /// **reads the facts the document gates scan and then writes a fact row**
    /// therefore runs in one critical section with those gates.
    ///
    /// **Scope, by design (unchanged):** the lock is **in-process**. The adapter
    /// is the single writer for its store (one process per durable store, one
    /// lock set per `RelateStore`), so a second process on the same files is
    /// already outside the supported contract; the lock maps a same-process
    /// interleave onto the two defined winners instead of adding cross-process
    /// coordination.
    fact_home_lock: std::sync::Mutex<()>,
}

/// The metadata a `:Change` row carries (the landed frame's fields).
#[derive(Debug, Clone)]
struct ChangeSpec {
    kind: String,
    wiki_id: Option<String>,
    node_ids: Vec<String>,
    edge_ids: Vec<String>,
}

/// One change-aware mutation's stamping inputs: the row spec, its unique id,
/// and the predicted commit sequence (the transaction's own bookmark, C-3).
#[derive(Debug, Clone)]
struct ChangeReq {
    spec: ChangeSpec,
    uid: u64,
    predicted: u64,
}

/// The default retention window (the landed durable format's constant).
const DEFAULT_CHANGE_RETENTION: u64 = 256;

/// One retained change row, rendered as the landed 7-key `change` frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRow {
    pub seq: u64,
    pub wiki_id: Option<String>,
    pub kind: String,
    pub node_ids: Vec<String>,
    pub edge_ids: Vec<String>,
    pub timestamp: String,
}

/// O2 — the outcome of a type declaration (spec §3.4). `Applied` is a committed
/// mutation and carries the write's own commit bookmark; `Unchanged` is the
/// content-identical repeat, which writes nothing and therefore has no token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OntologyDeclareOutcome {
    Applied {
        declaration: OntologyTypeDeclaration,
        token: u64,
    },
    /// **OW-16/N-1** — the provenance write: a declare that was otherwise the
    /// pure no-op but found `forked:true`. It commits a token and clears the
    /// flag, without changing the hash, version or log.
    Provenance {
        declaration: OntologyTypeDeclaration,
        token: u64,
    },
    Unchanged {
        declaration: OntologyTypeDeclaration,
    },
}

/// O3 — the outcome of a property declaration (spec §3.4/§4.2). Applied is a
/// committed mutation carrying its own bookmark; Unchanged is the
/// content-identical repeat, which writes nothing and therefore has no token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OntologyPropertyDeclareOutcome {
    Applied {
        declaration: OntologyPropertyDeclaration,
        token: u64,
    },
    /// **OW-16/N-1** — the provenance write (see the type outcome).
    Provenance {
        declaration: OntologyPropertyDeclaration,
        token: u64,
    },
    Unchanged {
        declaration: OntologyPropertyDeclaration,
    },
}

/// O3 — one successful instance write: the stored annotation and that call's
/// own commit bookmark (each call is its own commit; spec §3.4). A refusal
/// produces no outcome and no token.
#[derive(Debug, Clone, PartialEq)]
pub struct OntologyInstanceWriteOutcome {
    pub instance: OntologyInstance,
    pub token: u64,
}

/// **C1** — one ordered mutation inside [`RelateStore::apply_batch`]. The typed
/// arguments mirror the existing request surfaces; v1 deliberately excludes
/// ontology declarations/migrations. **C4** adds [`BatchOp::ApproveFact`] (the
/// fiat approval, §12 decision 2) — a batch-only operation (no route).
#[derive(Debug, Clone, PartialEq)]
pub enum BatchOp {
    CreateDocument {
        wiki_id: WikiId,
        title: String,
        tags: Vec<String>,
        author: Option<String>,
    },
    UpdateDocument {
        document_id: DocumentId,
        graph: Graph,
        vectors: Vec<(NodeId, Vec<f32>)>,
        base_revision: u64,
        title: Option<String>,
        tags: Option<Vec<String>>,
    },
    DeleteDocument {
        document_id: DocumentId,
    },
    CreateFact {
        wiki_id: WikiId,
        document_id: DocumentId,
        node_id: Option<NodeId>,
        fact_key: String,
        value: String,
        citations: Vec<(DocumentId, NodeId)>,
        authorship: Authorship,
    },
    UpdateFact {
        wiki_id: WikiId,
        fact_key: String,
        request: UpdateFactRequest,
        authorship: Authorship,
        precondition: Option<u64>,
    },
    DeleteFact {
        wiki_id: WikiId,
        fact_key: String,
        precondition: Option<u64>,
    },
    AssignOntologyInstance {
        entity: OntologyEntity,
        type_name: String,
        identity: OntologyIdentity,
        supplied: BTreeMap<String, serde_json::Value>,
    },
    /// **C4** — the fiat approval (§12 decision 2): materialize an **attestation
    /// document** in the fact's wiki and re-point the fact's invalidated
    /// coordinate to it. `caller` is the operator identity the engine **records**
    /// (the attestation document's `author`); it arbitrates nothing — who may
    /// approve is the shell's policy (A1). `replaces` names the coordinate:
    /// [`AttestationTarget::Home`] (the default) for the fact's home — together
    /// with every citation that no longer resolves — or one named citation.
    ApproveFact {
        wiki_id: WikiId,
        fact_key: String,
        reason: String,
        caller: String,
        authorship: Authorship,
        replaces: AttestationTarget,
    },
}

/// **C4** — the fact coordinate an [`BatchOp::ApproveFact`] replaces with the
/// attestation's `(document_id, node_id)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttestationTarget {
    /// The fact's **home** (the default). The home document may have been
    /// deleted or the home node removed in the same batch; every citation that
    /// no longer resolves at the approval's point is re-pointed with it, so the
    /// fact's final grounding is the attestation.
    Home,
    /// One named **citation** pair of the fact. The home is untouched; the pair
    /// must be one of the fact's citations and must no longer resolve.
    Citation {
        document_id: DocumentId,
        node_id: NodeId,
    },
}

/// **C1** — one op's committed projection (the same types the single write
/// returns), paired with its own `:Change` token in [`BatchOutcome`].
#[derive(Debug, Clone, PartialEq)]
pub enum BatchResult {
    Document(Document),
    DocumentDeleted(DocumentId),
    Fact(Fact),
    FactDeleted(Fact),
    OntologyInstance(OntologyInstance),
    /// **C4** — the approved fact and the attestation it was re-pointed to. The
    /// result body is the fact's E1 view carrying the additive `attestation`
    /// block (the attestation's document id is the fact's new coordinate).
    FactApproved {
        fact: Fact,
        attestation: Attestation,
    },
}

/// **C1** — one op's outcome: the projection and the `seq` of the `:Change` row
/// the op wrote in the batch transaction. `token` is `0` for an op that records
/// no change row today (`assignOntologyInstance`; its single-write token is a
/// relate bookmark, not a journal entry, so the wire token model stays C3's).
#[derive(Debug, Clone, PartialEq)]
pub struct BatchOutcome {
    pub result: BatchResult,
    pub token: u64,
}

/// **C1/C2** — a refused batch: the failing op index, the post-state invariant
/// (when the failure came from the validator), and whether the store committed
/// before a post-commit side effect (lexical/community refresh) failed. An
/// op/validator failure always leaves `applied == false`: the transaction was
/// rolled back and nothing moved.
#[derive(Debug)]
pub struct BatchError {
    pub failed_op: usize,
    pub invariant: Option<&'static str>,
    pub applied: bool,
    pub error: SpikeError,
}

impl BatchError {
    fn op(failed_op: usize, error: SpikeError) -> Self {
        Self {
            failed_op,
            invariant: None,
            applied: false,
            error,
        }
    }

    fn post_state(failed_op: usize, invariant: &'static str, detail: String) -> Self {
        Self {
            failed_op,
            invariant: Some(invariant),
            applied: false,
            error: SpikeError::Store(StoreError::ValidationError(detail)),
        }
    }
}

/// **C2** — one post-state finding. The first violation refuses the batch.
struct BatchViolation {
    op: usize,
    invariant: &'static str,
    detail: String,
}

/// **C1** — op provenance for C2's attribution: which op last touched a fact,
/// document or annotation identity, so a post-state finding names an op.
#[derive(Default)]
struct BatchProvenance {
    fact: HashMap<(String, String), usize>,
    doc: HashMap<String, usize>,
    annotation: HashMap<String, usize>,
    last: usize,
}

impl BatchProvenance {
    /// Best-effort attribution for a §6.4 finding: the annotation identity it
    /// names, else a document it names, else the last op.
    fn attribute(&self, detail: &str) -> usize {
        let mut op = None;
        for (key, index) in &self.annotation {
            if detail.contains(key.as_str()) {
                op = Some(*index);
            }
        }
        for (key, index) in &self.doc {
            if detail.contains(key.as_str()) {
                op = Some(op.map_or(*index, |current: usize| current.max(*index)));
            }
        }
        op.unwrap_or(self.last)
    }
}

/// **C1** — one post-commit side effect a batch applies in op order after the
/// single relate commit (the lexical sidecar and the community-staleness flag
/// are not part of the graph transaction; they are derived/annotative).
enum BatchPostEffect {
    Lexical {
        op: usize,
        wiki: String,
        doc: String,
        pairs: Vec<(String, String)>,
    },
    LexicalClear {
        op: usize,
        doc: String,
    },
    Communities {
        op: usize,
        locs: Vec<String>,
    },
}

impl BatchPostEffect {
    /// **M4 (C4b)** — the **op** that emitted this effect (an op can emit more
    /// than one, so the effect's flat index is not the op index).
    fn op(&self) -> usize {
        match self {
            BatchPostEffect::Lexical { op, .. }
            | BatchPostEffect::LexicalClear { op, .. }
            | BatchPostEffect::Communities { op, .. } => *op,
        }
    }
}

/// O4 — the outcome of a constraint declaration (spec §3.4/§5.4). Applied is a
/// committed mutation carrying its own bookmark; Unchanged is the
/// content-identical repeat, which writes nothing and therefore has no token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OntologyConstraintDeclareOutcome {
    Applied {
        declaration: OntologyConstraintDeclaration,
        token: u64,
    },
    /// **OW-16/N-1** — the provenance write (see the type outcome).
    Provenance {
        declaration: OntologyConstraintDeclaration,
        token: u64,
    },
    Unchanged {
        declaration: OntologyConstraintDeclaration,
    },
}

/// O4's constraint-declaration transaction branch.
#[allow(dead_code)]
enum ConstraintPlan {
    Applied {
        declaration: OntologyConstraintDeclaration,
        next_version: u64,
        constraints: Vec<OntologyConstraintDeclaration>,
        versions: Vec<OntologyVersionEntry>,
    },
    Provenance {
        declaration: OntologyConstraintDeclaration,
    },
    Unchanged {
        declaration: OntologyConstraintDeclaration,
    },
}

/// O3's property-declaration transaction branch.
#[allow(dead_code)]
enum PropertyPlan {
    Applied {
        declaration: OntologyPropertyDeclaration,
        next_version: u64,
        properties: Vec<OntologyPropertyDeclaration>,
        versions: Vec<OntologyVersionEntry>,
    },
    Provenance {
        declaration: OntologyPropertyDeclaration,
    },
    Unchanged {
        declaration: OntologyPropertyDeclaration,
    },
}

/// The transaction's internal branch, before the commit decision.
#[allow(dead_code)]
enum DeclarePlan {
    Applied {
        declaration: OntologyTypeDeclaration,
        next_version: u64,
        types: Vec<OntologyTypeDeclaration>,
        versions: Vec<OntologyVersionEntry>,
    },
    Provenance {
        declaration: OntologyTypeDeclaration,
    },
    Unchanged {
        declaration: OntologyTypeDeclaration,
    },
}

/// The store-level `:Meta{name:'ontology_registry'}` record, as read at open.
struct RegistryRecord {
    version: Option<u64>,
    rsv: Option<u32>,
    types: Option<String>,
    properties: Option<String>,
    constraints: Option<String>,
    versions: Option<String>,
    migrations: Option<String>,
    layout: Option<String>,
}

impl RegistryRecord {
    /// Whether any of the five declaration fields is present on the record (the
    /// §5.4 pre-fork/half-forked rows key on *presence*, even of `'[]'`).
    fn has_declaration_fields(&self) -> bool {
        self.types.is_some()
            || self.properties.is_some()
            || self.constraints.is_some()
            || self.versions.is_some()
    }
}

/// One `:Meta{name:'ontology_registry_wiki', wiki_id}` record, as read at open.
struct WikiRegistryRecord {
    wiki_id: String,
    version: u64,
    types: Option<String>,
    properties: Option<String>,
    constraints: Option<String>,
    versions: Option<String>,
}

/// M1/M2 — the breaking-migration transaction's payload: everything the commit
/// path publishes after the transaction lands. The migration log carries the
/// record, so the committed record is the log's last entry — one source, never
/// a second copy beside it. Both a hard remove and a rename land the same six
/// pieces (declarations, version log, record), so they share the one plan.
#[allow(dead_code)]
struct OntologyMigrationPlan {
    next_version: u64,
    schema_version: u32,
    types: Vec<OntologyTypeDeclaration>,
    properties: Vec<OntologyPropertyDeclaration>,
    constraints: Vec<OntologyConstraintDeclaration>,
    versions: Vec<OntologyVersionEntry>,
    migrations: Vec<OntologyMigrationRecord>,
}

/// M1 §6.3 — the relate refusals that mean "leave the constraint **inert**
/// rather than drop it": a graph-type-dependent constraint is managed by its
/// graph type and cannot be dropped individually, and a build without the DDL
/// answers with a syntax refusal. Those record the inert fallback; anything
/// else is a fault and the migration rolls back rather than claiming a drop or
/// an inert constraint it did not measure.
fn is_inert_drop_refusal(error: &SpikeError) -> bool {
    match error {
        SpikeError::Relate(relate::Error::Semantic(message)) => {
            message.contains("DependentConstraintManagedIndividually")
        }
        SpikeError::Relate(relate::Error::Syntax(_)) => true,
        _ => false,
    }
}

/// Map a relate error from `CREATE CONSTRAINT` to the ontology family's typed
/// failure (§5.4): duplicate name/schema and same-schema conflicts are the
/// landed `409 conflict`; `IncompatibleGraphTypeDependence` and every
/// syntax/shape refusal are `400 validation_error`; never a 502.
fn map_constraint_declaration_error(error: relate::Error) -> SpikeError {
    match error {
        relate::Error::Semantic(message) => {
            if message.contains("ConstraintAlreadyExists") || message.contains("ConstraintConflict")
            {
                SpikeError::Store(StoreError::ConflictError)
            } else {
                SpikeError::Store(StoreError::ValidationError(message))
            }
        }
        relate::Error::Syntax(message) => SpikeError::Store(StoreError::ValidationError(message)),
        other => SpikeError::Relate(other),
    }
}

/// Map a relate error from an instance write (§4.4/§5.6): a native
/// uniqueness/presence constraint failure is a `400 validation_error`, never the
/// 502 `engine_error` over-approximation. The compiled constraint is the atomic
/// backstop behind [`RelateStore::check_ontology_constraints`].
fn map_constraint_write_error(error: SpikeError) -> SpikeError {
    match error {
        SpikeError::Relate(relate::Error::UniquenessViolation { name }) => {
            SpikeError::Store(StoreError::ValidationError(format!(
                "ontology constraint {name:?} rejects a duplicate value"
            )))
        }
        SpikeError::Relate(relate::Error::ConstraintCreationFailed { detail }) => {
            SpikeError::Store(StoreError::ValidationError(detail))
        }
        SpikeError::Relate(relate::Error::Semantic(message))
            if message.contains("ConstraintValidationFailed") =>
        {
            SpikeError::Store(StoreError::ValidationError(message))
        }
        other => other,
    }
}

/// Render one annotation row's identity for a §5.6 existence refusal. The row
/// columns are `entity, doc, node, sd, sn, td, tn, kind, rt`.
fn render_identity_row(row: &[Value]) -> String {
    let text = |index: usize| as_str(&row[index]).unwrap_or_default();
    if text(0) == "node" {
        format!("node {}/{}", text(1), text(2))
    } else {
        let relation = as_str(&row[8]).unwrap_or_default();
        format!(
            "relationship [{}, {}, {}, {}, {}, {}]",
            text(3),
            text(4),
            text(5),
            text(6),
            text(7),
            if relation.is_empty() {
                "null".to_string()
            } else {
                relation
            }
        )
    }
}

/// Parse a registry JSON-text array field. A missing/null field is the empty
/// array (an O1 node); a malformed field is an unreadable registry and refuses
/// the open (spec §6.4).
fn parse_registry_json_array<T: serde::de::DeserializeOwned>(
    raw: Option<&str>,
    field: &str,
) -> SpikeResult<Vec<T>> {
    match raw {
        None => Ok(Vec::new()),
        Some("") => Ok(Vec::new()),
        Some(text) => serde_json::from_str(text).map_err(|e| {
            SpikeError::Relate(relate::Error::Semantic(format!(
                "the ontology registry {field} field is unreadable: {e}"
            )))
        }),
    }
}

/// The annotation record's identity columns (spec §2.3/§6.4): present on every
/// `:Ont_*` row, never a declared property. One table for the §6.4 validator and
/// the M2 rename's stored-column check, so a new identity column cannot be added
/// to one sweep and forgotten by the other.
const ANNOTATION_IDENTITY_COLUMNS: [&str; 11] = [
    "entity",
    "doc_id",
    "node_id",
    "edge_key",
    "src_doc",
    "src_node",
    "tgt_doc",
    "tgt_node",
    "kind",
    "relation_type",
    "wiki_id",
];

/// O5/M1 — bound an append-only registry log (the version log, §6.1, and the
/// migration log, §6.3) to its most recent
/// [`crate::ontology::MAX_VERSION_ENTRIES`] entries. The bound is enforced on
/// every commit and on load, so neither memory nor the stored record grows
/// without limit; the read's own truncation remains as the second belt. One
/// rule for both logs, never two copies.
fn bound_log<T>(entries: &mut Vec<T>) {
    let max = crate::ontology::MAX_VERSION_ENTRIES;
    if entries.len() > max {
        let excess = entries.len() - max;
        entries.drain(0..excess);
    }
}

/// **`ONTOLOGY-WIKI-SCOPED` OW-4** — normalize a declaration's `default` against
/// its value type (a `null` is the absence sentinel). One rule for the legacy
/// and per-wiki property entry points.
fn normalize_declared_default(
    value_type: OntologyValueType,
    default: Option<serde_json::Value>,
) -> SpikeResult<Option<serde_json::Value>> {
    match default {
        Some(serde_json::Value::Null) | None => Ok(None),
        Some(value) => normalize_property_value(value_type, &value)
            .map(Some)
            .map_err(|message| SpikeError::Store(StoreError::ValidationError(message))),
    }
}

/// One declared property with the value the annotation row will carry.
type MaterializedProperty<'a> = (&'a OntologyPropertyDeclaration, serde_json::Value);

/// The outcome of the instance write's steps 3–5: the properties to **set** (a
/// supplied value, or the declaration's default) and the absent ones to **remove**.
type MaterializedAnnotation<'a> = (
    Vec<MaterializedProperty<'a>>,
    Vec<&'a OntologyPropertyDeclaration>,
);

/// **O3 steps 3–5, one rule for the write path and the import's restore
/// (OW-15).** Every supplied property must be declared for the type; every value
/// must match its declared type; an absent value takes the declaration's default
/// or fails when the property is required.
///
/// R8a blind red (2026-12-18): a *present* null is not "absent" — the closed
/// value-type set has no null (§4.1) and §4.3 forbids an implicit
/// null-vs-absent ambiguity. Omit the key to mean absent.
fn materialize_annotation_properties<'a>(
    type_name: &str,
    declarations: &'a [OntologyPropertyDeclaration],
    supplied: &BTreeMap<String, serde_json::Value>,
) -> SpikeResult<MaterializedAnnotation<'a>> {
    for key in supplied.keys() {
        if !declarations.iter().any(|d| d.name == *key) {
            return Err(SpikeError::Store(StoreError::ValidationError(format!(
                "ontology property {key:?} is not declared for type {type_name:?}"
            ))));
        }
    }
    let mut materialized: Vec<(&OntologyPropertyDeclaration, serde_json::Value)> = Vec::new();
    let mut absent: Vec<&OntologyPropertyDeclaration> = Vec::new();
    for declaration in declarations {
        if supplied
            .get(&declaration.name)
            .is_some_and(|value| value.is_null())
        {
            return Err(SpikeError::Store(StoreError::ValidationError(format!(
                "ontology property {:?} must not be null; omit it to mean absent",
                declaration.name
            ))));
        }
        match supplied.get(&declaration.name) {
            Some(value) => {
                let normalized =
                    normalize_property_value(declaration.value_type, value).map_err(|message| {
                        SpikeError::Store(StoreError::ValidationError(format!(
                            "ontology property {:?}: {message}",
                            declaration.name
                        )))
                    })?;
                materialized.push((declaration, normalized));
            }
            _ => match &declaration.default {
                Some(default) => materialized.push((declaration, default.clone())),
                None if declaration.required => {
                    return Err(SpikeError::Store(StoreError::ValidationError(format!(
                        "required ontology property {:?} is absent and has no default",
                        declaration.name
                    ))))
                }
                None => absent.push(declaration),
            },
        }
    }
    Ok((materialized, absent))
}

/// **OW-15 (stage 3) — one artifact's declarations as the import restored them,
/// inside the import's one transaction.**
///
/// The record write and the instance rows' `MERGE` must agree about the same
/// declarations (value types, defaults, the compiled constraint names), so the
/// restore builds them **once** and hands the same set to both. It is a
/// transient value: the record is the single source of truth, and the post-commit
/// reload is what the served caches hold.
struct RestoredOntology {
    types: Vec<OntologyTypeDeclaration>,
    properties: Vec<OntologyPropertyDeclaration>,
    constraints: Vec<OntologyConstraintDeclaration>,
}

/// One registry field as the record stores it: the JSON text of `value`.
fn json_text<T: serde::Serialize>(value: &T) -> SpikeResult<relate::Value> {
    serde_json::to_string(value)
        .map(|text| relate::Value::String(text.into()))
        .map_err(|e| {
            SpikeError::Relate(relate::Error::Semantic(format!(
                "the restored ontology record does not serialize: {e}"
            )))
        })
}

/// **`ONTOLOGY-WIKI-SCOPED` M-4/C-6** — the by-key counts beside `counts` (which
/// counts declaration copies): deduplicated on `(entity, name)` and so on.
fn distinct_ontology_counts(
    types: &[OntologyTypeDeclaration],
    properties: &[OntologyPropertyDeclaration],
    constraints: &[OntologyConstraintDeclaration],
) -> crate::ontology::OntologyCounts {
    let node_keys: BTreeSet<(OntologyEntity, &str)> = types
        .iter()
        .filter(|d| d.entity == OntologyEntity::Node)
        .map(|d| (d.entity, d.name.as_str()))
        .collect();
    let rel_keys: BTreeSet<(OntologyEntity, &str)> = types
        .iter()
        .filter(|d| d.entity == OntologyEntity::Relationship)
        .map(|d| (d.entity, d.name.as_str()))
        .collect();
    let property_keys: BTreeSet<(OntologyEntity, &str, &str)> = properties
        .iter()
        .map(|d| (d.entity, d.type_name.as_str(), d.name.as_str()))
        .collect();
    let constraint_keys: BTreeSet<(OntologyEntity, &str, &str, OntologyConstraintKind)> =
        constraints
            .iter()
            .map(|d| (d.entity, d.type_name.as_str(), d.property.as_str(), d.kind))
            .collect();
    crate::ontology::OntologyCounts {
        node_types: node_keys.len() as u64,
        relationship_types: rel_keys.len() as u64,
        properties: property_keys.len() as u64,
        constraints: constraint_keys.len() as u64,
    }
}

/// Replace the in-memory declaration/version caches atomically-enough for the
/// read surface (declarations are serialized by `ontology_lock`).
#[allow(clippy::too_many_arguments)]
fn replace_ontology_caches(
    slot_types: &std::sync::Mutex<Vec<OntologyTypeDeclaration>>,
    slot_properties: &std::sync::Mutex<Vec<OntologyPropertyDeclaration>>,
    slot_constraints: &std::sync::Mutex<Vec<OntologyConstraintDeclaration>>,
    slot_versions: &std::sync::Mutex<Vec<OntologyVersionEntry>>,
    types: Vec<OntologyTypeDeclaration>,
    properties: Vec<OntologyPropertyDeclaration>,
    constraints: Vec<OntologyConstraintDeclaration>,
    versions: Vec<OntologyVersionEntry>,
) {
    match slot_types.lock() {
        Ok(mut guard) => *guard = types,
        Err(poisoned) => *poisoned.into_inner() = types,
    }
    match slot_properties.lock() {
        Ok(mut guard) => *guard = properties,
        Err(poisoned) => *poisoned.into_inner() = properties,
    }
    match slot_constraints.lock() {
        Ok(mut guard) => *guard = constraints,
        Err(poisoned) => *poisoned.into_inner() = constraints,
    }
    match slot_versions.lock() {
        Ok(mut guard) => *guard = versions,
        Err(poisoned) => *poisoned.into_inner() = versions,
    }
}

/// One registry scope's record fields, as read for a declaration transaction.
struct ScopeRegistryRecord {
    version: u64,
    types: Option<String>,
    properties: Option<String>,
    constraints: Option<String>,
    versions: Option<String>,
}

/// One wiki's fork copy: its term and its copied declarations/log.
type WikiForkCopy = (
    String,
    Vec<OntologyTypeDeclaration>,
    Vec<OntologyPropertyDeclaration>,
    Vec<OntologyConstraintDeclaration>,
    Vec<OntologyVersionEntry>,
);

impl RelateStore {
    /// Read one wiki's registry record. A wiki with no record reads an empty
    /// registry (OW-1: absence is not an error).
    fn read_wiki_record_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
    ) -> SpikeResult<ScopeRegistryRecord> {
        let mut p = BTreeMap::new();
        p.insert(
            "name".to_string(),
            Value::String(REGISTRY_WIKI_META_NAME.into()),
        );
        p.insert("wiki".to_string(), Value::String(wiki.into()));
        let r = self.engine.write(
            c,
            "MATCH (m:Meta {name: $name, wiki_id: $wiki}) \
             RETURN m.version AS version, m.types AS types, \
                    m.properties AS properties, m.constraints AS constraints, \
                    m.versions AS versions",
            p,
        )?;
        match r.rows.first() {
            Some(row) => Ok(ScopeRegistryRecord {
                version: as_i64(&row[0])
                    .filter(|v| *v >= 0)
                    .map(|v| v as u64)
                    .unwrap_or(0),
                types: as_str(&row[1]),
                properties: as_str(&row[2]),
                constraints: as_str(&row[3]),
                versions: as_str(&row[4]),
            }),
            None => Ok(ScopeRegistryRecord {
                version: 0,
                types: None,
                properties: None,
                constraints: None,
                versions: None,
            }),
        }
    }

    /// Write the given fields to one wiki's record, creating it on first write
    /// (`MERGE`). The store-level record is never touched here: its only fields
    /// are `layout`, `registry_schema_version` and `migrations` (OW-2).
    fn write_wiki_fields(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        fields: BTreeMap<String, Value>,
    ) -> SpikeResult<()> {
        let mut params = BTreeMap::new();
        params.insert(
            "name".to_string(),
            Value::String(REGISTRY_WIKI_META_NAME.into()),
        );
        params.insert("wiki".to_string(), Value::String(wiki.into()));
        let mut assignments = Vec::new();
        for (key, value) in fields {
            assignments.push(format!("m.{key} = ${key}"));
            params.insert(key, value);
        }
        let query = format!(
            "MERGE (m:Meta {{name: $name, wiki_id: $wiki}}) SET {}",
            assignments.join(", ")
        );
        self.engine.write(c, &query, params)?;
        Ok(())
    }

    /// Write a constraint scope's record (version, constraints, versions) in the
    /// caller's transaction.
    fn write_wiki_constraints(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        next: u64,
        constraints: &[OntologyConstraintDeclaration],
        versions: &[OntologyVersionEntry],
    ) -> SpikeResult<()> {
        let constraints_json = serde_json::to_string(constraints).map_err(|e| {
            SpikeError::Relate(relate::Error::Semantic(format!(
                "the ontology constraint declarations do not serialize: {e}"
            )))
        })?;
        let versions_json = serde_json::to_string(versions).map_err(|e| {
            SpikeError::Relate(relate::Error::Semantic(format!(
                "the ontology version log does not serialize: {e}"
            )))
        })?;
        let mut w = BTreeMap::new();
        w.insert("version".to_string(), Value::Int(next as i64));
        w.insert(
            "constraints".to_string(),
            Value::String(constraints_json.into()),
        );
        w.insert("versions".to_string(), Value::String(versions_json.into()));
        self.write_wiki_fields(c, wiki, w)
    }

    /// The `_in` declaration entry points require an existing wiki and a
    /// non-colliding normalised term (OW-5/OW-8). A collision is a 400 naming
    /// both wikis; an unknown wiki is the landed `wiki_not_found`.
    fn ensure_declaration_scope(&self, wiki: &str) -> SpikeResult<String> {
        self.require_wiki(&WikiId(wiki.to_string()))?;
        let term = wiki_term(wiki).ok_or_else(|| {
            SpikeError::Store(StoreError::ValidationError(format!(
                "wiki {wiki:?} normalises to an empty ontology term"
            )))
        })?;
        for other in self.list_wikis()? {
            if other.wiki_id.0 == wiki {
                continue;
            }
            if wiki_term(&other.wiki_id.0).as_deref() == Some(term.as_str()) {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "wikis {:?} and {wiki:?} normalise to the same ontology term {term:?}",
                    other.wiki_id.0
                ))));
            }
        }
        Ok(term)
    }

    /// **Test-compatibility shim only.** The landed `RelateStore`/`PortStore`
    /// entry points that predate OW-8 take no wiki; they resolve the store's
    /// **one** wiki and refuse if the store has zero or several. There is no
    /// termless registry path: every write lands on a per-wiki record.
    fn single_wiki_for_test(&self) -> SpikeResult<String> {
        let wikis = self.list_wikis()?;
        match wikis.as_slice() {
            [only] => Ok(only.wiki_id.0.clone()),
            // **N-2** — never create a wiki from a shim (a read such as
            // `list_ontology_instances` must not commit a `:Wiki` row, and the
            // sole `:Wiki` row is the wrong key when documents exist in a wiki
            // id with no `:Wiki` row). An empty store is the landed 400.
            [] => Err(SpikeError::Store(StoreError::ValidationError(
                "this ontology call predates the required `wikiId` and the store has no wiki; \
                 pass an explicit wiki"
                    .into(),
            ))),
            _ => Err(SpikeError::Store(StoreError::ValidationError(
                "this ontology call predates the required `wikiId` and the store has several \
                 wikis; pass an explicit wiki"
                    .into(),
            ))),
        }
    }
}

impl RelateStore {
    pub fn open_memory(dim: usize) -> SpikeResult<Self> {
        let store = Self {
            engine: RelateEngine::open_memory(dim)?,
            durable: false,
            annotations: std::sync::Mutex::new(HashMap::new()),
            change_retention: std::sync::atomic::AtomicU64::new(DEFAULT_CHANGE_RETENTION),
            change_floor: std::sync::atomic::AtomicU64::new(0),
            change_epoch: std::sync::atomic::AtomicU64::new(0),
            change_lock: std::sync::Mutex::new(()),
            change_uid: std::sync::atomic::AtomicU64::new(1),
            fail_next_commit: std::sync::atomic::AtomicBool::new(false),
            force_empty_citation_wikis: std::sync::atomic::AtomicBool::new(false),
            lexical_fail_at: std::sync::atomic::AtomicUsize::new(0),
            export_window_move_attempts: std::sync::atomic::AtomicU32::new(0),
            export_ontology_move_attempts: std::sync::atomic::AtomicU32::new(0),
            export_row_vanish_attempts: std::sync::atomic::AtomicU32::new(0),
            export_page_attempts: std::sync::atomic::AtomicU32::new(0),
            status_degraded: std::sync::atomic::AtomicBool::new(false),
            status_unusable: std::sync::atomic::AtomicBool::new(false),
            status_incompatible: std::sync::atomic::AtomicBool::new(false),
            ontology_version: std::sync::atomic::AtomicU64::new(
                crate::ontology::INITIAL_ONTOLOGY_VERSION,
            ),
            ontology_wiki_versions: std::sync::Mutex::new(BTreeMap::new()),
            ontology_errors: std::sync::Mutex::new(Vec::new()),
            ontology_validation_errors: std::sync::Mutex::new(BTreeMap::new()),
            ontology_duplicate_wikis: std::sync::Mutex::new(BTreeSet::new()),
            ontology_dirty: std::sync::atomic::AtomicBool::new(false),
            ontology_types: std::sync::Mutex::new(Vec::new()),
            ontology_properties: std::sync::Mutex::new(Vec::new()),
            ontology_constraints: std::sync::Mutex::new(Vec::new()),
            ontology_versions: std::sync::Mutex::new(Vec::new()),
            ontology_schema_version: std::sync::atomic::AtomicU32::new(
                REGISTRY_SCHEMA_VERSION_CURRENT,
            ),
            ontology_migrations: std::sync::Mutex::new(Vec::new()),
            ontology_lock: std::sync::Mutex::new(()),
            fact_home_lock: std::sync::Mutex::new(()),
        };
        // Learn the live write epoch (schema-init commits have already consumed
        // relate sequences) before any change-aware mutation predicts one.
        store.engine.probe_sequence()?;
        // O1: load and validate the registry node `init_schema` just created.
        store.load_ontology_registry()?;
        Ok(store)
    }

    pub fn open_path(path: &str, dim: usize) -> SpikeResult<Self> {
        let store = Self {
            engine: RelateEngine::open_path(path, dim)?,
            durable: true,
            annotations: std::sync::Mutex::new(HashMap::new()),
            change_retention: std::sync::atomic::AtomicU64::new(DEFAULT_CHANGE_RETENTION),
            change_floor: std::sync::atomic::AtomicU64::new(0),
            change_epoch: std::sync::atomic::AtomicU64::new(0),
            change_lock: std::sync::Mutex::new(()),
            change_uid: std::sync::atomic::AtomicU64::new(1),
            fail_next_commit: std::sync::atomic::AtomicBool::new(false),
            force_empty_citation_wikis: std::sync::atomic::AtomicBool::new(false),
            lexical_fail_at: std::sync::atomic::AtomicUsize::new(0),
            export_window_move_attempts: std::sync::atomic::AtomicU32::new(0),
            export_ontology_move_attempts: std::sync::atomic::AtomicU32::new(0),
            export_row_vanish_attempts: std::sync::atomic::AtomicU32::new(0),
            export_page_attempts: std::sync::atomic::AtomicU32::new(0),
            status_degraded: std::sync::atomic::AtomicBool::new(false),
            status_unusable: std::sync::atomic::AtomicBool::new(false),
            status_incompatible: std::sync::atomic::AtomicBool::new(false),
            ontology_version: std::sync::atomic::AtomicU64::new(
                crate::ontology::INITIAL_ONTOLOGY_VERSION,
            ),
            ontology_wiki_versions: std::sync::Mutex::new(BTreeMap::new()),
            ontology_errors: std::sync::Mutex::new(Vec::new()),
            ontology_validation_errors: std::sync::Mutex::new(BTreeMap::new()),
            ontology_duplicate_wikis: std::sync::Mutex::new(BTreeSet::new()),
            ontology_dirty: std::sync::atomic::AtomicBool::new(false),
            ontology_types: std::sync::Mutex::new(Vec::new()),
            ontology_properties: std::sync::Mutex::new(Vec::new()),
            ontology_constraints: std::sync::Mutex::new(Vec::new()),
            ontology_versions: std::sync::Mutex::new(Vec::new()),
            ontology_schema_version: std::sync::atomic::AtomicU32::new(
                REGISTRY_SCHEMA_VERSION_CURRENT,
            ),
            ontology_migrations: std::sync::Mutex::new(Vec::new()),
            ontology_lock: std::sync::Mutex::new(()),
            fact_home_lock: std::sync::Mutex::new(()),
        };
        // Learn the live write epoch before predicting the first change seq.
        store.engine.probe_sequence()?;
        // O1: load and validate the persisted registry node BEFORE the store is
        // served, so a durable reopen keeps the version and a corrupt registry
        // refuses the open (spec §6.4).
        store.load_ontology_registry()?;
        // **`ONTOLOGY-WIKI-SCOPED` OW-16/§5.2** — the open-time fork runs after
        // the registry is loaded (it reads the store's recorded format and its
        // declarations) and before the boot validator (which expects only
        // wiki-scoped labels). It is idempotent (a fresh or already-forked store
        // is a no-op) and a failed fork rolls back and refuses the open.
        store.fork_ontology_if_needed()?;
        // O5 §6.4: validate the loaded registry against the graph. A data
        // inconsistency opens **Degraded** with `valid:false` (declarations stay
        // allowed as the repair path; instance writes refuse 503); a registry
        // that cannot be read at all refused the open above (fail closed).
        store.validate_ontology_registry()?;
        // Restore the persisted retention floor and the change head, so a
        // reopened durable store refuses a pre-floor cursor and a subscription
        // resumes from the right epoch; the token is initialized from the head.
        store.restore_change_meta()?;
        Ok(store)
    }

    /// **`ONTOLOGY-WIKI-SCOPED` OW-1/OW-2/§4.1** — load the store-level record and
    /// every per-wiki `ontology_registry_wiki` record into the in-memory caches,
    /// and classify the store against §5.4's state table:
    ///
    /// - **fresh** (format 4, `layout:'per-wiki'`, no declaration fields, no
    ///   per-wiki records) — valid and **not** a fork candidate;
    /// - **pre-fork** (format 1/2/3, no `layout`) — the fork runs after this load;
    /// - **forked** (format 4, `layout:'per-wiki'`, no store-level declarations,
    ///   per-wiki records present) — valid;
    /// - **contradictory** (format 4 with no `layout`, an unknown layout, a format
    ///   that lags the layout, or a per-wiki record set beside store-level
    ///   declarations) — the open refuses.
    ///
    /// **There is no store-level declaration scope.** Declarations present on
    /// the store-level record are refused in a format-4/per-wiki-layout store
    /// (whatever the per-wiki count) and beside any per-wiki record in a
    /// pre-format-4 store; only a pre-format-4 record with **no** per-wiki
    /// record is the fork input (C-2 / §5.4).
    fn load_ontology_registry(&self) -> SpikeResult<()> {
        let mut c = self.engine.connection()?;
        let record = self.read_registry_record_on(&mut c)?;
        let wiki_records = self.read_wiki_records_on(&mut c)?;
        let store_fields_present = record.has_declaration_fields();

        let mut errors: Vec<String> = Vec::new();
        let recorded_schema_version = match record.rsv {
            Some(rsv) => rsv,
            None => {
                errors.push("the ontology registry schema version is unreadable".to_string());
                REGISTRY_SCHEMA_VERSION_LEGACY
            }
        };
        let above_range = recorded_schema_version > REGISTRY_SCHEMA_VERSION_MIGRATED;
        if above_range {
            errors.push(format!(
                "unsupported ontology registry schema version: expected {}..={}, found {}",
                REGISTRY_SCHEMA_VERSION_LEGACY,
                REGISTRY_SCHEMA_VERSION_MIGRATED,
                recorded_schema_version
            ));
        }
        // R9: an unreadable record is served as the legacy floor, never a minted
        // format (the read states a format it can name).
        let served_schema_version = if above_range {
            REGISTRY_SCHEMA_VERSION_LEGACY
        } else {
            recorded_schema_version
        };

        if !above_range {
            match record.layout.as_deref() {
                None => {
                    if recorded_schema_version >= REGISTRY_SCHEMA_VERSION_MIGRATED {
                        return Err(SpikeError::Relate(relate::Error::Semantic(
                            "a format-4 ontology registry is missing its layout: \
                             the store is contradictory and the open refuses"
                                .into(),
                        )));
                    }
                    // §5.4 row 5, verbatim: pre-format-4 declarations beside any
                    // per-wiki record are corruption.
                    if !wiki_records.is_empty() {
                        return Err(SpikeError::Relate(relate::Error::Semantic(
                            "a pre-format-4 ontology registry holds per-wiki records \
                             beside store-level declarations: the store is half-forked and \
                             the open refuses"
                                .into(),
                        )));
                    }
                }
                Some("per-wiki") => {
                    if recorded_schema_version < REGISTRY_SCHEMA_VERSION_MIGRATED {
                        return Err(SpikeError::Relate(relate::Error::Semantic(
                            "the ontology registry format lags its per-wiki layout: \
                             the store is contradictory and the open refuses"
                                .into(),
                        )));
                    }
                    // §5.4 row 8 / C-2: after the fork the store-level record may
                    // never carry declaration fields, whatever the per-wiki count.
                    if store_fields_present {
                        return Err(SpikeError::Relate(relate::Error::Semantic(
                            "the store-level ontology registry carries declaration fields \
                             beside the per-wiki layout: the store is half-forked and the \
                             open refuses"
                                .into(),
                        )));
                    }
                }
                Some(other) => {
                    return Err(SpikeError::Relate(relate::Error::Semantic(format!(
                        "the ontology registry carries an unknown layout {other:?}"
                    ))));
                }
            }
        }

        // --- the store-level migration log (the one ordered log) -------------
        let mut migrations: Vec<OntologyMigrationRecord> =
            parse_registry_json_array(record.migrations.as_deref(), REGISTRY_MIGRATIONS_FIELD)?;
        bound_log(&mut migrations);

        // --- duplicate per-wiki records (H-3 / C-4's detection premise) ------
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for wiki_record in &wiki_records {
            *counts.entry(wiki_record.wiki_id.clone()).or_default() += 1;
        }
        let mut duplicates: BTreeSet<String> = BTreeSet::new();
        for (wiki, count) in &counts {
            if *count > 1 {
                // The duplicate is a per-wiki finding: it is named by
                // `ontology_error_messages_for(wiki)` and the sibling stays clean.
                duplicates.insert(wiki.clone());
            }
        }
        match self.ontology_duplicate_wikis.lock() {
            Ok(mut slot) => *slot = duplicates,
            Err(poisoned) => *poisoned.into_inner() = duplicates,
        }

        // --- every per-wiki record (the only declaration source) -------------
        let mut types: Vec<OntologyTypeDeclaration> = Vec::new();
        let mut properties: Vec<OntologyPropertyDeclaration> = Vec::new();
        let mut constraints: Vec<OntologyConstraintDeclaration> = Vec::new();
        let mut versions: Vec<OntologyVersionEntry> = Vec::new();
        let mut scope_versions: BTreeMap<String, u64> = BTreeMap::new();
        for wiki_record in &wiki_records {
            let wiki = wiki_record.wiki_id.clone();
            let mut wiki_types: Vec<OntologyTypeDeclaration> =
                parse_registry_json_array(wiki_record.types.as_deref(), REGISTRY_TYPES_FIELD)?;
            let mut wiki_properties: Vec<OntologyPropertyDeclaration> = parse_registry_json_array(
                wiki_record.properties.as_deref(),
                REGISTRY_PROPERTIES_FIELD,
            )?;
            let mut wiki_constraints: Vec<OntologyConstraintDeclaration> =
                parse_registry_json_array(
                    wiki_record.constraints.as_deref(),
                    REGISTRY_CONSTRAINTS_FIELD,
                )?;
            let mut wiki_versions: Vec<OntologyVersionEntry> = parse_registry_json_array(
                wiki_record.versions.as_deref(),
                REGISTRY_VERSIONS_FIELD,
            )?;
            bound_log(&mut wiki_versions);
            for declaration in &mut wiki_types {
                if declaration.wiki_id.is_empty() {
                    declaration.wiki_id = wiki.clone();
                }
            }
            for declaration in &mut wiki_properties {
                if declaration.wiki_id.is_empty() {
                    declaration.wiki_id = wiki.clone();
                }
            }
            for declaration in &mut wiki_constraints {
                if declaration.wiki_id.is_empty() {
                    declaration.wiki_id = wiki.clone();
                }
            }
            for entry in &mut wiki_versions {
                if entry.wiki_id.is_empty() {
                    entry.wiki_id = wiki.clone();
                }
            }
            types.extend(wiki_types);
            properties.extend(wiki_properties);
            constraints.extend(wiki_constraints);
            versions.extend(wiki_versions);
            // A duplicate wiki's two records both load; the duplicate set marks
            // the wiki invalid and `wiki_summaries` reports it.
            scope_versions
                .entry(wiki)
                .and_modify(|v| *v = (*v).max(wiki_record.version))
                .or_insert(wiki_record.version);
        }

        let max_version = scope_versions.values().copied().max().unwrap_or(0);
        self.ontology_version
            .store(max_version, std::sync::atomic::Ordering::Release);
        self.ontology_schema_version
            .store(served_schema_version, std::sync::atomic::Ordering::Release);
        match self.ontology_wiki_versions.lock() {
            Ok(mut slot) => *slot = scope_versions,
            Err(poisoned) => *poisoned.into_inner() = scope_versions,
        }
        match self.ontology_migrations.lock() {
            Ok(mut slot) => *slot = migrations,
            Err(poisoned) => *poisoned.into_inner() = migrations,
        }
        let mut slot = match self.ontology_errors.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *slot = errors;
        replace_ontology_caches(
            &self.ontology_types,
            &self.ontology_properties,
            &self.ontology_constraints,
            &self.ontology_versions,
            types,
            properties,
            constraints,
            versions,
        );
        Ok(())
    }

    /// Read the store-level `:Meta{name:'ontology_registry'}` record.
    fn read_registry_record_on(&self, c: &mut relate::Connection) -> SpikeResult<RegistryRecord> {
        let mut p = BTreeMap::new();
        p.insert("name".to_string(), Value::String(REGISTRY_META_NAME.into()));
        let r = self.engine.write(
            c,
            "MATCH (m:Meta {name: $name}) \
             RETURN m.version AS version, m.registry_schema_version AS rsv, \
                    m.types AS types, m.properties AS properties, \
                    m.constraints AS constraints, m.versions AS versions, \
                    m.migrations AS migrations, m.layout AS layout",
            p,
        )?;
        let row = r.rows.first().ok_or_else(|| {
            SpikeError::Relate(relate::Error::Semantic(
                "the ontology registry metadata node is missing".into(),
            ))
        })?;
        Ok(RegistryRecord {
            version: as_i64(&row[0]).filter(|v| *v >= 0).map(|v| v as u64),
            rsv: as_i64(&row[1]).and_then(|v| u32::try_from(v).ok()),
            types: as_str(&row[2]),
            properties: as_str(&row[3]),
            constraints: as_str(&row[4]),
            versions: as_str(&row[5]),
            migrations: as_str(&row[6]),
            layout: as_str(&row[7]),
        })
    }

    /// Read every `:Meta{name:'ontology_registry_wiki'}` record.
    fn read_wiki_records_on(
        &self,
        c: &mut relate::Connection,
    ) -> SpikeResult<Vec<WikiRegistryRecord>> {
        let mut p = BTreeMap::new();
        p.insert(
            "name".to_string(),
            Value::String(REGISTRY_WIKI_META_NAME.into()),
        );
        let r = self.engine.write(
            c,
            "MATCH (m:Meta {name: $name}) \
             RETURN m.wiki_id AS wiki_id, m.version AS version, m.types AS types, \
                    m.properties AS properties, m.constraints AS constraints, \
                    m.versions AS versions ORDER BY m.wiki_id",
            p,
        )?;
        Ok(r.rows
            .iter()
            .filter_map(|row| {
                Some(WikiRegistryRecord {
                    wiki_id: as_str(&row[0])?,
                    version: as_i64(&row[1]).unwrap_or(0).max(0) as u64,
                    types: as_str(&row[2]),
                    properties: as_str(&row[3]),
                    constraints: as_str(&row[4]),
                    versions: as_str(&row[5]),
                })
            })
            .collect())
    }

    /// **`ONTOLOGY-WIKI-SCOPED` OW-16/§5.2** — the open-time fork. When the
    /// store-level record is in the *pre-fork* state (format 1/2/3, no `layout`,
    /// no per-wiki records), one relate transaction copies every declaration to
    /// every existing wiki, flags each copy `forked:true`, rewrites every
    /// `contentHash` (declarations and log entries) to the wiki-bearing preimage,
    /// re-labels every annotation by its document's wiki, drops and recreates
    /// every compiled constraint under the wiki-scoped name, writes exactly one
    /// `wikiScope` record, sets the format to 4 and the layout to `per-wiki`.
    /// Idempotent (a forked store is a no-op) and fail-closed (the state table has
    /// already refused a contradictory store). A zero-wiki store holding
    /// declarations refuses the open with a named reason (C-3); a zero-count
    /// zero-wiki store still advances the format and records the move.
    fn fork_ontology_if_needed(&self) -> SpikeResult<()> {
        let mut probe = self.engine.connection()?;
        let probe_record = self.read_registry_record_on(&mut probe)?;
        if probe_record.layout.is_some() {
            return Ok(());
        }
        if probe_record
            .rsv
            .map(|rsv| rsv >= REGISTRY_SCHEMA_VERSION_MIGRATED)
            .unwrap_or(false)
        {
            return Ok(());
        }
        if probe_record
            .rsv
            .map(|rsv| rsv > REGISTRY_SCHEMA_VERSION_MIGRATED)
            .unwrap_or(false)
        {
            return Ok(());
        }
        drop(probe);

        let _guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let started = std::time::Instant::now();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<bool> {
            let record = self.read_registry_record_on(&mut c)?;
            if record.layout.is_some() {
                return Ok(false);
            }
            let schema_from = match record.rsv {
                Some(rsv) if rsv < REGISTRY_SCHEMA_VERSION_MIGRATED => rsv,
                _ => return Ok(false),
            };
            if !self.read_wiki_records_on(&mut c)?.is_empty() {
                return Err(SpikeError::Relate(relate::Error::Semantic(
                    "a pre-format-4 ontology registry holds per-wiki records: \
                     the store is half-forked and the open refuses"
                        .into(),
                )));
            }
            let types: Vec<OntologyTypeDeclaration> =
                parse_registry_json_array(record.types.as_deref(), REGISTRY_TYPES_FIELD)?;
            let properties: Vec<OntologyPropertyDeclaration> =
                parse_registry_json_array(record.properties.as_deref(), REGISTRY_PROPERTIES_FIELD)?;
            let constraints: Vec<OntologyConstraintDeclaration> = parse_registry_json_array(
                record.constraints.as_deref(),
                REGISTRY_CONSTRAINTS_FIELD,
            )?;
            let versions: Vec<OntologyVersionEntry> =
                parse_registry_json_array(record.versions.as_deref(), REGISTRY_VERSIONS_FIELD)?;
            let mut migrations: Vec<OntologyMigrationRecord> =
                parse_registry_json_array(record.migrations.as_deref(), REGISTRY_MIGRATIONS_FIELD)?;
            let store_version = record.version.unwrap_or(0);

            // (1) enumerate the wikis: every `:Wiki` row union every `:Doc`'s wiki.
            let wiki_rows = self.engine.write(
                &mut c,
                "MATCH (w:Wiki) RETURN w.wiki_id AS wiki_id",
                BTreeMap::new(),
            )?;
            let doc_rows = self.engine.write(
                &mut c,
                "MATCH (d:Doc) WHERE d.wiki_id IS NOT NULL \
                 RETURN DISTINCT d.wiki_id AS wiki_id",
                BTreeMap::new(),
            )?;
            let mut wikis: Vec<String> = wiki_rows
                .rows
                .iter()
                .chain(doc_rows.rows.iter())
                .filter_map(|row| as_str(&row[0]))
                .collect();
            wikis.sort();
            wikis.dedup();

            let at = now();
            let mut terms = Vec::new();
            let mut seen_terms: BTreeMap<String, String> = BTreeMap::new();
            for wiki in &wikis {
                let term = wiki_term(wiki).ok_or_else(|| {
                    SpikeError::Store(StoreError::ValidationError(format!(
                        "wiki {wiki:?} normalises to an empty ontology term"
                    )))
                })?;
                if let Some(other) = seen_terms.insert(term.clone(), wiki.clone()) {
                    return Err(SpikeError::Store(StoreError::ValidationError(format!(
                        "wikis {other:?} and {wiki:?} normalise to the same ontology term {term:?}"
                    ))));
                }
                terms.push(OntologyWikiTermRecord {
                    wiki_id: wiki.clone(),
                    wiki_term: term,
                });
            }

            let mut labels = OntologyWikiScopeLabels {
                moved: 0,
                orphans: 0,
                legacy_labels: Vec::new(),
                native_constraints: Vec::new(),
                recreated: Vec::new(),
                reconciled: Vec::new(),
            };
            let mut forked_records: Vec<OntologyWikiForkRecord> = Vec::new();
            let mut rewritten_declarations: u64 = 0;
            let mut rewritten_log_entries: u64 = 0;
            let mut names_reconciled: u64 = 0;

            if wikis.is_empty() {
                // **C-3** — a pre-fork store holding declarations but no wiki has
                // nowhere to copy them into. Stamping it format 4 would leave the
                // store-level declarations in place and make the next open refuse;
                // this is an operator problem, so refuse now with a named reason.
                if !types.is_empty()
                    || !properties.is_empty()
                    || !constraints.is_empty()
                    || !versions.is_empty()
                {
                    return Err(SpikeError::Relate(relate::Error::Semantic(
                        "the store holds ontology declarations but no wiki to fork them into; \
                         create a wiki before upgrading (ONTOLOGY-WIKI-SCOPED §5.2 step 1 \
                         requires at least one wiki for a non-empty fork)"
                            .into(),
                    )));
                }
                // A zero-count pre-fork store still moves the format and states the
                // move (zero counts).
                migrations.push(OntologyMigrationRecord {
                    kind: OntologyMigrationKind::WikiScope,
                    at,
                    version: store_version,
                    schema_version_from: schema_from,
                    schema_version_to: REGISTRY_SCHEMA_VERSION_MIGRATED,
                    removed: None,
                    renamed: None,
                    label_scope: None,
                    wiki_scope: Some(OntologyMigrationWikiScope {
                        terms,
                        forked: forked_records,
                        hashes: OntologyWikiScopeHashes {
                            from: "legacy".to_string(),
                            rewritten_declarations: 0,
                            rewritten_log_entries: 0,
                            names_reconciled: 0,
                        },
                        labels,
                        refused_terms: Vec::new(),
                        took_ms: 0,
                    }),
                });
                bound_log(&mut migrations);
                let migrations_json = serde_json::to_string(&migrations).map_err(|e| {
                    SpikeError::Relate(relate::Error::Semantic(format!(
                        "the ontology migration log does not serialize: {e}"
                    )))
                })?;
                let mut w = BTreeMap::new();
                w.insert("name".to_string(), Value::String(REGISTRY_META_NAME.into()));
                w.insert(
                    "migrations".to_string(),
                    Value::String(migrations_json.into()),
                );
                w.insert(
                    "registry_schema_version".to_string(),
                    Value::Int(i64::from(REGISTRY_SCHEMA_VERSION_MIGRATED)),
                );
                w.insert("layout".to_string(), Value::String("per-wiki".into()));
                // **N-1** — the zero-count branch must retire the legacy
                // declaration fields exactly as the non-empty branch does;
                // otherwise the just-stamped format-4 record reads
                // `layout + declarations` and the post-commit reload (and every
                // later open) refuses. The fields are present as `'[]'` on the
                // oldest upgrade path.
                self.engine.write(
                    &mut c,
                    "MATCH (m:Meta {name: $name}) \
                     SET m.layout = $layout, m.registry_schema_version = $registry_schema_version, \
                         m.migrations = $migrations \
                     REMOVE m.version, m.types, m.properties, m.constraints, m.versions",
                    w,
                )?;
                return Ok(true);
            }

            // (2) copy every declaration to every wiki, with the wiki-bearing
            // hashes and the provenance flag (a field rewrite, never a
            // re-declaration: no `add` entry, no version bump, no log growth).
            let mut per_wiki: Vec<WikiForkCopy> = Vec::new();
            for wiki in &wikis {
                let term = seen_terms
                    .iter()
                    .find_map(|(term, id)| (id == wiki).then(|| term.clone()))
                    .expect("a derived term");
                let mut wiki_types = types.clone();
                for declaration in &mut wiki_types {
                    declaration.wiki_id = wiki.clone();
                    declaration.forked = true;
                    declaration.forked_at = Some(at.clone());
                    declaration.content_hash =
                        wiki_type_content_hash(wiki, declaration.entity, &declaration.name);
                    rewritten_declarations += 1;
                }
                let mut wiki_properties = properties.clone();
                for declaration in &mut wiki_properties {
                    declaration.wiki_id = wiki.clone();
                    declaration.forked = true;
                    declaration.forked_at = Some(at.clone());
                    declaration.content_hash = wiki_property_content_hash(
                        wiki,
                        declaration.entity,
                        &declaration.type_name,
                        &declaration.name,
                        declaration.value_type,
                        declaration.required,
                        declaration.default.as_ref(),
                    );
                    rewritten_declarations += 1;
                }
                let mut wiki_constraints = constraints.clone();
                for declaration in &mut wiki_constraints {
                    declaration.wiki_id = wiki.clone();
                    declaration.forked = true;
                    declaration.forked_at = Some(at.clone());
                    declaration.content_hash = wiki_constraint_content_hash(
                        wiki,
                        declaration.entity,
                        &declaration.type_name,
                        &declaration.property,
                        declaration.kind,
                    );
                    rewritten_declarations += 1;
                    let new_name = wiki_constraint_name(
                        &term,
                        declaration.entity,
                        &declaration.type_name,
                        &declaration.property,
                        declaration.kind,
                    );
                    if declaration.name != new_name {
                        names_reconciled += 1;
                        labels.reconciled.push(OntologyConstraintRename {
                            from: declaration.name.clone(),
                            to: new_name.clone(),
                            entity: declaration.entity,
                            type_name: declaration.type_name.clone(),
                            property: declaration.property.clone(),
                            kind: declaration.kind,
                        });
                        declaration.name = new_name;
                    }
                }
                let mut wiki_versions = versions.clone();
                for entry in &mut wiki_versions {
                    entry.wiki_id = wiki.clone();
                    let hash = if let (Some(property), Some(kind)) =
                        (entry.property.as_deref(), entry.kind.as_deref())
                    {
                        OntologyConstraintKind::from_wire(kind).map(|kind| {
                            wiki_constraint_content_hash(
                                wiki,
                                entry.entity,
                                entry.type_name.as_deref().unwrap_or(&entry.name),
                                property,
                                kind,
                            )
                        })
                    } else if entry.property.is_none()
                        && entry
                            .type_name
                            .as_deref()
                            .map(|t| t == entry.name)
                            .unwrap_or(true)
                    {
                        Some(wiki_type_content_hash(wiki, entry.entity, &entry.name))
                    } else {
                        wiki_properties
                            .iter()
                            .find(|p| {
                                p.entity == entry.entity
                                    && p.name == entry.name
                                    && entry
                                        .type_name
                                        .as_deref()
                                        .map(|t| t == p.type_name)
                                        .unwrap_or(true)
                            })
                            .map(|p| p.content_hash.clone())
                            .or_else(|| {
                                Some(wiki_type_content_hash(wiki, entry.entity, &entry.name))
                            })
                    };
                    if let Some(hash) = hash {
                        if entry.content_hash != hash {
                            entry.content_hash = hash;
                            rewritten_log_entries += 1;
                        }
                    }
                }
                bound_log(&mut wiki_versions);
                per_wiki.push((
                    term,
                    wiki_types,
                    wiki_properties,
                    wiki_constraints,
                    wiki_versions,
                ));
            }

            // (3) re-label every annotation row by its document's wiki.
            let moved_by_wiki = self.fork_relabel_annotations(&mut c, &wikis, &mut labels)?;

            // (4) drop and recreate the compiled constraints under the wiki names.
            let mut dropped: HashSet<String> = HashSet::new();
            for (term, _wt, _wp, wiki_constraints, _wv) in &per_wiki {
                for declaration in wiki_constraints {
                    let pre_a1 = legacy_constraint_name(
                        &declaration.type_name,
                        &declaration.property,
                        declaration.kind,
                    );
                    let b1 = constraint_name(
                        declaration.entity,
                        &declaration.type_name,
                        &declaration.property,
                        declaration.kind,
                    );
                    for legacy in [pre_a1, b1] {
                        if legacy != declaration.name
                            && !dropped.contains(&legacy)
                            && self.native_constraint_present(&mut c, &legacy)?
                        {
                            let drop = self.drop_compiled_constraint(&mut c, &legacy)?;
                            dropped.insert(legacy);
                            labels.native_constraints.push(drop);
                        }
                    }
                    c.query(&wiki_compile_constraint_cypher(
                        term,
                        declaration.entity,
                        &declaration.type_name,
                        &declaration.property,
                        declaration.kind,
                    ))
                    .map_err(map_constraint_declaration_error)?;
                    labels.recreated.push(declaration.name.clone());
                }
            }

            // (5) write the per-wiki records.
            for (term, wiki_types, wiki_properties, wiki_constraints, wiki_versions) in &per_wiki {
                let wiki = terms
                    .iter()
                    .find(|t| &t.wiki_term == term)
                    .map(|t| t.wiki_id.clone())
                    .expect("a wiki for the term");
                let version = wiki_versions
                    .iter()
                    .map(|v| v.version)
                    .max()
                    .unwrap_or(store_version);
                let types_json = serde_json::to_string(wiki_types).map_err(|e| {
                    SpikeError::Relate(relate::Error::Semantic(format!(
                        "the ontology declarations do not serialize: {e}"
                    )))
                })?;
                let properties_json = serde_json::to_string(wiki_properties).map_err(|e| {
                    SpikeError::Relate(relate::Error::Semantic(format!(
                        "the ontology property declarations do not serialize: {e}"
                    )))
                })?;
                let constraints_json = serde_json::to_string(wiki_constraints).map_err(|e| {
                    SpikeError::Relate(relate::Error::Semantic(format!(
                        "the ontology constraint declarations do not serialize: {e}"
                    )))
                })?;
                let versions_json = serde_json::to_string(wiki_versions).map_err(|e| {
                    SpikeError::Relate(relate::Error::Semantic(format!(
                        "the ontology version log does not serialize: {e}"
                    )))
                })?;
                let mut w = BTreeMap::new();
                w.insert(
                    "name".to_string(),
                    Value::String(REGISTRY_WIKI_META_NAME.into()),
                );
                w.insert("wiki".to_string(), Value::String(wiki.clone().into()));
                w.insert("version".to_string(), Value::Int(version as i64));
                w.insert("types".to_string(), Value::String(types_json.into()));
                w.insert(
                    "properties".to_string(),
                    Value::String(properties_json.into()),
                );
                w.insert(
                    "constraints".to_string(),
                    Value::String(constraints_json.into()),
                );
                w.insert("versions".to_string(), Value::String(versions_json.into()));
                self.engine.write(
                    &mut c,
                    "MERGE (m:Meta {name: $name, wiki_id: $wiki}) \
                     SET m.version = $version, m.types = $types, \
                         m.properties = $properties, m.constraints = $constraints, \
                         m.versions = $versions",
                    w,
                )?;
                forked_records.push(OntologyWikiForkRecord {
                    wiki_id: wiki.clone(),
                    types: wiki_types.len() as u64,
                    properties: wiki_properties.len() as u64,
                    constraints: wiki_constraints.len() as u64,
                    instances: moved_by_wiki.get(&wiki).copied().unwrap_or(0),
                    version,
                    forked: true,
                });
            }

            let took_ms = started.elapsed().as_millis() as u64
                + FORK_SLOW_FOR_TEST_MS.load(std::sync::atomic::Ordering::Acquire);
            // **C-1 / §5.2 / §10 C-3** — the ceiling is a bench acceptance, not a
            // runtime gate. Record the elapsed time, warn above the ceiling, and
            // never refuse the open: a compile-time constant cannot adapt to a
            // store, and a runtime refusal would brick the large stores the fork
            // is riskiest for.
            if took_ms > crate::ontology::FORK_WALL_CLOCK_CEILING {
                eprintln!(
                    "gnosis: warning: the ontology fork took {took_ms} ms, above the {} ms \
                     FORK_WALL_CLOCK_CEILING; the open continues (a bench overrun is a \
                     return to the gate, not an unopenable store)",
                    crate::ontology::FORK_WALL_CLOCK_CEILING
                );
            }
            let scope_version = forked_records
                .iter()
                .map(|f| f.version)
                .max()
                .unwrap_or(store_version);
            migrations.push(OntologyMigrationRecord {
                kind: OntologyMigrationKind::WikiScope,
                at,
                version: scope_version,
                schema_version_from: schema_from,
                schema_version_to: REGISTRY_SCHEMA_VERSION_MIGRATED,
                removed: None,
                renamed: None,
                label_scope: None,
                wiki_scope: Some(OntologyMigrationWikiScope {
                    terms,
                    forked: forked_records,
                    hashes: OntologyWikiScopeHashes {
                        from: "legacy".to_string(),
                        rewritten_declarations,
                        rewritten_log_entries,
                        names_reconciled,
                    },
                    labels,
                    refused_terms: Vec::new(),
                    took_ms,
                }),
            });
            bound_log(&mut migrations);

            // (6) amend the store-level record: keep only layout/format/log.
            let migrations_json = serde_json::to_string(&migrations).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology migration log does not serialize: {e}"
                )))
            })?;
            let mut w = BTreeMap::new();
            w.insert("name".to_string(), Value::String(REGISTRY_META_NAME.into()));
            w.insert(
                "migrations".to_string(),
                Value::String(migrations_json.into()),
            );
            w.insert(
                "registry_schema_version".to_string(),
                Value::Int(i64::from(REGISTRY_SCHEMA_VERSION_MIGRATED)),
            );
            w.insert("layout".to_string(), Value::String("per-wiki".into()));
            self.engine.write(
                &mut c,
                "MATCH (m:Meta {name: $name}) \
                 SET m.layout = $layout, m.registry_schema_version = $registry_schema_version, \
                     m.migrations = $migrations \
                 REMOVE m.version, m.types, m.properties, m.constraints, m.versions",
                w,
            )?;
            Ok(true)
        })();
        match outcome {
            Ok(true) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark);
                // Re-read the forked store into the caches.
                self.ontology_errors
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .clear();
                self.load_ontology_registry()?;
                Ok(())
            }
            Ok(false) => {
                let _ = c.rollback();
                Ok(())
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// Re-label every legacy annotation row by its document's wiki (fork step 5),
    /// one `MATCH … SET/REMOVE` per `(label, wiki, entity)` group (M-14, the
    /// M2/B1 shape). Rows whose document cannot be resolved are counted as
    /// orphans (M-13) and left in place. Returns the moved-row count per wiki so
    /// `forked[].instances` is measured, not hardcoded (M-12).
    fn fork_relabel_annotations(
        &self,
        c: &mut relate::Connection,
        wikis: &[String],
        labels: &mut OntologyWikiScopeLabels,
    ) -> SpikeResult<BTreeMap<String, u64>> {
        let all_labels = self.engine.write(
            c,
            "CALL db.labels() YIELD label RETURN label",
            BTreeMap::new(),
        )?;
        let mut legacy: Vec<String> = all_labels
            .rows
            .iter()
            .filter_map(|row| as_str(&row[0]))
            .filter(|label| {
                label.starts_with("Ont_")
                    && parse_scoped_annotation_label(label)
                        .map(|(_, term, _)| term.is_none())
                        .unwrap_or(true)
            })
            .collect();
        legacy.sort();
        legacy.dedup();
        let mut docs: BTreeMap<String, String> = BTreeMap::new();
        for wiki in wikis {
            let mut p = BTreeMap::new();
            p.insert("wiki".to_string(), Value::String(wiki.clone().into()));
            let r = self.engine.write(
                c,
                "MATCH (d:Doc {wiki_id: $wiki}) RETURN d.doc_id AS doc",
                p,
            )?;
            for row in &r.rows {
                if let Some(doc) = as_str(&row[0]) {
                    docs.insert(doc, wiki.clone());
                }
            }
        }
        let mut moved_by_wiki: BTreeMap<String, u64> = BTreeMap::new();
        for label in &legacy {
            labels.legacy_labels.push(label.clone());
            let parsed = parse_scoped_annotation_label(label);
            let fixed_entity = parsed.as_ref().map(|(entity, _, _)| *entity);
            let type_name = match &parsed {
                Some((_, _, type_name)) => type_name.clone(),
                None => match label.strip_prefix("Ont_") {
                    Some(rest) => rest.to_string(),
                    None => continue,
                },
            };
            if crate::ontology::validate_type_name(&type_name).is_err() {
                continue;
            }
            let rows = self.engine.write(
                c,
                &format!(
                    "MATCH (v:{label}) \
                     RETURN DISTINCT v.entity AS entity, v.doc_id AS doc_id, \
                            v.src_doc AS src_doc"
                ),
                BTreeMap::new(),
            )?;
            // Group the distinct (entity, doc) pairs by (wiki, entity).
            let mut groups: BTreeMap<(String, OntologyEntity), BTreeSet<String>> = BTreeMap::new();
            for row in &rows.rows {
                let entity = match fixed_entity {
                    Some(entity) => entity,
                    None => match as_str(&row[0]).and_then(|t| OntologyEntity::from_wire(&t)) {
                        Some(entity) => entity,
                        None => continue,
                    },
                };
                let doc = match entity {
                    OntologyEntity::Node => as_str(&row[1]),
                    OntologyEntity::Relationship => as_str(&row[2]),
                };
                let Some(doc) = doc else { continue };
                match docs.get(&doc) {
                    Some(wiki) => {
                        groups
                            .entry((wiki.clone(), entity))
                            .or_default()
                            .insert(doc);
                    }
                    None => labels.orphans += 1,
                }
            }
            for ((wiki, entity), docs_in_group) in groups {
                let Some(term) = wiki_term(&wiki) else {
                    continue;
                };
                let target = wiki_annotation_label(&term, entity, &type_name);
                let field = match entity {
                    OntologyEntity::Node => "v.doc_id",
                    OntologyEntity::Relationship => "v.src_doc",
                };
                let mut p = BTreeMap::new();
                p.insert("entity".to_string(), Value::String(entity.as_str().into()));
                p.insert(
                    "docs".to_string(),
                    Value::List(
                        docs_in_group
                            .iter()
                            .map(|doc| Value::String(doc.as_str().into()))
                            .collect::<Vec<_>>()
                            .into(),
                    ),
                );
                p.insert("wiki".to_string(), Value::String(wiki.clone().into()));
                // One statement per label per wiki term (M-14).
                let moved = self
                    .engine
                    .write(
                        c,
                        &format!(
                            "MATCH (v:{label}) WHERE v.entity = $entity AND {field} IN $docs \
                             SET v:{target}, v.wiki_id = $wiki REMOVE v:{label} \
                             RETURN count(v) AS moved"
                        ),
                        p,
                    )
                    .map_err(map_constraint_write_error)?;
                let moved = moved
                    .rows
                    .first()
                    .and_then(|row| as_i64(&row[0]))
                    .unwrap_or(0)
                    .max(0) as u64;
                labels.moved += moved;
                *moved_by_wiki.entry(wiki).or_default() += moved;
            }
        }
        Ok(moved_by_wiki)
    }

    /// O1/O2 — the ontology read surface (`GET /ontology`, spec §3.1): the
    /// registry's version, validity, reserved built-ins and accepted
    /// declarations. **No graph scan**: the version/errors/declarations were
    /// loaded at open and are refreshed by the declaration write path.
    pub fn ontology_registry(&self) -> crate::ontology::OntologyBody {
        // **A2-R1b (H1b)** — a data mutation committed since the last read has
        // already set the dirty flag; recompute here so the served `valid`/
        // `errors` can never lag the store (no reopen needed).
        self.revalidate_ontology_if_dirty();
        let errors = self.ontology_error_messages();
        let (types, properties, constraints, versions) = self.ontology_cache_snapshot();
        let distinct = distinct_ontology_counts(&types, &properties, &constraints);
        let wikis = self.wiki_summaries(&types, &properties, &constraints);
        let version = self
            .ontology_version
            .load(std::sync::atomic::Ordering::Acquire);
        crate::ontology::OntologyBody::from_parts(
            version,
            self.ontology_schema_version
                .load(std::sync::atomic::Ordering::Acquire),
            errors.is_empty(),
            errors,
            &types,
            &properties,
            &constraints,
            &versions,
        )
        .with_store_summary(distinct, wikis)
    }

    /// **`ONTOLOGY-WIKI-SCOPED` OW-7** — one wiki's registry body
    /// (`GET /wikis/:id/ontology`). An unknown wiki is the landed
    /// `wiki_not_found`; a wiki with no record reads an empty registry at the
    /// store's format (absence is not an error).
    pub fn wiki_ontology(&self, wiki: &str) -> SpikeResult<crate::ontology::OntologyBody> {
        self.require_wiki(&WikiId(wiki.to_string()))?;
        self.revalidate_ontology_if_dirty();
        let errors = self.ontology_error_messages_for(wiki);
        let (types, properties, constraints, versions) = self.ontology_cache_snapshot();
        let types: Vec<_> = types.into_iter().filter(|d| d.wiki_id == wiki).collect();
        let properties: Vec<_> = properties
            .into_iter()
            .filter(|d| d.wiki_id == wiki)
            .collect();
        let constraints: Vec<_> = constraints
            .into_iter()
            .filter(|d| d.wiki_id == wiki)
            .collect();
        let versions: Vec<_> = versions.into_iter().filter(|v| v.wiki_id == wiki).collect();
        let term = wiki_term(wiki).ok_or_else(|| {
            SpikeError::Store(StoreError::ValidationError(format!(
                "wiki {wiki:?} normalises to an empty ontology term"
            )))
        })?;
        let version = self
            .ontology_wiki_versions
            .lock()
            .map(|guard| guard.get(wiki).copied().unwrap_or(0))
            .unwrap_or(0);
        Ok(crate::ontology::OntologyBody::from_parts(
            version,
            self.ontology_schema_version
                .load(std::sync::atomic::Ordering::Acquire),
            errors.is_empty(),
            errors,
            &types,
            &properties,
            &constraints,
            &versions,
        )
        .with_wiki(wiki, &term))
    }

    /// The four registry caches, cloned under their locks.
    fn ontology_cache_snapshot(
        &self,
    ) -> (
        Vec<OntologyTypeDeclaration>,
        Vec<OntologyPropertyDeclaration>,
        Vec<OntologyConstraintDeclaration>,
        Vec<OntologyVersionEntry>,
    ) {
        let types = match self.ontology_types.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let properties = match self.ontology_properties.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let constraints = match self.ontology_constraints.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let versions = match self.ontology_versions.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        (types, properties, constraints, versions)
    }

    /// The derived `wikis[]` array (OW-7/OW-13): one entry per real (non-empty)
    /// wiki scope, ordered `wikiId` ascending.
    fn wiki_summaries(
        &self,
        types: &[OntologyTypeDeclaration],
        properties: &[OntologyPropertyDeclaration],
        constraints: &[OntologyConstraintDeclaration],
    ) -> Vec<OntologyWikiSummary> {
        let versions = match self.ontology_wiki_versions.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        versions
            .into_iter()
            .filter(|(wiki, _)| !wiki.is_empty())
            .map(|(wiki, version)| {
                let wiki_types: Vec<_> = types
                    .iter()
                    .filter(|d| d.wiki_id == wiki)
                    .cloned()
                    .collect();
                let wiki_properties: Vec<_> = properties
                    .iter()
                    .filter(|d| d.wiki_id == wiki)
                    .cloned()
                    .collect();
                let wiki_constraints: Vec<_> = constraints
                    .iter()
                    .filter(|d| d.wiki_id == wiki)
                    .cloned()
                    .collect();
                let valid = self.ontology_error_messages_for(&wiki).is_empty();
                OntologyWikiSummary {
                    term: wiki_term(&wiki).unwrap_or_default(),
                    wiki_id: wiki,
                    version,
                    valid,
                    counts: crate::ontology::OntologyCounts::custom(
                        &wiki_types,
                        &wiki_properties,
                        &wiki_constraints,
                    ),
                }
            })
            .collect()
    }

    /// M1 §6.3 — the store's **migration log**: every breaking migration this
    /// store has had, oldest first (bounded to the most recent
    /// `MAX_VERSION_ENTRIES`). The durable operator record behind a hard remove;
    /// there is **no wire route and no `GET /ontology` key** for it (the unit
    /// adds no route and no wire field), so this store-level accessor is the
    /// documented read.
    pub fn ontology_migrations(&self) -> Vec<OntologyMigrationRecord> {
        match self.ontology_migrations.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    /// M1 §6.1 — the record format **this store** carries: the format its record
    /// was created with (`REGISTRY_SCHEMA_VERSION_CURRENT` for every store this
    /// build creates — R9, in-memory and fresh durable) or the migration target
    /// after a legacy store is advanced. The same value `GET /ontology` serves,
    /// so the accessor and the wire cannot disagree.
    pub fn registry_schema_version(&self) -> u32 {
        self.ontology_schema_version
            .load(std::sync::atomic::Ordering::Acquire)
    }

    /// O5 §6.5 — the status projection of the registry: the one additive
    /// `ontology` key's value. Read from the same in-memory caches as
    /// [`Self::ontology_registry`] (no graph scan), so the status route and the
    /// read surface can never disagree about version/validity/counts.
    pub fn ontology_status(&self) -> OntologyStatus {
        let body = self.ontology_registry();
        OntologyStatus {
            version: body.version,
            valid: body.valid,
            counts: body.counts,
            wikis: body.wikis.unwrap_or_default(),
        }
    }

    /// **`WIKI-EXPORT` OW-14/H-9 — the non-mutating validity snapshot.**
    ///
    /// When the registry is dirty this runs the §6.4 sweep **into a local
    /// value**: it neither clears the dirty flag nor overwrites the cached
    /// error list. That is the whole reason it exists — the landed
    /// [`Self::ontology_registry`] (and [`Self::ontology_status`]) *clear* the
    /// flag and *overwrite* `valid`/`errors`, a side effect an export may not
    /// cause (WX-2/F-5). The returned pair is the wiki's own merged explanation:
    /// the store-level record errors, the wiki's data findings, and the
    /// duplicate-record marker (T-OW-50).
    pub fn validity_snapshot(&self, wiki: &str) -> SpikeResult<(bool, Vec<String>)> {
        let mut c = self.engine.connection()?;
        self.validity_snapshot_on(&mut c, wiki)
    }

    /// [`Self::validity_snapshot`] on the caller's connection, so the export's
    /// page reads its snapshot without opening a second connection inside the
    /// token sandwich. Nothing is written and the dirty flag is only **read**.
    fn validity_snapshot_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
    ) -> SpikeResult<(bool, Vec<String>)> {
        // Read the flag, never `swap` it: a dirty registry stays dirty.
        let dirty = self
            .ontology_dirty
            .load(std::sync::atomic::Ordering::Acquire);
        let fresh = if dirty {
            Some(self.collect_ontology_validation_errors_on(c)?)
        } else {
            None
        };
        let mut errors = match self.ontology_errors.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        match fresh {
            Some(validation) => errors.extend(validation.get(wiki).cloned().unwrap_or_default()),
            None => {
                let cached = match self.ontology_validation_errors.lock() {
                    Ok(guard) => guard.clone(),
                    Err(poisoned) => poisoned.into_inner().clone(),
                };
                errors.extend(cached.get(wiki).cloned().unwrap_or_default());
            }
        }
        let duplicate = match self.ontology_duplicate_wikis.lock() {
            Ok(guard) => guard.contains(wiki),
            Err(poisoned) => poisoned.into_inner().contains(wiki),
        };
        if duplicate {
            errors.push(format!(
                "the ontology registry holds more than one record for wiki {wiki:?}"
            ));
        }
        Ok((errors.is_empty(), errors))
    }

    /// Record the per-wiki ontology version after an annotation write's commit:
    /// the version is bumped inside the same transaction (OW-14/T-OW-49) and the
    /// served caches must not lag the store. The store-level `ontology.version`
    /// is the highest per-wiki version (OW-7/OW-13), so it moves with it.
    fn set_ontology_wiki_version(&self, wiki: &str, next: u64) {
        match self.ontology_wiki_versions.lock() {
            Ok(mut slot) => {
                slot.insert(wiki.to_string(), next);
            }
            Err(poisoned) => {
                poisoned.into_inner().insert(wiki.to_string(), next);
            }
        }
        self.ontology_version
            .fetch_max(next, std::sync::atomic::Ordering::AcqRel);
    }

    /// Reload every wiki's version into the served cache (used after a batch
    /// whose annotation ops bumped their wikis' versions inside the transaction).
    /// It touches only the version map and the store-level max; the declaration
    /// caches and the §6.4 findings are left to the batch's own post-state pass.
    fn refresh_ontology_wiki_versions(&self) -> SpikeResult<()> {
        let mut c = self.engine.connection()?;
        let records = self.read_wiki_records_on(&mut c)?;
        let max = records
            .iter()
            .map(|record| record.version)
            .max()
            .unwrap_or(0);
        match self.ontology_wiki_versions.lock() {
            Ok(mut slot) => {
                for record in &records {
                    slot.insert(record.wiki_id.clone(), record.version);
                }
            }
            Err(poisoned) => {
                let mut slot = poisoned.into_inner();
                for record in &records {
                    slot.insert(record.wiki_id.clone(), record.version);
                }
            }
        }
        self.ontology_version
            .fetch_max(max, std::sync::atomic::Ordering::AcqRel);
        Ok(())
    }

    /// **`WIKI-EXPORT` OW-14 — the page's second token, read on the served cache.**
    /// It is the wiki's registry version; the export reads it **before** the
    /// instance content and again at the tail, so a declaration or an annotation
    /// committing inside the build is a *moved window* (retry), never a page whose
    /// `items` and `ontology_version` disagree.
    fn export_ontology_version(&self, wiki: &str) -> u64 {
        match self.ontology_wiki_versions.lock() {
            Ok(guard) => guard.get(wiki).copied().unwrap_or(0),
            Err(poisoned) => poisoned.into_inner().get(wiki).copied().unwrap_or(0),
        }
    }

    /// **`WIKI-EXPORT` OW-14/INV-OW-9** — **this wiki's** registry as the
    /// export's `ontology` block, at the caller's `version` (the page's `o1`, the
    /// value the content was read under). It is deliberately **not**
    /// [`Self::ontology_registry`] (nor [`Self::ontology_status`]): both
    /// revalidate and answer the store's questions. This reads the same
    /// in-memory caches, filters them to the wiki, and projects the block's own
    /// snake_case shape (the caller passes the `validity_snapshot` pair).
    ///
    /// A wiki whose id normalises to no term is a request-shape refusal (the
    /// landed `GET /wikis/:id/ontology` rule), never a 200 with `wiki_term: ""`;
    /// a poisoned cache lock serves its inner value, never a fabricated `0`/`""`.
    pub fn export_ontology_for(
        &self,
        wiki: &str,
        version: u64,
        valid: bool,
        errors: Vec<String>,
    ) -> SpikeResult<ExportOntology> {
        let types: Vec<OntologyTypeDeclaration> = self
            .ontology_types()
            .into_iter()
            .filter(|d| d.wiki_id == wiki)
            .collect();
        let properties: Vec<OntologyPropertyDeclaration> = self
            .ontology_properties()
            .into_iter()
            .filter(|d| d.wiki_id == wiki)
            .collect();
        let constraints: Vec<OntologyConstraintDeclaration> = self
            .ontology_constraints()
            .into_iter()
            .filter(|d| d.wiki_id == wiki)
            .collect();
        let versions: Vec<OntologyVersionEntry> = match self.ontology_versions.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
        .into_iter()
        .filter(|v| v.wiki_id == wiki)
        .collect();
        let term = wiki_term(wiki).ok_or_else(|| {
            SpikeError::Store(StoreError::ValidationError(format!(
                "wiki {wiki:?} normalises to an empty ontology term"
            )))
        })?;
        Ok(ExportOntology::from_wiki(
            wiki,
            &term,
            version,
            self.ontology_schema_version
                .load(std::sync::atomic::Ordering::Acquire),
            valid,
            errors,
            &types,
            &properties,
            &constraints,
            &versions,
        ))
    }

    /// The merged `valid:false` explanation: record-level errors first, then the
    /// §6.4 data findings. The read surface serves both; `valid` is both empty.
    fn ontology_error_messages(&self) -> Vec<String> {
        let mut errors = match self.ontology_errors.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let validation = match self.ontology_validation_errors.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        for (_, messages) in validation {
            errors.extend(messages);
        }
        errors
    }

    /// **OW-6 / INV-OW-7 (H-1)** — one wiki's findings: the store-level
    /// record errors (format, duplicates) plus that wiki's own §6.4 findings.
    fn ontology_error_messages_for(&self, wiki: &str) -> Vec<String> {
        let mut errors = match self.ontology_errors.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let verification = match self.ontology_validation_errors.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        errors.extend(verification.get(wiki).cloned().unwrap_or_default());
        let duplicate = match self.ontology_duplicate_wikis.lock() {
            Ok(guard) => guard.contains(wiki),
            Err(poisoned) => poisoned.into_inner().contains(wiki),
        };
        if duplicate {
            errors.push(format!(
                "the ontology registry holds more than one record for wiki {wiki:?}"
            ));
        }
        errors
    }

    /// O2 — declare a custom node/relationship type (spec §3.4/§3.5/§7 O2).
    ///
    /// The **validate → duplicate-check → append → version-bump** read-modify-
    /// write runs in one relate transaction, so a concurrent declaration of the
    /// same key is refused as `Error::Conflict` and mapped to `409 conflict`. The
    /// identity branch is content-addressed: same `(entity, name)` + same content
    /// hash is a no-op (no write, no version bump, no token), while a different
    /// hash is the `409`.
    #[doc(hidden)]
    pub fn declare_ontology_type(
        &self,
        entity: OntologyEntity,
        name: &str,
    ) -> SpikeResult<OntologyDeclareOutcome> {
        let wiki = self.single_wiki_for_test()?;
        let content_hash = wiki_type_content_hash(&wiki, entity, name);
        self.declare_ontology_type_wiki(&wiki, entity, name, &content_hash)
    }

    /// **OW-8** — declare a custom type into one wiki. `wikiId` is required on
    /// the wire; an unknown wiki is `wiki_not_found`, and the content hash
    /// carries the wiki term (OW-3).
    pub fn declare_ontology_type_in(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        name: &str,
    ) -> SpikeResult<OntologyDeclareOutcome> {
        self.ensure_declaration_scope(wiki)?;
        let content_hash = wiki_type_content_hash(wiki, entity, name);
        self.declare_ontology_type_wiki(wiki, entity, name, &content_hash)
    }

    /// The transaction half: one per-wiki record, always (C-2).
    fn declare_ontology_type_wiki(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        name: &str,
        content_hash: &str,
    ) -> SpikeResult<OntologyDeclareOutcome> {
        let _guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<DeclarePlan> {
            // Validation is the first step of the one transaction (spec §3.4):
            // grammar then the reserved-name check, before any read/write.
            crate::ontology::validate_type_name(name)
                .map_err(|message| SpikeError::Store(StoreError::ValidationError(message)))?;
            if crate::ontology::is_reserved_type_name(name) {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology type name {name:?} is reserved"
                ))));
            }
            let record = self.read_wiki_record_on(&mut c, wiki)?;
            let mut types: Vec<OntologyTypeDeclaration> =
                parse_registry_json_array(record.types.as_deref(), REGISTRY_TYPES_FIELD)?;
            let mut versions: Vec<OntologyVersionEntry> =
                parse_registry_json_array(record.versions.as_deref(), REGISTRY_VERSIONS_FIELD)?;
            if let Some(existing) = types
                .iter()
                .find(|d| d.entity == entity && d.name == name)
                .cloned()
            {
                if existing.content_hash != content_hash {
                    return Err(SpikeError::Store(StoreError::ConflictError));
                }
                // **OW-16/N-1** — a declare that is otherwise the pure no-op but
                // finds a copied declaration's provenance flag is a write: clear
                // the flag, commit, and leave version/hash/log untouched.
                if existing.forked {
                    if let Some(slot) = types
                        .iter_mut()
                        .find(|d| d.entity == entity && d.name == name)
                    {
                        slot.forked = false;
                        slot.forked_at = None;
                    }
                    let types_json = serde_json::to_string(&types).map_err(|e| {
                        SpikeError::Relate(relate::Error::Semantic(format!(
                            "the ontology declarations do not serialize: {e}"
                        )))
                    })?;
                    let mut w = BTreeMap::new();
                    w.insert("types".to_string(), Value::String(types_json.into()));
                    self.write_wiki_fields(&mut c, wiki, w)?;
                    let declaration = types
                        .iter()
                        .find(|d| d.entity == entity && d.name == name)
                        .cloned()
                        .expect("the cleared declaration");
                    return Ok(DeclarePlan::Provenance { declaration });
                }
                return Ok(DeclarePlan::Unchanged {
                    declaration: existing,
                });
            }
            let next = record.version.saturating_add(1);
            let at = now();
            let wiki_id = wiki.to_string();
            let declaration = OntologyTypeDeclaration {
                entity,
                name: name.to_string(),
                content_hash: content_hash.to_string(),
                version: next,
                at: at.clone(),
                deprecated: false,
                wiki_id: wiki_id.clone(),
                forked: false,
                forked_at: None,
            };
            types.push(declaration.clone());
            versions.push(OntologyVersionEntry {
                version: next,
                op: "add".to_string(),
                entity,
                name: name.to_string(),
                type_name: Some(name.to_string()),
                property: None,
                kind: None,
                at,
                content_hash: content_hash.to_string(),
                wiki_id,
            });
            bound_log(&mut versions);
            let types_json = serde_json::to_string(&types).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology declarations do not serialize: {e}"
                )))
            })?;
            let versions_json = serde_json::to_string(&versions).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology version log does not serialize: {e}"
                )))
            })?;
            let mut w = BTreeMap::new();
            w.insert("version".to_string(), Value::Int(next as i64));
            w.insert("types".to_string(), Value::String(types_json.into()));
            w.insert("versions".to_string(), Value::String(versions_json.into()));
            self.write_wiki_fields(&mut c, wiki, w)?;
            Ok(DeclarePlan::Applied {
                declaration,
                next_version: next,
                types,
                versions,
            })
        })();
        match outcome {
            Ok(DeclarePlan::Unchanged { declaration }) => {
                // A no-op is a read of the existing declaration: nothing was
                // written, so nothing commits and no token is produced.
                let _ = c.rollback();
                Ok(OntologyDeclareOutcome::Unchanged { declaration })
            }
            Ok(DeclarePlan::Provenance { declaration }) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                let token = bookmark
                    .as_deref()
                    .and_then(RelateEngine::commit_seq_of)
                    .unwrap_or(declaration.version);
                self.load_ontology_registry()?;
                self.mark_ontology_dirty();
                Ok(OntologyDeclareOutcome::Provenance { declaration, token })
            }
            Ok(DeclarePlan::Applied {
                declaration,
                next_version,
                types: _,
                versions: _,
            }) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                let token = bookmark
                    .as_deref()
                    .and_then(RelateEngine::commit_seq_of)
                    // Defensive: a commit with writes should publish a bookmark;
                    // the version is a decimal, monotone fallback (never a feed
                    // cursor — spec §3.4).
                    .unwrap_or(next_version);
                self.load_ontology_registry()?;
                // **A2-R1b (H1b)** — a declaration may clear a missing-type
                // finding (the repair step), so a pending revalidation is flagged
                // before the read can serve the old state.
                self.mark_ontology_dirty();
                Ok(OntologyDeclareOutcome::Applied { declaration, token })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// O2 test seam (no production caller): seed one declaration with an
    /// explicit content hash, so the "same key, different definition ⇒ 409"
    /// branch is reachable without adding a definition term to the wire
    /// contract. Mirrors `fail_next_commit_for_test`'s `#[doc(hidden)]` shape.
    #[doc(hidden)]
    pub fn seed_ontology_type_for_test(
        &self,
        entity: OntologyEntity,
        name: &str,
        content_hash: &str,
    ) -> SpikeResult<()> {
        let wiki = self.single_wiki_for_test()?;
        match self.declare_ontology_type_wiki(&wiki, entity, name, content_hash)? {
            OntologyDeclareOutcome::Applied { .. } | OntologyDeclareOutcome::Provenance { .. } => {
                Ok(())
            }
            OntologyDeclareOutcome::Unchanged { .. } => Err(SpikeError::Store(
                StoreError::ValidationError("the seeded declaration already exists".into()),
            )),
        }
    }

    // ------------------------------------------------------------------
    // O3 — property declarations + instance writes/reads (§4, §6.4)
    // ------------------------------------------------------------------

    /// O3 — declare a custom property for one `(entity, type)` (spec
    /// §4.2/§4.6). The declaration is content-addressed: same natural key +
    /// same definition is a no-op, a changed definition is `409 conflict`, and
    /// only an accepted new declaration commits (and bumps the version).
    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn declare_ontology_property(
        &self,
        entity: OntologyEntity,
        type_name: &str,
        name: &str,
        value_type: OntologyValueType,
        required: bool,
        default: Option<serde_json::Value>,
    ) -> SpikeResult<OntologyPropertyDeclareOutcome> {
        let wiki = self.single_wiki_for_test()?;
        let default = normalize_declared_default(value_type, default)?;
        let content_hash = wiki_property_content_hash(
            &wiki,
            entity,
            type_name,
            name,
            value_type,
            required,
            default.as_ref(),
        );
        self.declare_ontology_property_wiki(
            &wiki,
            entity,
            type_name,
            name,
            value_type,
            required,
            default,
            &content_hash,
        )
    }

    /// **OW-8** — declare a property into one wiki (the wiki-bearing hash and
    /// the wiki-scoped label).
    #[allow(clippy::too_many_arguments)]
    pub fn declare_ontology_property_in(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
        name: &str,
        value_type: OntologyValueType,
        required: bool,
        default: Option<serde_json::Value>,
    ) -> SpikeResult<OntologyPropertyDeclareOutcome> {
        self.ensure_declaration_scope(wiki)?;
        let default = normalize_declared_default(value_type, default)?;
        let content_hash = wiki_property_content_hash(
            wiki,
            entity,
            type_name,
            name,
            value_type,
            required,
            default.as_ref(),
        );
        self.declare_ontology_property_wiki(
            wiki,
            entity,
            type_name,
            name,
            value_type,
            required,
            default,
            &content_hash,
        )
    }

    /// The transaction half of the two property entry points.
    #[allow(clippy::too_many_arguments)]
    fn declare_ontology_property_wiki(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
        name: &str,
        value_type: OntologyValueType,
        required: bool,
        default: Option<serde_json::Value>,
        content_hash: &str,
    ) -> SpikeResult<OntologyPropertyDeclareOutcome> {
        let _guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<PropertyPlan> {
            crate::ontology::validate_type_name(type_name)
                .map_err(|message| SpikeError::Store(StoreError::ValidationError(message)))?;
            validate_property_name(name)
                .map_err(|message| SpikeError::Store(StoreError::ValidationError(message)))?;
            if is_reserved_property_name(name) {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology property name {name:?} is reserved"
                ))));
            }
            let record = self.read_wiki_record_on(&mut c, wiki)?;
            let types: Vec<OntologyTypeDeclaration> =
                parse_registry_json_array(record.types.as_deref(), REGISTRY_TYPES_FIELD)?;
            if !types
                .iter()
                .any(|t| t.entity == entity && t.name == type_name)
            {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology type {type_name:?} is not declared for {} entities",
                    entity.as_str()
                ))));
            }
            let mut properties: Vec<OntologyPropertyDeclaration> =
                parse_registry_json_array(record.properties.as_deref(), REGISTRY_PROPERTIES_FIELD)?;
            let mut versions: Vec<OntologyVersionEntry> =
                parse_registry_json_array(record.versions.as_deref(), REGISTRY_VERSIONS_FIELD)?;
            if let Some(existing) = properties
                .iter()
                .find(|d| d.entity == entity && d.type_name == type_name && d.name == name)
                .cloned()
            {
                if existing.content_hash != content_hash {
                    return Err(SpikeError::Store(StoreError::ConflictError));
                }
                if existing.forked {
                    if let Some(slot) = properties
                        .iter_mut()
                        .find(|d| d.entity == entity && d.type_name == type_name && d.name == name)
                    {
                        slot.forked = false;
                        slot.forked_at = None;
                    }
                    let properties_json = serde_json::to_string(&properties).map_err(|e| {
                        SpikeError::Relate(relate::Error::Semantic(format!(
                            "the ontology property declarations do not serialize: {e}"
                        )))
                    })?;
                    let mut w = BTreeMap::new();
                    w.insert(
                        "properties".to_string(),
                        Value::String(properties_json.into()),
                    );
                    self.write_wiki_fields(&mut c, wiki, w)?;
                    let declaration = properties
                        .iter()
                        .find(|d| d.entity == entity && d.type_name == type_name && d.name == name)
                        .cloned()
                        .expect("the cleared declaration");
                    return Ok(PropertyPlan::Provenance { declaration });
                }
                return Ok(PropertyPlan::Unchanged {
                    declaration: existing,
                });
            }
            let label = {
                let term = wiki_term(wiki).unwrap_or_default();
                wiki_annotation_label(&term, entity, type_name)
            };
            // **A2-R1a (H1) — validate-first for a required property.** A
            // `required:true` (and default-less) declaration is an implicit
            // `exists`: if an existing instance of the type lacks it, refuse 400
            // (the §5.6 precedent) and write nothing. The label is the wiki's
            // label, so a sibling wiki's rows are never candidates (OW-4).
            if required {
                match default.as_ref() {
                    None => {
                        let offenders = self
                            .collect_annotations_missing_property(&mut c, &label, entity, name)?;
                        if !offenders.is_empty() {
                            return Err(SpikeError::Store(StoreError::ValidationError(format!(
                                "required ontology property {type_name:?}.{name} would be absent \
                                 on {} existing {} instance(s): {}",
                                offenders.len(),
                                entity.as_str(),
                                offenders.join(", ")
                            ))));
                        }
                    }
                    Some(value) => {
                        let mut params = BTreeMap::new();
                        params.insert("entity".to_string(), Value::String(entity.as_str().into()));
                        params.insert(
                            "default".to_string(),
                            json_to_stored_value(value_type, value),
                        );
                        self.engine.write(
                            &mut c,
                            &format!(
                                "MATCH (v:{label}) WHERE v.entity = $entity AND v.{name} IS NULL \
                                 SET v.{name} = $default"
                            ),
                            params,
                        )?;
                    }
                }
            }
            let next = record.version.saturating_add(1);
            let at = now();
            let wiki_id = wiki.to_string();
            let declaration = OntologyPropertyDeclaration {
                entity,
                type_name: type_name.to_string(),
                name: name.to_string(),
                value_type,
                required,
                default,
                content_hash: content_hash.to_string(),
                version: next,
                at: at.clone(),
                wiki_id: wiki_id.clone(),
                forked: false,
                forked_at: None,
            };
            properties.push(declaration.clone());
            versions.push(OntologyVersionEntry {
                version: next,
                op: "add".to_string(),
                entity,
                name: name.to_string(),
                type_name: Some(type_name.to_string()),
                property: None,
                kind: None,
                at,
                content_hash: content_hash.to_string(),
                wiki_id,
            });
            bound_log(&mut versions);
            let properties_json = serde_json::to_string(&properties).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology property declarations do not serialize: {e}"
                )))
            })?;
            let versions_json = serde_json::to_string(&versions).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology version log does not serialize: {e}"
                )))
            })?;
            let mut w = BTreeMap::new();
            w.insert("version".to_string(), Value::Int(next as i64));
            w.insert(
                "properties".to_string(),
                Value::String(properties_json.into()),
            );
            w.insert("versions".to_string(), Value::String(versions_json.into()));
            self.write_wiki_fields(&mut c, wiki, w)?;
            Ok(PropertyPlan::Applied {
                declaration,
                next_version: next,
                properties,
                versions,
            })
        })();
        match outcome {
            Ok(PropertyPlan::Unchanged { declaration }) => {
                // The content-identical branch: nothing was written, so no
                // commit and no token (§3.4's explicit non-mutating branch).
                let _ = c.rollback();
                Ok(OntologyPropertyDeclareOutcome::Unchanged { declaration })
            }
            Ok(PropertyPlan::Provenance { declaration }) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                let token = bookmark
                    .as_deref()
                    .and_then(RelateEngine::commit_seq_of)
                    .unwrap_or(declaration.version);
                self.load_ontology_registry()?;
                self.refresh_ontology_validation();
                Ok(OntologyPropertyDeclareOutcome::Provenance { declaration, token })
            }
            Ok(PropertyPlan::Applied {
                declaration,
                next_version,
                properties: _,
                versions: _,
            }) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                let token = bookmark
                    .as_deref()
                    .and_then(RelateEngine::commit_seq_of)
                    .unwrap_or(next_version);
                self.load_ontology_registry()?;
                // O5 §6.4 item 3: a newly-required property can invalidate
                // existing annotations (and re-declaring can repair), so the
                // property path re-runs validation.
                self.refresh_ontology_validation();
                Ok(OntologyPropertyDeclareOutcome::Applied { declaration, token })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// O4 — declare a custom `unique`/`exists`/`key` constraint (spec §5.1–§5.6).
    ///
    /// Validation is the first step of the one transaction: the type must be a
    /// declared custom type (built-in/reserved names are refused), the property
    /// must be a declared scalar property of that type (a list property may
    /// carry only `exists`), and the kind must be one of the three creatable
    /// kinds. The existing instance set is then validated (§5.6) so an
    /// `exists`/`key` is never created over an annotation that lacks the
    /// property and a `unique`/`key` is never created over existing duplicates.
    /// Only then is the label-scoped relate constraint compiled and created;
    /// the registry write and the DDL share the declaration transaction.
    ///
    /// Idempotency/conflict (§3.4/§5.4): the same natural key is a no-op (no
    /// write, no version bump, no token); any same-name different-key
    /// declaration is `409 conflict`; relate's `ConstraintAlreadyExists`/
    /// `ConstraintConflict` map to `409`; `IncompatibleGraphTypeDependence`
    /// and every syntax/shape refusal map to `400 validation_error`.
    #[doc(hidden)]
    pub fn declare_ontology_constraint(
        &self,
        entity: OntologyEntity,
        type_name: &str,
        property: &str,
        kind: OntologyConstraintKind,
    ) -> SpikeResult<OntologyConstraintDeclareOutcome> {
        let wiki = self.single_wiki_for_test()?;
        let content_hash = wiki_constraint_content_hash(&wiki, entity, type_name, property, kind);
        self.declare_ontology_constraint_wiki(
            &wiki,
            entity,
            type_name,
            property,
            kind,
            &content_hash,
        )
    }

    /// **OW-8** — declare a constraint into one wiki (the wiki-bearing hash and
    /// the wiki-scoped compiled name/label).
    pub fn declare_ontology_constraint_in(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
        property: &str,
        kind: OntologyConstraintKind,
    ) -> SpikeResult<OntologyConstraintDeclareOutcome> {
        self.ensure_declaration_scope(wiki)?;
        let content_hash = wiki_constraint_content_hash(wiki, entity, type_name, property, kind);
        self.declare_ontology_constraint_wiki(
            wiki,
            entity,
            type_name,
            property,
            kind,
            &content_hash,
        )
    }

    fn declare_ontology_constraint_wiki(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
        property: &str,
        kind: OntologyConstraintKind,
        content_hash: &str,
    ) -> SpikeResult<OntologyConstraintDeclareOutcome> {
        let term = wiki_term(wiki).unwrap_or_default();
        let _guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<ConstraintPlan> {
            crate::ontology::validate_type_name(type_name)
                .map_err(|message| SpikeError::Store(StoreError::ValidationError(message)))?;
            validate_property_name(property)
                .map_err(|message| SpikeError::Store(StoreError::ValidationError(message)))?;
            if crate::ontology::is_reserved_type_name(type_name) {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology constraint type {type_name:?} is reserved"
                ))));
            }
            if is_reserved_property_name(property) {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology constraint property {property:?} is reserved"
                ))));
            }
            let record = self.read_wiki_record_on(&mut c, wiki)?;
            let current_version = record.version;
            let types: Vec<OntologyTypeDeclaration> =
                parse_registry_json_array(record.types.as_deref(), REGISTRY_TYPES_FIELD)?;
            if !types
                .iter()
                .any(|t| t.entity == entity && t.name == type_name)
            {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology type {type_name:?} is not declared for {} entities",
                    entity.as_str()
                ))));
            }
            let properties: Vec<OntologyPropertyDeclaration> =
                parse_registry_json_array(record.properties.as_deref(), REGISTRY_PROPERTIES_FIELD)?;
            let declared_property = properties
                .iter()
                .find(|d| d.entity == entity && d.type_name == type_name && d.name == property)
                .ok_or_else(|| {
                    SpikeError::Store(StoreError::ValidationError(format!(
                        "ontology property {property:?} is not declared for type {type_name:?}"
                    )))
                })?;
            if declared_property.value_type.is_list() && kind != OntologyConstraintKind::Exists {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology list property {property:?} may not carry a {kind:?} constraint"
                ))));
            }
            let mut constraints: Vec<OntologyConstraintDeclaration> = parse_registry_json_array(
                record.constraints.as_deref(),
                REGISTRY_CONSTRAINTS_FIELD,
            )?;
            let mut versions: Vec<OntologyVersionEntry> =
                parse_registry_json_array(record.versions.as_deref(), REGISTRY_VERSIONS_FIELD)?;
            // A1: the compiled name carries the entity (and, per wiki, the term),
            // so a node type and a relationship type of the same name occupy two
            // distinct names.
            let compiled_name_for =
                |entity: OntologyEntity,
                 type_name: &str,
                 property: &str,
                 kind: OntologyConstraintKind| {
                    wiki_constraint_name(&term, entity, type_name, property, kind)
                };
            let compiled_cypher_for =
                |entity: OntologyEntity,
                 type_name: &str,
                 property: &str,
                 kind: OntologyConstraintKind| {
                    wiki_compile_constraint_cypher(&term, entity, type_name, property, kind)
                };
            let compiled_name = compiled_name_for(entity, type_name, property, kind);
            let legacy_name = legacy_constraint_name(type_name, property, kind);
            // L5 — a content-identical redeclaration is normally the read-only
            // no-op, but a pre-A1 store's served name may still be the
            // type-scoped `ont_<type>_…`. Reconcile that name here too (not only
            // when the *other* entity's declaration triggers the legacy block
            // below): drop the legacy native form, create the entity-scoped one,
            // and record the name change as an `add` entry at a fresh version.
            let renamed_existing: Option<usize> = constraints.iter().position(|d| {
                d.entity == entity
                    && d.type_name == type_name
                    && d.property == property
                    && d.kind == kind
            });
            if let Some(index) = renamed_existing {
                let existing = constraints[index].clone();
                if existing.content_hash != content_hash {
                    return Err(SpikeError::Store(StoreError::ConflictError));
                }
                if existing.name == compiled_name {
                    if existing.forked {
                        constraints[index].forked = false;
                        constraints[index].forked_at = None;
                        self.write_wiki_constraints(
                            &mut c,
                            wiki,
                            current_version,
                            &constraints,
                            &versions,
                        )?;
                        return Ok(ConstraintPlan::Provenance {
                            declaration: constraints[index].clone(),
                        });
                    }
                    return Ok(ConstraintPlan::Unchanged {
                        declaration: existing,
                    });
                }
                if self.native_constraint_present(&mut c, &existing.name)? {
                    match self
                        .drop_compiled_constraint(&mut c, &existing.name)?
                        .outcome
                    {
                        OntologyConstraintDropOutcome::Dropped => {}
                        OntologyConstraintDropOutcome::Inert => {
                            return Err(SpikeError::Store(StoreError::ConflictError))
                        }
                    }
                }
                c.query(&compiled_cypher_for(entity, type_name, property, kind))
                    .map_err(map_constraint_declaration_error)?;
                let next = current_version.saturating_add(1);
                let at = now();
                constraints[index].name = compiled_name.clone();
                versions.push(OntologyVersionEntry {
                    version: next,
                    op: "add".to_string(),
                    entity,
                    name: compiled_name.clone(),
                    type_name: Some(type_name.to_string()),
                    property: Some(property.to_string()),
                    kind: Some(kind.as_str().to_string()),
                    at,
                    content_hash: content_hash.to_string(),
                    wiki_id: wiki.to_string(),
                });
                bound_log(&mut versions);
                self.write_wiki_constraints(&mut c, wiki, next, &constraints, &versions)?;
                return Ok(ConstraintPlan::Applied {
                    declaration: constraints[index].clone(),
                    next_version: next,
                    constraints,
                    versions,
                });
            }
            // The compiled name is deterministic; an existing declaration that
            // owns the same name with a different natural key is a conflict
            // (§5.4). With the entity in the name this is now only the
            // same-entity lower-case collision (e.g. `Person` vs `PERSON`).
            // A same-wiki declaration whose compiled name differs only by the
            // type's letter case is the landed 409 (the served name preserves the
            // declaration's case, so the comparison is case-insensitive).
            if constraints
                .iter()
                .any(|d| d.name.eq_ignore_ascii_case(&compiled_name))
            {
                return Err(SpikeError::Store(StoreError::ConflictError));
            }
            // A1 legacy reconciliation (spec §5.3's A1 amendment). A store
            // created before A1 may carry the type-scoped name
            // `ont_<type>_<property>_<kind>` and its native constraint. Relate
            // treats a schema-equivalent declaration as a *skip*, so leaving
            // the legacy name in place would silently prevent the entity-scoped
            // name from being created. Inside this declaration's transaction we
            // therefore drop the legacy native constraint first (M1's measured
            // `DROP CONSTRAINT … IF EXISTS`) and recreate the schema under an
            // entity-scoped name — the existing declaration's own name where
            // one owns the legacy name, otherwise this declaration's. The
            // enforced rule (label, property, kind) is unchanged, so no format
            // bump and no migration record is owed; the declaration's `add`
            // version entry records the new name.
            let mut owner_reconciled: Option<usize> = None;
            if legacy_name != compiled_name
                && self.native_constraint_present(&mut c, &legacy_name)?
            {
                let owner = constraints.iter().position(|d| d.name == legacy_name);
                match self.drop_compiled_constraint(&mut c, &legacy_name)?.outcome {
                    OntologyConstraintDropOutcome::Dropped => {}
                    // A documented relate policy refusal means the legacy name
                    // still owns the schema; the entity-scoped declaration
                    // cannot be established, so this is an honest 409, never a
                    // silent skip.
                    OntologyConstraintDropOutcome::Inert => {
                        return Err(SpikeError::Store(StoreError::ConflictError))
                    }
                }
                if let Some(index) = owner {
                    let reconciled_name = compiled_name_for(
                        constraints[index].entity,
                        constraints[index].type_name.as_str(),
                        constraints[index].property.as_str(),
                        constraints[index].kind,
                    );
                    let reconciled_cypher = compiled_cypher_for(
                        constraints[index].entity,
                        constraints[index].type_name.as_str(),
                        constraints[index].property.as_str(),
                        constraints[index].kind,
                    );
                    c.query(&reconciled_cypher)
                        .map_err(map_constraint_declaration_error)?;
                    constraints[index].name = reconciled_name;
                    owner_reconciled = Some(index);
                }
            }
            let validation_label = wiki_annotation_label(&term, entity, type_name);
            self.validate_constraint_against_existing(
                &mut c,
                entity,
                type_name,
                property,
                kind,
                &validation_label,
            )?;
            let cypher = compiled_cypher_for(entity, type_name, property, kind);
            c.query(&cypher).map_err(map_constraint_declaration_error)?;
            let mut next = current_version.saturating_add(1);
            let at = now();
            // L6 — the owner rename is logged at its own version (the log and
            // the registry never diverge), then the caller's new declaration
            // lands at the next version.
            if let Some(index) = owner_reconciled {
                let owner = &constraints[index];
                versions.push(OntologyVersionEntry {
                    version: next,
                    op: "add".to_string(),
                    entity: owner.entity,
                    name: owner.name.clone(),
                    type_name: Some(owner.type_name.clone()),
                    property: Some(owner.property.clone()),
                    kind: Some(owner.kind.as_str().to_string()),
                    at: at.clone(),
                    content_hash: owner.content_hash.clone(),
                    wiki_id: wiki.to_string(),
                });
                next = next.saturating_add(1);
            }
            let declaration = OntologyConstraintDeclaration {
                entity,
                type_name: type_name.to_string(),
                property: property.to_string(),
                kind,
                name: compiled_name.clone(),
                content_hash: content_hash.to_string(),
                version: next,
                at: at.clone(),
                wiki_id: wiki.to_string(),
                forked: false,
                forked_at: None,
            };
            constraints.push(declaration.clone());
            versions.push(OntologyVersionEntry {
                version: next,
                op: "add".to_string(),
                entity,
                name: compiled_name.clone(),
                type_name: Some(type_name.to_string()),
                property: Some(property.to_string()),
                kind: Some(kind.as_str().to_string()),
                at,
                content_hash: content_hash.to_string(),
                wiki_id: wiki.to_string(),
            });
            bound_log(&mut versions);
            self.write_wiki_constraints(&mut c, wiki, next, &constraints, &versions)?;
            Ok(ConstraintPlan::Applied {
                declaration,
                next_version: next,
                constraints,
                versions,
            })
        })();
        match outcome {
            Ok(ConstraintPlan::Unchanged { declaration }) => {
                // The content-identical branch: nothing was written, so no
                // commit and no token (§3.4's explicit non-mutating branch).
                let _ = c.rollback();
                Ok(OntologyConstraintDeclareOutcome::Unchanged { declaration })
            }
            Ok(ConstraintPlan::Provenance { declaration }) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                let token = bookmark
                    .as_deref()
                    .and_then(RelateEngine::commit_seq_of)
                    .unwrap_or(declaration.version);
                self.load_ontology_registry()?;
                self.mark_ontology_dirty();
                Ok(OntologyConstraintDeclareOutcome::Provenance { declaration, token })
            }
            Ok(ConstraintPlan::Applied {
                declaration,
                next_version,
                constraints: _,
                versions: _,
            }) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                let token = bookmark
                    .as_deref()
                    .and_then(RelateEngine::commit_seq_of)
                    .unwrap_or(next_version);
                self.load_ontology_registry()?;
                // **A2-R1b (H1b)** — revalidate on the next validity read.
                self.mark_ontology_dirty();
                Ok(OntologyConstraintDeclareOutcome::Applied { declaration, token })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    // ------------------------------------------------------------------
    // O5 — tombstone and hard remove (spec §6.2/§6.3)
    //
    // There is **no wire route** for either operation in v1 (spec §7 O5: the
    // table stays 28). These store methods are the documented migration
    // surface a test/operator (or a future maintenance unit) drives.
    // ------------------------------------------------------------------

    /// O5 §6.3 — tombstone a type: set `deprecated:true`, append an
    /// `op:"tombstone"` version-log entry and bump the version. New instances
    /// of the type are refused; existing instances remain readable and the
    /// registry stays `valid:true`. A second tombstone is a no-op (no commit,
    /// no bump). An unknown `(entity, name)` is `400 validation_error`.
    #[doc(hidden)]
    pub fn tombstone_ontology_type(&self, entity: OntologyEntity, name: &str) -> SpikeResult<()> {
        let wiki = self.single_wiki_for_test()?;
        self.tombstone_ontology_type_in(&wiki, entity, name)
    }

    /// **OW-11** — the per-wiki tombstone: only that wiki's declaration and log.
    pub fn tombstone_ontology_type_in(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        name: &str,
    ) -> SpikeResult<()> {
        let _guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut c = self.engine.connection()?;
        c.begin()?;
        #[allow(clippy::type_complexity)]
        let outcome = (|| -> SpikeResult<
            Option<(u64, Vec<OntologyTypeDeclaration>, Vec<OntologyVersionEntry>)>,
        > {
            let record = self.read_wiki_record_on(&mut c, wiki)?;
            let current_version = record.version;
            let mut types: Vec<OntologyTypeDeclaration> =
                parse_registry_json_array(record.types.as_deref(), REGISTRY_TYPES_FIELD)?;
            let mut versions: Vec<OntologyVersionEntry> =
                parse_registry_json_array(record.versions.as_deref(), REGISTRY_VERSIONS_FIELD)?;
            let index = types
                .iter()
                .position(|d| d.entity == entity && d.name == name)
                .ok_or_else(|| {
                    SpikeError::Store(StoreError::ValidationError(format!(
                        "ontology type {name:?} is not declared for {} entities",
                        entity.as_str()
                    )))
                })?;
            if types[index].deprecated {
                return Ok(None);
            }
            types[index].deprecated = true;
            let next = current_version.saturating_add(1);
            versions.push(OntologyVersionEntry {
                version: next,
                op: "tombstone".to_string(),
                entity,
                name: name.to_string(),
                type_name: Some(name.to_string()),
                property: None,
                kind: None,
                at: now(),
                content_hash: types[index].content_hash.clone(),
                wiki_id: wiki.to_string(),
            });
            bound_log(&mut versions);
            let types_json = serde_json::to_string(&types).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology declarations do not serialize: {e}"
                )))
            })?;
            let versions_json = serde_json::to_string(&versions).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology version log does not serialize: {e}"
                )))
            })?;
            let mut w = BTreeMap::new();
            w.insert("version".to_string(), Value::Int(next as i64));
            w.insert("types".to_string(), Value::String(types_json.into()));
            w.insert("versions".to_string(), Value::String(versions_json.into()));
            self.write_wiki_fields(&mut c, wiki, w)?;
            Ok(Some((next, types, versions)))
        })();
        match outcome {
            Ok(None) => {
                let _ = c.rollback();
                Ok(())
            }
            Ok(Some((next_version, types, versions))) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                self.ontology_version
                    .store(next_version, std::sync::atomic::Ordering::Release);
                let properties = match self.ontology_properties.lock() {
                    Ok(guard) => guard.clone(),
                    Err(poisoned) => poisoned.into_inner().clone(),
                };
                let constraints = match self.ontology_constraints.lock() {
                    Ok(guard) => guard.clone(),
                    Err(poisoned) => poisoned.into_inner().clone(),
                };
                let _ = (types, properties, constraints, versions);
                self.load_ontology_registry()?;
                // **A2-R1b (H1b)** — revalidate on the next validity read.
                self.mark_ontology_dirty();
                Ok(())
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// O5/M1 §6.3 — hard remove a type. This **is** the breaking-migration
    /// path (§12 residual 1, closed by M1), never an ontology "edit".
    ///
    /// Refused while any instance of the type exists (`400 validation_error`,
    /// unchanged). With zero instances it performs the §6.3 sequence in **one
    /// relate transaction**:
    ///
    /// 1. the type's compiled `ont_*` constraints are **dropped first** —
    ///    `DROP CONSTRAINT <name> IF EXISTS`, measured on this vendored relate:
    ///    the statement exists, is name-addressed, needs no empty label, and
    ///    drops the constraint's backing index with it. A relate *policy*
    ///    refusal (a graph-type-dependent constraint,
    ///    `DependentConstraintManagedIndividually`) falls back to the
    ///    documented **inert** constraint, is recorded as inert, and is never
    ///    claimed as dropped;
    /// 2. `registrySchemaVersion` moves to the migration format (§6.1:
    ///    `1/2 → 3` on a legacy store, `3 → 3` on a store this build created —
    ///    **R9, 2026-12-18**: a migration on the current format records the move
    ///    because no newer record shape exists to version);
    /// 3. a dated migration record — the removed declaration, its properties,
    ///    its constraint declarations and each native constraint's fate — is
    ///    appended to the registry's durable migration log (§6.3);
    /// 4. the declaration and its per-type properties/constraints leave the
    ///    registry, and the version log records its `op:"tombstone"` entry
    ///    (§6.1's closed `add`/`tombstone` vocabulary is unmoved).
    ///
    /// It deletes **no graph data** — the zero-instance gate is what makes that
    /// true — and there is **no wire route** for it in v1 (§5.4): this
    /// store-level method is the documented operator path. The schema DDL and
    /// the registry write share the transaction, so a rollback restores the
    /// dropped constraint (measured).
    #[doc(hidden)]
    pub fn hard_remove_ontology_type(&self, entity: OntologyEntity, name: &str) -> SpikeResult<()> {
        let wiki = self.single_wiki_for_test()?;
        self.hard_remove_ontology_type_in(&wiki, entity, name)
    }

    /// **OW-11/H-2** — the per-wiki hard remove: it reads and writes only that
    /// wiki's record, counts only that wiki's instances, drops only that wiki's
    /// compiled constraints, and records the wiki in the payload.
    pub fn hard_remove_ontology_type_in(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        name: &str,
    ) -> SpikeResult<()> {
        let _guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<Option<OntologyMigrationPlan>> {
            let record = self.read_wiki_record_on(&mut c, wiki)?;
            let store_record = self.read_registry_record_on(&mut c)?;
            let current_version = record.version;
            let schema_from = store_record.rsv.unwrap_or(REGISTRY_SCHEMA_VERSION_CURRENT);
            let mut types: Vec<OntologyTypeDeclaration> =
                parse_registry_json_array(record.types.as_deref(), REGISTRY_TYPES_FIELD)?;
            let mut properties: Vec<OntologyPropertyDeclaration> =
                parse_registry_json_array(record.properties.as_deref(), REGISTRY_PROPERTIES_FIELD)?;
            let mut constraints: Vec<OntologyConstraintDeclaration> = parse_registry_json_array(
                record.constraints.as_deref(),
                REGISTRY_CONSTRAINTS_FIELD,
            )?;
            let mut versions: Vec<OntologyVersionEntry> =
                parse_registry_json_array(record.versions.as_deref(), REGISTRY_VERSIONS_FIELD)?;
            let mut migrations: Vec<OntologyMigrationRecord> = parse_registry_json_array(
                store_record.migrations.as_deref(),
                REGISTRY_MIGRATIONS_FIELD,
            )?;
            let index = types
                .iter()
                .position(|d| d.entity == entity && d.name == name)
                .ok_or_else(|| {
                    SpikeError::Store(StoreError::ValidationError(format!(
                        "ontology type {name:?} is not declared for {} entities",
                        entity.as_str()
                    )))
                })?;
            // Refuse while any instance of THIS entity exists: the shared
            // annotation label may also carry the other entity's instances.
            let term = wiki_term(wiki).unwrap_or_default();
            let label = wiki_annotation_label(&term, entity, name);
            let mut count_params = BTreeMap::new();
            count_params.insert("entity".to_string(), Value::String(entity.as_str().into()));
            let counts = self.engine.write(
                &mut c,
                &format!("MATCH (v:{label}) WHERE v.entity = $entity RETURN count(v) AS n"),
                count_params,
            )?;
            let instances = counts
                .rows
                .first()
                .and_then(|row| as_i64(&row[0]))
                .unwrap_or(0);
            if instances > 0 {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology type {name:?} cannot be hard-removed while {instances} \
                     {} instance(s) exist",
                    entity.as_str()
                ))));
            }
            let removed_type = types.remove(index);
            let removed_properties: Vec<OntologyPropertyDeclaration> = properties
                .iter()
                .filter(|d| d.entity == entity && d.type_name == name)
                .cloned()
                .collect();
            let removed_constraints: Vec<OntologyConstraintDeclaration> = constraints
                .iter()
                .filter(|d| d.entity == entity && d.type_name == name)
                .cloned()
                .collect();
            // (b) §6.3: the native constraint DDL goes **first**, before the
            // registry forgets the declaration. The names are the validated
            // compiled `ont_*` identifiers, never raw input; the statement is
            // name-addressed and `IF EXISTS` makes a repeated migration a
            // no-op. The drop shares the transaction with the registry write.
            let mut native_constraints: Vec<OntologyConstraintDrop> =
                Vec::with_capacity(removed_constraints.len());
            for declaration in &removed_constraints {
                native_constraints.push(self.drop_compiled_constraint(&mut c, &declaration.name)?);
            }
            properties.retain(|d| !(d.entity == entity && d.type_name == name));
            constraints.retain(|d| !(d.entity == entity && d.type_name == name));
            let next = current_version.saturating_add(1);
            let at = now();
            versions.push(OntologyVersionEntry {
                version: next,
                op: "tombstone".to_string(),
                entity,
                name: name.to_string(),
                type_name: Some(name.to_string()),
                property: None,
                kind: None,
                at: at.clone(),
                content_hash: removed_type.content_hash.clone(),
                wiki_id: wiki.to_string(),
            });
            bound_log(&mut versions);
            // (c) the format moves to this build's migration generation (§6.1,
            // B1): a store below it jumps to 3 because the code that performs
            // the migration already writes the entity-scoped label/record shape;
            // a store already at the cap records `3 → 3` and no new format is
            // minted.
            let schema_to = schema_from.max(REGISTRY_SCHEMA_VERSION_MIGRATED);
            migrations.push(OntologyMigrationRecord {
                kind: OntologyMigrationKind::HardRemove,
                at,
                version: next,
                schema_version_from: schema_from,
                schema_version_to: schema_to,
                removed: Some(OntologyMigrationRemovals {
                    wiki_id: wiki.to_string(),
                    removed_type,
                    properties: removed_properties,
                    constraints: removed_constraints,
                    native_constraints,
                }),
                renamed: None,
                label_scope: None,
                wiki_scope: None,
            });
            bound_log(&mut migrations);
            let types_json = serde_json::to_string(&types).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology declarations do not serialize: {e}"
                )))
            })?;
            let properties_json = serde_json::to_string(&properties).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology property declarations do not serialize: {e}"
                )))
            })?;
            let constraints_json = serde_json::to_string(&constraints).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology constraint declarations do not serialize: {e}"
                )))
            })?;
            let versions_json = serde_json::to_string(&versions).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology version log does not serialize: {e}"
                )))
            })?;
            let migrations_json = serde_json::to_string(&migrations).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology migration log does not serialize: {e}"
                )))
            })?;
            let mut w = BTreeMap::new();
            w.insert("version".to_string(), Value::Int(next as i64));
            w.insert("types".to_string(), Value::String(types_json.into()));
            w.insert(
                "properties".to_string(),
                Value::String(properties_json.into()),
            );
            w.insert(
                "constraints".to_string(),
                Value::String(constraints_json.into()),
            );
            w.insert("versions".to_string(), Value::String(versions_json.into()));
            self.write_wiki_fields(&mut c, wiki, w)?;
            let mut sw = BTreeMap::new();
            sw.insert(
                "name".to_string(),
                Value::String(crate::ontology::REGISTRY_META_NAME.into()),
            );
            sw.insert(
                "registry_schema_version".to_string(),
                Value::Int(i64::from(schema_to)),
            );
            sw.insert(
                "migrations".to_string(),
                Value::String(migrations_json.into()),
            );
            self.engine.write(
                &mut c,
                "MATCH (m:Meta {name: $name}) \
                 SET m.registry_schema_version = $registry_schema_version, \
                     m.migrations = $migrations",
                sw,
            )?;
            Ok(Some(OntologyMigrationPlan {
                next_version: next,
                schema_version: schema_to,
                types,
                properties,
                constraints,
                versions,
                migrations,
            }))
        })();
        match outcome {
            Ok(Some(plan)) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                self.ontology_version
                    .store(plan.next_version, std::sync::atomic::Ordering::Release);
                self.ontology_schema_version
                    .store(plan.schema_version, std::sync::atomic::Ordering::Release);
                match self.ontology_migrations.lock() {
                    Ok(mut slot) => *slot = plan.migrations,
                    Err(poisoned) => *poisoned.into_inner() = plan.migrations,
                }
                let _ = plan;
                self.load_ontology_registry()?;
                // A removal can expose an annotation label as undeclared.
                self.refresh_ontology_validation();
                Ok(())
            }
            Ok(None) => {
                let _ = c.rollback();
                Ok(())
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// M2 §6.2/§6.3 — **rename** a custom type: the caller has already declared
    /// the new type (`to`) and its properties/constraints (the add-new half);
    /// this migration does the rest — tombstone the old type and move its
    /// instances — in **one relate transaction**, because a rename touches data,
    /// not just metadata (§6.3's closing rule).
    ///
    /// Sequence (every refusal happens before the first write; a refusal writes
    /// nothing):
    ///
    /// 1. **Validate** — both declarations exist for `entity`, `from != to`, `to`
    ///    is not one of the reserved names, neither type is tombstoned (except
    ///    the exact recorded repeat, below), every stored column of `:Ont_<from>`
    ///    is declared on `to` with the **same** value type, every required `to`
    ///    property is present or defaultable, the moved values satisfy `to`'s
    ///    declared `unique`/`exists`/`key` constraints, and no existing
    ///    `:Ont_<to>` record already carries one of the moved identities (that
    ///    one is the `409 conflict`).
    /// 2. **Drop first** — each of `from`'s compiled `ont_*` constraints through
    ///    M1's measured `DROP CONSTRAINT <name> IF EXISTS` (§6.3), recorded
    ///    `dropped`/`inert`. `to`'s constraints were declared in the add-new half
    ///    and are neither dropped nor recreated: the rename only ever drops the
    ///    **old** type's, and `CREATE CONSTRAINT … IF NOT EXISTS` would be a
    ///    no-op anyway.
    /// 3. **Move** — `SET v:Ont_<to>` + `REMOVE v:Ont_<from>` on every annotation
    ///    row of the type, in one statement, so the identity, the node/edge ids
    ///    and every stored value are **preserved** (a re-label, not a copy and
    ///    not a delete/re-create); a required `to` default is materialized in the
    ///    same `SET` so the new label is validated against complete rows. The
    ///    statement's own `count(v)` is the record's `moved`.
    /// 4. **Tombstone** — `from.deprecated = true` plus one `op:"tombstone"`
    ///    version-log entry and one version bump; `from`'s constraint
    ///    declarations leave the registry (their native DDL is gone, so serving
    ///    them would claim enforcement that no longer exists — the record keeps
    ///    them) while its property declarations stay (the type still exists,
    ///    deprecated; §6.3's tombstone keeps the declaration).
    /// 5. **Format + record** — `registrySchemaVersion` moves to the migration
    ///    format (§6.1; `1/2 → 3` on a legacy store and `3 → 3` on one already
    ///    at the current format — R9) and a dated
    ///    `{kind:"rename", renamed:{from, to, moved, nativeConstraints[]}}`
    ///    record joins the durable migration log.
    ///
    /// A **repeated identical** migration is a no-op: the `from` type is already
    /// tombstoned by the record naming the same `to`, so no row moves, no version
    /// bumps and no second record is appended. Renaming an absent type, or one
    /// tombstoned by anything else, is `400 validation_error`; the reserved seven
    /// are never targets. There is **no wire route** for this (§5.4): it is the
    /// documented store-level operator path.
    #[doc(hidden)]
    pub fn migrate_rename_ontology_type(
        &self,
        entity: OntologyEntity,
        from: &str,
        to: &str,
    ) -> SpikeResult<()> {
        let wiki = self.single_wiki_for_test()?;
        self.migrate_rename_ontology_type_in(&wiki, entity, from, to)
    }

    /// **OW-11/H-2** — the per-wiki rename: both declarations, the rows and the
    /// compiled constraints are read/moved inside that wiki's record and labels;
    /// the record carries the wiki.
    pub fn migrate_rename_ontology_type_in(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        from: &str,
        to: &str,
    ) -> SpikeResult<()> {
        let _guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<Option<OntologyMigrationPlan>> {
            let record = self.read_wiki_record_on(&mut c, wiki)?;
            let store_record = self.read_registry_record_on(&mut c)?;
            let current_version = record.version;
            let schema_from = store_record.rsv.unwrap_or(REGISTRY_SCHEMA_VERSION_CURRENT);
            let mut types: Vec<OntologyTypeDeclaration> =
                parse_registry_json_array(record.types.as_deref(), REGISTRY_TYPES_FIELD)?;
            let properties: Vec<OntologyPropertyDeclaration> =
                parse_registry_json_array(record.properties.as_deref(), REGISTRY_PROPERTIES_FIELD)?;
            let mut constraints: Vec<OntologyConstraintDeclaration> = parse_registry_json_array(
                record.constraints.as_deref(),
                REGISTRY_CONSTRAINTS_FIELD,
            )?;
            let mut versions: Vec<OntologyVersionEntry> =
                parse_registry_json_array(record.versions.as_deref(), REGISTRY_VERSIONS_FIELD)?;
            let mut migrations: Vec<OntologyMigrationRecord> = parse_registry_json_array(
                store_record.migrations.as_deref(),
                REGISTRY_MIGRATIONS_FIELD,
            )?;
            let declaration_error =
                |message: String| SpikeError::Store(StoreError::ValidationError(message));
            // (1) the self/target rules first, so a reserved target is named as
            // reserved rather than as "not declared".
            if from == to {
                return Err(declaration_error(format!(
                    "ontology type {from:?} cannot be renamed onto itself"
                )));
            }
            if is_reserved_type_name(to) {
                return Err(declaration_error(format!(
                    "ontology type {to:?} is reserved and is never a rename target"
                )));
            }
            // (1) both declarations exist for this entity.
            let from_index = types
                .iter()
                .position(|d| d.entity == entity && d.name == from)
                .ok_or_else(|| {
                    declaration_error(format!(
                        "ontology type {from:?} is not declared for {} entities",
                        entity.as_str()
                    ))
                })?;
            let to_index = types
                .iter()
                .position(|d| d.entity == entity && d.name == to)
                .ok_or_else(|| {
                    declaration_error(format!(
                        "ontology type {to:?} is not declared for {} entities; the new type and \
                         its properties/constraints are the caller's add-new half and must be \
                         declared before the rename",
                        entity.as_str()
                    ))
                })?;
            if types[from_index].deprecated {
                // The one idempotent case: the recorded rename already names
                // this exact (from, to) pair. Nothing moves, nothing bumps.
                let repeated = migrations.iter().rev().any(|record| {
                    record.kind == OntologyMigrationKind::Rename
                        && record
                            .renamed
                            .as_ref()
                            .is_some_and(|renamed| renamed.from == from && renamed.to == to)
                });
                if repeated {
                    return Ok(None);
                }
                return Err(declaration_error(format!(
                    "ontology type {from:?} is deprecated; a tombstoned type is not an active \
                     rename source"
                )));
            }
            if types[to_index].deprecated {
                return Err(declaration_error(format!(
                    "ontology type {to:?} is deprecated and refuses renamed instances"
                )));
            }
            let from_properties: Vec<OntologyPropertyDeclaration> = properties
                .iter()
                .filter(|d| d.entity == entity && d.type_name == from)
                .cloned()
                .collect();
            let to_properties: Vec<OntologyPropertyDeclaration> = properties
                .iter()
                .filter(|d| d.entity == entity && d.type_name == to)
                .cloned()
                .collect();
            let from_constraints: Vec<OntologyConstraintDeclaration> = constraints
                .iter()
                .filter(|d| d.entity == entity && d.type_name == from)
                .cloned()
                .collect();
            let to_constraints: Vec<OntologyConstraintDeclaration> = constraints
                .iter()
                .filter(|d| d.entity == entity && d.type_name == to)
                .cloned()
                .collect();
            let term = wiki_term(wiki).unwrap_or_default();
            let label_from = wiki_annotation_label(&term, entity, from);
            let label_to = wiki_annotation_label(&term, entity, to);

            // (1a) every stored column of `:Ont_<from>` must be declared on `to`
            // with the same value type — measured from the rows themselves, not
            // from the declarations alone, so a hand-edited store is refused
            // rather than silently carrying an undeclared column across.
            let mut key_params = BTreeMap::new();
            key_params.insert("entity".to_string(), Value::String(entity.as_str().into()));
            let key_rows = self.engine.write(
                &mut c,
                &format!(
                    "MATCH (v:{label_from}) WHERE v.entity = $entity \
                     RETURN DISTINCT keys(v) AS annotation_keys"
                ),
                key_params,
            )?;
            let mut stored_columns: Vec<String> = Vec::new();
            for key_row in &key_rows.rows {
                for key in as_str_list(&key_row[0]) {
                    if !ANNOTATION_IDENTITY_COLUMNS.contains(&key.as_str())
                        && !stored_columns.contains(&key)
                    {
                        stored_columns.push(key);
                    }
                }
            }
            stored_columns.sort();
            for column in &stored_columns {
                let Some(target) = to_properties.iter().find(|d| &d.name == column) else {
                    return Err(declaration_error(format!(
                        "ontology type rename {from:?} -> {to:?} cannot carry the stored column \
                         {column:?}: it is not declared on {to:?}"
                    )));
                };
                let Some(source) = from_properties.iter().find(|d| &d.name == column) else {
                    return Err(declaration_error(format!(
                        "ontology type rename {from:?} -> {to:?} cannot carry the stored column \
                         {column:?}: it is not declared on {from:?}, so its value type cannot be \
                         proven compatible"
                    )));
                };
                if source.value_type != target.value_type {
                    return Err(declaration_error(format!(
                        "ontology type rename {from:?} -> {to:?} cannot carry the column \
                         {column:?}: {from:?} declares {} but {to:?} declares {}",
                        source.value_type.as_str(),
                        target.value_type.as_str()
                    )));
                }
            }
            // (1b) every required `to` property is present or defaultable. A
            // default is materialized on the moved rows, which is also what the
            // §6.4 validator accepts (a materialized default counts as present).
            let mut defaults: Vec<(String, Value)> = Vec::new();
            for declaration in &to_properties {
                if !declaration.required {
                    continue;
                }
                match &declaration.default {
                    Some(default) => defaults.push((
                        declaration.name.clone(),
                        json_to_stored_value(declaration.value_type, default),
                    )),
                    None => {
                        if !from_properties.iter().any(|d| d.name == declaration.name) {
                            return Err(declaration_error(format!(
                                "ontology type rename {from:?} -> {to:?} cannot satisfy the \
                                 required property {:?}: {to:?} declares it required with no \
                                 default and {from:?} never declares it",
                                declaration.name
                            )));
                        }
                        let missing = self.count_annotations_missing_property(
                            &mut c,
                            &label_from,
                            entity,
                            &declaration.name,
                            None,
                        )?;
                        if missing > 0 {
                            return Err(declaration_error(format!(
                                "ontology type rename {from:?} -> {to:?} cannot satisfy the \
                                 required property {:?}: {missing} {} instance(s) lack it and it \
                                 has no default",
                                declaration.name,
                                entity.as_str()
                            )));
                        }
                    }
                }
            }
            // (1c) `to`'s already-declared constraints must hold over the moved
            // values. This is the deterministic 400 in front of the native
            // constraint that would otherwise abort the relabel with relate's own
            // text; the native constraint stays the atomic backstop.
            for constraint in &to_constraints {
                let property = constraint.property.as_str();
                let default = defaults
                    .iter()
                    .find(|(name, _)| name == property)
                    .map(|(_, value)| value.clone());
                if constraint.kind.requires_presence() {
                    let missing = self.count_annotations_missing_property(
                        &mut c,
                        &label_from,
                        entity,
                        property,
                        default.as_ref(),
                    )?;
                    if missing > 0 {
                        return Err(declaration_error(format!(
                            "ontology {} constraint {:?} on {to}.{property} would be violated by \
                             {missing} renamed instance(s) without the property",
                            constraint.kind.as_str(),
                            constraint.name
                        )));
                    }
                }
                if constraint.kind.requires_uniqueness() {
                    let mut uniqueness_params = BTreeMap::new();
                    uniqueness_params
                        .insert("entity".to_string(), Value::String(entity.as_str().into()));
                    let value_expr = match &default {
                        Some(value) => {
                            uniqueness_params.insert("default".to_string(), value.clone());
                            format!("coalesce(v.{property}, $default)")
                        }
                        None => format!("v.{property}"),
                    };
                    let counts = self.engine.write(
                        &mut c,
                        &format!(
                            "MATCH (v:{label_from}) WHERE v.entity = $entity AND \
                             {value_expr} IS NOT NULL \
                             RETURN count(v) AS total, count(DISTINCT {value_expr}) AS distinct_values"
                        ),
                        uniqueness_params,
                    )?;
                    let total = counts
                        .rows
                        .first()
                        .and_then(|row| as_i64(&row[0]))
                        .unwrap_or(0);
                    let distinct = counts
                        .rows
                        .first()
                        .and_then(|row| as_i64(&row[1]))
                        .unwrap_or(0);
                    let clash_expr = match &default {
                        Some(_) => format!("coalesce(a.{property}, $default)"),
                        None => format!("a.{property}"),
                    };
                    let mut cross_params = BTreeMap::new();
                    cross_params
                        .insert("entity".to_string(), Value::String(entity.as_str().into()));
                    if let Some(value) = &default {
                        cross_params.insert("default".to_string(), value.clone());
                    }
                    let cross = self.engine.write(
                        &mut c,
                        &format!(
                            "MATCH (a:{label_from}) WHERE a.entity = $entity AND \
                             {clash_expr} IS NOT NULL \
                             MATCH (b:{label_to}) WHERE b.entity = $entity AND \
                             b.{property} = {clash_expr} \
                             RETURN count(a) AS n"
                        ),
                        cross_params,
                    )?;
                    let clashing = cross
                        .rows
                        .first()
                        .and_then(|row| as_i64(&row[0]))
                        .unwrap_or(0);
                    if total != distinct || clashing > 0 {
                        return Err(declaration_error(format!(
                            "ontology {} constraint {:?} on {to}.{property} would be violated by \
                             the renamed values ({total} instance(s), {distinct} distinct)",
                            constraint.kind.as_str(),
                            constraint.name
                        )));
                    }
                }
            }
            // (1d) a target annotation identity already exists: the rename would
            // have to merge two records for one graph identity, which the
            // content-addressed annotation model never allows.
            let mut conflict_params = BTreeMap::new();
            conflict_params.insert("entity".to_string(), Value::String(entity.as_str().into()));
            let identity_predicate = match entity {
                OntologyEntity::Node => "b.doc_id = a.doc_id AND b.node_id = a.node_id",
                OntologyEntity::Relationship => "b.edge_key = a.edge_key",
            };
            let conflicts = self.engine.write(
                &mut c,
                &format!(
                    "MATCH (a:{label_from}) WHERE a.entity = $entity \
                     MATCH (b:{label_to}) WHERE b.entity = $entity AND {identity_predicate} \
                     RETURN count(a) AS n"
                ),
                conflict_params,
            )?;
            let clashing_identities = conflicts
                .rows
                .first()
                .and_then(|row| as_i64(&row[0]))
                .unwrap_or(0);
            if clashing_identities > 0 {
                return Err(SpikeError::Store(StoreError::ConflictError));
            }

            // (2) the old type's native constraints go **first**, before the
            // registry forgets (or the data leaves) the declaration.
            let removed_type = types[from_index].clone();
            let mut native_constraints: Vec<OntologyConstraintDrop> =
                Vec::with_capacity(from_constraints.len());
            for declaration in &from_constraints {
                native_constraints.push(self.drop_compiled_constraint(&mut c, &declaration.name)?);
            }

            // (3) the move: re-label in place, materializing required defaults
            // before the new label is present so the label-add validation sees
            // complete rows. Identity and values are preserved by construction.
            let mut move_params = BTreeMap::new();
            move_params.insert("entity".to_string(), Value::String(entity.as_str().into()));
            let mut set_items: Vec<String> = Vec::new();
            for (index, (property, value)) in defaults.iter().enumerate() {
                let param = format!("default{index}");
                set_items.push(format!("v.{property} = coalesce(v.{property}, ${param})"));
                move_params.insert(param, value.clone());
            }
            set_items.push(format!("v:{label_to}"));
            let moved_rows = self
                .engine
                .write(
                    &mut c,
                    &format!(
                        "MATCH (v:{label_from}) WHERE v.entity = $entity SET {} \
                         REMOVE v:{label_from} RETURN count(v) AS moved",
                        set_items.join(", ")
                    ),
                    move_params,
                )
                .map_err(map_constraint_write_error)?;
            let moved = moved_rows
                .rows
                .first()
                .and_then(|row| as_i64(&row[0]))
                .unwrap_or(0)
                .max(0) as u64;

            // (4) tombstone the old declaration. Its constraint declarations are
            // dropped from the registry with the DDL (the record keeps them); its
            // property declarations stay with the (still existing) type.
            types[from_index].deprecated = true;
            constraints.retain(|d| !(d.entity == entity && d.type_name == from));
            let next = current_version.saturating_add(1);
            let at = now();
            versions.push(OntologyVersionEntry {
                version: next,
                op: "tombstone".to_string(),
                entity,
                name: from.to_string(),
                type_name: Some(from.to_string()),
                property: None,
                kind: None,
                at: at.clone(),
                content_hash: removed_type.content_hash.clone(),
                wiki_id: wiki.to_string(),
            });
            bound_log(&mut versions);

            // (5) the format and the durable record. A store below this build's
            // generation jumps to 3 (the entity-scoped label/record shape is
            // already written by this code); a store at the cap records `3 → 3`.
            let schema_to = schema_from.max(REGISTRY_SCHEMA_VERSION_MIGRATED);
            migrations.push(OntologyMigrationRecord {
                kind: OntologyMigrationKind::Rename,
                at,
                version: next,
                schema_version_from: schema_from,
                schema_version_to: schema_to,
                removed: None,
                renamed: Some(OntologyMigrationRename {
                    wiki_id: wiki.to_string(),
                    from: from.to_string(),
                    to: to.to_string(),
                    moved,
                    native_constraints,
                }),
                label_scope: None,
                wiki_scope: None,
            });
            bound_log(&mut migrations);
            let types_json = serde_json::to_string(&types).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology declarations do not serialize: {e}"
                )))
            })?;
            let properties_json = serde_json::to_string(&properties).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology property declarations do not serialize: {e}"
                )))
            })?;
            let constraints_json = serde_json::to_string(&constraints).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology constraint declarations do not serialize: {e}"
                )))
            })?;
            let versions_json = serde_json::to_string(&versions).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology version log does not serialize: {e}"
                )))
            })?;
            let migrations_json = serde_json::to_string(&migrations).map_err(|e| {
                SpikeError::Relate(relate::Error::Semantic(format!(
                    "the ontology migration log does not serialize: {e}"
                )))
            })?;
            let mut w = BTreeMap::new();
            w.insert("version".to_string(), Value::Int(next as i64));
            w.insert("types".to_string(), Value::String(types_json.into()));
            w.insert(
                "properties".to_string(),
                Value::String(properties_json.into()),
            );
            w.insert(
                "constraints".to_string(),
                Value::String(constraints_json.into()),
            );
            w.insert("versions".to_string(), Value::String(versions_json.into()));
            self.write_wiki_fields(&mut c, wiki, w)?;
            let mut sw = BTreeMap::new();
            sw.insert(
                "name".to_string(),
                Value::String(crate::ontology::REGISTRY_META_NAME.into()),
            );
            sw.insert(
                "registry_schema_version".to_string(),
                Value::Int(i64::from(schema_to)),
            );
            sw.insert(
                "migrations".to_string(),
                Value::String(migrations_json.into()),
            );
            self.engine.write(
                &mut c,
                "MATCH (m:Meta {name: $name}) \
                 SET m.registry_schema_version = $registry_schema_version, \
                     m.migrations = $migrations",
                sw,
            )?;
            Ok(Some(OntologyMigrationPlan {
                next_version: next,
                schema_version: schema_to,
                types,
                properties,
                constraints,
                versions,
                migrations,
            }))
        })();
        match outcome {
            Ok(Some(plan)) => {
                let bookmark = self.commit(&mut c)?;
                self.engine.record_bookmark(bookmark.clone());
                self.ontology_version
                    .store(plan.next_version, std::sync::atomic::Ordering::Release);
                self.ontology_schema_version
                    .store(plan.schema_version, std::sync::atomic::Ordering::Release);
                match self.ontology_migrations.lock() {
                    Ok(mut slot) => *slot = plan.migrations,
                    Err(poisoned) => *poisoned.into_inner() = plan.migrations,
                }
                let _ = plan;
                self.load_ontology_registry()?;
                // The moved rows now sit under `to`'s declarations; re-run the
                // §6.4 check so a rename can never leave a silent `valid:true`.
                self.refresh_ontology_validation();
                Ok(())
            }
            Ok(None) => {
                let _ = c.rollback();
                Ok(())
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// M2 — count the annotations on a label whose `property` is absent, after
    /// the one default a rename materializes (a required `to` property with a
    /// default). One query shape for the required-property gate and the
    /// `exists`/`key` pre-check, so the two cannot disagree.
    fn count_annotations_missing_property(
        &self,
        c: &mut relate::Connection,
        label: &str,
        entity: OntologyEntity,
        property: &str,
        default: Option<&Value>,
    ) -> SpikeResult<u64> {
        let mut params = BTreeMap::new();
        params.insert("entity".to_string(), Value::String(entity.as_str().into()));
        let predicate = match default {
            Some(value) => {
                params.insert("default".to_string(), value.clone());
                format!("coalesce(v.{property}, $default) IS NULL")
            }
            None => format!("v.{property} IS NULL"),
        };
        let r = self.engine.write(
            c,
            &format!(
                "MATCH (v:{label}) WHERE v.entity = $entity AND {predicate} \
                 RETURN count(v) AS n"
            ),
            params,
        )?;
        Ok(r.rows
            .first()
            .and_then(|row| as_i64(&row[0]))
            .unwrap_or(0)
            .max(0) as u64)
    }

    /// **A2-R1a (H1)** — the §5.6 shape for a `required:true` property: every
    /// existing annotation of the type (for this entity) that lacks the column,
    /// rendered as an identity. The declaration path refuses 400 with this list
    /// when there is no default; with a default it materializes the default on
    /// the same rows in the declaration transaction instead.
    fn collect_annotations_missing_property(
        &self,
        c: &mut relate::Connection,
        label: &str,
        entity: OntologyEntity,
        property: &str,
    ) -> SpikeResult<Vec<String>> {
        let mut params = BTreeMap::new();
        params.insert("entity".to_string(), Value::String(entity.as_str().into()));
        let r = self.engine.write(
            c,
            &format!(
                "MATCH (v:{label}) WHERE v.entity = $entity AND v.{property} IS NULL \
                 RETURN v.entity AS entity, v.doc_id AS doc, v.node_id AS node, \
                        v.src_doc AS sd, v.src_node AS sn, v.tgt_doc AS td, v.tgt_node AS tn, \
                        v.kind AS kind, v.relation_type AS rt"
            ),
            params,
        )?;
        Ok(r.rows.iter().map(|row| render_identity_row(row)).collect())
    }

    /// A1 — whether a native constraint with `name` is currently in the schema.
    /// Read-only (`SHOW CONSTRAINTS`), used by the declaration path's legacy
    /// reconciliation so a fresh store never issues a pointless DROP.
    fn native_constraint_present(
        &self,
        c: &mut relate::Connection,
        name: &str,
    ) -> SpikeResult<bool> {
        let result = self.engine.write(c, "SHOW CONSTRAINTS", BTreeMap::new())?;
        let Some(index) = result
            .header
            .columns
            .iter()
            .position(|column| column == "name")
        else {
            return Ok(false);
        };
        Ok(result
            .rows
            .iter()
            .filter_map(|row| row[index].as_string())
            .any(|existing| existing == name))
    }

    /// §6.3 step (b) — drop one compiled `ont_*` constraint on the caller's
    /// connection (the migration's transaction). The name is a validated
    /// compiled identifier, never raw input. A measured drop records
    /// `Dropped`; a **documented** relate refusal records `Inert` (the
    /// constraint stays in the schema, inert, and the record says so — never a
    /// faked drop); any other fault propagates so the migration rolls back.
    fn drop_compiled_constraint(
        &self,
        c: &mut relate::Connection,
        name: &str,
    ) -> SpikeResult<OntologyConstraintDrop> {
        let ddl = format!("DROP CONSTRAINT {name} IF EXISTS");
        match self.engine.write(c, &ddl, BTreeMap::new()) {
            Ok(_) => Ok(OntologyConstraintDrop {
                name: name.to_string(),
                outcome: OntologyConstraintDropOutcome::Dropped,
                detail: None,
            }),
            Err(error) if is_inert_drop_refusal(&error) => Ok(OntologyConstraintDrop {
                name: name.to_string(),
                outcome: OntologyConstraintDropOutcome::Inert,
                detail: Some(error.to_string()),
            }),
            Err(error) => Err(SpikeError::Store(StoreError::ValidationError(format!(
                "the compiled ontology constraint {name:?} could not be dropped and the \
                 refusal is not a documented inert fallback: {error}"
            )))),
        }
    }

    /// §5.6 — validate the existing annotation set before creating a
    /// constraint. `exists`/`key` refuse (400) when an existing annotation
    /// lacks the property, listing the offending identities; `unique`/`key`
    /// refuse (400) when existing non-null values already collide. The check is
    /// label-scoped because the compiled constraint is, and the label is
    /// entity-scoped (B1), so a node declaration never validates against the
    /// relationship type's rows.
    #[allow(clippy::too_many_arguments)]
    fn validate_constraint_against_existing(
        &self,
        c: &mut relate::Connection,
        _entity: OntologyEntity,
        type_name: &str,
        property: &str,
        kind: OntologyConstraintKind,
        label: &str,
    ) -> SpikeResult<()> {
        if kind.requires_presence() {
            let query = format!(
                "MATCH (v:{label}) WHERE v.{property} IS NULL \
                 RETURN v.entity AS entity, v.doc_id AS doc, v.node_id AS node, \
                        v.src_doc AS sd, v.src_node AS sn, v.tgt_doc AS td, v.tgt_node AS tn, \
                        v.kind AS kind, v.relation_type AS rt"
            );
            let r = self.engine.write(c, &query, BTreeMap::new())?;
            if !r.rows.is_empty() {
                let identities: Vec<String> =
                    r.rows.iter().map(|row| render_identity_row(row)).collect();
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology {} constraint on {type_name}.{property} would be violated by \
                     existing instances without the property: {}",
                    kind.as_str(),
                    identities.join(", ")
                ))));
            }
        }
        if kind.requires_uniqueness() {
            let query = format!(
                "MATCH (v:{label}) WHERE v.{property} IS NOT NULL \
                 WITH v.{property} AS value, count(v) AS n WHERE n > 1 \
                 RETURN value AS value, n AS n"
            );
            let r = self.engine.write(c, &query, BTreeMap::new())?;
            if !r.rows.is_empty() {
                let values: Vec<String> =
                    r.rows.iter().map(|row| format!("{:?}", row[0])).collect();
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology {} constraint on {type_name}.{property} would be violated by \
                     existing duplicate values: {}",
                    kind.as_str(),
                    values.join(", ")
                ))));
            }
        }
        Ok(())
    }

    /// O3 test seam — seed one property declaration with an explicit content
    /// hash so the "same key, different definition ⇒ 409" branch is reachable
    /// without adding a definition term to the wire contract. Mirrors O2's
    /// `seed_ontology_type_for_test`.
    #[doc(hidden)]
    pub fn seed_ontology_property_for_test(
        &self,
        entity: OntologyEntity,
        type_name: &str,
        name: &str,
        content_hash: &str,
    ) -> SpikeResult<()> {
        // Ensure the type exists so the seed exercises the conflict branch, not
        // the unknown-type refusal.
        let _ = self.declare_ontology_type(entity, type_name)?;
        let value_type = OntologyValueType::String;
        let wiki = self.single_wiki_for_test()?;
        match self.declare_ontology_property_wiki(
            &wiki,
            entity,
            type_name,
            name,
            value_type,
            false,
            None,
            content_hash,
        )? {
            OntologyPropertyDeclareOutcome::Applied { .. }
            | OntologyPropertyDeclareOutcome::Provenance { .. } => Ok(()),
            OntologyPropertyDeclareOutcome::Unchanged { .. } => Err(SpikeError::Store(
                StoreError::ValidationError("the seeded property already exists".into()),
            )),
        }
    }

    /// O3 — the one instance-write boundary (spec §4.4). Validation order:
    /// type exists (and is usable); identity exists in the graph; every
    /// supplied property is declared for the type; every value matches its
    /// declared type; required properties are present or defaulted; then the
    /// O4 constraint hook. **A refusal writes nothing and returns no token.**
    ///
    /// The annotation is a separate type-scoped record (`:Ont_<Type>`) keyed by
    /// graph identity. It is never a `Node`/`Edge` field and never writes
    /// `n.kind`/`e.kind`; the validated §9 Q1 grammar makes interpolating the
    /// label and property names into Cypher safe (values stay parameters).
    #[doc(hidden)]
    pub fn assign_ontology_instance(
        &self,
        entity: OntologyEntity,
        type_name: &str,
        identity: &OntologyIdentity,
        supplied: &BTreeMap<String, serde_json::Value>,
    ) -> SpikeResult<OntologyInstanceWriteOutcome> {
        self.assign_ontology_instance_scoped(entity, type_name, identity, supplied)
    }

    /// **`ONTOLOGY-WIKI-SCOPED` OW-6/OW-9** — the wire's instance write: the
    /// wiki is **derived from the document**, never an argument (a node from its
    /// document, an edge from its source document), and the type is looked up in
    /// *that* wiki's registry.
    pub fn assign_ontology_instance_scoped(
        &self,
        entity: OntologyEntity,
        type_name: &str,
        identity: &OntologyIdentity,
        supplied: &BTreeMap<String, serde_json::Value>,
    ) -> SpikeResult<OntologyInstanceWriteOutcome> {
        let _guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut c = self.engine.connection()?;
        let document_id = match identity {
            OntologyIdentity::Node { document_id, .. } => DocumentId(document_id.clone()),
            OntologyIdentity::Relationship(edge) => DocumentId(edge.source_document_id.0.clone()),
        };
        let wiki = self.doc_wiki_on(&mut c, &document_id)?.ok_or_else(|| {
            SpikeError::Store(StoreError::ValidationError(format!(
                "ontology instance document {} does not exist or carries no wiki",
                document_id.0
            )))
        })?;
        if self.ontology_invalid_for(&wiki) {
            return Err(SpikeError::Store(StoreError::EngineUnavailable));
        }
        c.begin()?;
        let instance = match self
            .assign_ontology_instance_tx(&mut c, &wiki, entity, type_name, identity, supplied)
        {
            Ok(instance) => instance,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        // The version bump was written inside `assign_ontology_instance_tx`'s
        // transaction; read it before the commit so the served cache can be
        // refreshed from the exact number that landed.
        let bumped = self.read_wiki_record_on(&mut c, &wiki)?.version;
        let bookmark = self.commit(&mut c)?;
        self.engine.record_bookmark(bookmark.clone());
        self.set_ontology_wiki_version(&wiki, bumped);
        self.mark_ontology_dirty();
        let token = bookmark
            .as_deref()
            .and_then(RelateEngine::commit_seq_of)
            .unwrap_or(0);
        Ok(OntologyInstanceWriteOutcome { instance, token })
    }
    /// without the lock/commit/dirty mark). Every existence/constraint read runs
    /// on `c`, so a batch can annotate a node or edge an earlier op created.
    fn assign_ontology_instance_tx(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
        identity: &OntologyIdentity,
        supplied: &BTreeMap<String, serde_json::Value>,
    ) -> SpikeResult<OntologyInstance> {
        if identity.entity() != entity {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "the ontology instance identity does not match the request entity".into(),
            )));
        }
        // **INV-OW-7 (H-1)** — only the offending wiki's writes refuse.
        if self.ontology_invalid_for(wiki) {
            return Err(SpikeError::Store(StoreError::EngineUnavailable));
        }
        // O5 §6.3: a tombstoned type refuses NEW instances; existing annotations
        // remain readable through `list_ontology_instances`.
        // **C-4** — the type must be declared in the wiki derived from the
        // document; there is no fallback to another scope. A type absent there is
        // the landed 400 "not declared".
        let type_declaration = self
            .ontology_types()
            .into_iter()
            .find(|d| d.wiki_id == wiki && d.entity == entity && d.name == type_name)
            .ok_or_else(|| {
                SpikeError::Store(StoreError::ValidationError(format!(
                    "ontology type {type_name:?} is not declared for {} entities in wiki {wiki:?}",
                    entity.as_str()
                )))
            })?;
        if type_declaration.deprecated {
            return Err(SpikeError::Store(StoreError::ValidationError(format!(
                "ontology type {type_name:?} is deprecated and refuses new instances"
            ))));
        }
        let declarations = self.ontology_property_declarations_scoped(wiki, entity, type_name);
        // 2. identity exists in the graph.
        match identity {
            OntologyIdentity::Node {
                document_id,
                node_id,
            } => {
                if !self.node_exists_on(
                    c,
                    &DocumentId(document_id.clone()),
                    &NodeId(node_id.clone()),
                )? {
                    return Err(SpikeError::Store(StoreError::ValidationError(format!(
                        "ontology instance node {document_id}/{node_id} does not exist"
                    ))));
                }
            }
            OntologyIdentity::Relationship(edge) => {
                if !self.edge_identity_exists_on(c, edge)? {
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "ontology instance edge identity does not exist".into(),
                    )));
                }
            }
        }
        // 3./4./5. the declared property set materialised against the supplied
        // values (one shared rule: the import's restore runs the same steps).
        let (materialized, absent) =
            materialize_annotation_properties(type_name, &declarations, supplied)?;
        // 6. O4's constraint hook. O4 compiles `unique`/`exists`/`key` into
        // label-scoped relate constraints; O3 keeps the boundary here so the
        // write path does not move when that unit lands.
        self.check_ontology_constraints_on(c, wiki, entity, type_name, identity, &materialized)?;
        // 7. the annotation row itself, on the label this wiki's term derives.
        self.write_annotation_on(c, wiki, entity, type_name, identity, &materialized, &absent)?;
        // **OW-14/T-OW-49 — the second token moves with the annotation set.**
        // An annotation write emits no `:Change` row and moves no head (OW-6), so
        // `watermark` cannot see it. The export's `ontology_version` is the
        // wiki's registry version, and this bump is what makes an annotation
        // between two pages detectable at all. It is **not** a declaration: no
        // `versions` entry is appended (that log stays the declaration log) and
        // no content hash moves. `read_wiki_record_on` reads the row on this
        // transaction's own connection, so several annotation ops in one batch
        // see each other's bump.
        //
        // **Stage 3 exception, stated:** the import's restore does **not** bump —
        // the restored version is the artifact's block's, written once after the
        // declarations (OW-15: never recomputed from the log).
        let next = self.read_wiki_record_on(c, wiki)?.version.saturating_add(1);
        let mut bump = BTreeMap::new();
        bump.insert("version".to_string(), Value::Int(next as i64));
        self.write_wiki_fields(c, wiki, bump)?;
        let mut properties = BTreeMap::new();
        for declaration in &declarations {
            let value = materialized
                .iter()
                .find(|(d, _)| d.name == declaration.name)
                .map(|(_, v)| v.clone())
                .unwrap_or(serde_json::Value::Null);
            properties.insert(declaration.name.clone(), value);
        }
        Ok(OntologyInstance {
            identity: identity.clone(),
            type_name: type_name.to_string(),
            properties,
        })
    }

    /// **O3 steps 6–7, shared with the import's restore (OW-15).** The
    /// label-scoped annotation row: `MERGE` on the identity under
    /// `Ont_<entity>_<term>_<type>`, set every materialised property and remove
    /// every absent one. The same statement the single instance write issues, so
    /// a restored row and a written row cannot differ.
    #[allow(clippy::too_many_arguments)]
    fn write_annotation_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
        identity: &OntologyIdentity,
        materialized: &[MaterializedProperty<'_>],
        absent: &[&OntologyPropertyDeclaration],
    ) -> SpikeResult<()> {
        let label = {
            let term = wiki_term(wiki).unwrap_or_default();
            wiki_annotation_label(&term, entity, type_name)
        };
        let mut params = BTreeMap::new();
        let mut sets: Vec<String> = Vec::new();
        let mut removes: Vec<String> = Vec::new();
        match identity {
            OntologyIdentity::Node {
                document_id,
                node_id,
            } => {
                params.insert(
                    "doc".to_string(),
                    Value::String(document_id.as_str().into()),
                );
                params.insert("node".to_string(), Value::String(node_id.as_str().into()));
                sets.push("v.entity = $entity".to_string());
                sets.push("v.wiki_id = $wiki".to_string());
                params.insert("entity".to_string(), Value::String("node".into()));
                params.insert("wiki".to_string(), Value::String(wiki.into()));
            }
            OntologyIdentity::Relationship(edge) => {
                params.insert(
                    "edge_key".to_string(),
                    Value::String(edge.encode().as_str().into()),
                );
                sets.extend([
                    "v.entity = $entity".to_string(),
                    "v.src_doc = $sd".to_string(),
                    "v.src_node = $sn".to_string(),
                    "v.tgt_doc = $td".to_string(),
                    "v.tgt_node = $tn".to_string(),
                    "v.kind = $kind".to_string(),
                    "v.relation_type = $rt".to_string(),
                ]);
                sets.push("v.wiki_id = $wiki".to_string());
                params.insert("entity".to_string(), Value::String("relationship".into()));
                params.insert("wiki".to_string(), Value::String(wiki.into()));
                params.insert(
                    "sd".to_string(),
                    Value::String(edge.source_document_id.0.as_str().into()),
                );
                params.insert(
                    "sn".to_string(),
                    Value::String(edge.source_node_id.0.as_str().into()),
                );
                params.insert(
                    "td".to_string(),
                    Value::String(edge.target_document_id.0.as_str().into()),
                );
                params.insert(
                    "tn".to_string(),
                    Value::String(edge.target_node_id.0.as_str().into()),
                );
                params.insert(
                    "kind".to_string(),
                    Value::String(edge_kind_str(edge.kind).into()),
                );
                params.insert(
                    "rt".to_string(),
                    match &edge.relation_type {
                        Some(rt) => Value::String(rt.as_str().into()),
                        None => Value::Null,
                    },
                );
            }
        }
        for (index, (declaration, value)) in materialized.iter().enumerate() {
            let param = format!("p{index}");
            sets.push(format!("v.{} = ${param}", declaration.name));
            params.insert(param, json_to_stored_value(declaration.value_type, value));
        }
        for declaration in absent {
            removes.push(format!("v.{}", declaration.name));
        }
        let identity_pattern = match identity {
            OntologyIdentity::Node { .. } => "{doc_id: $doc, node_id: $node}",
            OntologyIdentity::Relationship(_) => "{edge_key: $edge_key}",
        };
        let mut query = format!(
            "MERGE (v:{label} {identity_pattern}) SET {}",
            sets.join(", ")
        );
        if !removes.is_empty() {
            query.push_str(&format!(" REMOVE {}", removes.join(", ")));
        }
        self.engine
            .write(c, &query, params)
            .map_err(map_constraint_write_error)?;
        Ok(())
    }

    /// O3 — the paged instance read (spec §3.1 row 27/§4.5). One scan of the
    /// type's annotation label, bounded by `page`/`pageSize` (`1..=100`, the
    /// `listDocuments` bounds rule); returns every declared key, `null` when the
    /// stored column is absent. Undeclared stored columns are ignored.
    #[allow(clippy::too_many_arguments)]
    pub fn list_ontology_instances(
        &self,
        type_name: &str,
        page: u64,
        page_size: u64,
        document_id: Option<&str>,
        node_id: Option<&str>,
    ) -> SpikeResult<(Vec<OntologyInstance>, u64)> {
        let wiki = self.single_wiki_for_test()?;
        self.list_ontology_instances_scoped(&wiki, type_name, page, page_size, document_id, node_id)
    }

    /// **`ONTOLOGY-WIKI-SCOPED` OW-9/C-2** — the per-wiki instance read: only the
    /// named wiki's rows for a type declared there (the H-4 fix).
    #[allow(clippy::too_many_arguments)]
    pub fn list_ontology_instances_scoped(
        &self,
        wiki: &str,
        type_name: &str,
        page: u64,
        page_size: u64,
        document_id: Option<&str>,
        node_id: Option<&str>,
    ) -> SpikeResult<(Vec<OntologyInstance>, u64)> {
        self.require_wiki(&WikiId(wiki.to_string()))?;
        self.list_ontology_instances_impl(wiki, type_name, page, page_size, document_id, node_id)
    }

    #[allow(clippy::too_many_arguments)]
    fn list_ontology_instances_impl(
        &self,
        wiki: &str,
        type_name: &str,
        page: u64,
        page_size: u64,
        document_id: Option<&str>,
        node_id: Option<&str>,
    ) -> SpikeResult<(Vec<OntologyInstance>, u64)> {
        if page < 1 || !(1..=100).contains(&page_size) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "page must be >= 1 and page_size must be in 1..=100".into(),
            )));
        }
        let entities: Vec<OntologyEntity> = self
            .ontology_types()
            .into_iter()
            .filter(|d| d.wiki_id == wiki && d.name == type_name)
            .map(|d| d.entity)
            .collect();
        if entities.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(format!(
                "ontology type {type_name:?} is not declared"
            ))));
        }
        let mut unique = entities.clone();
        unique.sort_by_key(|e| e.as_str());
        unique.dedup();
        // The union of declared properties across the type's entities; a row's
        // own entity selects which half it projects.
        let declarations: Vec<OntologyPropertyDeclaration> = self
            .ontology_properties()
            .into_iter()
            .filter(|d| d.wiki_id == wiki && d.type_name == type_name && unique.contains(&d.entity))
            .collect();
        let mut names: Vec<String> = declarations.iter().map(|d| d.name.clone()).collect();
        names.sort();
        names.dedup();
        // B1: the label is entity-scoped, so a same-named node+relationship pair
        // occupies two labels. The read keeps its type-only signature (the wire
        // `type` param is not entity-scoped) by matching either label and using
        // the row's `entity` discriminator, exactly as before.
        let term = wiki_term(wiki).unwrap_or_default();
        let labels: Vec<String> = unique
            .iter()
            .map(|entity| wiki_annotation_label(&term, *entity, type_name))
            .collect();
        let mut projected: Vec<String> = vec![
            "v.entity AS entity".to_string(),
            "v.doc_id AS doc_id".to_string(),
            "v.node_id AS node_id".to_string(),
            "v.src_doc AS src_doc".to_string(),
            "v.src_node AS src_node".to_string(),
            "v.tgt_doc AS tgt_doc".to_string(),
            "v.tgt_node AS tgt_node".to_string(),
            "v.kind AS kind".to_string(),
            "v.relation_type AS relation_type".to_string(),
        ];
        for (index, name) in names.iter().enumerate() {
            projected.push(format!("v.{name} AS p{index}"));
        }
        let mut filters = vec![
            "any(l IN labels(v) WHERE l IN $labels)".to_string(),
            "v.entity IN $entities".to_string(),
        ];
        let mut params = BTreeMap::new();
        params.insert(
            "labels".to_string(),
            Value::List(
                labels
                    .iter()
                    .map(|label| Value::String(label.as_str().into()))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        params.insert(
            "entities".to_string(),
            Value::List(
                unique
                    .iter()
                    .map(|e| Value::String(e.as_str().into()))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        if let Some(document_id) = document_id {
            filters.push("v.doc_id = $doc".to_string());
            params.insert("doc".to_string(), Value::String(document_id.into()));
        }
        if let Some(node_id) = node_id {
            filters.push("v.node_id = $node".to_string());
            params.insert("node".to_string(), Value::String(node_id.into()));
        }
        let where_clause = filters.join(" AND ");
        let mut c = self.engine.connection()?;
        let count_rows = self.engine.write(
            &mut c,
            &format!("MATCH (v) WHERE {where_clause} RETURN count(v) AS n"),
            params.clone(),
        )?;
        let total = count_rows
            .rows
            .first()
            .and_then(|row| as_i64(&row[0]))
            .unwrap_or(0)
            .max(0) as u64;
        // **L2 (B3, 2026-12-18)** — the offset is computed in Rust and never
        // cast through a signed boundary. A page past the set (including
        // `u64::MAX`, where the product overflows) is the total/empty page, the
        // `list_documents` precedent, not a negative `SKIP` the engine refuses
        // as a 502.
        let start = (page - 1).saturating_mul(page_size);
        if start >= total {
            return Ok((Vec::new(), total));
        }
        let mut page_params = params;
        page_params.insert(
            "skip".to_string(),
            Value::Int(i64::try_from(start).unwrap_or(i64::MAX)),
        );
        page_params.insert("limit".to_string(), Value::Int(page_size as i64));
        let query = format!(
            "MATCH (v) WHERE {where_clause} RETURN {} \
             ORDER BY v.entity, v.doc_id, v.node_id, v.src_doc, v.src_node, \
                      v.tgt_doc, v.tgt_node, v.kind, v.relation_type \
             SKIP $skip LIMIT $limit",
            projected.join(", ")
        );
        let rows = self.engine.write(&mut c, &query, page_params)?;
        let mut items = Vec::with_capacity(rows.rows.len());
        for row in &rows.rows {
            let entity = as_str(&row[0])
                .and_then(|s| OntologyEntity::from_wire(&s))
                .unwrap_or(OntologyEntity::Node);
            let identity = match entity {
                OntologyEntity::Node => OntologyIdentity::Node {
                    document_id: as_str(&row[1]).unwrap_or_default(),
                    node_id: as_str(&row[2]).unwrap_or_default(),
                },
                OntologyEntity::Relationship => OntologyIdentity::Relationship(EdgeIdRef {
                    source_document_id: DocumentId(as_str(&row[3]).unwrap_or_default()),
                    source_node_id: NodeId(as_str(&row[4]).unwrap_or_default()),
                    target_document_id: DocumentId(as_str(&row[5]).unwrap_or_default()),
                    target_node_id: NodeId(as_str(&row[6]).unwrap_or_default()),
                    kind: parse_edge_kind(&as_str(&row[7]).unwrap_or_default()),
                    relation_type: as_str(&row[8]),
                }),
            };
            let mut properties = BTreeMap::new();
            for declaration in declarations.iter().filter(|d| d.entity == entity) {
                let index = names
                    .iter()
                    .position(|n| n == &declaration.name)
                    .expect("a projected property name");
                let value = stored_value_to_json(&row[9 + index]);
                properties.insert(declaration.name.clone(), value);
            }
            items.push(OntologyInstance {
                identity,
                type_name: type_name.to_string(),
                properties,
            });
        }
        Ok((items, total))
    }

    /// O3 — the §6.4 integrity read: report orphaned annotations without
    /// erroring. An orphan is a stored annotation whose identity no longer
    /// exists in the graph (a dropped node / a rewritten-away edge). It is
    /// reported, never silently deleted.
    pub fn ontology_integrity(&self) -> SpikeResult<OntologyIntegrityReport> {
        self.revalidate_ontology_if_dirty();
        let errors = self.ontology_error_messages();
        let mut orphans = Vec::new();
        let mut seen: Vec<(String, OntologyEntity, String)> = Vec::new();
        for declaration in self.ontology_types() {
            if seen.contains(&(
                declaration.wiki_id.clone(),
                declaration.entity,
                declaration.name.clone(),
            )) {
                continue;
            }
            seen.push((
                declaration.wiki_id.clone(),
                declaration.entity,
                declaration.name.clone(),
            ));
            let term = wiki_term(&declaration.wiki_id).unwrap_or_default();
            let label = wiki_annotation_label(&term, declaration.entity, &declaration.name);
            let mut c = self.engine.connection()?;
            match declaration.entity {
                OntologyEntity::Node => {
                    let r = self.engine.write(
                        &mut c,
                        &format!(
                            "MATCH (v:{label}) WHERE v.entity = 'node' \
                             OPTIONAL MATCH (n:N {{doc_id: v.doc_id, node_id: v.node_id}}) \
                             WITH v, n WHERE n IS NULL \
                             RETURN v.doc_id AS doc, v.node_id AS node"
                        ),
                        BTreeMap::new(),
                    )?;
                    for row in &r.rows {
                        let document_id = as_str(&row[0]).unwrap_or_default();
                        let node_id = as_str(&row[1]).unwrap_or_default();
                        orphans.push(OntologyOrphan {
                            entity: declaration.entity,
                            type_name: declaration.name.clone(),
                            identity: OntologyIdentity::Node {
                                document_id,
                                node_id,
                            }
                            .to_wire(),
                        });
                    }
                }
                OntologyEntity::Relationship => {
                    let r = self.engine.write(
                        &mut c,
                        &format!(
                            "MATCH (v:{label}) WHERE v.entity = 'relationship' \
                             OPTIONAL MATCH (e:Edge {{src_doc: v.src_doc, src_node: v.src_node, \
                                tgt_doc: v.tgt_doc, tgt_node: v.tgt_node, kind: v.kind}}) \
                             WHERE (v.relation_type IS NULL AND e.relation_type IS NULL) OR \
                                   e.relation_type = v.relation_type \
                             WITH v, e WHERE e IS NULL \
                             RETURN v.src_doc AS sd, v.src_node AS sn, v.tgt_doc AS td, \
                                    v.tgt_node AS tn, v.kind AS kind, v.relation_type AS rt"
                        ),
                        BTreeMap::new(),
                    )?;
                    for row in &r.rows {
                        orphans.push(OntologyOrphan {
                            entity: declaration.entity,
                            type_name: declaration.name.clone(),
                            identity: OntologyIdentity::Relationship(EdgeIdRef {
                                source_document_id: DocumentId(as_str(&row[0]).unwrap_or_default()),
                                source_node_id: NodeId(as_str(&row[1]).unwrap_or_default()),
                                target_document_id: DocumentId(as_str(&row[2]).unwrap_or_default()),
                                target_node_id: NodeId(as_str(&row[3]).unwrap_or_default()),
                                kind: parse_edge_kind(&as_str(&row[4]).unwrap_or_default()),
                                relation_type: as_str(&row[5]),
                            })
                            .to_wire(),
                        });
                    }
                }
            }
        }
        let valid = errors.is_empty() && orphans.is_empty();
        Ok(OntologyIntegrityReport {
            valid,
            errors,
            orphans,
        })
    }

    /// O3 test seam — set one arbitrary (undeclared) column on an existing
    /// annotation, standing in for a hand-edited store. The read must ignore it
    /// (§4.5), never error. No production caller.
    #[doc(hidden)]
    pub fn seed_ontology_annotation_column_for_test(
        &self,
        identity: &OntologyIdentity,
        type_name: &str,
        column: &str,
        value: serde_json::Value,
    ) -> SpikeResult<()> {
        if !column
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "test column names must be lower-case identifiers".into(),
            )));
        }
        let label = annotation_label(identity.entity(), type_name);
        let pattern = match identity {
            OntologyIdentity::Node { .. } => "{doc_id: $doc, node_id: $node}",
            OntologyIdentity::Relationship(_) => "{edge_key: $edge_key}",
        };
        let mut params = BTreeMap::new();
        match identity {
            OntologyIdentity::Node {
                document_id,
                node_id,
            } => {
                params.insert(
                    "doc".to_string(),
                    Value::String(document_id.as_str().into()),
                );
                params.insert("node".to_string(), Value::String(node_id.as_str().into()));
            }
            OntologyIdentity::Relationship(edge) => {
                params.insert(
                    "edge_key".to_string(),
                    Value::String(edge.encode().as_str().into()),
                );
            }
        }
        params.insert(
            "value".to_string(),
            json_to_stored_value(OntologyValueType::String, &value),
        );
        let mut c = self.engine.connection()?;
        self.engine.write(
            &mut c,
            &format!("MATCH (v:{label} {pattern}) SET v.{column} = $value"),
            params,
        )?;
        Ok(())
    }

    /// The O4 constraint hook (§4.4 step 6): the declared `unique`/`exists`/
    /// `key` constraints are enforced twice — this pre-write check produces the
    /// deterministic `400 validation_error`, and the compiled label-scoped
    /// relate constraint is the atomic backstop inside relate's write path.
    /// The O4 constraint hook on the caller's connection, so the uniqueness leg
    /// sees an earlier batch op's annotation rows.
    #[allow(clippy::too_many_arguments)]
    fn check_ontology_constraints_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
        identity: &OntologyIdentity,
        materialized: &[MaterializedProperty<'_>],
    ) -> SpikeResult<()> {
        let constraints: Vec<OntologyConstraintDeclaration> = self
            .ontology_constraints()
            .into_iter()
            .filter(|c| c.wiki_id == wiki && c.entity == entity && c.type_name == type_name)
            .collect();
        self.check_ontology_constraints_with(
            c,
            wiki,
            entity,
            type_name,
            identity,
            materialized,
            &constraints,
        )
    }

    /// The same hook against an **explicit** constraint set, for the import's
    /// restore (OW-15): inside the import's one transaction the declarations were
    /// just written and the served cache does not hold them yet, so the restored
    /// rows are checked against the constraints this transaction created — the one
    /// place where the import's validation set grows (OW-15, stated).
    #[allow(clippy::too_many_arguments)]
    fn check_ontology_constraints_with(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
        identity: &OntologyIdentity,
        materialized: &[MaterializedProperty<'_>],
        constraints: &[OntologyConstraintDeclaration],
    ) -> SpikeResult<()> {
        if constraints.is_empty() {
            return Ok(());
        }
        let term = wiki_term(wiki).unwrap_or_default();
        let label = wiki_annotation_label(&term, entity, type_name);
        for constraint in constraints {
            let value = materialized
                .iter()
                .find(|(declaration, _)| declaration.name == constraint.property);
            match value {
                None => {
                    if constraint.kind.requires_presence() {
                        return Err(SpikeError::Store(StoreError::ValidationError(format!(
                            "ontology {} constraint {:?} requires property {:?}",
                            constraint.kind.as_str(),
                            constraint.name,
                            constraint.property
                        ))));
                    }
                }
                Some((declaration, value)) => {
                    if constraint.kind.requires_uniqueness() {
                        let mut params = BTreeMap::new();
                        params.insert(
                            "value".to_string(),
                            json_to_stored_value(declaration.value_type, value),
                        );
                        let identity_filter = match identity {
                            OntologyIdentity::Node {
                                document_id,
                                node_id,
                            } => {
                                params.insert(
                                    "doc".to_string(),
                                    Value::String(document_id.as_str().into()),
                                );
                                params.insert(
                                    "node".to_string(),
                                    Value::String(node_id.as_str().into()),
                                );
                                "NOT (v.doc_id = $doc AND v.node_id = $node)"
                            }
                            OntologyIdentity::Relationship(edge) => {
                                params.insert(
                                    "edge_key".to_string(),
                                    Value::String(edge.encode().as_str().into()),
                                );
                                "v.edge_key <> $edge_key"
                            }
                        };
                        params.insert("entity".to_string(), Value::String(entity.as_str().into()));
                        // B1: the label is entity-scoped and the discriminator is
                        // filtered too, so a node write can never be refused by a
                        // relationship row's value (M1's pre-check leg).
                        let query = format!(
                            "MATCH (v:{label}) WHERE v.entity = $entity AND v.{} = $value \
                             AND {identity_filter} RETURN count(v) AS n",
                            constraint.property
                        );
                        let r = self.engine.write(c, &query, params)?;
                        let partners = r.rows.first().and_then(|row| as_i64(&row[0])).unwrap_or(0);
                        if partners > 0 {
                            return Err(SpikeError::Store(StoreError::ValidationError(format!(
                                "ontology {} constraint {:?} rejects a duplicate value for {:?}",
                                constraint.kind.as_str(),
                                constraint.name,
                                constraint.property
                            ))));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn ontology_invalid(&self) -> bool {
        // **A2-R1b (H1b)** — the status producer and the instance-write guard
        // read through here, so a pending data mutation is revalidated before
        // either can report `Ready`/accept a write.
        self.revalidate_ontology_if_dirty();
        let record = match self.ontology_errors.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if !record.is_empty() {
            return true;
        }
        let validation = match self.ontology_validation_errors.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if validation.values().any(|messages| !messages.is_empty()) {
            return true;
        }
        let duplicate = match self.ontology_duplicate_wikis.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        !duplicate.is_empty()
    }

    /// **OW-6 / INV-OW-7 (H-1)** — one wiki's validity. A sibling's defect does
    /// not redden this wiki's write path; the store-level `Degraded` still sees
    /// it through [`Self::ontology_invalid`].
    fn ontology_invalid_for(&self, wiki: &str) -> bool {
        self.revalidate_ontology_if_dirty();
        let record = match self.ontology_errors.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if !record.is_empty() {
            return true;
        }
        let validation = match self.ontology_validation_errors.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if validation
            .get(wiki)
            .is_some_and(|messages| !messages.is_empty())
        {
            return true;
        }
        let duplicate = match self.ontology_duplicate_wikis.lock() {
            Ok(guard) => guard.contains(wiki),
            Err(poisoned) => poisoned.into_inner().contains(wiki),
        };
        duplicate
    }

    /// O5 §6.4 — validate the registry against the stored data. The four
    /// requirements are checked over every `Ont_` annotation label:
    ///
    /// 1. the annotation's type is declared (a label with no declaration is a
    ///    hard-removed/never-declared type);
    /// 2. every stored column is declared for the type;
    /// 3. every required property is present (a materialized default counts);
    /// 4. the annotation's graph identity still exists (no orphan).
    ///
    /// Findings are **data inconsistency**, not corruption: they mark the
    /// registry `valid:false` (the producer then opens the engine `Degraded` and
    /// instance writes refuse 503) and are reported by `GET /ontology`'s
    /// `errors`. Nothing is deleted.
    fn validate_ontology_registry(&self) -> SpikeResult<()> {
        let errors = self.collect_ontology_validation_errors()?;
        let mut slot = match self.ontology_validation_errors.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *slot = errors;
        Ok(())
    }

    /// Re-run validation after an ontology **declaration** or **migration** (the
    /// low-frequency, lock-holding repair paths): the registry has just committed
    /// and the caller expects the read to agree immediately. The inline scan is
    /// O(annotations) (the §6.4 sweep), so the higher-frequency data writes
    /// ([`Self::mark_ontology_dirty`]) coalesce instead of paying it per write.
    fn refresh_ontology_validation(&self) {
        self.ontology_dirty
            .store(false, std::sync::atomic::Ordering::Release);
        let errors = match self.collect_ontology_validation_errors() {
            Ok(errors) => errors,
            Err(error) => {
                let mut map = BTreeMap::new();
                map.insert(
                    String::new(),
                    vec![format!(
                        "the ontology registry validation could not run: {error}"
                    )],
                );
                map
            }
        };
        let mut slot = match self.ontology_validation_errors.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *slot = errors;
    }

    /// **A2-R1b (H1b)** — record that a committed data mutation may have changed
    /// the §6.4 findings. The scan itself is deferred to the next validity read,
    /// so the write path never pays it and several writes coalesce into one scan.
    fn mark_ontology_dirty(&self) {
        self.ontology_dirty
            .store(true, std::sync::atomic::Ordering::Release);
    }

    /// **A2-R1b (H1b)** — recompute the §6.4 findings exactly once after the last
    /// dirtying mutation. A mutation that lands during the scan sets the flag
    /// again and the next read recomputes, so the served validity never lags a
    /// committed write.
    fn revalidate_ontology_if_dirty(&self) {
        if !self
            .ontology_dirty
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            return;
        }
        let errors = match self.collect_ontology_validation_errors() {
            Ok(errors) => errors,
            Err(error) => {
                let mut map = BTreeMap::new();
                map.insert(
                    String::new(),
                    vec![format!(
                        "the ontology registry validation could not run: {error}"
                    )],
                );
                map
            }
        };
        let mut slot = match self.ontology_validation_errors.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *slot = errors;
    }

    fn collect_ontology_validation_errors(&self) -> SpikeResult<BTreeMap<String, Vec<String>>> {
        let mut c = self.engine.connection()?;
        self.collect_ontology_validation_errors_on(&mut c)
    }

    /// [`Self::collect_ontology_validation_errors`] on the caller's connection
    /// (C2: the post-state pass must see the batch's own uncommitted writes).
    /// The declared labels are unioned into the scanned label set because
    /// relate's catalog may not expose a label the open transaction created.
    fn collect_ontology_validation_errors_on(
        &self,
        c: &mut relate::Connection,
    ) -> SpikeResult<BTreeMap<String, Vec<String>>> {
        let types = self.ontology_types();
        let properties = self.ontology_properties();
        let term_to_wiki: BTreeMap<String, String> = match self.ontology_wiki_versions.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
        .into_keys()
        .filter(|wiki| !wiki.is_empty())
        .filter_map(|wiki| wiki_term(&wiki).map(|term| (term, wiki)))
        .collect();
        let mut errors: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let labels = self.engine.write(
            c,
            "CALL db.labels() YIELD label RETURN label",
            BTreeMap::new(),
        )?;
        let mut labels: Vec<String> = labels.rows.iter().filter_map(|r| as_str(&r[0])).collect();
        for declaration in &types {
            labels.push(if declaration.wiki_id.is_empty() {
                annotation_label(declaration.entity, &declaration.name)
            } else {
                let term = wiki_term(&declaration.wiki_id).unwrap_or_default();
                wiki_annotation_label(&term, declaration.entity, &declaration.name)
            });
        }
        labels.sort();
        labels.dedup();
        for label in labels {
            if !label.starts_with("Ont_") {
                continue;
            }
            // The label names its entity (`Ont_node_<type>` / `Ont_rel_<type>`)
            // and, per wiki, its term (`Ont_node_<w>_<type>`). A pre-B1 shared
            // label (`Ont_<type>`) carries no entity; its rows' discriminator
            // decides. An unparseable `Ont_*` label is a hand-created orphan and
            // is reported rather than silently skipped.
            let (label_entity, scope_id, type_name) = match parse_scoped_annotation_label(&label) {
                Some((entity, term, type_name)) => {
                    let scope = match term {
                        None => String::new(),
                        Some(term) => match term_to_wiki.get(&term) {
                            Some(wiki) => wiki.clone(),
                            None => {
                                errors.entry(String::new()).or_default().push(format!(
                                    "annotation label {label:?} names an undeclared wiki term {term:?}"
                                ));
                                continue;
                            }
                        },
                    };
                    (Some(entity), scope, type_name)
                }
                None => match label.strip_prefix("Ont_") {
                    Some(type_name) if !type_name.is_empty() => {
                        (None, String::new(), type_name.to_string())
                    }
                    _ => {
                        errors.entry(String::new()).or_default().push(format!(
                            "annotation label {label:?} is not an ontology annotation label"
                        ));
                        continue;
                    }
                },
            };
            let type_declarations: Vec<&OntologyTypeDeclaration> = types
                .iter()
                .filter(|d| {
                    d.wiki_id == scope_id
                        && d.name == type_name
                        && label_entity.map(|e| d.entity == e).unwrap_or(true)
                })
                .collect();
            if type_declarations.is_empty() {
                errors.entry(scope_id.clone()).or_default().push(format!(
                    "annotation label {label:?} has no declared ontology type"
                ));
                continue;
            }
            let mut property_names: Vec<String> = properties
                .iter()
                .filter(|p| {
                    p.wiki_id == scope_id
                        && p.type_name == type_name
                        && label_entity.map(|e| p.entity == e).unwrap_or(true)
                })
                .map(|p| p.name.clone())
                .collect();
            property_names.sort();
            property_names.dedup();
            let mut projection: Vec<String> = vec![
                "v.entity AS entity".to_string(),
                "v.doc_id AS doc_id".to_string(),
                "v.node_id AS node_id".to_string(),
                "v.src_doc AS src_doc".to_string(),
                "v.src_node AS src_node".to_string(),
                "v.tgt_doc AS tgt_doc".to_string(),
                "v.tgt_node AS tgt_node".to_string(),
                "v.kind AS kind".to_string(),
                "v.relation_type AS relation_type".to_string(),
                "keys(v) AS annotation_keys".to_string(),
            ];
            for (index, name) in property_names.iter().enumerate() {
                projection.push(format!("v.{name} AS p{index}"));
            }
            let rows = self.engine.write(
                c,
                &format!("MATCH (v:{label}) RETURN {}", projection.join(", ")),
                BTreeMap::new(),
            )?;
            // **L8 (B3, 2026-12-18)** — batched identity existence. The old
            // scan opened one connection and ran one query per annotation
            // (`node_exists`/`edge_identity_exists`), which is O(n) round-trips
            // and measured ~16 s at 1k / ~18.5 min at 10k annotations on the
            // reference debug box. One `IN $docs` lookup per label builds the
            // existing-identity set; the per-row error text and order are
            // unchanged.
            let node_pairs: Vec<(String, String)> = rows
                .rows
                .iter()
                .filter(|row| as_str(&row[0]).as_deref() == Some("node"))
                .map(|row| {
                    (
                        as_str(&row[1]).unwrap_or_default(),
                        as_str(&row[2]).unwrap_or_default(),
                    )
                })
                .collect();
            let missing_nodes: HashSet<(String, String)> = if node_pairs.is_empty() {
                HashSet::new()
            } else {
                let mut docs: Vec<String> = node_pairs.iter().map(|(d, _)| d.clone()).collect();
                docs.sort();
                docs.dedup();
                let mut p = BTreeMap::new();
                p.insert(
                    "docs".to_string(),
                    Value::List(
                        docs.iter()
                            .map(|d| Value::String(d.as_str().into()))
                            .collect::<Vec<_>>()
                            .into(),
                    ),
                );
                let r = self.engine.write(
                    c,
                    "MATCH (n:N) WHERE n.doc_id IN $docs \
                     RETURN n.doc_id AS doc, n.node_id AS node",
                    p,
                )?;
                let existing: HashSet<(String, String)> = r
                    .rows
                    .iter()
                    .map(|row| {
                        (
                            as_str(&row[0]).unwrap_or_default(),
                            as_str(&row[1]).unwrap_or_default(),
                        )
                    })
                    .collect();
                node_pairs
                    .into_iter()
                    .filter(|pair| !existing.contains(pair))
                    .collect()
            };
            let edge_identities: Vec<EdgeIdRef> = rows
                .rows
                .iter()
                .filter(|row| as_str(&row[0]).as_deref() == Some("relationship"))
                .map(|row| EdgeIdRef {
                    source_document_id: DocumentId(as_str(&row[3]).unwrap_or_default()),
                    source_node_id: NodeId(as_str(&row[4]).unwrap_or_default()),
                    target_document_id: DocumentId(as_str(&row[5]).unwrap_or_default()),
                    target_node_id: NodeId(as_str(&row[6]).unwrap_or_default()),
                    kind: parse_edge_kind(&as_str(&row[7]).unwrap_or_default()),
                    relation_type: as_str(&row[8]),
                })
                .collect();
            let missing_edges: HashSet<String> = if edge_identities.is_empty() {
                HashSet::new()
            } else {
                let mut docs: Vec<String> = Vec::new();
                for edge in &edge_identities {
                    docs.push(edge.source_document_id.0.clone());
                    docs.push(edge.target_document_id.0.clone());
                }
                docs.sort();
                docs.dedup();
                let mut p = BTreeMap::new();
                p.insert(
                    "docs".to_string(),
                    Value::List(
                        docs.iter()
                            .map(|d| Value::String(d.as_str().into()))
                            .collect::<Vec<_>>()
                            .into(),
                    ),
                );
                let r = self.engine.write(
                    c,
                    "MATCH (e:Edge) WHERE e.src_doc IN $docs AND e.tgt_doc IN $docs \
                     RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, \
                            e.tgt_node AS tn, e.kind AS kind, e.relation_type AS rt",
                    p,
                )?;
                let existing: HashSet<String> = r
                    .rows
                    .iter()
                    .map(|row| {
                        EdgeIdRef {
                            source_document_id: DocumentId(as_str(&row[0]).unwrap_or_default()),
                            source_node_id: NodeId(as_str(&row[1]).unwrap_or_default()),
                            target_document_id: DocumentId(as_str(&row[2]).unwrap_or_default()),
                            target_node_id: NodeId(as_str(&row[3]).unwrap_or_default()),
                            kind: parse_edge_kind(&as_str(&row[4]).unwrap_or_default()),
                            relation_type: as_str(&row[5]),
                        }
                        .encode()
                    })
                    .collect();
                edge_identities
                    .iter()
                    .filter(|edge| !existing.contains(&edge.encode()))
                    .map(|edge| edge.encode())
                    .collect()
            };
            for row in &rows.rows {
                let entity_token = as_str(&row[0]).unwrap_or_default();
                let Some(entity) = OntologyEntity::from_wire(&entity_token) else {
                    errors.entry(scope_id.clone()).or_default().push(format!(
                        "annotation in {label:?} has an unknown entity {entity_token:?}"
                    ));
                    continue;
                };
                if !type_declarations.iter().any(|t| t.entity == entity) {
                    errors.entry(scope_id.clone()).or_default().push(format!(
                        "annotation label {label:?} is not declared for {entity_token} entities"
                    ));
                }
                for key in as_str_list(&row[9]) {
                    if !ANNOTATION_IDENTITY_COLUMNS.contains(&key.as_str())
                        && !property_names.iter().any(|name| name == &key)
                    {
                        errors.entry(scope_id.clone()).or_default().push(format!(
                            "annotation in {label:?} carries undeclared column {key:?}"
                        ));
                    }
                }
                for (index, name) in property_names.iter().enumerate() {
                    let Some(declaration) = properties.iter().find(|d| {
                        d.wiki_id == scope_id
                            && d.entity == entity
                            && d.type_name == type_name
                            && &d.name == name
                    }) else {
                        continue;
                    };
                    if declaration.required
                        && declaration.default.is_none()
                        && matches!(row.get(10 + index), None | Some(Value::Null))
                    {
                        errors.entry(scope_id.clone()).or_default().push(format!(
                            "annotation in {label:?} is missing required property {name:?}"
                        ));
                    }
                }
                match entity {
                    OntologyEntity::Node => {
                        let document_id = DocumentId(as_str(&row[1]).unwrap_or_default());
                        let node_id = NodeId(as_str(&row[2]).unwrap_or_default());
                        if missing_nodes.contains(&(document_id.0.clone(), node_id.0.clone())) {
                            errors.entry(scope_id.clone()).or_default().push(format!(
                                "annotation {label:?} at node {}/{} is orphaned: the node no \
                                     longer exists",
                                document_id.0, node_id.0
                            ));
                        }
                    }
                    OntologyEntity::Relationship => {
                        let edge = EdgeIdRef {
                            source_document_id: DocumentId(as_str(&row[3]).unwrap_or_default()),
                            source_node_id: NodeId(as_str(&row[4]).unwrap_or_default()),
                            target_document_id: DocumentId(as_str(&row[5]).unwrap_or_default()),
                            target_node_id: NodeId(as_str(&row[6]).unwrap_or_default()),
                            kind: parse_edge_kind(&as_str(&row[7]).unwrap_or_default()),
                            relation_type: as_str(&row[8]),
                        };
                        if missing_edges.contains(&edge.encode()) {
                            errors.entry(scope_id.clone()).or_default().push(format!(
                                "annotation {label:?} at relationship {} is orphaned: the edge no \
                                     longer exists",
                                edge.encode()
                            ));
                        }
                    }
                }
            }
        }
        Ok(errors)
    }

    fn ontology_types(&self) -> Vec<OntologyTypeDeclaration> {
        match self.ontology_types.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn ontology_properties(&self) -> Vec<OntologyPropertyDeclaration> {
        match self.ontology_properties.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn ontology_constraints(&self) -> Vec<OntologyConstraintDeclaration> {
        match self.ontology_constraints.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn ontology_property_declarations_scoped(
        &self,
        wiki: &str,
        entity: OntologyEntity,
        type_name: &str,
    ) -> Vec<OntologyPropertyDeclaration> {
        self.ontology_properties()
            .into_iter()
            .filter(|d| d.wiki_id == wiki && d.entity == entity && d.type_name == type_name)
            .collect()
    }

    /// The edge-identity existence predicate on the caller's connection (an
    /// open batch transaction sees an edge an earlier op created).
    fn edge_identity_exists_on(
        &self,
        c: &mut relate::Connection,
        edge: &EdgeIdRef,
    ) -> SpikeResult<bool> {
        let mut p = BTreeMap::new();
        p.insert(
            "sd".to_string(),
            Value::String(edge.source_document_id.0.as_str().into()),
        );
        p.insert(
            "sn".to_string(),
            Value::String(edge.source_node_id.0.as_str().into()),
        );
        p.insert(
            "td".to_string(),
            Value::String(edge.target_document_id.0.as_str().into()),
        );
        p.insert(
            "tn".to_string(),
            Value::String(edge.target_node_id.0.as_str().into()),
        );
        p.insert(
            "kind".to_string(),
            Value::String(edge_kind_str(edge.kind).into()),
        );
        let relation = match &edge.relation_type {
            Some(rt) => {
                p.insert("rt".to_string(), Value::String(rt.as_str().into()));
                "e.relation_type = $rt"
            }
            None => "e.relation_type IS NULL",
        };
        let r = self.engine.write(
            c,
            &format!(
                "MATCH (e:Edge {{src_doc: $sd, src_node: $sn, tgt_doc: $td, \
                 tgt_node: $tn, kind: $kind}}) WHERE {relation} RETURN 1 AS ok"
            ),
            p,
        )?;
        Ok(!r.rows.is_empty())
    }

    fn restore_change_meta(&self) -> SpikeResult<()> {
        let mut c = self.engine.connection()?;
        if let Ok(r) = self.engine.write(
            &mut c,
            "MATCH (m:Meta {name: 'change_floor'}) RETURN m.floor AS floor",
            BTreeMap::new(),
        ) {
            if let Some(floor) = r.rows.first().and_then(|row| as_i64(&row[0])) {
                self.change_floor
                    .store(floor.max(0) as u64, std::sync::atomic::Ordering::Release);
            }
        }
        // The change head is the max of the persisted head and the retained
        // rows' own max: a row trimmed away must not rewind the cursor.
        let mut head: u64 = 0;
        if let Ok(r) = self.engine.write(
            &mut c,
            "MATCH (m:Meta {name: 'head'}) RETURN m.seq AS seq",
            BTreeMap::new(),
        ) {
            if let Some(seq) = r.rows.first().and_then(|row| as_i64(&row[0])) {
                head = head.max(seq.max(0) as u64);
            }
        }
        if let Ok(r) = self.engine.write(
            &mut c,
            "MATCH (h:Change) RETURN coalesce(max(h.seq), 0) AS seq",
            BTreeMap::new(),
        ) {
            if let Some(seq) = r.rows.first().and_then(|row| as_i64(&row[0])) {
                head = head.max(seq.max(0) as u64);
            }
        }
        self.change_epoch
            .store(head, std::sync::atomic::Ordering::Release);
        self.engine.record_token(head);
        Ok(())
    }

    pub fn engine(&self) -> &RelateEngine {
        &self.engine
    }

    // ------------------------------------------------------------------
    // U2b — change rows, one-commit mutations, durability axis
    // ------------------------------------------------------------------

    /// The three-valued `durability` projection (D-2/§2.11): the fenced-handle
    /// latch wins over the durable/in-memory construction.
    pub fn durability_axis(&self) -> &'static str {
        if self.engine.durability_disabled() {
            "disabled"
        } else if self.durable {
            "durable"
        } else {
            "in-memory"
        }
    }

    /// The retained-change bound in force (0 = unbounded).
    pub fn change_retention(&self) -> u64 {
        self.change_retention
            .load(std::sync::atomic::Ordering::Acquire)
    }

    /// One-shot test seam: fail the **next** explicit commit with relate's
    /// `Error::Storage` (the fenced-handle class). `#[doc(hidden)] pub` and no
    /// production caller, so the 503 mapping is reachable deterministically.
    #[doc(hidden)]
    /// **C-1 test seam** — add `ms` to every fork's measured `tookMs` in this
    /// process. The open must still succeed and record the inflated value.
    #[doc(hidden)]
    pub fn set_fork_slow_for_test(ms: u64) {
        FORK_SLOW_FOR_TEST_MS.store(ms, std::sync::atomic::Ordering::Release);
    }

    pub fn fail_next_commit_for_test(&self) {
        self.fail_next_commit
            .store(true, std::sync::atomic::Ordering::Release);
    }

    /// **M4 (B2)** — one-shot seam: the next citation-wiki lookup returns an
    /// empty map. The mutation still commits; its projection degrades to
    /// `wiki_id: null` instead of refusing a landed write.
    #[doc(hidden)]
    pub fn force_empty_citation_wikis_for_test(&self) {
        self.force_empty_citation_wikis
            .store(true, std::sync::atomic::Ordering::Release);
    }

    /// **M4 (C4b)** — one-shot seam: the `n`th lexical post-commit effect
    /// (1-based) fails after the graph transaction has committed. `0` disables.
    #[doc(hidden)]
    pub fn fail_lexical_effects_for_test(&self, fail_at: usize) {
        self.lexical_fail_at
            .store(fail_at, std::sync::atomic::Ordering::Release);
    }

    /// **`WIKI-EXPORT` E1b (H-3)** — the retry seam: the next `n` export
    /// **attempts** (`n = 0` disables) have their **second** committed-head read
    /// answered one higher than their first, so WX-3's "the store moved under
    /// this page" outcome is reachable without racing a live writer. The bump is
    /// a *reading*, not a commit: nothing is written and the next attempt reads
    /// the real head again.
    #[doc(hidden)]
    pub fn force_export_window_move_for_test(&self, n: u32) {
        self.export_window_move_attempts
            .store(n, std::sync::atomic::Ordering::Release);
    }

    /// **`WIKI-EXPORT` OW-S2b (AR2-01)** — the second-token seam: the next `n`
    /// export attempts (`n = 0` disables) have their **second** ontology-version
    /// read answered one higher than the first, standing where a declaration or
    /// annotation write would commit after the instance content was read. The
    /// page must treat that as "the ontology moved under this page" and retry,
    /// never serve `items` read under one version with the other's token.
    #[doc(hidden)]
    pub fn force_export_ontology_move_for_test(&self, n: u32) {
        self.export_ontology_move_attempts
            .store(n, std::sync::atomic::Ordering::Release);
    }

    /// **`WIKI-EXPORT` E1b (H-1/H-3)** — the in-window-delete seam: the next `n`
    /// export attempts (`n = 0` disables) find the **first document body of their
    /// window absent**. That is the shape a served `DELETE /documents/:id` leaves
    /// when it commits between the ordered id-list read and the body read: the
    /// page must retry, never answer `502`.
    #[doc(hidden)]
    pub fn force_export_row_vanish_for_test(&self, n: u32) {
        self.export_row_vanish_attempts
            .store(n, std::sync::atomic::Ordering::Release);
    }

    /// **`WIKI-EXPORT` E1b (H-3)** — the attempts the last
    /// [`Self::export_wiki_page`] call spent.
    ///
    /// This is a plain `#[doc(hidden)] pub` accessor rather than a `#[cfg(test)]`
    /// one because the cells that read it are **integration** targets: cargo
    /// builds the library **without** `--cfg test` for them, so a `cfg(test)`
    /// item would be invisible exactly where the seam is used (the
    /// `fail_next_commit_for_test` family's own shape).
    #[doc(hidden)]
    pub fn export_page_attempts_for_test(&self) -> u32 {
        self.export_page_attempts
            .load(std::sync::atomic::Ordering::Acquire)
    }

    fn next_change_req(&self, spec: ChangeSpec) -> ChangeReq {
        // U1c parity: the change cursor is a **journal-entry counter**, stepping
        // by exactly one per recorded change (the wire contract's `(floor, head]`
        // step-1 rule), not relate's global commit bookmark — that sequence also
        // counts schema/constraint/probe/audit commits, so using it as the cursor
        // would leave holes in the feed. The row is still written inside the
        // mutation's own transaction (C-3); only the number it carries changes.
        // Every caller holds `change_lock`, so the read-modify-write is serial.
        self.change_req_at(
            spec,
            self.change_epoch
                .load(std::sync::atomic::Ordering::Acquire)
                .saturating_add(1),
        )
    }

    /// Build one change request at an **explicit** predicted sequence. A batch
    /// numbers each op's row in order from the same base (C1), so the whole
    /// transaction's rows are contiguous `(base, base + n]` journal entries.
    fn change_req_at(&self, spec: ChangeSpec, predicted: u64) -> ChangeReq {
        ChangeReq {
            spec,
            uid: self
                .change_uid
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            predicted,
        }
    }

    /// Commit an explicit transaction, latching the fenced-handle state on a
    /// relate `Storage` failure. The one-shot test seam fails *before* the
    /// commit and rolls the transaction back, so a failed commit moves nothing.
    fn commit(&self, c: &mut relate::Connection) -> SpikeResult<Option<String>> {
        if self
            .fail_next_commit
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            let _ = c.rollback();
            self.engine.fence();
            return Err(SpikeError::Relate(relate::Error::Storage(
                "injected commit failure (U2b test seam)".into(),
            )));
        }
        match c.commit() {
            Ok(bookmark) => Ok(bookmark),
            Err(e) => {
                if matches!(e, relate::Error::Storage(_)) {
                    self.engine.fence();
                }
                Err(SpikeError::Relate(e))
            }
        }
    }

    /// Write the `:Change` row **and** the persisted head inside the caller's
    /// open transaction (C-3). The row's `seq` is the transaction's predicted
    /// commit bookmark.
    fn write_change_on(&self, c: &mut relate::Connection, req: &ChangeReq) -> SpikeResult<()> {
        let mut p = BTreeMap::new();
        p.insert("uid".to_string(), Value::Int(req.uid as i64));
        p.insert("seq".to_string(), Value::Int(req.predicted as i64));
        p.insert(
            "kind".to_string(),
            Value::String(req.spec.kind.clone().into()),
        );
        p.insert("at".to_string(), Value::String(now().as_str().into()));
        p.insert(
            "wiki_id".to_string(),
            match &req.spec.wiki_id {
                Some(w) => Value::String(w.as_str().into()),
                None => Value::Null,
            },
        );
        p.insert(
            "node_ids".to_string(),
            Value::String(
                serde_json::to_string(&req.spec.node_ids)
                    .unwrap_or_else(|_| "[]".into())
                    .into(),
            ),
        );
        p.insert(
            "edge_ids".to_string(),
            Value::String(
                serde_json::to_string(&req.spec.edge_ids)
                    .unwrap_or_else(|_| "[]".into())
                    .into(),
            ),
        );
        self.engine.write(
            c,
            "CREATE (:Change {uid: $uid, seq: $seq, kind: $kind, at: $at, \
             wiki_id: $wiki_id, node_ids: $node_ids, edge_ids: $edge_ids})",
            p,
        )?;
        let mut ph = BTreeMap::new();
        ph.insert("seq".to_string(), Value::Int(req.predicted as i64));
        self.engine
            .write(c, "MERGE (m:Meta {name: 'head'}) SET m.seq = $seq", ph)?;
        Ok(())
    }

    /// Apply the retention bound inside the caller's open transaction: at most
    /// one DELETE and one floor write, in the **same commit** as the mutation
    /// (so no trim commit can move the relate sequence out from under the next
    /// prediction). Returns the advanced floor, if any.
    fn trim_changes_on(&self, c: &mut relate::Connection, head: u64) -> SpikeResult<Option<u64>> {
        let bound = self
            .change_retention
            .load(std::sync::atomic::Ordering::Acquire);
        if bound == 0 {
            return Ok(None);
        }
        let rows = self.engine.write(
            c,
            "MATCH (h:Change) RETURN h.seq AS seq ORDER BY seq",
            BTreeMap::new(),
        )?;
        let seqs: Vec<i64> = rows.rows.iter().filter_map(|r| as_i64(&r[0])).collect();
        if seqs.len() as u64 <= bound {
            return Ok(None);
        }
        let drop_n = seqs.len() - bound as usize;
        let cut = seqs[drop_n - 1].max(0) as u64;
        let mut p = BTreeMap::new();
        p.insert("cut".to_string(), Value::Int(cut as i64));
        self.engine
            .write(c, "MATCH (h:Change) WHERE h.seq <= $cut DELETE h", p)?;
        let mut pm = BTreeMap::new();
        pm.insert("floor".to_string(), Value::Int(cut as i64));
        self.engine.write(
            c,
            "MERGE (m:Meta {name: 'change_floor'}) SET m.floor = $floor",
            pm,
        )?;
        let _ = head;
        Ok(Some(cut))
    }

    /// Finish a change-aware commit: record the relate bookmark (for the durable
    /// fence/handle health), advance the floor, and return the **change sequence**
    /// (the row's own `seq`, C-3). Since U1c the sequence is independent of
    /// relate's commit bookmark, so no repair step is needed: the row written
    /// under `change_lock` is already numbered correctly.
    fn finish_change(
        &self,
        req: &ChangeReq,
        bookmark: Option<String>,
        cut: Option<u64>,
    ) -> SpikeResult<u64> {
        self.engine.record_bookmark(bookmark);
        if let Some(cut) = cut {
            self.change_floor
                .store(cut, std::sync::atomic::Ordering::Release);
        }
        let seq = req.predicted;
        self.change_epoch
            .store(seq, std::sync::atomic::Ordering::Release);
        Ok(seq)
    }

    /// **R8c** — take the fact/home serialization point (`fact_home_lock`).
    /// Poison-tolerant, like the ontology lock: a panicked holder must not wedge
    /// every later fact/document write; the transaction's own rollback is what
    /// makes a panic safe here.
    ///
    /// **R9** — the members are now every path that reads the facts the document
    /// delete/rewrite gates scan and then writes a fact row: the create/update
    /// paths, `delete_fact`, both merge paths, and the two document gates above
    /// (see the field's own doc). The lock is **in-process by design**: the
    /// adapter is the single writer for its store.
    fn lock_fact_home(&self) -> std::sync::MutexGuard<'_, ()> {
        match self.fact_home_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    /// The wiki that owns a document, if it exists (a read; commits nothing).
    fn doc_wiki_of(&self, doc: &DocumentId) -> SpikeResult<Option<String>> {
        let mut c = self.engine.connection()?;
        self.doc_wiki_on(&mut c, doc)
    }

    /// [`Self::doc_wiki_of`] on the caller's connection (an open batch
    /// transaction sees its own earlier document writes).
    fn doc_wiki_on(
        &self,
        c: &mut relate::Connection,
        doc: &DocumentId,
    ) -> SpikeResult<Option<String>> {
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc.0.as_str().into()));
        let r = self.engine.write(
            c,
            "MATCH (d:Doc {doc_id: $doc}) RETURN d.wiki_id AS wiki",
            p,
        )?;
        Ok(r.rows.first().and_then(|row| as_str(&row[0])))
    }

    // ------------------------------------------------------------------
    // Wikis and documents
    // ------------------------------------------------------------------

    pub fn get_wiki(&self, wiki_id: &WikiId) -> SpikeResult<Wiki> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (w:Wiki {wiki_id: $wiki}) RETURN w.wiki_id AS id, w.name AS name",
            p,
        )?;
        r.rows
            .first()
            .map(|row| Wiki {
                wiki_id: WikiId(as_str(&row[0]).unwrap_or_default()),
                name: as_str(&row[1]).unwrap_or_default(),
            })
            .ok_or(SpikeError::Store(StoreError::WikiNotFound))
    }

    pub fn list_wikis(&self) -> SpikeResult<Vec<Wiki>> {
        let mut c = self.engine.connection()?;
        let r = c.query("MATCH (w:Wiki) RETURN w.wiki_id AS id, w.name AS name ORDER BY id")?;
        Ok(r.rows
            .iter()
            .map(|row| Wiki {
                wiki_id: WikiId(as_str(&row[0]).unwrap_or_default()),
                name: as_str(&row[1]).unwrap_or_default(),
            })
            .collect())
    }

    pub fn create_wiki(&self, name: &str) -> SpikeResult<Wiki> {
        let (wiki, _) = self.create_wiki_inner(name, None)?;
        Ok(wiki)
    }

    /// U2b (C-3): `createWiki` with the `:Change` row inside the same commit.
    pub fn create_wiki_changed(&self, name: &str) -> SpikeResult<(Wiki, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        let req = self.next_change_req(ChangeSpec {
            kind: "create_wiki".to_string(),
            wiki_id: None,
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        self.create_wiki_inner(name, Some(req))
    }

    fn create_wiki_inner(&self, name: &str, change: Option<ChangeReq>) -> SpikeResult<(Wiki, u64)> {
        if name.is_empty() || name.chars().count() > 100 {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "wiki name must be non-empty and at most 100 chars".into(),
            )));
        }
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<String> {
            let n = self.engine.next_id_on(&mut c, "id")?;
            let wiki_id = format!("wiki-{n}");
            let mut p = BTreeMap::new();
            p.insert("id".to_string(), Value::String(wiki_id.as_str().into()));
            p.insert("name".to_string(), Value::String(name.into()));
            self.engine.write(
                &mut c,
                "CREATE (w:Wiki {wiki_id: $id, name: $name}) RETURN w.wiki_id AS id",
                p,
            )?;
            Ok(wiki_id)
        })();
        let wiki_id = match outcome {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        let mut req = change;
        if let Some(r) = req.as_mut() {
            r.spec.wiki_id = Some(wiki_id.clone());
        }
        if let Some(r) = req.as_ref() {
            self.write_change_on(&mut c, r)?;
        }
        let cut = match req.as_ref() {
            Some(r) => self.trim_changes_on(&mut c, r.predicted)?,
            None => None,
        };
        let bookmark = self.commit(&mut c)?;
        let seq = match req.as_ref() {
            Some(r) => self.finish_change(r, bookmark, cut)?,
            None => {
                self.engine.record_bookmark(bookmark);
                0
            }
        };
        Ok((
            Wiki {
                wiki_id: WikiId(wiki_id),
                name: name.to_string(),
            },
            seq,
        ))
    }

    pub fn create_document(
        &self,
        wiki_id: &WikiId,
        title: &str,
        tags: &[String],
        author: Option<&str>,
    ) -> SpikeResult<Document> {
        let (doc, _) = self.create_document_inner(wiki_id, title, tags, author, None)?;
        Ok(doc)
    }

    /// U2b (C-3): `createDocument` with the `:Change` row inside the same commit.
    pub fn create_document_changed(
        &self,
        wiki_id: &WikiId,
        title: &str,
        tags: &[String],
        author: Option<&str>,
    ) -> SpikeResult<(Document, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        let req = self.next_change_req(ChangeSpec {
            kind: "create_document".to_string(),
            wiki_id: Some(wiki_id.0.clone()),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        self.create_document_inner(wiki_id, title, tags, author, Some(req))
    }

    fn create_document_inner(
        &self,
        wiki_id: &WikiId,
        title: &str,
        tags: &[String],
        author: Option<&str>,
        change: Option<ChangeReq>,
    ) -> SpikeResult<(Document, u64)> {
        let mut c = self.engine.connection()?;
        c.begin()?;
        let (doc, _) =
            match self.create_document_tx(&mut c, wiki_id, title, tags, author, change.clone()) {
                Ok(v) => v,
                Err(e) => {
                    let _ = c.rollback();
                    return Err(e);
                }
            };
        let cut = match change.as_ref() {
            Some(r) => self.trim_changes_on(&mut c, r.predicted)?,
            None => None,
        };
        let bookmark = self.commit(&mut c)?;
        let seq = match change.as_ref() {
            Some(r) => self.finish_change(r, bookmark, cut)?,
            None => {
                self.engine.record_bookmark(bookmark);
                0
            }
        };
        Ok((doc, seq))
    }

    /// C1 — the transaction-aware `createDocument`. The caller owns the
    /// transaction, the locks and the commit; this writes the document and its
    /// `:Change` row (when one was requested) on `c` and returns the
    /// transaction's own projection of the new document.
    fn create_document_tx(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
        title: &str,
        tags: &[String],
        author: Option<&str>,
        mut change: Option<ChangeReq>,
    ) -> SpikeResult<(Document, u64)> {
        self.require_wiki_on(c, wiki_id)?;
        if title.is_empty() || title.chars().count() > 200 {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "title must be non-empty and at most 200 chars".into(),
            )));
        }
        let now = now();
        let n = self.engine.next_id_on(c, "id")?;
        let doc_id = format!("doc-{n}");
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc_id.as_str().into()));
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert("title".to_string(), Value::String(title.into()));
        let r = self.engine.write(
            c,
            "MATCH (w:Wiki {wiki_id: $wiki}) \
             CREATE (d:Doc {doc_id: $doc, wiki_id: $wiki, title: $title, \
                            revision: 0, state: 'Draft'}) \
             RETURN d.doc_id AS id",
            p,
        )?;
        if r.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::WikiNotFound));
        }
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc_id.as_str().into()));
        p.insert(
            "tags".to_string(),
            Value::List(
                tags.iter()
                    .map(|t| Value::String(t.as_str().into()))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        p.insert(
            "author".to_string(),
            Value::String(author.unwrap_or("").into()),
        );
        p.insert("now".to_string(), Value::String(now.as_str().into()));
        self.engine.write(
            c,
            "MATCH (d:Doc {doc_id: $doc}) \
             SET d.tags = $tags, d.author = $author, d.created_at = $now, d.updated_at = $now",
            p,
        )?;
        if let Some(r) = change.as_mut() {
            r.spec.wiki_id = Some(wiki_id.0.clone());
            self.write_change_on(c, r)?;
        }
        let seq = change.as_ref().map(|r| r.predicted).unwrap_or(0);
        let doc = self
            .get_document_on(c, &DocumentId(doc_id))?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        Ok((doc, seq))
    }

    /// `updateDocument`: replace the node + edge set, bump the revision, and
    /// refresh the lexical sidecar.
    pub fn update_document(
        &self,
        document_id: &DocumentId,
        graph: &Graph,
        vectors: &[(NodeId, Vec<f32>)],
        base_revision: u64,
    ) -> SpikeResult<Document> {
        self.update_document_meta(document_id, graph, vectors, base_revision, None, None)
    }

    /// The wire shape: `updateDocument` may also set `title` / `tags` in the same
    /// mutation.
    pub fn update_document_meta(
        &self,
        document_id: &DocumentId,
        graph: &Graph,
        vectors: &[(NodeId, Vec<f32>)],
        base_revision: u64,
        title: Option<&str>,
        tags: Option<&[String]>,
    ) -> SpikeResult<Document> {
        let (doc, _) = self.retry_on_conflict(|| {
            self.try_update_document_meta(
                document_id,
                graph,
                vectors,
                base_revision,
                title,
                tags,
                None,
            )
        })?;
        Ok(doc)
    }

    /// U2b (C-3): `updateDocument` with the `:Change` row inside the same
    /// commit. The returned `u64` is that commit's own bookmark.
    pub fn update_document_meta_changed(
        &self,
        document_id: &DocumentId,
        graph: &Graph,
        vectors: &[(NodeId, Vec<f32>)],
        base_revision: u64,
        title: Option<&str>,
        tags: Option<&[String]>,
    ) -> SpikeResult<(Document, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        let wiki = self
            .doc_wiki_of(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        let req = self.next_change_req(ChangeSpec {
            kind: "update_document".to_string(),
            wiki_id: Some(wiki),
            node_ids: graph.nodes.iter().map(|n| n.node_id.0.clone()).collect(),
            edge_ids: graph
                .edges
                .iter()
                .map(|e| crate::EdgeIdRef::of(e).encode())
                .collect(),
        });
        let (doc, seq) = self.retry_on_conflict(|| {
            self.try_update_document_meta(
                document_id,
                graph,
                vectors,
                base_revision,
                title,
                tags,
                Some(req.clone()),
            )
        })?;
        Ok((doc, seq.unwrap_or(0)))
    }

    #[allow(clippy::too_many_arguments)]
    fn try_update_document_meta(
        &self,
        document_id: &DocumentId,
        graph: &Graph,
        vectors: &[(NodeId, Vec<f32>)],
        base_revision: u64,
        title: Option<&str>,
        tags: Option<&[String]>,
        change: Option<ChangeReq>,
    ) -> SpikeResult<(Document, Option<u64>)> {
        // **R8c** — the rewrite's fact gate (A2-R2/H3) is the delete gate's
        // sibling: it too scans committed `:Fact` rows and then removes nodes,
        // so it takes the fact/home serialization point for the whole
        // transaction. A create homed (or citing) into the removed set can no
        // longer land between the scan and the commit.
        let _guard = self.lock_fact_home();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let (doc, _) = match self.update_document_tx(
            &mut c,
            document_id,
            graph,
            vectors,
            base_revision,
            title,
            tags,
            change.clone(),
            false,
            true,
        ) {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        let cut = match change.as_ref() {
            Some(r) => self.trim_changes_on(&mut c, r.predicted)?,
            None => None,
        };
        let bookmark = self.commit(&mut c)?;
        let seq = match change.as_ref() {
            Some(r) => Some(self.finish_change(r, bookmark, cut)?),
            None => {
                self.engine.record_bookmark(bookmark);
                None
            }
        };
        // **A2-R1b (H1b/H2)** — the rewrite changed the identity set and pruned
        // any vanished annotations; revalidate on the next validity read so the
        // status cannot lag the committed graph.
        self.mark_ontology_dirty();

        // The landed lexical leg indexes the document's title/tags as part of
        // every node's text (a doc is retrievable by its title).
        let doc_tags = doc.tags.join(" ");
        let pairs: Vec<(String, String)> = graph
            .nodes
            .iter()
            .map(|n| {
                let value = n.value.clone().unwrap_or_default();
                (
                    n.node_id.0.clone(),
                    format!("{value} {} {doc_tags}", doc.title)
                        .trim()
                        .to_string(),
                )
            })
            .collect();
        self.engine
            .replace_lexical_doc(&doc.wiki_id.0, &document_id.0, &pairs)?;

        // §4.4.1a on-community-member-change: every new node of this document
        // that is a community member flips that community STALE (the landed
        // `member_locs` predicate uses the updated graph's node set).
        let member_locs: Vec<String> = graph
            .nodes
            .iter()
            .map(|n| loc_key(document_id, &n.node_id))
            .collect();
        self.mark_communities_stale(&member_locs)?;

        let doc = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        Ok((doc, seq))
    }

    /// C1 — the transaction-aware `updateDocument` (the `try_update_document_meta`
    /// body without the lock/commit/side-effects). `defer_fact_gate` skips the
    /// H3 committed-fact scan for a batch's intermediate states; the C2
    /// post-state pass validates the final graph instead.
    #[allow(clippy::too_many_arguments)]
    fn update_document_tx(
        &self,
        c: &mut relate::Connection,
        document_id: &DocumentId,
        graph: &Graph,
        vectors: &[(NodeId, Vec<f32>)],
        base_revision: u64,
        title: Option<&str>,
        tags: Option<&[String]>,
        mut change: Option<ChangeReq>,
        defer_fact_gate: bool,
        bump_revision: bool,
    ) -> SpikeResult<(Document, u64)> {
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let head = self.engine.write(
            c,
            "MATCH (d:Doc {doc_id: $doc}) RETURN d.revision AS rev, d.wiki_id AS wiki",
            p.clone(),
        )?;
        if head.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        }
        let revision = as_i64(&head.rows[0][0]).unwrap_or(-1);
        let reconcile = if revision != base_revision as i64 {
            let anns = self.annotations.lock().unwrap();
            match anns.get(&document_id.0) {
                Some(set) => (base_revision + 1..=revision.max(0) as u64).all(|r| set.contains(&r)),
                None => false,
            }
        } else {
            false
        };
        if revision != base_revision as i64 && !reconcile {
            return Err(SpikeError::Store(StoreError::ConflictError));
        }
        let reconciled_states: HashMap<
            (DocumentId, NodeId, DocumentId, NodeId, EdgeKind),
            ReferenceState,
        > = if reconcile {
            match self.get_document_on(c, document_id)? {
                Some(current) => current
                    .graph
                    .edges
                    .iter()
                    .filter_map(|e| {
                        e.state.map(|s| {
                            (
                                (
                                    e.source.0.clone(),
                                    e.source.1.clone(),
                                    e.target.0.clone(),
                                    e.target.1.clone(),
                                    e.kind,
                                ),
                                s,
                            )
                        })
                    })
                    .collect(),
                None => HashMap::new(),
            }
        } else {
            HashMap::new()
        };
        // §4.1.3: exactly one doc-head and one doc-end.
        let heads = graph
            .edges
            .iter()
            .filter(|e| e.kind == EdgeKind::DocHead)
            .count();
        let ends = graph
            .edges
            .iter()
            .filter(|e| e.kind == EdgeKind::DocEnd)
            .count();
        if heads != 1 || ends != 1 {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "graph must be a valid Provident graph (exactly one doc-head and one doc-end)"
                    .into(),
            )));
        }
        let wiki_id = as_str(&head.rows[0][1]).unwrap_or_default();

        // The new node set, for self-referential target resolution.
        let node_map: HashMap<NodeId, (Option<String>, NodeKind)> = graph
            .nodes
            .iter()
            .map(|n| (n.node_id.clone(), (n.value.clone(), n.kind)))
            .collect();

        // Edge states are derived for `state: None`, non-cross-wiki edges — the
        // landed rule (`derive_unstated_reference_states`).
        // §4.2.7.5 / GRAPH-OWNS-RELATION-AND-MERGE: a `Relation` edge whose
        // same-document endpoint vanished from the replaced graph is pruned, so a
        // removed end-point removes the triple (never a zombie). A cross-document
        // endpoint is left to the owning document's own pass (the landed rule).
        let mut edge_rows: Vec<Value> = Vec::new();
        for (ord, edge) in graph.edges.iter().enumerate() {
            if relation_edge_is_pruned(edge, document_id, &graph.nodes) {
                continue;
            }
            let mut state = self.derive_edge_state(c, edge, document_id, &node_map)?;
            if let Some(s) = reconciled_states.get(&(
                edge.source.0.clone(),
                edge.source.1.clone(),
                edge.target.0.clone(),
                edge.target.1.clone(),
                edge.kind,
            )) {
                state = Some(*s);
            }
            let mut m = BTreeMap::new();
            m.insert("id".to_string(), Value::String(edge_id(edge).into()));
            m.insert(
                "sd".to_string(),
                Value::String(edge.source.0 .0.as_str().into()),
            );
            m.insert(
                "sn".to_string(),
                Value::String(edge.source.1 .0.as_str().into()),
            );
            m.insert(
                "td".to_string(),
                Value::String(edge.target.0 .0.as_str().into()),
            );
            m.insert(
                "tn".to_string(),
                Value::String(edge.target.1 .0.as_str().into()),
            );
            m.insert(
                "kind".to_string(),
                Value::String(edge_kind_str(edge.kind).into()),
            );
            m.insert(
                "state".to_string(),
                match state {
                    Some(s) => Value::String(state_str(s).into()),
                    None => Value::Null,
                },
            );
            m.insert("cross".to_string(), Value::Bool(edge.cross_wiki));
            m.insert(
                "rt".to_string(),
                match &edge.relation_type {
                    Some(s) => Value::String(s.as_str().into()),
                    None => Value::Null,
                },
            );
            m.insert("ord".to_string(), Value::Int(ord as i64));
            m.insert("created".to_string(), Value::String(now().as_str().into()));
            edge_rows.push(Value::Map(m.into()));
        }

        // Node rows, split by the presence of an embedding.
        let mut with_vec: Vec<Value> = Vec::new();
        let mut without_vec: Vec<Value> = Vec::new();
        for (ord, node) in graph.nodes.iter().enumerate() {
            let mut m = BTreeMap::new();
            m.insert(
                "key".to_string(),
                Value::String(format!("{}/{}", document_id.0, node.node_id.0).into()),
            );
            m.insert(
                "nid".to_string(),
                Value::String(node.node_id.0.as_str().into()),
            );
            m.insert(
                "kind".to_string(),
                Value::String(node_kind_str(node.kind).into()),
            );
            m.insert(
                "value".to_string(),
                match &node.value {
                    Some(v) => Value::String(v.as_str().into()),
                    None => Value::Null,
                },
            );
            m.insert(
                "fk".to_string(),
                match &node.fact_key {
                    Some(s) => Value::String(s.as_str().into()),
                    None => Value::Null,
                },
            );
            let (td, tn) = match &node.target {
                Some((d, n)) => (
                    Value::String(d.0.as_str().into()),
                    Value::String(n.0.as_str().into()),
                ),
                None => (Value::Null, Value::Null),
            };
            m.insert("td".to_string(), td);
            m.insert("tn".to_string(), tn);
            m.insert("ord".to_string(), Value::Int(ord as i64));
            match vectors.iter().find(|(id, _)| id == &node.node_id) {
                Some((_, vec)) => {
                    m.insert(
                        "vec".to_string(),
                        Value::List(
                            vec.iter()
                                .map(|f| Value::Float(*f as f64))
                                .collect::<Vec<_>>()
                                .into(),
                        ),
                    );
                    // §4.5.3a.2: the binary field is derived at write time, so
                    // every embedded write path carries it (the same rule as
                    // `set_node_embedding`).
                    m.insert(
                        "sig".to_string(),
                        Value::String(crate::relate::binary_signature(vec).as_str().into()),
                    );
                    with_vec.push(Value::Map(m.into()));
                }
                None => without_vec.push(Value::Map(m.into())),
            }
        }

        let outcome = (|| -> SpikeResult<()> {
            // **A2-R2 (H3, decision A) — refuse a rewrite that would dangle a
            // committed fact's citation or home.** The check runs before any
            // deletion, inside the rewrite's own transaction, so a refusal writes
            // nothing (the caller re-points a citation with the fact update route,
            // or retires a home-vanishing fact with the delete route). Scope
            // mirrors `delete_document`'s gate: every committed `:Fact`,
            // cross-wiki citations included. Only nodes the current document
            // actually has and the new graph drops are "removed"; a synthetic
            // home that never resolved is not this rewrite's doing.
            //
            // **C1 — the batch deferral.** A batch skips this pre-state gate for
            // its intermediate states and validates the final state in C2 (a
            // re-point in the same transaction makes the removal valid).
            let new_node_ids: HashSet<&str> =
                graph.nodes.iter().map(|n| n.node_id.0.as_str()).collect();
            let current = self.engine.write(
                c,
                "MATCH (n:N {doc_id: $doc}) RETURN n.node_id AS node_id",
                p.clone(),
            )?;
            let removed: HashSet<String> = current
                .rows
                .iter()
                .filter_map(|row| as_str(&row[0]))
                .filter(|node| !new_node_ids.contains(node.as_str()))
                .collect();
            if !defer_fact_gate && !removed.is_empty() {
                let facts = self.engine.write(
                    c,
                    "MATCH (f:Fact) RETURN f.citations AS cites, f.document_id AS home_doc, \
                            f.node_id AS home_node",
                    BTreeMap::new(),
                )?;
                for row in &facts.rows {
                    if as_str(&row[1]).as_deref() == Some(document_id.0.as_str())
                        && as_str(&row[2])
                            .as_deref()
                            .is_some_and(|node| removed.contains(node))
                    {
                        return Err(SpikeError::Store(StoreError::DocumentInUse));
                    }
                    for citation in as_str_list(&row[0]) {
                        if let Some((cited_doc, cited_node)) = citation.split_once('\u{1f}') {
                            if cited_doc == document_id.0 && removed.contains(cited_node) {
                                return Err(SpikeError::Store(StoreError::DocumentInUse));
                            }
                        }
                    }
                }
            }
            self.engine
                .write(c, "MATCH (e:Edge {doc_id: $doc}) DELETE e", p.clone())?;
            self.engine
                .write(c, "MATCH (n:N {doc_id: $doc}) DETACH DELETE n", p.clone())?;
            let mut pw = p.clone();
            pw.insert("wiki".to_string(), Value::String(wiki_id.as_str().into()));
            if !with_vec.is_empty() {
                let mut pw = pw.clone();
                pw.insert("rows".to_string(), Value::List(with_vec.clone().into()));
                self.engine.write(
                    c,
                    &format!(
                        "UNWIND $rows AS r \
                         CREATE (n:N {{key: r.key, wiki_id: $wiki, doc_id: $doc, node_id: r.nid, \
                                      kind: r.kind, value: r.value, fact_key: r.fk, \
                                      target_doc: r.td, target_node: r.tn, ord: r.ord, \
                                      embedding: vector(r.vec, {}, FLOAT32), \
                                      binary_sig: r.sig}})",
                        self.engine.dim()
                    ),
                    pw,
                )?;
            }
            if !without_vec.is_empty() {
                let mut pw = pw.clone();
                pw.insert("rows".to_string(), Value::List(without_vec.clone().into()));
                self.engine.write(
                    c,
                    "UNWIND $rows AS r \
                     CREATE (n:N {key: r.key, wiki_id: $wiki, doc_id: $doc, node_id: r.nid, \
                                  kind: r.kind, value: r.value, fact_key: r.fk, \
                                  target_doc: r.td, target_node: r.tn, ord: r.ord})",
                    pw,
                )?;
            }
            let mut pk = p.clone();
            pk.insert(
                "nodes".to_string(),
                Value::List(
                    graph
                        .nodes
                        .iter()
                        .map(|n| Value::String(n.node_id.0.as_str().into()))
                        .collect::<Vec<_>>()
                        .into(),
                ),
            );
            c.query_with_params(
                "UNWIND $nodes AS nid MERGE (k:Known {key: $doc + '\u{1f}' + nid}) \
                 SET k.doc_id = $doc, k.node_id = nid",
                pk.clone(),
            )?;
            if !edge_rows.is_empty() {
                let mut pe = p.clone();
                pe.insert("wiki".to_string(), Value::String(wiki_id.as_str().into()));
                pe.insert("edges".to_string(), Value::List(edge_rows.clone().into()));
                self.engine.write(
                    c,
                    "UNWIND $edges AS e \
                     CREATE (:Edge {edge_id: e.id, doc_id: $doc, wiki_id: $wiki, \
                                    src_doc: e.sd, src_node: e.sn, tgt_doc: e.td, \
                                    tgt_node: e.tn, kind: e.kind, state: e.state, \
                                    cross_wiki: e.cross, relation_type: e.rt, ord: e.ord, \
                                    created_at: e.created})",
                    pe,
                )?;
            }
            // **A2-R1b (H2, decision A) — prune exactly the annotations whose
            // identity no longer exists after this rewrite**, keeping the
            // survivors (`annotation_survives_document_rewrite`). For nodes, the
            // new node set is known; for edges, the validator's own existence
            // predicate is reused, so the prune and the §6.4 check cannot
            // disagree. Both run inside the rewrite's transaction.
            self.engine.write(
                c,
                "MATCH (v) WHERE any(l IN labels(v) WHERE l STARTS WITH 'Ont_') AND \
                    v.entity = 'node' AND v.doc_id = $doc AND NOT v.node_id IN $nodes \
                 DELETE v",
                pk,
            )?;
            self.engine.write(
                c,
                "MATCH (v) WHERE any(l IN labels(v) WHERE l STARTS WITH 'Ont_') AND \
                    v.entity = 'relationship' AND (v.src_doc = $doc OR v.tgt_doc = $doc) \
                 OPTIONAL MATCH (e:Edge {src_doc: v.src_doc, src_node: v.src_node, \
                    tgt_doc: v.tgt_doc, tgt_node: v.tgt_node, kind: v.kind}) \
                 WHERE (v.relation_type IS NULL AND e.relation_type IS NULL) OR \
                       e.relation_type = v.relation_type \
                 WITH v, e WHERE e IS NULL \
                 DELETE v",
                p.clone(),
            )?;
            let mut pn = p.clone();
            pn.insert("now".to_string(), Value::String(now().as_str().into()));
            // **C4b (L4)** — a fresh creation's own graph takes no revision
            // bump: the create *is* the record, and an `update_document` row
            // would break the approval's two-row story. `base_revision` stays
            // sane because the fresh document is revision `0` both before and
            // after.
            if bump_revision {
                self.engine.write(
                    c,
                    "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now",
                    pn.clone(),
                )?;
            }
            if title.is_some() || tags.is_some() {
                let mut pm = pn.clone();
                pm.insert(
                    "title".to_string(),
                    match title {
                        Some(t) => Value::String(t.into()),
                        None => Value::Null,
                    },
                );
                pm.insert(
                    "tags".to_string(),
                    match tags {
                        Some(ts) => Value::List(
                            ts.iter()
                                .map(|t| Value::String(t.as_str().into()))
                                .collect::<Vec<_>>()
                                .into(),
                        ),
                        None => Value::Null,
                    },
                );
                self.engine.write(
                    c,
                    "MATCH (d:Doc {doc_id: $doc}) \
                     SET d.title = coalesce($title, d.title), d.tags = coalesce($tags, d.tags)",
                    pm,
                )?;
            }
            Ok(())
        })();
        outcome?;
        if let Some(r) = change.as_mut() {
            r.spec.wiki_id = Some(wiki_id.clone());
            self.write_change_on(c, r)?;
        }
        let seq = change.as_ref().map(|r| r.predicted).unwrap_or(0);
        let doc = self
            .get_document_on(c, document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        Ok((doc, seq))
    }

    pub fn get_document(&self, document_id: &DocumentId) -> SpikeResult<Option<Document>> {
        let mut c = self.engine.connection()?;
        self.get_document_on(&mut c, document_id)
    }

    /// [`Self::get_document`] on the caller's connection (an open batch
    /// transaction sees the document state its earlier ops produced).
    fn get_document_on(
        &self,
        c: &mut relate::Connection,
        document_id: &DocumentId,
    ) -> SpikeResult<Option<Document>> {
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let head = self.engine.write(
            c,
            "MATCH (d:Doc {doc_id: $doc}) \
             RETURN d.wiki_id AS wiki, d.title AS title, d.revision AS rev, d.state AS state, \
                    d.tags AS tags, d.author AS author, d.created_at AS created, \
                    d.updated_at AS updated, d.attests_wiki AS aw, d.attests_fact AS af, \
                    d.attests_caller AS ac, d.attests_authorship_source AS asrc, \
                    d.attests_authorship_authority AS aauth, \
                    d.attests_replaced_document AS rd, d.attests_replaced_node AS rn, \
                    d.attests_prior_source AS ps, d.attests_prior_authority AS pa, \
                    d.attests_reason AS ar",
            p.clone(),
        )?;
        if head.rows.is_empty() {
            return Ok(None);
        }
        let row = &head.rows[0];
        let nodes = self.engine.write(
            c,
            "MATCH (n:N {doc_id: $doc}) \
             RETURN n.node_id AS id, n.kind AS kind, n.value AS value, n.fact_key AS fk, \
                    n.target_doc AS td, n.target_node AS tn ORDER BY n.ord",
            p.clone(),
        )?;
        let edges = self.engine.write(
            c,
            "MATCH (e:Edge {doc_id: $doc}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt ORDER BY e.ord",
            p,
        )?;
        Ok(Some(Document {
            document_id: document_id.clone(),
            wiki_id: WikiId(as_str(&row[0]).unwrap_or_default()),
            revision: as_i64(&row[2]).unwrap_or(0).max(0) as u64,
            state: parse_doc_state(&as_str(&row[3]).unwrap_or_default()),
            graph: Graph {
                nodes: nodes
                    .rows
                    .iter()
                    .map(|r| node_from_row(r, document_id))
                    .collect(),
                edges: edges.rows.iter().map(|r| edge_from_row(r)).collect(),
            },
            title: as_str(&row[1]).unwrap_or_default(),
            created_at: as_str(&row[6]).unwrap_or_default(),
            updated_at: as_str(&row[7]).unwrap_or_default(),
            tags: as_str_list(&row[4]),
            author: Some(as_str(&row[5]).unwrap_or_default()).filter(|s| !s.is_empty()),
            attests_wiki: as_str(&row[8]),
            attests_fact: as_str(&row[9]),
            attests_caller: as_str(&row[10]),
            attests_authorship_source: as_str(&row[11]),
            attests_authorship_authority: as_str(&row[12]),
            attests_replaced_document: as_str(&row[13]),
            attests_replaced_node: as_str(&row[14]),
            attests_prior_source: as_str(&row[15]),
            attests_prior_authority: as_str(&row[16]),
            attests_reason: as_str(&row[17]),
        }))
    }

    /// **ER-01 E2 — the batched citation wiki resolution.** One lookup for every
    /// distinct cited document on a page: `MATCH (d:Doc) WHERE d.doc_id IN
    /// $docs RETURN d.doc_id, d.wiki_id`. A cited document missing from the
    /// store simply has no row, so the caller projects its citation with
    /// `wiki_id: null` (never dropped) — the same semantics as the E1
    /// per-citation `get_document` read, in one query instead of N.
    pub fn wiki_ids_for_documents(
        &self,
        document_ids: &[DocumentId],
    ) -> SpikeResult<HashMap<DocumentId, WikiId>> {
        // **M4 (B2)** — the one-shot degraded-projection seam. Its *only* caller
        // in production is the pre-commit response projection; an empty map
        // projects every citation with `wiki_id: null`, never a refusal. The
        // `_on` form below is deliberately seam-free: a page read is not a
        // post-commit projection.
        if self
            .force_empty_citation_wikis
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            return Ok(HashMap::new());
        }
        if document_ids.is_empty() {
            // No connection for the common no-citations case (the `_on` form
            // keeps the same guard for a caller that already holds one).
            return Ok(HashMap::new());
        }
        let mut c = self.engine.connection()?;
        self.wiki_ids_for_documents_on(&mut c, document_ids)
    }

    /// [`Self::wiki_ids_for_documents`] **on the caller's connection** — the
    /// `_on` form the read family already uses (`get_document_on`,
    /// `attestations_at_on`, `export_watermark_on`). The export's page sandwich
    /// must not open a second connection between its two token reads (WX-3), so
    /// it uses this form.
    pub fn wiki_ids_for_documents_on(
        &self,
        c: &mut relate::Connection,
        document_ids: &[DocumentId],
    ) -> SpikeResult<HashMap<DocumentId, WikiId>> {
        if document_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut p = BTreeMap::new();
        p.insert(
            "docs".to_string(),
            Value::List(
                document_ids
                    .iter()
                    .map(|d| Value::String(d.0.as_str().into()))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        let r = self.engine.write(
            c,
            "MATCH (d:Doc) WHERE d.doc_id IN $docs \
             RETURN d.doc_id AS doc, d.wiki_id AS wiki",
            p,
        )?;
        let mut out = HashMap::with_capacity(r.rows.len());
        for row in &r.rows {
            if let (Some(doc), Some(wiki)) = (as_str(&row[0]), as_str(&row[1])) {
                out.insert(DocumentId(doc), WikiId(wiki));
            }
        }
        Ok(out)
    }

    pub fn list_documents(
        &self,
        wiki_id: &WikiId,
        filter: &ListDocumentsFilter,
    ) -> SpikeResult<DocumentList> {
        self.require_wiki(wiki_id)?;
        let page = filter.page.unwrap_or(1);
        let page_size = filter.page_size.unwrap_or(20);
        if page < 1 || !(1..=100).contains(&page_size) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "page must be >= 1 and page_size must be in 1..=100".into(),
            )));
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (d:Doc {wiki_id: $wiki}) \
             RETURN d.doc_id AS id, d.title AS title, d.state AS state, d.revision AS rev, \
                    d.updated_at AS updated, d.tags AS tags ORDER BY id",
            p,
        )?;
        let mut matched: Vec<DocumentSummary> = r
            .rows
            .iter()
            .filter(|row| {
                filter
                    .state
                    .map(|wanted| parse_doc_state(&as_str(&row[2]).unwrap_or_default()) == wanted)
                    .unwrap_or(true)
            })
            .filter(|row| {
                filter
                    .tag
                    .as_ref()
                    .map(|tag| as_str_list(&row[5]).contains(tag))
                    .unwrap_or(true)
            })
            .map(|row| DocumentSummary {
                document_id: DocumentId(as_str(&row[0]).unwrap_or_default()),
                wiki_id: wiki_id.clone(),
                title: as_str(&row[1]).unwrap_or_default(),
                state: parse_doc_state(&as_str(&row[2]).unwrap_or_default()),
                revision: as_i64(&row[3]).unwrap_or_default().max(0) as u64,
                updated_at: as_str(&row[4]).unwrap_or_default(),
            })
            .collect();
        matched.sort_by(|a, b| a.document_id.0.cmp(&b.document_id.0));
        let total = matched.len();
        let start = (page as usize - 1).saturating_mul(page_size as usize);
        let items = if start >= total {
            Vec::new()
        } else {
            matched
                .into_iter()
                .skip(start)
                .take(page_size as usize)
                .collect()
        };
        Ok(DocumentList {
            items,
            total: total as u64,
            page,
            page_size,
        })
    }

    // ------------------------------------------------------------------
    // Edges and reference states
    // ------------------------------------------------------------------

    pub fn edges_for_document(&self, document_id: &DocumentId) -> SpikeResult<Vec<Edge>> {
        if !self.doc_exists(document_id)? {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        }
        self.query_edges(
            "MATCH (e:Edge {doc_id: $doc}) RETURN e.src_doc AS sd, e.src_node AS sn, \
             e.tgt_doc AS td, e.tgt_node AS tn, e.kind AS kind, e.state AS state, \
             e.cross_wiki AS cross, e.relation_type AS rt ORDER BY e.ord",
            [("doc", document_id.0.clone())],
        )
    }

    pub fn edges_from(&self, document_id: &DocumentId, node_id: &NodeId) -> SpikeResult<Vec<Edge>> {
        if !self.doc_exists(document_id)? {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        }
        if !self.node_exists(document_id, node_id)? {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "node does not exist in document".into(),
            )));
        }
        self.query_edges(
            "MATCH (e:Edge {doc_id: $doc, src_node: $node}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt ORDER BY e.ord",
            [("doc", document_id.0.clone()), ("node", node_id.0.clone())],
        )
    }

    pub fn edges_to(&self, document_id: &DocumentId, node_id: &NodeId) -> SpikeResult<Vec<Edge>> {
        if !self.doc_exists(document_id)? {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        }
        if !self.node_exists(document_id, node_id)? {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "node does not exist in document".into(),
            )));
        }
        self.query_edges(
            "MATCH (e:Edge {tgt_doc: $doc, tgt_node: $node}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt ORDER BY e.ord",
            [("doc", document_id.0.clone()), ("node", node_id.0.clone())],
        )
    }

    pub fn edges_by_kind(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
        kind: EdgeKind,
    ) -> SpikeResult<Vec<Edge>> {
        if !self.doc_exists(document_id)? {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        }
        if !self.node_exists(document_id, node_id)? {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "node does not exist in document".into(),
            )));
        }
        self.query_edges(
            "MATCH (e:Edge {doc_id: $doc, src_node: $node, kind: $kind}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt ORDER BY e.ord",
            [
                ("doc", document_id.0.clone()),
                ("node", node_id.0.clone()),
                ("kind", edge_kind_str(kind).to_string()),
            ],
        )
    }

    pub fn doc_head_for_document(&self, document_id: &DocumentId) -> SpikeResult<Node> {
        if !self.doc_exists(document_id)? {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let r = self.engine.write(
            &mut c,
            "MATCH (e:Edge {doc_id: $doc, kind: 'DocHead'}) RETURN e.tgt_node AS n LIMIT 1",
            p,
        )?;
        if r.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        let node_id = as_str(&r.rows[0][0]).unwrap_or_default();
        let mut pn = BTreeMap::new();
        pn.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        pn.insert("node".to_string(), Value::String(node_id.as_str().into()));
        let n = self.engine.write(
            &mut c,
            "MATCH (n:N {doc_id: $doc, node_id: $node}) \
             RETURN n.node_id AS id, n.kind AS kind, n.value AS value, n.fact_key AS fk, \
                    n.target_doc AS td, n.target_node AS tn",
            pn,
        )?;
        if n.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        Ok(node_from_row(&n.rows[0], document_id))
    }

    /// §4.4.3 — the publish gate: a `BROKEN`/`STALE` stored reference, or a
    /// non-cross-wiki reference whose target is not live, blocks publication.
    pub fn publish_document(&self, document_id: &DocumentId) -> SpikeResult<Document> {
        self.retry_on_conflict(|| self.try_publish_document(document_id, None))
            .map(|(doc, _)| doc)
    }

    /// U2b (C-3): `publishDocument` with the `:Change` row in the same commit.
    pub fn publish_document_changed(
        &self,
        document_id: &DocumentId,
    ) -> SpikeResult<(Document, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        let wiki = self
            .doc_wiki_of(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        let req = self.next_change_req(ChangeSpec {
            kind: "publish_document".to_string(),
            wiki_id: Some(wiki),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        let (doc, seq) =
            self.retry_on_conflict(|| self.try_publish_document(document_id, Some(req.clone())))?;
        Ok((doc, seq.unwrap_or(0)))
    }

    fn try_publish_document(
        &self,
        document_id: &DocumentId,
        change: Option<ChangeReq>,
    ) -> SpikeResult<(Document, Option<u64>)> {
        let current = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        for edge in &current.graph.edges {
            if !matches!(
                edge.kind,
                EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
            ) {
                continue;
            }
            if matches!(
                edge.state,
                Some(ReferenceState::Broken) | Some(ReferenceState::Stale)
            ) {
                return Err(SpikeError::Store(StoreError::UnresolvedReference));
            }
            if !edge.cross_wiki && !self.target_is_live(&edge.target.0 .0, &edge.target.1 .0)? {
                return Err(SpikeError::Store(StoreError::UnresolvedReference));
            }
        }
        // §4.4.1a: a node of this document that is a member of a STALE community
        // blocks publication until the community is re-derived.
        {
            let mut c = self.engine.connection()?;
            let comms = self.engine.write(
                &mut c,
                "MATCH (c:Community) RETURN c.members AS members, c.state AS state",
                BTreeMap::new(),
            )?;
            for row in &comms.rows {
                if as_str(&row[1]).as_deref() != Some("Stale") {
                    continue;
                }
                let members = as_str_list(&row[0]);
                if current
                    .graph
                    .nodes
                    .iter()
                    .any(|n| members.contains(&loc_key(document_id, &n.node_id)))
                {
                    return Err(SpikeError::Store(StoreError::UnresolvedReference));
                }
            }
        }
        if !current.state.can_transition_to(DocState::Published) {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        self.transition_mutation(document_id, DocState::Published, change, false)
    }

    pub fn unpublish_document(&self, document_id: &DocumentId) -> SpikeResult<Document> {
        let current = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        if !current.state.can_transition_to(DocState::Draft) {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        self.transition_mutation(document_id, DocState::Draft, None, false)
            .map(|(doc, _)| doc)
    }

    /// U2b (C-3): `unpublishDocument` with the `:Change` row in the same commit.
    pub fn unpublish_document_changed(
        &self,
        document_id: &DocumentId,
    ) -> SpikeResult<(Document, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        let current = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        if !current.state.can_transition_to(DocState::Draft) {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        let req = self.next_change_req(ChangeSpec {
            kind: "unpublish_document".to_string(),
            wiki_id: Some(current.wiki_id.0.clone()),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        let (doc, seq) =
            self.transition_mutation(document_id, DocState::Draft, Some(req), false)?;
        Ok((doc, seq.unwrap_or(0)))
    }

    pub fn archive_document(&self, document_id: &DocumentId) -> SpikeResult<Document> {
        let current = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        if !current.state.can_transition_to(DocState::Archived) {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        self.transition_mutation(document_id, DocState::Archived, None, true)
            .map(|(doc, _)| doc)
    }

    /// U2b (C-3): `archiveDocument` — the state transition, the incoming-edge
    /// propagation and the `:Change` row all share one commit.
    pub fn archive_document_changed(
        &self,
        document_id: &DocumentId,
    ) -> SpikeResult<(Document, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        let current = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        if !current.state.can_transition_to(DocState::Archived) {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        let req = self.next_change_req(ChangeSpec {
            kind: "archive_document".to_string(),
            wiki_id: Some(current.wiki_id.0.clone()),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        let (doc, seq) =
            self.transition_mutation(document_id, DocState::Archived, Some(req), true)?;
        Ok((doc, seq.unwrap_or(0)))
    }

    /// One transaction: the state transition, the optional archive propagation,
    /// the optional `:Change` row and the retention trim.
    fn transition_mutation(
        &self,
        document_id: &DocumentId,
        to: DocState,
        change: Option<ChangeReq>,
        propagate_archive: bool,
    ) -> SpikeResult<(Document, Option<u64>)> {
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<()> {
            self.transition_on(&mut c, document_id, to)?;
            if propagate_archive {
                self.propagate_target_archive_on(&mut c, document_id)?;
            }
            Ok(())
        })();
        if let Err(e) = outcome {
            let _ = c.rollback();
            return Err(e);
        }
        if let Some(r) = change.as_ref() {
            self.write_change_on(&mut c, r)?;
        }
        let cut = match change.as_ref() {
            Some(r) => self.trim_changes_on(&mut c, r.predicted)?,
            None => None,
        };
        let bookmark = self.commit(&mut c)?;
        let seq = match change.as_ref() {
            Some(r) => Some(self.finish_change(r, bookmark, cut)?),
            None => {
                self.engine.record_bookmark(bookmark);
                None
            }
        };
        let doc = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        Ok((doc, seq))
    }

    /// Archiving a target flips every incoming link/crosslink to BROKEN and every
    /// incoming embed to STALE, bumping each referencing document.
    fn propagate_target_archive_on(
        &self,
        c: &mut relate::Connection,
        document_id: &DocumentId,
    ) -> SpikeResult<()> {
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let rows = self.engine.write(
            c,
            "MATCH (e:Edge {tgt_doc: $doc}) \
             WHERE e.kind IN ['Link', 'Embed', 'Crosslink'] AND e.doc_id <> $doc \
             RETURN e.doc_id AS src_doc, e.src_node AS sn, e.tgt_node AS tn, e.kind AS kind",
            p,
        )?;
        let mut docs: Vec<String> = Vec::new();
        for row in &rows.rows {
            let src_doc = as_str(&row[0]).unwrap_or_default();
            let sn = as_str(&row[1]).unwrap_or_default();
            let tn = as_str(&row[2]).unwrap_or_default();
            let kind = as_str(&row[3]).unwrap_or_default();
            let new_state = if kind == "Embed" { "Stale" } else { "Broken" };
            let mut pe = BTreeMap::new();
            pe.insert("doc".to_string(), Value::String(src_doc.as_str().into()));
            pe.insert("sn".to_string(), Value::String(sn.as_str().into()));
            pe.insert("tn".to_string(), Value::String(tn.as_str().into()));
            pe.insert("kind".to_string(), Value::String(kind.as_str().into()));
            pe.insert("state".to_string(), Value::String(new_state.into()));
            self.engine.write(
                c,
                "MATCH (e:Edge {doc_id: $doc, src_node: $sn, tgt_node: $tn, kind: $kind}) \
                 SET e.state = $state",
                pe,
            )?;
            if !docs.contains(&src_doc) {
                docs.push(src_doc);
            }
        }
        for doc in docs {
            let mut pd = BTreeMap::new();
            pd.insert("doc".to_string(), Value::String(doc.as_str().into()));
            pd.insert("now".to_string(), Value::String(now().as_str().into()));
            self.engine.write(
                c,
                "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now",
                pd,
            )?;
        }
        Ok(())
    }

    fn transition_on(
        &self,
        c: &mut relate::Connection,
        document_id: &DocumentId,
        to: DocState,
    ) -> SpikeResult<()> {
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        p.insert("state".to_string(), Value::String(doc_state_str(to).into()));
        p.insert("now".to_string(), Value::String(now().as_str().into()));
        self.engine.write(
            c,
            "MATCH (d:Doc {doc_id: $doc}) \
             SET d.state = $state, d.revision = d.revision + 1, d.updated_at = $now",
            p,
        )?;
        Ok(())
    }

    /// §4.4.5 — a document is in use when another document references it.
    pub fn delete_document(&self, document_id: &DocumentId) -> SpikeResult<()> {
        self.delete_document_inner(document_id, None).map(|_| ())
    }

    /// U2b (C-3): `deleteDocument` with the `:Change` row in the same commit.
    pub fn delete_document_changed(&self, document_id: &DocumentId) -> SpikeResult<u64> {
        let _guard = self.change_lock.lock().unwrap();
        let wiki = self
            .doc_wiki_of(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        let req = self.next_change_req(ChangeSpec {
            kind: "delete_document".to_string(),
            wiki_id: Some(wiki),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        self.delete_document_inner(document_id, Some(req))
            .map(|seq| seq.unwrap_or(0))
    }

    fn delete_document_inner(
        &self,
        document_id: &DocumentId,
        change: Option<ChangeReq>,
    ) -> SpikeResult<Option<u64>> {
        // **R8c — the other half of the serialization point**
        // (`R8B-CREATE-DELETE-DANGLE`): the committed-fact gate below (which now
        // covers a fact's **home**, not only its citations) and the delete it
        // guards run under the same lock a concurrent `create_fact` /
        // `update_fact` holds across its own transaction, so the scan cannot
        // straddle a fact commit. A create that wins is seen by the scan and
        // refuses the delete (`DocumentInUse`); a delete that wins makes the
        // create's in-transaction re-check answer `DocumentNotFound`.
        let _guard = self.lock_fact_home();
        let mut c = self.engine.connection()?;
        c.begin()?;
        if let Err(e) = self.delete_document_tx(&mut c, document_id, false, change.clone()) {
            let _ = c.rollback();
            return Err(e);
        }
        let cut = match change.as_ref() {
            Some(r) => self.trim_changes_on(&mut c, r.predicted)?,
            None => None,
        };
        let bookmark = self.commit(&mut c)?;
        let seq = match change.as_ref() {
            Some(r) => Some(self.finish_change(r, bookmark, cut)?),
            None => {
                self.engine.record_bookmark(bookmark);
                None
            }
        };
        // **A2-R1b (H1b/H2)** — the cascade changed the annotation set; the next
        // validity read recomputes before it can report `Ready`.
        self.mark_ontology_dirty();
        self.engine.replace_lexical_doc("", &document_id.0, &[])?;
        Ok(seq)
    }

    /// C1 — the transaction-aware `deleteDocument` (the `delete_document_inner`
    /// body without the lock/commit/side-effects). `defer_fact_gate` skips the
    /// pre-state committed-fact scan for a batch's intermediate states; C2
    /// validates the final state instead.
    fn delete_document_tx(
        &self,
        c: &mut relate::Connection,
        document_id: &DocumentId,
        defer_fact_gate: bool,
        mut change: Option<ChangeReq>,
    ) -> SpikeResult<u64> {
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let exists = self.engine.write(
            c,
            "MATCH (d:Doc {doc_id: $doc}) RETURN d.wiki_id AS wiki",
            p.clone(),
        )?;
        let Some(wiki) = exists.rows.first().and_then(|row| as_str(&row[0])) else {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        };
        let incoming = self.engine.write(
            c,
            "MATCH (e:Edge {tgt_doc: $doc}) \
             WHERE e.doc_id <> $doc AND e.kind IN ['Link', 'Embed', 'Crosslink'] \
             RETURN count(e) AS n",
            p.clone(),
        )?;
        let n = incoming
            .rows
            .first()
            .and_then(|r| as_i64(&r[0]))
            .unwrap_or(0);
        if n > 0 {
            return Err(SpikeError::Store(StoreError::DocumentInUse));
        }
        // A committed fact citing a node of this document blocks the delete
        // (the landed delete gate scans the fact store, not only edges).
        //
        // **ER-02 W4 — option A (2026-12-17): the gate covers the fact's
        // HOME too.** A fact homed in this document but citing elsewhere would
        // otherwise survive with a dangling home (the E1 list's
        // `MATCH (d:Doc {doc_id: f.document_id})` join would drop it while
        // `get_fact` still served it). The fact delete (`delete_fact`) is the
        // documented way to lift the refusal; `P-SM-4`'s text is amended to
        // "cites **or homes**".
        //
        // **C1 — the batch deferral.** A batch skips this pre-state gate for its
        // intermediate states and validates the final state in C2 (a fact retire
        // in the same transaction makes the delete valid).
        if !defer_fact_gate {
            let prefix = format!("{}\u{1f}", document_id.0);
            let facts = self.engine.write(
                c,
                "MATCH (f:Fact) RETURN f.citations AS cites, f.document_id AS home",
                BTreeMap::new(),
            )?;
            for row in &facts.rows {
                if as_str(&row[1]).as_deref() == Some(document_id.0.as_str())
                    || as_str_list(&row[0]).iter().any(|c| c.starts_with(&prefix))
                {
                    return Err(SpikeError::Store(StoreError::DocumentInUse));
                }
            }
        }
        // **A2-R1b (H2, decision A) — cascade the annotations whose home is
        // this document** in the same transaction. A node annotation lives at
        // `(doc_id, node_id)` when `doc_id == D`; an edge annotation's identity
        // references D through either endpoint document. Neither can survive
        // the delete, and leaving them would orphan the registry (the next
        // open would read `valid:false` and 503 every instance write). The
        // delete is label-agnostic (`labels(v)`), so a hand-edited orphan label
        // is swept too; the status is revalidated by the dirty flag below.
        let mut pa = BTreeMap::new();
        pa.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        self.engine.write(
            c,
            "MATCH (v) WHERE any(l IN labels(v) WHERE l STARTS WITH 'Ont_') AND \
                ((v.entity = 'node' AND v.doc_id = $doc) OR \
                 (v.entity = 'relationship' AND (v.src_doc = $doc OR v.tgt_doc = $doc))) \
             DELETE v",
            pa,
        )?;
        // An edge annotation whose identity is an edge **owned by** D must go
        // too, even when both endpoints live in other documents (the edge row
        // is deleted below, and the annotation carries no owning-document
        // column). Match the six-term identity against D's `:Edge` rows before
        // the delete, so no such annotation can survive as an orphan.
        let mut pa = BTreeMap::new();
        pa.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        self.engine.write(
            c,
            "MATCH (v) WHERE any(l IN labels(v) WHERE l STARTS WITH 'Ont_') AND \
                v.entity = 'relationship' \
             MATCH (e:Edge {doc_id: $doc, src_doc: v.src_doc, src_node: v.src_node, \
                tgt_doc: v.tgt_doc, tgt_node: v.tgt_node, kind: v.kind}) \
             WHERE (v.relation_type IS NULL AND e.relation_type IS NULL) OR \
                   e.relation_type = v.relation_type \
             DELETE v",
            pa,
        )?;
        self.engine
            .write(c, "MATCH (e:Edge {doc_id: $doc}) DELETE e", p.clone())?;
        self.engine
            .write(c, "MATCH (n:N {doc_id: $doc}) DETACH DELETE n", p.clone())?;
        self.engine
            .write(c, "MATCH (k:Known {doc_id: $doc}) DELETE k", p.clone())?;
        self.engine
            .write(c, "MATCH (d:Doc {doc_id: $doc}) DELETE d", p)?;
        if let Some(r) = change.as_mut() {
            r.spec.wiki_id = Some(wiki);
            self.write_change_on(c, r)?;
        }
        Ok(change.as_ref().map(|r| r.predicted).unwrap_or(0))
    }

    /// §4.4.2 — a targeted reference-state edit (`FRESH`/`STALE`/`RESOLVED`/`BROKEN`).
    pub fn set_reference_state(
        &self,
        document_id: &DocumentId,
        source: &NodeId,
        target: &NodeId,
        state: &str,
    ) -> SpikeResult<Edge> {
        self.retry_on_conflict(|| self.try_set_reference_state(document_id, source, target, state))
    }

    fn try_set_reference_state(
        &self,
        document_id: &DocumentId,
        source: &NodeId,
        target: &NodeId,
        state: &str,
    ) -> SpikeResult<Edge> {
        let new_state = parse_reference_state(state).ok_or_else(|| {
            SpikeError::Store(StoreError::ValidationError(
                "invalid reference state".into(),
            ))
        })?;
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        p.insert("src".to_string(), Value::String(source.0.as_str().into()));
        p.insert("tgt".to_string(), Value::String(target.0.as_str().into()));
        p.insert(
            "state".to_string(),
            Value::String(state_str(new_state).into()),
        );
        self.engine.write(
            &mut c,
            "MATCH (e:Edge {doc_id: $doc, src_node: $src, tgt_node: $tgt}) SET e.state = $state",
            p.clone(),
        )?;
        let mut pn = p.clone();
        pn.insert("now".to_string(), Value::String(now().as_str().into()));
        let bumped = self.engine.write(
            &mut c,
            "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now \
             RETURN d.revision AS rev",
            pn,
        )?;
        if let Some(row) = bumped.rows.first() {
            if let Some(rev) = as_i64(&row[0]) {
                self.annotations
                    .lock()
                    .unwrap()
                    .entry(document_id.0.clone())
                    .or_default()
                    .insert(rev.max(0) as u64);
            }
        }
        let edges = self.edges_from(document_id, source)?;
        let edge = edges
            .into_iter()
            .find(|e| e.target.1 == *target)
            .ok_or_else(|| {
                SpikeError::Store(StoreError::ValidationError(
                    "reference edge not found".into(),
                ))
            })?;
        Ok(edge)
    }

    /// §4.4.4 — every reference edge in the wiki.
    pub fn get_consistency_report(
        &self,
        wiki_id: &WikiId,
    ) -> SpikeResult<Vec<ConsistencyReferenceReport>> {
        self.require_wiki(wiki_id)?;
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (e:Edge {wiki_id: $wiki}) \
             WHERE e.kind IN ['Link', 'Embed', 'Crosslink'] \
             RETURN e.doc_id AS doc, e.src_node AS node, e.kind AS kind, e.state AS state, \
                    e.tgt_doc AS td, e.tgt_node AS tn, e.cross_wiki AS cross \
             ORDER BY doc, node, kind, td, tn",
            p,
        )?;
        let mut out = Vec::new();
        for row in &r.rows {
            let kind = parse_edge_kind(&as_str(&row[2]).unwrap_or_default());
            let cross = matches!(&row[6], Value::Bool(true));
            let td = as_str(&row[4]).unwrap_or_default();
            let tn = as_str(&row[5]).unwrap_or_default();
            let state = match parse_reference_state(&as_str(&row[3]).unwrap_or_default()) {
                Some(s) => s,
                None => {
                    let live = self.target_is_live(&td, &tn)?;
                    if matches!(kind, EdgeKind::Embed) {
                        if live {
                            ReferenceState::Fresh
                        } else {
                            ReferenceState::Stale
                        }
                    } else if live {
                        ReferenceState::Resolved
                    } else {
                        ReferenceState::Broken
                    }
                }
            };
            out.push(ConsistencyReferenceReport {
                document_id: DocumentId(as_str(&row[0]).unwrap_or_default()),
                node_id: NodeId(as_str(&row[1]).unwrap_or_default()),
                kind,
                state,
                target: (DocumentId(td), NodeId(tn)),
                cross_wiki: cross,
            });
        }
        Ok(out)
    }

    // ------------------------------------------------------------------
    // Facts and citations
    // ------------------------------------------------------------------

    /// **ER-02 W2 (C1)** — `createFact` with the **optional home node**:
    /// `node_id: Option<&NodeId>` after the home document. `Some(n)` requires `n`
    /// to resolve as a node **inside** `document_id` (the citation-miss
    /// `ValidationError` otherwise); `None` keeps the derived `fact-<fact_key>`
    /// default. **ER-02 W3 (C4)** — the stored `:Fact` row carries `last_seq`
    /// (its latest change sequence; `0` when this path records no change row).
    #[allow(clippy::too_many_arguments)]
    pub fn create_fact(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
    ) -> SpikeResult<Fact> {
        let (fact, _) = self.create_fact_inner(
            wiki_id,
            document_id,
            node_id,
            fact_key,
            value,
            citations,
            authorship,
            None,
        )?;
        Ok(fact)
    }

    /// **ER-01W W1 (C-3)** — `createFact` with the `:Change` row inside the same
    /// commit. The returned `u64` is that row's own `seq` (the token / feed
    /// cursor), never a store-head re-read.
    ///
    /// The change row is the **`create_fact`** kind (already in the contract's
    /// closed vocabulary), scoped to the wiki, with `nodeIds` = the fact's home
    /// node (the derived `fact-<fact_key>` by default, or ER-02 W2's presented
    /// `node_id`) and no edges.
    #[allow(clippy::too_many_arguments)]
    pub fn create_fact_changed(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
    ) -> SpikeResult<(Fact, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        // The wiki check precedes the home-node resolution, so a ghost wiki is
        // the uniform `WikiNotFound` (P-SM-5) even when a `node_id` is presented.
        self.require_wiki(wiki_id)?;
        let home = self.resolve_fact_home(document_id, node_id, fact_key)?;
        let req = self.next_change_req(ChangeSpec {
            kind: "create_fact".to_string(),
            wiki_id: Some(wiki_id.0.clone()),
            node_ids: vec![home],
            edge_ids: Vec::new(),
        });
        self.create_fact_inner(
            wiki_id,
            document_id,
            node_id,
            fact_key,
            value,
            citations,
            authorship,
            Some(req),
        )
    }

    /// The fact's home node: the presented `node_id` (which must resolve inside
    /// `document_id`) or the derived `fact-<fact_key>` default. **ER-02 W2.**
    fn resolve_fact_home(
        &self,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        fact_key: &str,
    ) -> SpikeResult<String> {
        let mut c = self.engine.connection()?;
        self.resolve_fact_home_on(&mut c, document_id, node_id, fact_key)
    }

    /// [`Self::resolve_fact_home`] on the caller's connection (a batch sees a
    /// home node an earlier op created).
    fn resolve_fact_home_on(
        &self,
        c: &mut relate::Connection,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        fact_key: &str,
    ) -> SpikeResult<String> {
        match node_id {
            Some(node) => {
                if !self.node_exists_on(c, document_id, node)? {
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "fact home node does not resolve in the home document".into(),
                    )));
                }
                Ok(node.0.clone())
            }
            None => Ok(format!("fact-{fact_key}")),
        }
    }

    /// **R8c — the home re-check INSIDE the create's transaction**
    /// (`R8B-CREATE-DELETE-DANGLE`, `P-TP-17`). The pre-transaction check in
    /// [`Self::create_fact_inner`] is not enough on its own: a `delete_document`
    /// (or a rewrite that drops the home node) could commit between it and this
    /// transaction's commit. Called under `fact_home_lock`, so the delete/rewrite
    /// gate cannot straddle the create; this re-verification inside the same
    /// transaction closes the remaining window (the legacy store's
    /// `reference_lock` + in-write re-verify shape).
    ///
    /// A vanished home document stays the landed `DocumentNotFound`, a
    /// same-named-but-foreign home the pinned `ValidationError`, and a vanished
    /// presented home node its own `ValidationError` — the same errors the
    /// pre-transaction checks raise.
    fn verify_fact_home_on(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
    ) -> SpikeResult<()> {
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let r = self.engine.write(
            c,
            "MATCH (d:Doc {doc_id: $doc}) RETURN d.wiki_id AS wiki",
            p,
        )?;
        match r.rows.first().and_then(|row| as_str(&row[0])) {
            None => return Err(SpikeError::Store(StoreError::DocumentNotFound)),
            Some(wiki) if wiki != wiki_id.0 => {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "fact home document does not belong to the fact's wiki".into(),
                )));
            }
            Some(_) => {}
        }
        if let Some(node) = node_id {
            let mut p = BTreeMap::new();
            p.insert(
                "doc".to_string(),
                Value::String(document_id.0.as_str().into()),
            );
            p.insert("node".to_string(), Value::String(node.0.as_str().into()));
            let r = self.engine.write(
                c,
                "MATCH (n:N {doc_id: $doc, node_id: $node}) RETURN 1 AS ok",
                p,
            )?;
            if r.rows.is_empty() {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "fact home node does not resolve in the home document".into(),
                )));
            }
        }
        Ok(())
    }

    /// **A3 (B2)** — the update's home re-point: the presented node must resolve
    /// inside the fact's **existing home document** (and therefore its wiki), or
    /// the stored home is kept. A node of another document is the citation-miss
    /// `ValidationError`; the document itself never moves.
    /// The A3 re-home rule on the caller's connection (a batch update may
    /// re-point to a node an earlier op created).
    fn resolve_rehome_on(
        &self,
        c: &mut relate::Connection,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        current: &NodeId,
    ) -> SpikeResult<NodeId> {
        match node_id {
            Some(node) => {
                if !self.node_exists_on(c, document_id, node)? {
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "fact home node does not resolve in the home document".into(),
                    )));
                }
                Ok(node.clone())
            }
            None => Ok(current.clone()),
        }
    }

    /// **L9 (B2)** — deduplicate first, then resolve every unique citation in
    /// **one** connection/query. Shape:
    ///
    /// ```text
    /// MATCH (n:N) WHERE n.doc_id IN $docs
    /// RETURN n.doc_id AS doc, n.node_id AS node
    /// ```
    ///
    /// `$docs` is the deduped set's documents; the unique `(doc, node)` pairs are
    /// filtered against that one result set in memory. The deduped list is the
    /// write's stored citation array; no per-citation `node_exists` round-trip
    /// remains on the fact write path. A citation absent from the result set is
    /// the `validation_error` "citation does not resolve".
    fn resolve_citations(
        &self,
        citations: &[(DocumentId, NodeId)],
    ) -> SpikeResult<Vec<(DocumentId, NodeId)>> {
        let mut c = self.engine.connection()?;
        self.resolve_citations_on(&mut c, citations)
    }

    /// [`Self::resolve_citations`] on the caller's connection (an open batch
    /// transaction resolves citations against its own earlier writes).
    fn resolve_citations_on(
        &self,
        c: &mut relate::Connection,
        citations: &[(DocumentId, NodeId)],
    ) -> SpikeResult<Vec<(DocumentId, NodeId)>> {
        let deduped = dedup(citations);
        if deduped.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "fact requires at least one citation".into(),
            )));
        }
        if self.first_unresolved_citation_on(c, &deduped)?.is_some() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "citation does not resolve".into(),
            )));
        }
        Ok(deduped)
    }

    /// The L9 citation predicate (one batched `IN $docs` lookup) shared by
    /// [`Self::resolve_citations_on`] and the C2 post-state validator. Returns
    /// the first unique citation that names no live `:N` row.
    fn first_unresolved_citation_on(
        &self,
        c: &mut relate::Connection,
        citations: &[(DocumentId, NodeId)],
    ) -> SpikeResult<Option<(DocumentId, NodeId)>> {
        if citations.is_empty() {
            return Ok(None);
        }
        let resolved = self.resolved_citation_keys_on(c, citations)?;
        Ok(citations
            .iter()
            .find(|(doc, node)| !resolved.contains(&loc_key(doc, node)))
            .cloned())
    }

    /// The L9 predicate's positive half: the `loc_key` set of the citations that
    /// resolve to a live `:N` row, in **one** batched `IN $docs` query. One
    /// implementation, three callers — the citation gate
    /// ([`Self::first_unresolved_citation_on`]), the C2 post-state validator
    /// (through it) and the C4 approval (which needs *every* unresolved citation
    /// of the home form, not just the first).
    fn resolved_citation_keys_on(
        &self,
        c: &mut relate::Connection,
        citations: &[(DocumentId, NodeId)],
    ) -> SpikeResult<HashSet<String>> {
        if citations.is_empty() {
            return Ok(HashSet::new());
        }
        // One query, the E2 read's `IN $docs` shape: fetch the nodes of every
        // cited document, then filter the unique (doc, node) pairs in one pass.
        let docs: Vec<Value> = citations
            .iter()
            .map(|(document_id, _)| document_id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|document_id| Value::String(document_id.0.as_str().into()))
            .collect();
        let mut p = BTreeMap::new();
        p.insert("docs".to_string(), Value::List(docs.into()));
        let r = self.engine.write(
            c,
            "MATCH (n:N) WHERE n.doc_id IN $docs \
             RETURN n.doc_id AS doc, n.node_id AS node",
            p,
        )?;
        Ok(r.rows
            .iter()
            .filter_map(|row| match (as_str(&row[0]), as_str(&row[1])) {
                (Some(doc), Some(node)) => Some(format!("{doc}\u{1f}{node}")),
                _ => None,
            })
            .collect())
    }

    #[allow(clippy::too_many_arguments)]
    fn create_fact_inner(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
        change: Option<ChangeReq>,
    ) -> SpikeResult<(Fact, u64)> {
        // **R8c** — the fact/home serialization point, held across the whole
        // transaction (the commit included), so a concurrent delete/rewrite of
        // the home cannot interleave with the checks below.
        let _guard = self.lock_fact_home();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let (fact, _) = match self.create_fact_tx(
            &mut c,
            wiki_id,
            document_id,
            node_id,
            fact_key,
            value,
            citations,
            authorship,
            change.clone(),
        ) {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        let cut = match change.as_ref() {
            Some(r) => self.trim_changes_on(&mut c, r.predicted)?,
            None => None,
        };
        let bookmark = self.commit(&mut c)?;
        let seq = match change.as_ref() {
            Some(r) => self.finish_change(r, bookmark, cut)?,
            None => {
                self.engine.record_bookmark(bookmark);
                0
            }
        };
        Ok((fact, seq))
    }

    /// C1 — the transaction-aware `createFact` (the `create_fact_inner` body
    /// without the lock/commit). Every read (wiki, home, citations, duplicate
    /// key) runs on `c`, so a batch sees its own earlier document/node writes.
    #[allow(clippy::too_many_arguments)]
    fn create_fact_tx(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
        mut change: Option<ChangeReq>,
    ) -> SpikeResult<(Fact, u64)> {
        self.require_wiki_on(c, wiki_id)?;
        if fact_key.trim().is_empty() || value.trim().is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "fact key and value must be non-empty".into(),
            )));
        }
        if citations.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "fact requires at least one citation".into(),
            )));
        }
        // **L9 (B2)** — dedup before resolution and resolve the unique set in
        // one batched query (not one `node_exists` connection per citation).
        let deduped = self.resolve_citations_on(c, citations)?;
        // **ER-01W W1 + M3 (B2)** — the home document must exist **and belong to
        // the fact's wiki**. Without the existence check a fact could be created
        // with a dangling home, and the list join (`MATCH (d:Doc {doc_id:
        // f.document_id})`) would then drop it silently. Without the wiki check a
        // fact under wiki A could be homed in a document of wiki B (P-SM-1: facts
        // are wiki-scoped). A missing document stays the landed
        // `DocumentNotFound`; a foreign-wiki home is `validation_error`.
        match self.doc_wiki_on(c, document_id)? {
            None => return Err(SpikeError::Store(StoreError::DocumentNotFound)),
            Some(wiki) if wiki != wiki_id.0 => {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "fact home document does not belong to the fact's wiki".into(),
                )));
            }
            Some(_) => {}
        }
        // **ER-02 W2 (C1)** — the presented home node must resolve *inside* the
        // home document (the citation-miss validation class).
        let home = self.resolve_fact_home_on(c, document_id, node_id, fact_key)?;
        // **ER-02 W3 (C4)** — the fact's latest change sequence: the row this
        // transaction writes, or `0` when the caller records no change row.
        let last_seq = change.as_ref().map(|r| r.predicted).unwrap_or(0);
        let now = now();
        // **R8c — the home re-check inside the transaction.** The checks above
        // plus this re-verification in the create's own transaction close the
        // window even for a path that does not hold `fact_home_lock`. A home that
        // vanished in between is `DocumentNotFound`, never a committed dangling
        // home.
        self.verify_fact_home_on(c, wiki_id, document_id, node_id)?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        let existing = self.engine.write(
            c,
            "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) RETURN f.fact_key AS k",
            p,
        )?;
        if !existing.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::ConflictError));
        }
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        p.insert(
            "value".to_string(),
            Value::String(value.to_string().as_str().into()),
        );
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        p.insert("node".to_string(), Value::String(home.as_str().into()));
        p.insert(
            "uid".to_string(),
            Value::String(format!("{}\u{1f}{}", wiki_id.0, fact_key).as_str().into()),
        );
        p.insert("now".to_string(), Value::String(now.as_str().into()));
        p.insert("cites".to_string(), citations_value(&deduped));
        p.insert("last_seq".to_string(), Value::Int(last_seq as i64));
        p.insert(
            "auth_source".to_string(),
            Value::String(authorship_source_str(authorship.source).into()),
        );
        p.insert(
            "auth_authority".to_string(),
            Value::String(authorship_authority_str(authorship.authority).into()),
        );
        let created = self.engine.write(
            c,
            "CREATE (f:Fact {uid: $uid, wiki_id: $wiki, fact_key: $key, value: $value, \
                             document_id: $doc, node_id: $node, updated_at: $now, \
                             citations: $cites, last_seq: $last_seq, auth_source: $auth_source, \
                             auth_authority: $auth_authority})",
            p,
        );
        if let Err(e) = created {
            let conflicted = matches!(e, SpikeError::Relate(relate::Error::Conflict))
                || e.to_string().to_lowercase().contains("constraint");
            if conflicted {
                return Err(SpikeError::Store(StoreError::ConflictError));
            }
            return Err(e);
        }
        if let Some(r) = change.as_mut() {
            r.spec.wiki_id = Some(wiki_id.0.clone());
            r.spec.node_ids = vec![home.clone()];
            self.write_change_on(c, r)?;
        }
        let seq = change.as_ref().map(|r| r.predicted).unwrap_or(0);
        // **M4 (B2)** — the response is built from the just-written values, not
        // a post-commit store read: a read fault can no longer turn a committed
        // create into a token-less refusal.
        let fact = Fact {
            fact_key: fact_key.to_string(),
            value: value.to_string(),
            document_id: document_id.clone(),
            node_id: NodeId(home),
            updated_at: now,
            citations: deduped,
            authorship: *authorship,
        };
        Ok((fact, seq))
    }

    pub fn get_fact(&self, wiki_id: &WikiId, fact_key: &str) -> SpikeResult<Fact> {
        self.require_wiki(wiki_id)?;
        if fact_key.trim().is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "fact key must be non-empty".into(),
            )));
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        let r = self.engine.write(
            &mut c,
            "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) \
             RETURN f.fact_key AS key, f.value AS value, f.document_id AS doc, \
                    f.node_id AS node, f.updated_at AS updated, f.citations AS cites, \
                    f.auth_source AS src, f.auth_authority AS auth",
            p,
        )?;
        r.rows
            .first()
            .map(|row| fact_from_row(row))
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))
    }

    pub fn list_facts(&self, wiki_id: &WikiId, filter: &ListFactsFilter) -> SpikeResult<FactList> {
        self.require_wiki(wiki_id)?;
        let page = filter.page.unwrap_or(1);
        let page_size = filter.page_size.unwrap_or(20);
        if page < 1 || !(1..=100).contains(&page_size) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "page must be >= 1 and page_size must be in 1..=100".into(),
            )));
        }
        // **ER-01 E1:** a `cited_node_id` is meaningful only as one half of the
        // exact `(cited_document_id, cited_node_id)` pair; a node without its
        // document is the pinned `validation_error`, never a silent wildcard.
        if filter.cited_node_id.is_some() && filter.cited_document_id.is_none() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "cited_node_id requires cited_document_id".into(),
            )));
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (f:Fact {wiki_id: $wiki}) MATCH (d:Doc {doc_id: f.document_id}) \
             RETURN f.fact_key AS key, f.value AS value, f.document_id AS doc, \
                    f.node_id AS node, f.updated_at AS updated, f.citations AS cites, \
                    f.auth_source AS src, f.auth_authority AS auth, d.state AS state \
             ORDER BY f.fact_key",
            p,
        )?;
        let mut matched: Vec<(Fact, String)> = r
            .rows
            .iter()
            .map(|row| (fact_from_row(row), as_str(&row[8]).unwrap_or_default()))
            .filter(|(fact, state)| {
                // The canonical state filter (the home document's state).
                let state_ok = filter
                    .state
                    .map(|wanted| parse_doc_state(state) == wanted)
                    .unwrap_or(true);
                // ER-01 E1 — the home filter (`document_id`) and the two reverse
                // filters AND with `state` and with each other. Citations are
                // stored as the flat `"<doc>\u{1f}<node>"` strings; matching the
                // typed pairs is the same predicate as that exact/prefix
                // containment, without re-splitting the stored strings.
                let home_ok = filter
                    .document_id
                    .as_ref()
                    .map(|wanted| &fact.document_id == wanted)
                    .unwrap_or(true);
                let cited_ok = match (&filter.cited_document_id, &filter.cited_node_id) {
                    (Some(doc), Some(node)) => {
                        fact.citations.iter().any(|(d, n)| d == doc && n == node)
                    }
                    (Some(doc), None) => fact.citations.iter().any(|(d, _)| d == doc),
                    // `(None, Some(_))` was refused above; `(None, None)` is the
                    // unfiltered reverse leg.
                    _ => true,
                };
                state_ok && home_ok && cited_ok
            })
            .collect();
        matched.sort_by(|a, b| a.0.fact_key.cmp(&b.0.fact_key));
        let total = matched.len();
        let start = (page as usize - 1).saturating_mul(page_size as usize);
        let items = if start >= total {
            Vec::new()
        } else {
            matched
                .into_iter()
                .skip(start)
                .take(page_size as usize)
                .map(|(f, _)| f)
                .collect()
        };
        Ok(FactList {
            items,
            total: total as u64,
            page,
            page_size,
        })
    }

    pub fn update_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
    ) -> SpikeResult<Fact> {
        self.retry_on_conflict(|| self.try_update_fact(wiki_id, fact_key, request, authorship))
    }

    /// **ER-02 W3 (C2/C4/C5)** — the wire `updateFact`: the register's rules, the
    /// stored `last_seq` write, and the `update_fact` `:Change` row in **one**
    /// transaction. The returned `u64` is that row's own `seq` (the token / feed
    /// cursor).
    ///
    /// The rules are the §4.3 register's: the key is the **path** and never
    /// rewritten (`fact_key` is not a parameter of the write); `citations`
    /// **replace** the stored array (a re-point is an overwrite, not an append);
    /// `value`/`citations` non-empty and every citation resolving
    /// (`ValidationError`); `updated_at` is non-decreasing — the write stores
    /// `max(now, previous)`; the presented `authorship` is recorded verbatim.
    ///
    /// **C4** — the optional `precondition` compares against the fact's stored
    /// `last_seq`; a mismatch is `ConflictError` (409 `conflict`) and **nothing is
    /// written** (no SET, no row, no cursor move). `last_seq` is `0` for a fact
    /// whose latest write recorded no change row (the plain in-process paths).
    ///
    /// No conflict retry runs here: the change row's `seq` is predicted once
    /// under `change_lock`, so a write-write conflict surfaces as the landed
    /// 409 rather than being silently re-numbered.
    pub fn update_fact_changed(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
        precondition: Option<u64>,
    ) -> SpikeResult<(Fact, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        // **R8c** — the update is a fact write path too: it can store citations
        // into a document a concurrent delete is about to remove, so it takes
        // the same serialization point as the create and the delete gate.
        let _home_guard = self.lock_fact_home();
        let req = self.next_change_req(ChangeSpec {
            kind: "update_fact".to_string(),
            wiki_id: Some(wiki_id.0.clone()),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        let mut c = self.engine.connection()?;
        c.begin()?;
        let (updated, _) = match self.update_fact_tx(
            &mut c,
            wiki_id,
            fact_key,
            request,
            authorship,
            Some(req.clone()),
            precondition,
            None,
        ) {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        let cut = self.trim_changes_on(&mut c, req.predicted)?;
        let bookmark = self.commit(&mut c)?;
        let seq = self.finish_change(&req, bookmark, cut)?;
        // **M4 (B2)** — no post-commit read or propagation: the response is the
        // constructed just-committed projection.
        Ok((updated, seq))
    }

    /// C1 — the transaction-aware `updateFact` (the shared body of the changed
    /// and plain paths): every read (wiki, current fact, `last_seq`, citations,
    /// re-home target) runs on `c`, so a batch sees its own earlier writes.
    /// `change = None` is the plain in-process path, whose stored `last_seq` is
    /// the sentinel `0`.
    #[allow(clippy::too_many_arguments)]
    fn update_fact_tx(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
        mut change: Option<ChangeReq>,
        precondition: Option<u64>,
        pre_batch_last_seq: Option<Option<u64>>,
    ) -> SpikeResult<(Fact, u64)> {
        self.require_wiki_on(c, wiki_id)?;
        // **L1 (B2)** — `0` is the lib-only-write sentinel, never a wire token.
        // Refusing it here keeps the in-process and wire paths identical.
        if precondition == Some(0) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "precondition must be a positive commit token".into(),
            )));
        }
        let deduped = self.validate_fact_update_on(c, request)?;
        let existing = self.get_fact_on(c, wiki_id, fact_key)?;
        // **M1 (C4b)** — a batch passes the pre-batch snapshot; a single write
        // reads the live stored value (the pre-batch state of its one op).
        let stored = match pre_batch_last_seq {
            Some(snapshot) => snapshot,
            None => self.fact_last_seq_on(c, wiki_id, fact_key)?,
        };
        if let Some(presented) = precondition {
            if Some(presented) != stored {
                // C4: the stale token is the conflict; nothing is written.
                return Err(SpikeError::Store(StoreError::ConflictError));
            }
        }
        // **A3 (B2)** — re-point the home *inside the fact's existing home
        // document*; the document itself never moves.
        let home = self.resolve_rehome_on(
            c,
            &existing.document_id,
            request.node_id.as_ref(),
            &existing.node_id,
        )?;
        // The register's non-decreasing rule: `max(now, previous)`.
        let updated_at = std::cmp::max(now(), existing.updated_at.clone());
        let last_seq = change.as_ref().map(|r| r.predicted).unwrap_or(0);
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        p.insert(
            "value".to_string(),
            Value::String(request.value.as_str().into()),
        );
        p.insert("cites".to_string(), citations_value(&deduped));
        p.insert("now".to_string(), Value::String(updated_at.as_str().into()));
        p.insert("node".to_string(), Value::String(home.0.as_str().into()));
        p.insert("last_seq".to_string(), Value::Int(last_seq as i64));
        p.insert(
            "auth_source".to_string(),
            Value::String(authorship_source_str(authorship.source).into()),
        );
        p.insert(
            "auth_authority".to_string(),
            Value::String(authorship_authority_str(authorship.authority).into()),
        );
        self.engine.write(
            c,
            "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) \
             SET f.value = $value, f.citations = $cites, f.updated_at = $now, \
                 f.node_id = $node, f.last_seq = $last_seq, \
                 f.auth_source = $auth_source, f.auth_authority = $auth_authority",
            p,
        )?;
        // **M4 (B2)** — the staleness/community propagation runs **inside**
        // the mutation's transaction, not after the commit: a propagation
        // fault rolls the whole update back instead of leaving a committed
        // write whose response is refused. A re-home marks both the old
        // and the new location.
        self.propagate_fact_staleness_on(c, &existing.document_id, &existing.node_id)?;
        let mut locs = vec![loc_key(&existing.document_id, &existing.node_id)];
        if home != existing.node_id {
            self.propagate_fact_staleness_on(c, &existing.document_id, &home)?;
            locs.push(loc_key(&existing.document_id, &home));
        }
        self.mark_communities_stale_on(c, &locs)?;
        if let Some(r) = change.as_mut() {
            r.spec.wiki_id = Some(wiki_id.0.clone());
            r.spec.node_ids = vec![home.0.clone()];
            self.write_change_on(c, r)?;
        }
        Ok((
            Fact {
                fact_key: fact_key.to_string(),
                value: request.value.clone(),
                document_id: existing.document_id,
                node_id: home,
                updated_at,
                citations: deduped,
                authorship: *authorship,
            },
            last_seq,
        ))
    }

    /// The register's C2 rules, shared by both update paths: a non-empty value, a
    /// non-empty citation list, every citation resolving. Returns the **deduped**
    /// citation array (**L9** — dedup before the one batched resolution).
    /// The register's C2 rules on the caller's connection: a non-empty value, a
    /// non-empty citation list, every citation resolving. Returns the **deduped**
    /// citation array (**L9** — dedup before the one batched resolution).
    fn validate_fact_update_on(
        &self,
        c: &mut relate::Connection,
        request: &UpdateFactRequest,
    ) -> SpikeResult<Vec<(DocumentId, NodeId)>> {
        if request.value.trim().is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "fact value must be non-empty".into(),
            )));
        }
        if request.citations.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "fact requires at least one citation".into(),
            )));
        }
        self.resolve_citations_on(c, &request.citations)
    }

    fn try_update_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
    ) -> SpikeResult<Fact> {
        // **R8c** — the plain update path shares the fact/home serialization
        // point (see `create_fact_inner`); `retry_on_conflict` re-acquires it on
        // each attempt, which is harmless because nothing nests it.
        let _guard = self.lock_fact_home();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let (updated, _) = match self.update_fact_tx(
            &mut c, wiki_id, fact_key, request, authorship, None, None, None,
        ) {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        let bookmark = self.commit(&mut c)?;
        self.engine.record_bookmark(bookmark);
        Ok(updated)
    }

    /// `get_fact`'s row read on the caller's **open transaction** (so an update's
    /// precondition, its SET and its change row share one snapshot). Same column
    /// order as [`Self::get_fact`]'s projection.
    fn get_fact_on(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
        fact_key: &str,
    ) -> SpikeResult<Fact> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        let r = self.engine.write(
            c,
            "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) \
             RETURN f.fact_key AS key, f.value AS value, f.document_id AS doc, \
                    f.node_id AS node, f.updated_at AS updated, f.citations AS cites, \
                    f.auth_source AS src, f.auth_authority AS auth",
            p,
        )?;
        r.rows
            .first()
            .map(|row| fact_from_row(row))
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))
    }

    /// The fact's stored `last_seq` (C4) on the caller's open transaction; a row
    /// written before the property existed reads `None` (the pre-W3 shape), which
    /// no presented precondition can match.
    fn fact_last_seq_on(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
        fact_key: &str,
    ) -> SpikeResult<Option<u64>> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        let r = self.engine.write(
            c,
            "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) RETURN f.last_seq AS last_seq",
            p,
        )?;
        Ok(r.rows
            .first()
            .and_then(|row| as_i64(&row[0]))
            .map(|v| v.max(0) as u64))
    }

    /// **ER-02 W4 (C3/C5/C6)** — `deleteFact`: retire a fact. The `:Fact` row and
    /// its **`delete_fact`** `:Change` row commit in **one** transaction; the
    /// returned `u64` is that row's own `seq` (the token / feed cursor), and the
    /// returned [`Fact`] is the **retired projection** (the last value before
    /// removal — the delete response's body).
    ///
    /// Rules:
    ///
    /// * the key is the identity: an unknown key is `DocumentNotFound` (the wire
    ///   translates it to the E1 `fact_not_found`), a blank key is
    ///   `ValidationError`;
    /// * the optional `precondition` compares against the stored `last_seq`
    ///   (**C4**); a mismatch is `ConflictError` and nothing is written;
    /// * **decision 2 — mark broken, never refuse**: a `reference` edge whose
    ///   target is the retired home node stays in the store with its state flipped
    ///   (`Link`/`Crosslink` → `Broken`, `Embed` → `Stale`) and its source
    ///   document's revision bumped, in the same transaction, so the §4.4.4
    ///   consistency report reads the reference as `BROKEN` instead of a silently
    ///   dangled `Resolved`;
    /// * communities incorporating the retired location are marked stale after
    ///   the commit (§4.4.1a), exactly as an update does.
    pub fn delete_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        precondition: Option<u64>,
    ) -> SpikeResult<(Fact, u64)> {
        let _guard = self.change_lock.lock().unwrap();
        // **R9 — the delete is a participant too** (`docs/specs/
        // ontology-facts-adversarial-report.md` §6's R8c residual). This path
        // deletes a committed `:Fact` row — the exact row `delete_document`'s and
        // the rewrite's fact gates scan. Outside the lock, a `delete_fact` that
        // commits while a `delete_document` is scanning makes the delete answer
        // `DocumentInUse` over a fact that is gone by the time that transaction
        // commits: a **spurious refusal** (a retry would succeed) that no caller
        // can tell from the true one. Under the lock the scan sees only committed
        // states, so `DocumentInUse` is always true at the moment it is served.
        let _home_guard = self.lock_fact_home();
        let req = self.next_change_req(ChangeSpec {
            kind: "delete_fact".to_string(),
            wiki_id: Some(wiki_id.0.clone()),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        let mut c = self.engine.connection()?;
        c.begin()?;
        let (retired, _) = match self.delete_fact_tx(
            &mut c,
            wiki_id,
            fact_key,
            Some(req.clone()),
            precondition,
            None,
        ) {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        let cut = self.trim_changes_on(&mut c, req.predicted)?;
        let bookmark = self.commit(&mut c)?;
        let seq = self.finish_change(&req, bookmark, cut)?;
        Ok((retired, seq))
    }

    /// C1 — the transaction-aware `deleteFact` (the body without the lock and
    /// commit). The retired projection is read on `c`, so a batch can retire a
    /// fact an earlier op created.
    fn delete_fact_tx(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
        fact_key: &str,
        mut change: Option<ChangeReq>,
        precondition: Option<u64>,
        pre_batch_last_seq: Option<Option<u64>>,
    ) -> SpikeResult<(Fact, u64)> {
        self.require_wiki_on(c, wiki_id)?;
        if fact_key.trim().is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "fact key must be non-empty".into(),
            )));
        }
        // **L1 (B2)** — `0` is never a wire token; it is the lib-only-write
        // sentinel and must not satisfy a presented precondition.
        if precondition == Some(0) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "precondition must be a positive commit token".into(),
            )));
        }
        let live = self.get_fact_on(c, wiki_id, fact_key)?;
        // **M1 (C4b)** — the batch passes the pre-batch snapshot.
        let stored = match pre_batch_last_seq {
            Some(snapshot) => snapshot,
            None => self.fact_last_seq_on(c, wiki_id, fact_key)?,
        };
        if let Some(presented) = precondition {
            if Some(presented) != stored {
                return Err(SpikeError::Store(StoreError::ConflictError));
            }
        }
        self.mark_fact_references_broken_on(c, &live.document_id, &live.node_id)?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        self.engine.write(
            c,
            "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) DELETE f",
            p,
        )?;
        // **M4 (B2)** — §4.4.1a's community staleness is part of the delete's
        // transaction, not a post-commit fallible step.
        self.mark_communities_stale_on(c, &[loc_key(&live.document_id, &live.node_id)])?;
        if let Some(r) = change.as_mut() {
            r.spec.wiki_id = Some(wiki_id.0.clone());
            r.spec.node_ids = vec![live.node_id.0.clone()];
            self.write_change_on(c, r)?;
        }
        let seq = change.as_ref().map(|r| r.predicted).unwrap_or(0);
        Ok((live, seq))
    }

    // ------------------------------------------------------------------
    // C4 — the fiat approval (the attestation document + the re-point)
    // ------------------------------------------------------------------

    /// **C4 — `approveFact`** (`docs/specs/commit-batched-writes-review.md` §12
    /// decision 2): materialize the attestation document and re-point the fact's
    /// invalidated coordinate to it, all on the batch's shared transaction.
    ///
    /// The order is the recorded one: the **attestation document** (`:Doc` +
    /// a minimal valid graph — one `doc-head`, one `doc-end`, one content node
    /// whose value is the reason) is created in the fact's wiki first, then the
    /// fact's `update_fact` row re-points the coordinate. Two rows are written in
    /// the batch transaction, mirroring §12.1: the `create_document` row (the
    /// attestation's creation; its graph is written as part of that creation and
    /// takes no separate `update_document` row) and the `update_fact` row (the
    /// re-point). The op's returned token is the **fact row's** seq — the row a
    /// consumer chains its next precondition on.
    ///
    /// **Preconditions (structural, inside the transaction):** the fact exists;
    /// `reason` is non-empty; the named coordinate is **invalid at this op's
    /// point in the batch** (a home document that is gone or a home node that no
    /// longer resolves; a named citation that is one of the fact's citations and
    /// no longer resolves). A coordinate that still resolves is
    /// `validation_error` — a fiat attestation is for an invalidated coordinate,
    /// never a silent substitution for a real re-point/retire (§3 item 4).
    ///
    /// **No policy check:** the caller/authorship are **recorded** (the document's
    /// `author` is the caller) and never arbitrated — who may approve is the
    /// shell's rule (A1). **No revocation:** a later re-point/approval supersedes
    /// this coordinate; the document stays as the audit record.
    #[allow(clippy::too_many_arguments)]
    fn approve_fact_tx(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
        fact_key: &str,
        reason: &str,
        caller: &str,
        authorship: &Authorship,
        replaces: &AttestationTarget,
        create_change: Option<ChangeReq>,
        update_change: Option<ChangeReq>,
    ) -> SpikeResult<(Fact, Attestation)> {
        self.require_wiki_on(c, wiki_id)?;
        if reason.trim().is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "an attestation requires a non-empty reason".into(),
            )));
        }
        let existing = self.get_fact_on(c, wiki_id, fact_key)?;
        // The named coordinate must be invalid at this point in the batch.
        match replaces {
            AttestationTarget::Home => {
                let home_doc_exists = self.doc_wiki_on(c, &existing.document_id)?.is_some();
                // The derived `fact-<key>` home is a legal synthetic coordinate
                // (the C2 validator's rule), so it counts as resolved even though
                // no `:N` row carries it; a missing home document is invalid.
                let derived = existing.node_id.0 == format!("fact-{fact_key}");
                let home_resolves = home_doc_exists
                    && (derived
                        || self.node_exists_on(c, &existing.document_id, &existing.node_id)?);
                if home_resolves {
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "the fact's home still resolves: a fiat approval is only for an \
                         invalidated coordinate (use updateFact to re-point a live one)"
                            .into(),
                    )));
                }
            }
            AttestationTarget::Citation {
                document_id,
                node_id,
            } => {
                if !existing
                    .citations
                    .iter()
                    .any(|(doc, node)| doc == document_id && node == node_id)
                {
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "the named citation is not one of the fact's citations".into(),
                    )));
                }
                if self.node_exists_on(c, document_id, node_id)? {
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "the named citation still resolves: a fiat approval is only for an \
                         invalidated coordinate (use updateFact to re-point a live one)"
                            .into(),
                    )));
                }
            }
        }

        // **C4b (M3)** — the coordinate this approval replaces: the old home for
        // the home form, or the named citation. Stored on the record so the old
        // pair stays recoverable after its document/node is gone.
        let replaced_pair = match replaces {
            AttestationTarget::Home => (existing.document_id.clone(), existing.node_id.clone()),
            AttestationTarget::Citation {
                document_id,
                node_id,
            } => (document_id.clone(), node_id.clone()),
        };

        // 1. The attestation document: a real `:Doc` in the fact's wiki whose
        //    title names the fact + the reason, authored by the caller.
        let title = attestation_title(fact_key, reason);
        let (doc, _) = self.create_document_tx(
            c,
            wiki_id,
            &title,
            &[
                ATTESTATION_TAG.to_string(),
                ATTESTATION_ASSERTION_TAG.to_string(),
            ],
            Some(caller),
            create_change,
        )?;
        // 2. Its minimal valid graph: the one content node holds the reason (the
        //    attestation itself); the doc-head/doc-end pair makes it a document.
        let att_node = NodeId(ATTESTATION_NODE_ID.to_string());
        let graph = Graph {
            nodes: vec![Node {
                document_id: doc.document_id.clone(),
                node_id: att_node.clone(),
                kind: NodeKind::Content,
                value: Some(reason.to_string()),
                fact_key: None,
                target: None,
            }],
            edges: vec![
                Edge {
                    source: (doc.document_id.clone(), NodeId("ROOT".to_string())),
                    target: (doc.document_id.clone(), att_node.clone()),
                    kind: EdgeKind::DocHead,
                    state: None,
                    cross_wiki: false,
                    relation_type: None,
                },
                Edge {
                    source: (doc.document_id.clone(), att_node.clone()),
                    target: (doc.document_id.clone(), NodeId("END".to_string())),
                    kind: EdgeKind::DocEnd,
                    state: None,
                    cross_wiki: false,
                    relation_type: None,
                },
            ],
        };
        // The fresh document is at revision 0; its graph is the create's own
        // content, so it takes no separate `update_document` row (§12.1's two
        // rows: `create_document` + `update_fact`).
        self.update_document_tx(
            c,
            &doc.document_id,
            &graph,
            &[],
            0,
            None,
            None,
            None,
            true,
            false,
        )?;
        // **C4b (H1/M2/M3)** — the binding and the audit record are written on
        // the attestation `:Doc` itself. Only this function writes them, so a
        // caller cannot manufacture a binding through the ordinary document
        // routes. The stored `authorship`/`caller` are the approval's own; the
        // `prior` pair is the replaced row's provenance.
        let mut pd = BTreeMap::new();
        pd.insert(
            "doc".to_string(),
            Value::String(doc.document_id.0.as_str().into()),
        );
        pd.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        pd.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        pd.insert(
            "caller".to_string(),
            Value::String(caller.to_string().as_str().into()),
        );
        pd.insert(
            "asrc".to_string(),
            Value::String(authorship_source_str(authorship.source).into()),
        );
        pd.insert(
            "aauth".to_string(),
            Value::String(authorship_authority_str(authorship.authority).into()),
        );
        pd.insert(
            "rd".to_string(),
            Value::String(replaced_pair.0 .0.as_str().into()),
        );
        pd.insert(
            "rn".to_string(),
            Value::String(replaced_pair.1 .0.as_str().into()),
        );
        pd.insert(
            "ps".to_string(),
            Value::String(authorship_source_str(existing.authorship.source).into()),
        );
        pd.insert(
            "pa".to_string(),
            Value::String(authorship_authority_str(existing.authorship.authority).into()),
        );
        pd.insert(
            "reason".to_string(),
            Value::String(reason.to_string().as_str().into()),
        );
        self.engine.write(
            c,
            "MATCH (d:Doc {doc_id: $doc}) \
             SET d.attests_wiki = $wiki, d.attests_fact = $key, d.attests_caller = $caller, \
                 d.attests_authorship_source = $asrc, d.attests_authorship_authority = $aauth, \
                 d.attests_replaced_document = $rd, d.attests_replaced_node = $rn, \
                 d.attests_prior_source = $ps, d.attests_prior_authority = $pa, \
                 d.attests_reason = $reason",
            pd,
        )?;
        let attestation = Attestation {
            document_id: doc.document_id.clone(),
            node_id: att_node.clone(),
            reason: reason.to_string(),
            at: doc.created_at.clone(),
            wiki_id: wiki_id.clone(),
            fact_key: fact_key.to_string(),
            caller: caller.to_string(),
            authorship: *authorship,
            replaced: Some(AttestationCoordinate {
                document_id: replaced_pair.0.clone(),
                node_id: replaced_pair.1.clone(),
            }),
        };

        // 3. The re-point. The home target replaces the home *and* every citation
        //    that no longer resolves at this point (the home's document may have
        //    vanished with them); the citation target replaces exactly the named
        //    pair and keeps the home.
        let resolved = self.resolved_citation_keys_on(c, &existing.citations)?;
        let (home, citations) = match replaces {
            AttestationTarget::Home => {
                let citations: Vec<(DocumentId, NodeId)> = existing
                    .citations
                    .iter()
                    .map(|(document_id, node_id)| {
                        if resolved.contains(&loc_key(document_id, node_id)) {
                            (document_id.clone(), node_id.clone())
                        } else {
                            (attestation.document_id.clone(), att_node.clone())
                        }
                    })
                    .collect();
                (
                    (attestation.document_id.clone(), att_node.clone()),
                    dedup(&citations),
                )
            }
            AttestationTarget::Citation {
                document_id,
                node_id,
            } => {
                let citations: Vec<(DocumentId, NodeId)> = existing
                    .citations
                    .iter()
                    .map(|(doc, node)| {
                        if doc == document_id && node == node_id {
                            (attestation.document_id.clone(), att_node.clone())
                        } else {
                            (doc.clone(), node.clone())
                        }
                    })
                    .collect();
                (
                    (existing.document_id.clone(), existing.node_id.clone()),
                    dedup(&citations),
                )
            }
        };
        // The register's non-decreasing rule (`updateFact`'s own).
        let updated_at = std::cmp::max(now(), existing.updated_at.clone());
        let last_seq = update_change.as_ref().map(|r| r.predicted).unwrap_or(0);
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "key".to_string(),
            Value::String(fact_key.to_string().as_str().into()),
        );
        p.insert(
            "value".to_string(),
            Value::String(existing.value.as_str().into()),
        );
        p.insert("cites".to_string(), citations_value(&citations));
        p.insert("now".to_string(), Value::String(updated_at.as_str().into()));
        p.insert("doc".to_string(), Value::String(home.0 .0.as_str().into()));
        p.insert("node".to_string(), Value::String(home.1 .0.as_str().into()));
        p.insert("last_seq".to_string(), Value::Int(last_seq as i64));
        p.insert(
            "auth_source".to_string(),
            Value::String(authorship_source_str(authorship.source).into()),
        );
        p.insert(
            "auth_authority".to_string(),
            Value::String(authorship_authority_str(authorship.authority).into()),
        );
        self.engine.write(
            c,
            "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) \
             SET f.value = $value, f.citations = $cites, f.updated_at = $now, \
                 f.document_id = $doc, f.node_id = $node, f.last_seq = $last_seq, \
                 f.auth_source = $auth_source, f.auth_authority = $auth_authority",
            p,
        )?;
        // The staleness/community propagation runs in the same transaction (M4).
        // **C4b (L6)** — the citation form touches only the replaced citation:
        // the home did not move, so it is neither staled nor propagated. The
        // home form marks the old home and the new attestation coordinate.
        let locs = match replaces {
            AttestationTarget::Home => {
                self.propagate_fact_staleness_on(c, &existing.document_id, &existing.node_id)?;
                let mut locs = vec![loc_key(&existing.document_id, &existing.node_id)];
                if home.0 != existing.document_id || home.1 != existing.node_id {
                    self.propagate_fact_staleness_on(c, &home.0, &home.1)?;
                    locs.push(loc_key(&home.0, &home.1));
                }
                locs
            }
            AttestationTarget::Citation { .. } => {
                self.propagate_fact_staleness_on(c, &replaced_pair.0, &replaced_pair.1)?;
                vec![loc_key(&replaced_pair.0, &replaced_pair.1)]
            }
        };
        self.mark_communities_stale_on(c, &locs)?;
        let mut update_change = update_change;
        if let Some(r) = update_change.as_mut() {
            r.spec.wiki_id = Some(wiki_id.0.clone());
            r.spec.node_ids = vec![home.1 .0.clone()];
            self.write_change_on(c, r)?;
        }
        Ok((
            Fact {
                fact_key: fact_key.to_string(),
                value: existing.value,
                document_id: home.0,
                node_id: home.1,
                updated_at,
                citations,
                authorship: *authorship,
            },
            attestation,
        ))
    }

    /// **C4 / C4b (H1/L9)** — the attestation records at the given coordinates:
    /// the read projection's one batched lookup.
    ///
    /// A coordinate is an attestation **iff its document carries the approval's
    /// binding** — `attests_wiki` + `attests_fact`, written only by
    /// [`Self::approve_fact_tx`] — and its node resolves there. The `attestation`
    /// tag is cosmetic: a caller-created document carrying it is **not** an
    /// attestation. The record's reason/`at`/caller/authorship/replaced pair come
    /// from the document's stored fields (the node value is the fallback reason),
    /// so a later fact-row write cannot rewrite the record.
    ///
    /// The first lookup (the document rows) is **always-on** for a non-empty
    /// candidate set; the second (the node values) runs only when at least one
    /// document is bound. A coordinate whose document/binding/node is absent is
    /// simply not in the map (a normal fact coordinate), never a refusal.
    pub fn attestations_at(
        &self,
        coordinates: &[(DocumentId, NodeId)],
    ) -> SpikeResult<HashMap<(DocumentId, NodeId), Attestation>> {
        if coordinates.is_empty() {
            return Ok(HashMap::new());
        }
        let mut c = self.engine.connection()?;
        self.attestations_at_on(&mut c, coordinates)
    }

    /// [`Self::attestations_at`] on the caller's connection (an open batch
    /// transaction sees the attestation its own op created).
    fn attestations_at_on(
        &self,
        c: &mut relate::Connection,
        coordinates: &[(DocumentId, NodeId)],
    ) -> SpikeResult<HashMap<(DocumentId, NodeId), Attestation>> {
        struct Bound {
            created: String,
            wiki: String,
            fact: String,
            caller: String,
            source: String,
            authority: String,
            replaced_document: Option<String>,
            replaced_node: Option<String>,
            reason: Option<String>,
        }

        let docs: Vec<Value> = coordinates
            .iter()
            .map(|(document_id, _)| document_id.0.clone())
            .collect::<BTreeSet<String>>()
            .into_iter()
            .map(|document_id| Value::String(document_id.as_str().into()))
            .collect();
        let mut p = BTreeMap::new();
        p.insert("docs".to_string(), Value::List(docs.into()));
        let r = self.engine.write(
            c,
            "MATCH (d:Doc) WHERE d.doc_id IN $docs \
             RETURN d.doc_id AS doc, d.created_at AS created, \
                    d.attests_wiki AS wiki, d.attests_fact AS fact, \
                    d.attests_caller AS caller, d.attests_authorship_source AS asrc, \
                    d.attests_authorship_authority AS aauth, \
                    d.attests_replaced_document AS rd, d.attests_replaced_node AS rn, \
                    d.attests_reason AS reason",
            p,
        )?;
        let mut bound: HashMap<String, Bound> = HashMap::new();
        for row in &r.rows {
            let Some(doc) = as_str(&row[0]) else { continue };
            // **The binding is the gate.** Tag-only documents are inert, and a
            // binding without both halves is not an approval this pass wrote.
            let (Some(wiki), Some(fact)) = (as_str(&row[2]), as_str(&row[3])) else {
                continue;
            };
            bound.insert(
                doc,
                Bound {
                    created: as_str(&row[1]).unwrap_or_default(),
                    wiki,
                    fact,
                    caller: as_str(&row[4]).unwrap_or_default(),
                    source: as_str(&row[5]).unwrap_or_default(),
                    authority: as_str(&row[6]).unwrap_or_default(),
                    replaced_document: as_str(&row[7]),
                    replaced_node: as_str(&row[8]),
                    reason: as_str(&row[9]),
                },
            );
        }
        if bound.is_empty() {
            return Ok(HashMap::new());
        }
        let wanted: HashMap<(String, String), (DocumentId, NodeId)> = coordinates
            .iter()
            .filter(|(document_id, _)| bound.contains_key(&document_id.0))
            .map(|(document_id, node_id)| {
                (
                    (document_id.0.clone(), node_id.0.clone()),
                    (document_id.clone(), node_id.clone()),
                )
            })
            .collect();
        let docs: Vec<Value> = bound
            .keys()
            .map(|doc| Value::String(doc.as_str().into()))
            .collect();
        let mut p = BTreeMap::new();
        p.insert("docs".to_string(), Value::List(docs.into()));
        let r = self.engine.write(
            c,
            "MATCH (n:N) WHERE n.doc_id IN $docs \
             RETURN n.doc_id AS doc, n.node_id AS node, n.value AS value",
            p,
        )?;
        let mut out = HashMap::new();
        for row in &r.rows {
            let (Some(doc), Some(node)) = (as_str(&row[0]), as_str(&row[1])) else {
                continue;
            };
            let Some((document_id, node_id)) = wanted.get(&(doc.clone(), node)) else {
                continue;
            };
            let Some(record) = bound.get(&doc) else {
                continue;
            };
            let replaced = match (
                record.replaced_document.clone(),
                record.replaced_node.clone(),
            ) {
                (Some(document_id), Some(node_id)) => Some(AttestationCoordinate {
                    document_id: DocumentId(document_id),
                    node_id: NodeId(node_id),
                }),
                _ => None,
            };
            out.insert(
                (document_id.clone(), node_id.clone()),
                Attestation {
                    document_id: document_id.clone(),
                    node_id: node_id.clone(),
                    reason: record
                        .reason
                        .clone()
                        .or_else(|| as_str(&row[2]))
                        .unwrap_or_default(),
                    at: record.created.clone(),
                    wiki_id: WikiId(record.wiki.clone()),
                    fact_key: record.fact.clone(),
                    caller: record.caller.clone(),
                    authorship: Authorship {
                        source: parse_authorship_source(&record.source),
                        authority: parse_authorship_authority(&record.authority),
                    },
                    replaced,
                },
            );
        }
        Ok(out)
    }

    // ------------------------------------------------------------------
    // `WIKI-IMPORT` — the per-wiki graph import (restore)
    // (`docs/specs/wiki-import-review.md` §3 WI-1…WI-15; row 46)
    // ------------------------------------------------------------------

    /// **WI-4 — one transaction, the whole wiki, on the batch's plumbing.**
    ///
    /// `POST /wikis/:id/import` reconstructs **one** wiki under the artifact's own
    /// ids (WI-3), or writes **nothing** (INV-WI-1). The locks are taken once, in the
    /// batch's fixed order — `change_lock → fact_home_lock → ontology_lock` (the
    /// ontology lock is taken although the import writes no annotation: a lock order
    /// with a hole is how the next additive item family re-orders it). The change
    /// epoch is loaded once and **N contiguous `seq`s** are reserved for the
    /// `create_wiki` row and the one row per imported record (WI-14); **one**
    /// retention trim runs after the last row; the derived lexical leg runs **after**
    /// the commit, and its failure is reported with `applied: true` (M-6).
    ///
    /// **State is an initial condition** (WI-6): a restored document is written at
    /// `revision 0` with the artifact's `state`/timestamps/author — no transition
    /// runs, so neither `InvalidState` nor `UnresolvedReference` can refuse an import.
    ///
    /// **Edge states are derived once, after every node and edge is written** (WI-11,
    /// H-3): phase 1 stores `state = NULL` for every edge; phase 2 runs the store's
    /// own `derive_edge_state` over the completed wiki, so a forward reference lands
    /// `Resolved` rather than `Broken`. The artifact's own `state` is dropped.
    ///
    /// **The approval is reconstructed, not re-run** (WI-10/`D-WI-RECONSTRUCT`): the
    /// ten `attests_*` fields are written verbatim **iff** exactly one document
    /// that the fact names (its citation set or its home) carries
    /// `attests_wiki == this wiki` and `attests_fact == this fact key`; `|D| == 0`
    /// and `|D| > 1` write no binding and report the fact.
    pub fn import_wiki(&self, request: &ImportRequest) -> Result<ImportReport, ImportRefusal> {
        let artifact = &request.artifact;
        let wiki = artifact.wiki_id.as_str();

        // The one fixed lock order (`store.rs::apply_batch_mode`'s, adopted
        // wholesale — H-4). Nothing below re-acquires any of these.
        let _change_guard = self.change_lock.lock().unwrap();
        let _home_guard = self.lock_fact_home();
        let _ontology_guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };

        let mut c = self
            .engine
            .connection()
            .map_err(|error| ImportRefusal::from_error(error.into()))?;
        if let Err(error) = c.begin() {
            return Err(ImportRefusal::from_error(SpikeError::Relate(error).into()));
        }

        let outcome = (|| -> Result<(ImportReport, u64), ImportRefusal> {
            // --- 1. the identity preconditions (WI-2/WI-3, M-3) ---------------
            //
            // The wiki must be absent **and** no id in the artifact may exist: a
            // store that already minted `doc-1` for another wiki collides with the
            // artifact's `doc-1`, so "warm" means "the ids the artifact does not
            // use". Every refusal names the colliding id.
            let mut p = BTreeMap::new();
            p.insert("wiki".to_string(), Value::String(wiki.into()));
            let existing_wiki = self.engine.write(
                &mut c,
                "MATCH (w:Wiki {wiki_id: $wiki}) RETURN w.wiki_id AS id",
                p,
            )?;
            if !existing_wiki.rows.is_empty() {
                return Err(ImportRefusal::conflict(format!(
                    "the wiki {wiki:?} already exists in this store; an import reconstructs a \
                     wiki the store does not hold"
                )));
            }
            // **OW-15 — the wiki term is recomputed on the target and a collision
            // refuses before any write.** The term is what the annotation label and
            // the compiled constraint name are built from, so two wikis on one term
            // would share a label — the precondition, never a rename.
            self.refuse_wiki_term_collision_on(&mut c, wiki)
                .map_err(ImportRefusal::from)?;
            for document in &artifact.documents {
                let mut p = BTreeMap::new();
                p.insert(
                    "doc".to_string(),
                    Value::String(document.document_id.0.as_str().into()),
                );
                let existing = self.engine.write(
                    &mut c,
                    "MATCH (d:Doc {doc_id: $doc}) RETURN d.doc_id AS id",
                    p,
                )?;
                if !existing.rows.is_empty() {
                    return Err(ImportRefusal::conflict(format!(
                        "the document id {:?} already exists in this store",
                        document.document_id.0
                    )));
                }
            }

            // --- 2. the citation wiki agreement (WI-7/WI-8/M-5) --------------
            let artifact_docs: HashMap<&str, &Document> = artifact
                .documents
                .iter()
                .map(|document| (document.document_id.0.as_str(), document))
                .collect();
            for fact in &artifact.facts {
                if fact.citations.is_empty() {
                    return Err(ImportRefusal::validation(format!(
                        "the fact {:?} requires at least one citation",
                        fact.fact_key
                    )));
                }
                for citation in &fact.citations {
                    let located = match artifact_docs.get(citation.document_id.as_str()) {
                        Some(document) => Some((
                            artifact.wiki_id.clone(),
                            document
                                .graph
                                .nodes
                                .iter()
                                .any(|node| node.node_id.0 == citation.node_id),
                        )),
                        None => {
                            let stored_wiki = self
                                .doc_wiki_on(&mut c, &DocumentId(citation.document_id.clone()))?;
                            let live = self.node_exists_on(
                                &mut c,
                                &DocumentId(citation.document_id.clone()),
                                &NodeId(citation.node_id.clone()),
                            )?;
                            stored_wiki.map(|stored| (stored, live))
                        }
                    };
                    let named = citation
                        .wiki_id
                        .clone()
                        .unwrap_or_else(|| artifact.wiki_id.clone());
                    let pair = format!("({}, {})", citation.document_id, citation.node_id);
                    let Some((actual_wiki, live)) = located else {
                        // WI-8: a dangling citation is mislabelled as intra-wiki by the
                        // read (an absent document yields `wiki_id: null,
                        // cross_wiki: false`), so it is a refusal naming the missing wiki.
                        return Err(ImportRefusal::validation(format!(
                            "the citation {pair} does not resolve: the wiki {named:?} it names \
                             is absent from this store. Restore that wiki first"
                        )));
                    };
                    // **I1b/C2** — the citation must resolve **into the wiki it
                    // names**, and the comparison is `named == the resolved
                    // document's actual wiki` in **both** branches. `:Fact.citations`
                    // stores only the `(doc, node)` pair, so a mismatch the import
                    // accepted would be silently re-labelled to the found wiki by the
                    // next export — the read cannot represent the disagreement.
                    if named != actual_wiki {
                        return Err(ImportRefusal::validation(format!(
                            "the citation {pair} names the wiki {named:?} but the cited \
                             document is stored in the wiki {actual_wiki:?}; a citation must \
                             resolve into the wiki it names"
                        )));
                    }
                    if citation.cross_wiki {
                        if actual_wiki == artifact.wiki_id {
                            return Err(ImportRefusal::validation(format!(
                                "the cross-wiki citation {pair} names the wiki {named:?} but the \
                                 cited document is stored in this wiki {actual_wiki:?}"
                            )));
                        }
                    } else if actual_wiki != artifact.wiki_id {
                        return Err(ImportRefusal::validation(format!(
                            "the intra-wiki citation {pair} names the wiki {named:?} but the \
                             cited document is stored in the wiki {actual_wiki:?}"
                        )));
                    }
                    if !live {
                        return Err(ImportRefusal::validation(format!(
                            "the citation {pair} does not resolve: the wiki {named:?} it names \
                             carries no such node"
                        )));
                    }
                }
            }

            // --- 3. the reconstruction predicate (WI-10) ---------------------
            //
            // ``D`` = the documents the fact names (its citation set ∪ its home)
            // that carry `(attests_wiki, attests_fact) == (this wiki, this fact key)`.
            // `|D| == 1` restores that document's binding verbatim; `|D| == 0` or
            // `> 1` writes no binding, and a fact that *had* a candidate binding is
            // reported (`attestation: "not-bound"`).
            let mut bound_documents: HashSet<String> = HashSet::new();
            let mut not_bound_facts: Vec<String> = Vec::new();
            for fact in &artifact.facts {
                let mut candidates: Vec<&Document> = Vec::new();
                if let Some(home) = artifact_docs.get(fact.document_id.as_str()) {
                    candidates.push(home);
                }
                for citation in &fact.citations {
                    if let Some(document) = artifact_docs.get(citation.document_id.as_str()) {
                        if !candidates
                            .iter()
                            .any(|seen| seen.document_id == document.document_id)
                        {
                            candidates.push(document);
                        }
                    }
                }
                let bound: Vec<&Document> = candidates
                    .iter()
                    .copied()
                    .filter(|document| {
                        document.attests_wiki.as_deref() == Some(artifact.wiki_id.as_str())
                            && document.attests_fact.as_deref() == Some(fact.fact_key.as_str())
                    })
                    .collect();
                if bound.len() == 1 {
                    bound_documents.insert(bound[0].document_id.0.clone());
                } else if candidates.iter().any(|document| {
                    document.attests_wiki.is_some() || document.attests_fact.is_some()
                }) && !not_bound_facts.iter().any(|key| key == &fact.fact_key)
                {
                    not_bound_facts.push(fact.fact_key.clone());
                }
            }
            // **I1b/M-1** — the artifact-wide pre-pass. A document that carries any
            // binding field and is **not** restored is an approval the import did not
            // reproduce: it is counted, and the fact it names is reported. Without
            // this, a binding named by no fact (or a second candidate) vanished from
            // the response entirely.
            let mut dropped_bindings = 0u64;
            for document in &artifact.documents {
                if (document.attests_wiki.is_some() || document.attests_fact.is_some())
                    && !bound_documents.contains(&document.document_id.0)
                {
                    dropped_bindings += 1;
                    if let Some(key) = document.attests_fact.as_deref() {
                        if !not_bound_facts.iter().any(|seen| seen == key) {
                            not_bound_facts.push(key.to_string());
                        }
                    }
                }
            }

            // --- 4. the rows: one per record, contiguous `seq`s (WI-14) -----
            let mut next_seq = self.change_epoch.load(std::sync::atomic::Ordering::Acquire);

            // The wiki's own `create_wiki` row (M-2: `rows = 1 + documents + facts`).
            let wiki_seq = bump_seq(&mut next_seq);
            let mut p = BTreeMap::new();
            p.insert("wiki".to_string(), Value::String(wiki.into()));
            p.insert(
                "name".to_string(),
                Value::String(artifact.wiki_name.as_str().into()),
            );
            self.engine.write(
                &mut c,
                "CREATE (w:Wiki {wiki_id: $wiki, name: $name}) RETURN w.wiki_id AS id",
                p,
            )?;
            let wiki_req = self.change_req_at(
                ChangeSpec {
                    kind: "create_wiki".to_string(),
                    wiki_id: Some(artifact.wiki_id.clone()),
                    node_ids: Vec::new(),
                    edge_ids: Vec::new(),
                },
                wiki_seq,
            );
            self.write_change_on(&mut c, &wiki_req)?;

            // Phase 1 — every `:Doc`, `:N` and `:Edge`, the last with `state = NULL`.
            for document in &artifact.documents {
                // **I1b/L-6 + C3** — a duplicate `node_id` inside one document would
                // trip the `N.key` unique constraint at write time and surface as a
                // `502`; the contract says a malformed artifact is a `400` naming the
                // field. The check runs **inside the transaction** at this document's
                // write point (the wiki row and any earlier document are already
                // written), so the refusal still proves the rollback.
                let mut seen_nodes: HashSet<&str> = HashSet::new();
                for node in &document.graph.nodes {
                    if !seen_nodes.insert(node.node_id.0.as_str()) {
                        return Err(ImportRefusal::validation(format!(
                            "the document {:?} carries the node id {:?} more than once",
                            document.document_id.0, node.node_id.0
                        )));
                    }
                }
                let seq = bump_seq(&mut next_seq);
                self.import_document_rows_on(
                    &mut c,
                    wiki,
                    document,
                    bound_documents.contains(&document.document_id.0),
                )?;
                let req = self.change_req_at(
                    ChangeSpec {
                        kind: "create_document".to_string(),
                        wiki_id: Some(artifact.wiki_id.clone()),
                        node_ids: Vec::new(),
                        edge_ids: Vec::new(),
                    },
                    seq,
                );
                self.write_change_on(&mut c, &req)?;
            }

            // Phase 2 — derive **every** reference edge's state once, over the
            // completed wiki (WI-11/H-3). A forward reference therefore sees its
            // target already in the transaction.
            let mut edge_states = 0u64;
            let mut unresolved: HashMap<String, u64> = HashMap::new();
            for document in &artifact.documents {
                let node_map: HashMap<NodeId, (Option<String>, NodeKind)> = document
                    .graph
                    .nodes
                    .iter()
                    .map(|node| (node.node_id.clone(), (node.value.clone(), node.kind)))
                    .collect();
                for edge in &document.graph.edges {
                    // **I1b/M-4** — the same prune `update_document_tx` applies: a
                    // `relation` edge whose same-document endpoint the graph does not
                    // carry is not written, so a hand-assembled artifact cannot land a
                    // zombie triple.
                    if relation_edge_is_pruned(edge, &document.document_id, &document.graph.nodes) {
                        continue;
                    }
                    // The artifact's own `state` is dropped (A-WI-7): derivate from a
                    // `state: None` probe so only the store's rule decides.
                    let mut probe = edge.clone();
                    probe.state = None;
                    let state =
                        self.derive_edge_state(&mut c, &probe, &document.document_id, &node_map)?;
                    let reference = matches!(
                        edge.kind,
                        EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                    ) && !edge.cross_wiki;
                    if reference {
                        edge_states += 1;
                        if matches!(state, Some(ReferenceState::Broken | ReferenceState::Stale)) {
                            *unresolved
                                .entry(document.document_id.0.clone())
                                .or_default() += 1;
                        }
                    }
                    let mut p = BTreeMap::new();
                    p.insert("id".to_string(), Value::String(edge_id(edge).into()));
                    p.insert(
                        "state".to_string(),
                        match state {
                            Some(state) => Value::String(state_str(state).into()),
                            None => Value::Null,
                        },
                    );
                    self.engine.write(
                        &mut c,
                        "MATCH (e:Edge {edge_id: $id}) SET e.state = $state",
                        p,
                    )?;
                }
            }

            // Facts — the artifact's pair, value, order-preserving citations, home,
            // `authorship` and `updated_at`; `last_seq` is this fact's own row (WI-5).
            for fact in &artifact.facts {
                let seq = bump_seq(&mut next_seq);
                let citations = dedup(&fact.citation_pairs());
                let mut p = BTreeMap::new();
                p.insert("wiki".to_string(), Value::String(wiki.into()));
                p.insert(
                    "key".to_string(),
                    Value::String(fact.fact_key.as_str().into()),
                );
                p.insert(
                    "value".to_string(),
                    Value::String(fact.value.as_str().into()),
                );
                p.insert(
                    "doc".to_string(),
                    Value::String(fact.document_id.as_str().into()),
                );
                p.insert(
                    "node".to_string(),
                    Value::String(fact.node_id.as_str().into()),
                );
                p.insert(
                    "uid".to_string(),
                    Value::String(format!("{}\u{1f}{}", wiki, fact.fact_key).as_str().into()),
                );
                p.insert(
                    "now".to_string(),
                    Value::String(fact.updated_at.as_str().into()),
                );
                p.insert("cites".to_string(), citations_value(&citations));
                p.insert("last_seq".to_string(), Value::Int(seq as i64));
                p.insert(
                    "auth_source".to_string(),
                    Value::String(authorship_source_str(fact.authorship.source).into()),
                );
                p.insert(
                    "auth_authority".to_string(),
                    Value::String(authorship_authority_str(fact.authorship.authority).into()),
                );
                self.engine.write(
                    &mut c,
                    "CREATE (f:Fact {uid: $uid, wiki_id: $wiki, fact_key: $key, value: $value, \
                                   document_id: $doc, node_id: $node, updated_at: $now, \
                                   citations: $cites, last_seq: $last_seq, \
                                   auth_source: $auth_source, auth_authority: $auth_authority})",
                    p,
                )?;
                let req = self.change_req_at(
                    ChangeSpec {
                        kind: "create_fact".to_string(),
                        wiki_id: Some(artifact.wiki_id.clone()),
                        node_ids: vec![fact.node_id.clone()],
                        edge_ids: Vec::new(),
                    },
                    seq,
                );
                self.write_change_on(&mut c, &req)?;
            }

            // --- 4b. the wiki's ontology and its annotations (OW-15) ----------
            //
            // The declarations are restored from the artifact's block by the
            // ordinary declaration semantics — including the content hashes,
            // **recomputed** against the target's wiki term — and the custom
            // constraints are **actually created**. The version written is the
            // block's, never recomputed from the log (an annotation write advances
            // it and appends no entry; OW-S2b/AR2-11).
            let restored_ontology = match artifact.ontology_block.as_ref() {
                Some(block) => Some(
                    self.import_ontology_on(&mut c, wiki, block)
                        .map_err(ImportRefusal::from)?,
                ),
                None => None,
            };
            // The `instance` items: the ordinary instance write against the rows
            // this transaction just wrote. An identity that does not resolve is a
            // refusal (the import's `decode` already proved it resolves inside the
            // artifact; this is the store's own check, on this transaction).
            let restored_instances = self
                .import_instances_on(
                    &mut c,
                    wiki,
                    restored_ontology.as_ref(),
                    &artifact.instances,
                )
                .map_err(ImportRefusal::from)?;
            let dropped_instances =
                (artifact.instances.len() as u64).saturating_sub(restored_instances);

            // --- 5. the counter, as a monotone maximum (WI-3/B-2/H-1) --------
            //
            // **I1b/C1** — the allocator is ONE counter for both halves of the scheme
            // (`doc-N` and `wiki-N`), so the maximum folds the artifact's **wiki** id
            // and every **document** id; a **document-less** artifact still moves it
            // (otherwise a later `createWiki` can re-mint the imported `wiki-N`).
            // **I1b/M-2** — `counter_suffix` is the same `≤ 19`-digit canonical test
            // the validator applies, so a 20-digit body the validator called "not a
            // scheme id" can never be parsed and clamped into `m.next`.
            let mut max_suffix = counter_suffix(wiki);
            for document in &artifact.documents {
                if let Some(suffix) = counter_suffix(&document.document_id.0) {
                    max_suffix = Some(max_suffix.map_or(suffix, |seen| seen.max(suffix)));
                }
            }
            if let Some(max_suffix) = max_suffix {
                let wanted = max_suffix.saturating_add(1);
                let p = BTreeMap::new();
                self.engine.write(
                    &mut c,
                    "MERGE (m:Meta {name: 'id'}) ON CREATE SET m.next = 0",
                    p.clone(),
                )?;
                let current = self.engine.write(
                    &mut c,
                    "MATCH (m:Meta {name: 'id'}) RETURN m.next AS n",
                    p.clone(),
                )?;
                let current = current
                    .rows
                    .first()
                    .and_then(|row| as_i64(&row[0]))
                    .unwrap_or(0);
                if (wanted as i64) > current {
                    let mut p = BTreeMap::new();
                    p.insert("n".to_string(), Value::Int(wanted as i64));
                    self.engine
                        .write(&mut c, "MATCH (m:Meta {name: 'id'}) SET m.next = $n", p)?;
                }
            }

            // --- 6. the ephemeral report (§4.5/M-4) --------------------------
            let mut state_report: Vec<serde_json::Value> = Vec::new();
            for document in &artifact.documents {
                if let Some(count) = unresolved.get(&document.document_id.0) {
                    if *count > 0 {
                        state_report.push(serde_json::json!({
                            "document_id": document.document_id.0,
                            "state": doc_state_token(document.state),
                            "unresolved": count,
                        }));
                    }
                }
            }
            for fact_key in &not_bound_facts {
                state_report.push(serde_json::json!({
                    "fact_key": fact_key,
                    "attestation": "not-bound",
                }));
            }

            let rows = 1 + artifact.documents.len() as u64 + artifact.facts.len() as u64;
            let report = ImportReport {
                imported: ImportedRecord {
                    wiki: ImportedWiki {
                        wiki_id: artifact.wiki_id.clone(),
                        name: artifact.wiki_name.clone(),
                    },
                    documents: artifact.documents.len() as u64,
                    facts: artifact.facts.len() as u64,
                },
                by: ImportProvenance {
                    caller: request.caller.clone(),
                    authorship: request.authorship,
                },
                skipped: ImportSkipped {
                    items: artifact.skipped_items,
                    kinds: artifact.skipped_kinds.clone(),
                },
                derived: ImportDerived {
                    edge_states,
                    revision: 0,
                },
                dropped: ImportDropped {
                    attestation_bindings: dropped_bindings,
                    // **OW-S2b/§14.15 clause 9 (stage 3)** — the two
                    // `"skipped-not-restored"` strings are retired. Each member is
                    // the **count of rows the import could not restore** (the same
                    // shape as `attestation_bindings`), `0` on a clean restore. A
                    // row the import cannot restore is a **refusal** today, so the
                    // difference is zero by construction and the count states it
                    // rather than asserting it; an annotation has no item family of
                    // its own (it travels as an `instance`), so `annotations`
                    // tracks `instances`, member for member.
                    annotations: dropped_instances,
                    instances: dropped_instances,
                },
                source: ImportSource {
                    watermark: artifact.watermark.clone(),
                    revision_max: artifact.revision_max,
                    ontology: artifact.ontology.clone(),
                },
                state_report,
                rows,
                cursor: Some(next_seq.to_string()),
                // The graph's own post-state answer; **overwritten after the commit**
                // with the restored wiki's ontology verdict when the artifact carried
                // a block (OW-S3b/M-1).
                valid: true,
                applied: true,
                failed: None,
            };
            Ok((report, next_seq))
        })();

        let (mut report, last_seq) = match outcome {
            Ok(value) => value,
            Err(refusal) => {
                let _ = c.rollback();
                return Err(refusal);
            }
        };

        // --- 7. `dryRun`: the whole executor ran and the transaction has passed its
        // own checks; roll it back and return the preview (WI-13/S-WI-7). -----------
        if request.dry_run {
            let _ = c.rollback();
            report.cursor = None;
            report.applied = false;
            return Ok(report);
        }

        // --- 8. one retention trim, after the last row (H-4) -----------------
        let cut = match self.trim_changes_on(&mut c, last_seq) {
            Ok(cut) => cut,
            Err(error) => {
                let _ = c.rollback();
                return Err(ImportRefusal::from_error(error.into()));
            }
        };
        let bookmark = match self.commit(&mut c) {
            Ok(bookmark) => bookmark,
            Err(error) => return Err(ImportRefusal::from_error(error.into())),
        };
        self.engine.record_bookmark(bookmark);
        if let Some(cut) = cut {
            self.change_floor
                .store(cut, std::sync::atomic::Ordering::Release);
        }
        self.change_epoch
            .store(last_seq, std::sync::atomic::Ordering::Release);

        // --- 8b. the ontology caches, from the record that just committed ---
        //
        // The restore wrote one per-wiki registry record; the served read and
        // every later write resolve declarations through the in-memory caches, so
        // they are reloaded **from the store** (never patched by hand: the record
        // is the single source of truth — §4.2.7.2) and the §6.4 sweep is run once,
        // so a restored wiki answers `valid`/`errors` about its **restored** rows
        // rather than about a state that no longer exists. Nothing here can fail the
        // import: the graph committed. A reload failure answers `applied: true` and
        // names the effect, the lexical rule's own posture (M-6); the boot load is
        // the backstop. Skipped when the artifact carried no block (nothing was
        // written).
        //
        // **OW-S3b/M-1 — `payload.valid` is the post-state verdict, not a
        // constant.** After the sweep, `valid` is read from the same per-wiki
        // finding set the per-wiki read serves (`ontology_error_messages_for(wiki)`:
        // the store-level record errors, this wiki's §6.4 findings and the
        // duplicate-record marker), so the response cannot claim a validity the
        // read would contradict. A reload that failed leaves `valid: false` beside
        // `failed: "ontology"` — the one state in which the engine must not claim a
        // verdict it could not compute. With no block there is no ontology claim to
        // make and `valid` keeps the graph post-state's answer (`true`).
        if artifact.ontology_block.is_some() {
            match self.load_ontology_registry() {
                Ok(()) => {
                    self.refresh_ontology_validation();
                    report.valid = self.ontology_error_messages_for(wiki).is_empty();
                }
                Err(_) => {
                    report.failed = Some("ontology".to_string());
                    report.valid = false;
                }
            }
        }

        // --- 9. the derived lexical leg, after the commit (WI-11/M-6) -------
        // A failure here is reported with `applied: true` naming the effect: the
        // graph already landed. The boot rebuild is the backstop.
        for document in &artifact.documents {
            let doc_tags = document.tags.join(" ");
            let pairs: Vec<(String, String)> = document
                .graph
                .nodes
                .iter()
                .map(|node| {
                    let value = node.value.clone().unwrap_or_default();
                    (
                        node.node_id.0.clone(),
                        format!("{value} {} {doc_tags}", document.title)
                            .trim()
                            .to_string(),
                    )
                })
                .collect();
            if self
                .engine
                .replace_lexical_doc(wiki, &document.document_id.0, &pairs)
                .is_err()
            {
                report.failed = Some("lexical".to_string());
                break;
            }
        }
        Ok(report)
    }

    /// **OW-15 — the wiki term, recomputed on the target, and the collision
    /// refusal.** The term is the `w` in every annotation label
    /// (`Ont_<entity>_<w>_<type>`) and every compiled constraint name, so two
    /// wikis on one term would share a label and one wiki's `exists`/`key` would
    /// judge a sibling's rows (OW-5). The check runs **before any write**, on this
    /// transaction's connection, and names both wikis and the shared term.
    fn refuse_wiki_term_collision_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
    ) -> SpikeResult<String> {
        let term = wiki_term(wiki).ok_or_else(|| {
            SpikeError::Store(StoreError::ValidationError(format!(
                "wiki {wiki:?} normalises to an empty ontology term"
            )))
        })?;
        let rows =
            self.engine
                .write(c, "MATCH (w:Wiki) RETURN w.wiki_id AS id", BTreeMap::new())?;
        for row in &rows.rows {
            let Some(other) = as_str(&row[0]) else {
                continue;
            };
            if other == wiki {
                continue;
            }
            if wiki_term(&other).as_deref() == Some(term.as_str()) {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "the wiki {other:?} already holds the normalised ontology term \
                     {term:?}; importing {wiki:?} would put two wikis on one term (the \
                     annotation label and the compiled constraint names carry it)"
                ))));
            }
        }
        Ok(term)
    }

    /// **OW-15 — restore the artifact's `ontology` block into the target wiki, in
    /// the import's one transaction.**
    ///
    /// Per declaration this is the **ordinary declaration semantics**, in the
    /// declaration path's own order, with the store's own rules for the parts that
    /// are derived:
    ///
    /// * the **grammar** and the **reserved-name** checks ran at decode (the
    ///   artifact is validated before anything is written, WI-12), together with
    ///   the in-artifact duplicate and the type-before-member rules;
    /// * the **content hash** is **recomputed** against the target's wiki
    ///   (`wiki_type_content_hash` &c.) — never taken from the artifact, which
    ///   carries provenance, not authority;
    /// * the **wiki term** is the target's, recomputed from the restored id, and it
    ///   is what the annotation label and the compiled constraint name are built
    ///   from (`wiki_constraint_name`), so a **custom constraint is actually
    ///   created** by the ordinary `CREATE CONSTRAINT` statement;
    /// * the **version log** is the artifact's, bounded at
    ///   [`crate::ontology::MAX_VERSION_ENTRIES`], with each entry's content hash
    ///   recomputed from the declaration it names (an entry that names nothing
    ///   restorable keeps the artifact's hash) and a constraint entry's derived
    ///   `name` recompiled against the target term;
    /// * the **declaration versions/`at`** are history and are **copied**, not
    ///   re-derived (the ledger of what happened on the source); only `version`,
    ///   the hashes and the compiled names are the target's;
    /// * the **`forked` provenance flag travels** (C-1/OW-15), so a restored wiki
    ///   keeps the provenance it had, and `definitions` is recomputed from the
    ///   restored declarations (never trusted from the block).
    ///
    /// `version` is the **block's**, written once after every declaration: taken
    /// verbatim, **never** recomputed from `versions` (an annotation write advances
    /// it and appends no entry — OW-S2b/AR2-11). The record is written once, with
    /// the four arrays and the log, so the wiki can never be read half-restored.
    fn import_ontology_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        block: &crate::relate::ImportOntology,
    ) -> SpikeResult<RestoredOntology> {
        let term = wiki_term(wiki).ok_or_else(|| {
            SpikeError::Store(StoreError::ValidationError(format!(
                "wiki {wiki:?} normalises to an empty ontology term"
            )))
        })?;

        let mut types: Vec<OntologyTypeDeclaration> = Vec::with_capacity(block.types.len());
        for declaration in &block.types {
            types.push(OntologyTypeDeclaration {
                entity: declaration.entity,
                name: declaration.name.clone(),
                content_hash: wiki_type_content_hash(wiki, declaration.entity, &declaration.name),
                version: declaration.version,
                at: declaration.at.clone(),
                deprecated: declaration.deprecated,
                wiki_id: wiki.to_string(),
                forked: declaration.forked,
                forked_at: declaration.forked_at.clone(),
            });
        }
        let mut properties: Vec<OntologyPropertyDeclaration> =
            Vec::with_capacity(block.properties.len());
        for declaration in &block.properties {
            let default =
                normalize_declared_default(declaration.value_type, declaration.default.clone())?;
            properties.push(OntologyPropertyDeclaration {
                entity: declaration.entity,
                type_name: declaration.type_name.clone(),
                name: declaration.name.clone(),
                value_type: declaration.value_type,
                required: declaration.required,
                content_hash: wiki_property_content_hash(
                    wiki,
                    declaration.entity,
                    &declaration.type_name,
                    &declaration.name,
                    declaration.value_type,
                    declaration.required,
                    default.as_ref(),
                ),
                default,
                version: declaration.version,
                at: declaration.at.clone(),
                wiki_id: wiki.to_string(),
                forked: declaration.forked,
                forked_at: declaration.forked_at.clone(),
            });
        }
        let mut constraints: Vec<OntologyConstraintDeclaration> =
            Vec::with_capacity(block.constraints.len());
        for declaration in &block.constraints {
            let name = wiki_constraint_name(
                &term,
                declaration.entity,
                &declaration.type_name,
                &declaration.property,
                declaration.kind,
            );
            constraints.push(OntologyConstraintDeclaration {
                entity: declaration.entity,
                type_name: declaration.type_name.clone(),
                property: declaration.property.clone(),
                kind: declaration.kind,
                name,
                content_hash: wiki_constraint_content_hash(
                    wiki,
                    declaration.entity,
                    &declaration.type_name,
                    &declaration.property,
                    declaration.kind,
                ),
                version: declaration.version,
                at: declaration.at.clone(),
                wiki_id: wiki.to_string(),
                forked: declaration.forked,
                forked_at: declaration.forked_at.clone(),
            });
            // **The native schema is actually created**, by the ordinary
            // declaration path's statement — never a hand-built DDL, and never
            // assumed. A relate policy refusal is the declaration surface's own
            // `409`/`400` (its transaction half rolls this one back).
            c.query(&wiki_compile_constraint_cypher(
                &term,
                declaration.entity,
                &declaration.type_name,
                &declaration.property,
                declaration.kind,
            ))
            .map_err(map_constraint_declaration_error)?;
        }

        // The declaration log: the artifact's entries, bounded, with the hash and
        // the derived constraint name recomputed against this wiki.
        let type_hash = |entity: OntologyEntity, name: &str| -> Option<&str> {
            types
                .iter()
                .find(|declaration| declaration.entity == entity && declaration.name == name)
                .map(|declaration| declaration.content_hash.as_str())
        };
        let property_hash = |entity: OntologyEntity, type_name: &str, name: &str| -> Option<&str> {
            properties
                .iter()
                .find(|declaration| {
                    declaration.entity == entity
                        && declaration.type_name == type_name
                        && declaration.name == name
                })
                .map(|declaration| declaration.content_hash.as_str())
        };
        let constraint_hash = |entity: OntologyEntity,
                               type_name: &str,
                               property: &str,
                               kind: OntologyConstraintKind|
         -> Option<&str> {
            constraints
                .iter()
                .find(|declaration| {
                    declaration.entity == entity
                        && declaration.type_name == type_name
                        && declaration.property == property
                        && declaration.kind == kind
                })
                .map(|declaration| declaration.content_hash.as_str())
        };
        let mut versions: Vec<OntologyVersionEntry> = Vec::with_capacity(block.versions.len());
        for entry in &block.versions {
            let kind = entry
                .kind
                .as_deref()
                .and_then(OntologyConstraintKind::from_wire);
            // A type entry names the type (`name == type`, both the `add` and the
            // `tombstone` op); a property entry names the property and carries the
            // owning type in `type`. The hash is the declaration's, recomputed —
            // and **only** the declaration's: an entry that names nothing restorable
            // (a tombstone for a type the block no longer carries, a property of an
            // absent type) keeps **the artifact's** hash as provenance rather than
            // borrowing some other declaration's (OW-S3b/M-3: a fallback would
            // fabricate a hash for a declaration the log names and the block does
            // not).
            let declared_type = entry.type_name.as_deref().unwrap_or(entry.name.as_str());
            let (name, content_hash) = match (entry.property.as_deref(), kind) {
                (Some(property), Some(kind)) => (
                    wiki_constraint_name(&term, entry.entity, declared_type, property, kind),
                    constraint_hash(entry.entity, declared_type, property, kind),
                ),
                _ if declared_type == entry.name.as_str() => {
                    (entry.name.clone(), type_hash(entry.entity, declared_type))
                }
                _ => (
                    entry.name.clone(),
                    property_hash(entry.entity, declared_type, entry.name.as_str()),
                ),
            };
            versions.push(OntologyVersionEntry {
                version: entry.version,
                op: entry.op.clone(),
                entity: entry.entity,
                name,
                type_name: entry.type_name.clone(),
                property: entry.property.clone(),
                kind: entry.kind.clone(),
                at: entry.at.clone(),
                content_hash: content_hash
                    .map(str::to_string)
                    .unwrap_or_else(|| entry.content_hash.clone()),
                wiki_id: wiki.to_string(),
            });
        }
        bound_log(&mut versions);

        let mut fields = BTreeMap::new();
        fields.insert("version".to_string(), Value::Int(block.version as i64));
        fields.insert("types".to_string(), json_text(&types)?);
        fields.insert("properties".to_string(), json_text(&properties)?);
        fields.insert("constraints".to_string(), json_text(&constraints)?);
        fields.insert("versions".to_string(), json_text(&versions)?);
        self.write_wiki_fields(c, wiki, fields)?;
        Ok(RestoredOntology {
            types,
            properties,
            constraints,
        })
    }

    /// **OW-15 — restore the artifact's `instance` items**, each as the ordinary
    /// instance write, against the declarations this transaction just wrote (the
    /// served cache does not hold them until the commit).
    ///
    /// The validation order is the one instance-write boundary's: the type is
    /// declared **in this wiki** (the block's, restored above); the identity exists
    /// in the graph this transaction wrote; every supplied property is declared for
    /// the type and type-checks; absent values default or fail when required; then
    /// the restored constraints are checked and the label-scoped row is merged.
    ///
    /// **No version bump**: the ordinary instance write advances the wiki's token
    /// by one (OW-14/AR2-11), but the restore's token is the artifact's and is
    /// already written by [`Self::import_ontology_on`]. The rows are the artifact's;
    /// the count is what the response's `dropped.instances` is derived from.
    ///
    /// The identity was proved to resolve **inside the artifact** at decode
    /// (OW-S2b/AR2-08's `refuse` arm); this is the store's own check that the row it
    /// just wrote is the one the annotation names — a relation edge the artifact
    /// carries can still have been pruned (I1b/M-4), and an annotation over a
    /// pruned edge would be an orphan.
    fn import_instances_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        restored: Option<&RestoredOntology>,
        instances: &[crate::relate::ImportInstance],
    ) -> SpikeResult<u64> {
        let mut restored_count = 0u64;
        for instance in instances {
            let Some(restored) = restored else {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "the `instance` item for the type {:?} has no restored declaration set",
                    instance.type_name
                ))));
            };
            if !restored.types.iter().any(|declaration| {
                declaration.entity == instance.entity && declaration.name == instance.type_name
            }) {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "the `instance` item names the {} type {:?}, which this wiki does not \
                     declare",
                    instance.entity.as_str(),
                    instance.type_name
                ))));
            }
            match &instance.identity {
                OntologyIdentity::Node {
                    document_id,
                    node_id,
                } => {
                    if !self.node_exists_on(
                        c,
                        &DocumentId(document_id.clone()),
                        &NodeId(node_id.clone()),
                    )? {
                        return Err(SpikeError::Store(StoreError::ValidationError(format!(
                            "the `instance` item annotates the node {document_id}/{node_id}, \
                             which the restored graph does not carry: the identity does not \
                             resolve (refuse, never re-point)"
                        ))));
                    }
                }
                OntologyIdentity::Relationship(edge) => {
                    if !self.edge_identity_exists_on(c, edge)? {
                        return Err(SpikeError::Store(StoreError::ValidationError(format!(
                            "the `instance` item annotates the edge {}, which the restored \
                             graph does not carry: the identity does not resolve (refuse, \
                             never re-point)",
                            edge.encode()
                        ))));
                    }
                }
            }
            let declarations: Vec<OntologyPropertyDeclaration> = restored
                .properties
                .iter()
                .filter(|declaration| {
                    declaration.entity == instance.entity
                        && declaration.type_name == instance.type_name
                })
                .cloned()
                .collect();
            let constraints: Vec<OntologyConstraintDeclaration> = restored
                .constraints
                .iter()
                .filter(|declaration| {
                    declaration.entity == instance.entity
                        && declaration.type_name == instance.type_name
                })
                .cloned()
                .collect();
            let (materialized, absent) = materialize_annotation_properties(
                &instance.type_name,
                &declarations,
                &instance.properties,
            )?;
            self.check_ontology_constraints_with(
                c,
                wiki,
                instance.entity,
                &instance.type_name,
                &instance.identity,
                &materialized,
                &constraints,
            )?;
            self.write_annotation_on(
                c,
                wiki,
                instance.entity,
                &instance.type_name,
                &instance.identity,
                &materialized,
                &absent,
            )?;
            restored_count += 1;
        }
        Ok(restored_count)
    }

    /// WI-5/WI-6/WI-11 phase 1 — write one restored document's `:Doc`, `:N` and
    /// `:Edge` rows on the caller's transaction. The document lands at **revision 0**
    /// with the artifact's `state`, `created_at`/`updated_at`, `tags` and `author`;
    /// every edge lands with `state = NULL` (phase 2 derives them). `write_binding`
    /// is WI-10's predicate result: only then are the `attests_*` fields written.
    fn import_document_rows_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        document: &Document,
        write_binding: bool,
    ) -> SpikeResult<()> {
        let doc_id = document.document_id.0.as_str();
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc_id.into()));
        p.insert("wiki".to_string(), Value::String(wiki.into()));
        p.insert(
            "title".to_string(),
            Value::String(document.title.as_str().into()),
        );
        p.insert(
            "state".to_string(),
            Value::String(doc_state_token(document.state).into()),
        );
        p.insert(
            "tags".to_string(),
            Value::List(
                document
                    .tags
                    .iter()
                    .map(|tag| Value::String(tag.as_str().into()))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        p.insert(
            "author".to_string(),
            Value::String(document.author.as_deref().unwrap_or("").into()),
        );
        p.insert(
            "created".to_string(),
            Value::String(document.created_at.as_str().into()),
        );
        p.insert(
            "updated".to_string(),
            Value::String(document.updated_at.as_str().into()),
        );
        self.engine.write(
            c,
            "CREATE (d:Doc {doc_id: $doc, wiki_id: $wiki, title: $title, revision: 0, \
                           state: $state, tags: $tags, author: $author, created_at: $created, \
                           updated_at: $updated})",
            p,
        )?;

        if write_binding {
            // WI-10 — the artifact's ten binding/audit fields, verbatim.
            let mut pb = BTreeMap::new();
            pb.insert("doc".to_string(), Value::String(doc_id.into()));
            let fields = [
                ("attests_wiki", &document.attests_wiki),
                ("attests_fact", &document.attests_fact),
                ("attests_caller", &document.attests_caller),
                (
                    "attests_authorship_source",
                    &document.attests_authorship_source,
                ),
                (
                    "attests_authorship_authority",
                    &document.attests_authorship_authority,
                ),
                (
                    "attests_replaced_document",
                    &document.attests_replaced_document,
                ),
                ("attests_replaced_node", &document.attests_replaced_node),
                ("attests_prior_source", &document.attests_prior_source),
                ("attests_prior_authority", &document.attests_prior_authority),
                ("attests_reason", &document.attests_reason),
            ];
            for (name, value) in fields {
                pb.insert(
                    name.to_string(),
                    match value {
                        Some(value) => Value::String(value.as_str().into()),
                        None => Value::Null,
                    },
                );
            }
            self.engine.write(
                c,
                "MATCH (d:Doc {doc_id: $doc}) \
                 SET d.attests_wiki = $attests_wiki, d.attests_fact = $attests_fact, \
                     d.attests_caller = $attests_caller, \
                     d.attests_authorship_source = $attests_authorship_source, \
                     d.attests_authorship_authority = $attests_authorship_authority, \
                     d.attests_replaced_document = $attests_replaced_document, \
                     d.attests_replaced_node = $attests_replaced_node, \
                     d.attests_prior_source = $attests_prior_source, \
                     d.attests_prior_authority = $attests_prior_authority, \
                     d.attests_reason = $attests_reason",
                pb,
            )?;
        }

        // Nodes — no embedding (N-WI-9: the vector leg is empty for a restored wiki).
        let node_rows: Vec<Value> = document
            .graph
            .nodes
            .iter()
            .enumerate()
            .map(|(ord, node)| {
                let mut m = BTreeMap::new();
                m.insert(
                    "key".to_string(),
                    Value::String(format!("{doc_id}/{}", node.node_id.0).into()),
                );
                m.insert(
                    "nid".to_string(),
                    Value::String(node.node_id.0.as_str().into()),
                );
                m.insert(
                    "kind".to_string(),
                    Value::String(node_kind_str(node.kind).into()),
                );
                m.insert(
                    "value".to_string(),
                    match &node.value {
                        Some(value) => Value::String(value.as_str().into()),
                        None => Value::Null,
                    },
                );
                m.insert(
                    "fk".to_string(),
                    match &node.fact_key {
                        Some(key) => Value::String(key.as_str().into()),
                        None => Value::Null,
                    },
                );
                let (td, tn) = match &node.target {
                    Some((target_doc, target_node)) => (
                        Value::String(target_doc.0.as_str().into()),
                        Value::String(target_node.0.as_str().into()),
                    ),
                    None => (Value::Null, Value::Null),
                };
                m.insert("td".to_string(), td);
                m.insert("tn".to_string(), tn);
                m.insert("ord".to_string(), Value::Int(ord as i64));
                Value::Map(m.into())
            })
            .collect();
        if !node_rows.is_empty() {
            let mut pn = BTreeMap::new();
            pn.insert("doc".to_string(), Value::String(doc_id.into()));
            pn.insert("wiki".to_string(), Value::String(wiki.into()));
            pn.insert("rows".to_string(), Value::List(node_rows.into()));
            self.engine.write(
                c,
                "UNWIND $rows AS r \
                 CREATE (n:N {key: r.key, wiki_id: $wiki, doc_id: $doc, node_id: r.nid, \
                              kind: r.kind, value: r.value, fact_key: r.fk, \
                              target_doc: r.td, target_node: r.tn, ord: r.ord})",
                pn,
            )?;
            let mut pk = BTreeMap::new();
            pk.insert("doc".to_string(), Value::String(doc_id.into()));
            pk.insert(
                "nodes".to_string(),
                Value::List(
                    document
                        .graph
                        .nodes
                        .iter()
                        .map(|node| Value::String(node.node_id.0.as_str().into()))
                        .collect::<Vec<_>>()
                        .into(),
                ),
            );
            self.engine.write(
                c,
                "UNWIND $nodes AS nid MERGE (k:Known {key: $doc + '\u{1f}' + nid}) \
                 SET k.doc_id = $doc, k.node_id = nid",
                pk,
            )?;
        }

        // Edges — `state = NULL` (phase 2 derives it over the completed wiki).
        // **I1b/M-4** — the same `relation_edge_is_pruned` rule as
        // `update_document_tx`: a `relation` edge whose same-document endpoint the
        // graph does not carry is skipped in **both** phases, never written.
        let edges: Vec<Value> = document
            .graph
            .edges
            .iter()
            .enumerate()
            .filter(|(_, edge)| {
                !relation_edge_is_pruned(edge, &document.document_id, &document.graph.nodes)
            })
            .map(|(ord, edge)| {
                let mut m = BTreeMap::new();
                m.insert("id".to_string(), Value::String(edge_id(edge).into()));
                m.insert(
                    "sd".to_string(),
                    Value::String(edge.source.0 .0.as_str().into()),
                );
                m.insert(
                    "sn".to_string(),
                    Value::String(edge.source.1 .0.as_str().into()),
                );
                m.insert(
                    "td".to_string(),
                    Value::String(edge.target.0 .0.as_str().into()),
                );
                m.insert(
                    "tn".to_string(),
                    Value::String(edge.target.1 .0.as_str().into()),
                );
                m.insert(
                    "kind".to_string(),
                    Value::String(edge_kind_str(edge.kind).into()),
                );
                m.insert("cross".to_string(), Value::Bool(edge.cross_wiki));
                m.insert(
                    "rt".to_string(),
                    match &edge.relation_type {
                        Some(relation) => Value::String(relation.as_str().into()),
                        None => Value::Null,
                    },
                );
                m.insert("ord".to_string(), Value::Int(ord as i64));
                m.insert(
                    "created".to_string(),
                    Value::String(document.created_at.as_str().into()),
                );
                Value::Map(m.into())
            })
            .collect();
        if !edges.is_empty() {
            let mut pe = BTreeMap::new();
            pe.insert("doc".to_string(), Value::String(doc_id.into()));
            pe.insert("wiki".to_string(), Value::String(wiki.into()));
            pe.insert("edges".to_string(), Value::List(edges.into()));
            self.engine.write(
                c,
                "UNWIND $edges AS e \
                 CREATE (:Edge {edge_id: e.id, doc_id: $doc, wiki_id: $wiki, \
                                src_doc: e.sd, src_node: e.sn, tgt_doc: e.td, tgt_node: e.tn, \
                                kind: e.kind, state: null, cross_wiki: e.cross, \
                                relation_type: e.rt, ord: e.ord, created_at: e.created})",
                pe,
            )?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // C1/C2 — the ordered batch executor + the post-state validator
    // ------------------------------------------------------------------

    /// **C1** — commit an ordered batch of existing mutations in **one** relate
    /// transaction, validating the **final** state once before the commit
    /// (C2). Every op reuses its single-write per-op checks; the two pre-state
    /// gates that refuse an otherwise-valid intermediate state (`DocumentInUse`
    /// from the delete/rewrite fact scan) are deferred, and the annotation
    /// cascade/prune still runs in the transaction.
    ///
    /// Locks are taken **once**, in the fixed order `change_lock →
    /// fact_home_lock → ontology_lock`, and never re-acquired (no nesting).
    /// Each op that records a `:Change` row today writes it in this same
    /// transaction with a contiguous sequence; the returned [`BatchOutcome`]
    /// carries that row's token (`0` for `assignOntologyInstance`, which records
    /// no row). Any per-op failure or post-state violation rolls the single
    /// transaction back and returns a [`BatchError`] naming the op (and the
    /// violated invariant, for C2); nothing is applied.
    ///
    /// Approvals are C4's (`approveFact`); the wire route, the op/size limits
    /// and the `dryRun` mode are C3's; `dryRun` is
    /// [`RelateStore::validate_batch`]. **M1 (C4b):** every presented
    /// `precondition` is compared against the fact's **pre-batch** `last_seq`,
    /// snapshotted once before the first op.
    pub fn apply_batch(&self, ops: &[BatchOp]) -> Result<Vec<BatchOutcome>, BatchError> {
        self.apply_batch_mode(ops, false)
    }

    /// **C3** — the `dryRun` half of the same executor: take the one fixed lock
    /// order, run every op and the C2 post-state pass **on the transaction**, then
    /// **roll back**. Nothing is committed: no `:Change` row, no document/fact
    /// mutation, no bookmark, no epoch/floor move and **no post-commit side
    /// effect** (the lexical sidecar and the community-staleness flag are
    /// skipped). The returned outcomes are the preview (a created document's id
    /// is the id the commit *would* have used; it does not exist afterwards) and
    /// their `token` fields are **zero** — a preview is never a chainable token
    /// (C4b/L7).
    ///
    /// A refusal is the same [`BatchError`] the committed path returns, with
    /// `applied == false` (there is no post-commit stage to fail here).
    pub fn validate_batch(&self, ops: &[BatchOp]) -> Result<Vec<BatchOutcome>, BatchError> {
        self.apply_batch_mode(ops, true)
    }

    /// The executor body shared by [`RelateStore::apply_batch`] (commit) and
    /// [`RelateStore::validate_batch`] (`dry_run`, rollback after validation).
    fn apply_batch_mode(
        &self,
        ops: &[BatchOp],
        dry_run: bool,
    ) -> Result<Vec<BatchOutcome>, BatchError> {
        if ops.is_empty() {
            return Ok(Vec::new());
        }
        // The one fixed lock order. Nothing inside the loop re-acquires any of
        // these (the tx variants take no locks).
        let _change_guard = self.change_lock.lock().unwrap();
        let _home_guard = self.lock_fact_home();
        let _ontology_guard = match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };

        let mut next_seq = self.change_epoch.load(std::sync::atomic::Ordering::Acquire);
        let mut c = self
            .engine
            .connection()
            .map_err(|error| BatchError::op(0, error))?;
        if let Err(error) = c.begin() {
            return Err(BatchError::op(0, SpikeError::Relate(error)));
        }

        // **M1 (C4b)** — snapshot every touched fact's `last_seq` **once**, at
        // the pre-batch state, before the first op. A precondition is a
        // statement about the state the caller saw, not about an intermediate
        // row this same batch wrote. A fact created earlier in this batch has no
        // pre-batch entry (and no row): a precondition naming it is a conflict.
        let mut pre_batch_fact_seq: HashMap<(String, String), Option<u64>> = HashMap::new();
        for (index, op) in ops.iter().enumerate() {
            let (wiki_id, fact_key) = match op {
                BatchOp::UpdateFact {
                    wiki_id, fact_key, ..
                }
                | BatchOp::DeleteFact {
                    wiki_id, fact_key, ..
                } => (wiki_id, fact_key),
                _ => continue,
            };
            let key = (wiki_id.0.clone(), fact_key.clone());
            if pre_batch_fact_seq.contains_key(&key) {
                continue;
            }
            match self.fact_last_seq_on(&mut c, wiki_id, fact_key) {
                Ok(seq) => {
                    pre_batch_fact_seq.insert(key, seq);
                }
                Err(error) => {
                    let _ = c.rollback();
                    return Err(BatchError::op(index, error));
                }
            }
        }

        let mut outcomes: Vec<BatchOutcome> = Vec::with_capacity(ops.len());
        let mut effects: Vec<BatchPostEffect> = Vec::new();
        let mut provenance = BatchProvenance::default();
        let mut touched_ontology = false;
        let mut last_req: Option<ChangeReq> = None;

        for (index, op) in ops.iter().enumerate() {
            provenance.last = index;
            let step = self.apply_batch_op(
                &mut c,
                op,
                index,
                &mut next_seq,
                &mut provenance,
                &pre_batch_fact_seq,
                &mut effects,
                &mut touched_ontology,
            );
            match step {
                Ok((result, change)) => {
                    let token = change.as_ref().map(|r| r.predicted).unwrap_or(0);
                    if change.is_some() {
                        last_req = change;
                    }
                    outcomes.push(BatchOutcome { result, token });
                }
                Err(error) => {
                    let _ = c.rollback();
                    return Err(BatchError::op(index, error));
                }
            }
        }

        // C2 — one validation pass on the transaction's final state.
        let violations = match self.validate_batch_state_on(&mut c, &provenance) {
            Ok(violations) => violations,
            Err(error) => {
                let _ = c.rollback();
                return Err(BatchError::post_state(
                    provenance.last,
                    "validation_scan",
                    format!("the batch post-state validation could not run: {error}"),
                ));
            }
        };
        if let Some(violation) = violations.into_iter().next() {
            let _ = c.rollback();
            return Err(BatchError::post_state(
                violation.op,
                violation.invariant,
                violation.detail,
            ));
        }

        // C3 — `dryRun`: the transaction now holds the batch's whole effect and
        // has passed the post-state pass; roll it back and return the preview.
        // The one commit, the retention trim, the bookmark/epoch/floor moves and
        // every post-commit side effect below are skipped.
        if dry_run {
            let _ = c.rollback();
            // **C4b (L7)** — a preview is not a token: nothing committed, so
            // every outcome's token is `0` (the wire's `dryRun` body carries no
            // `commitTokens`/`cursor` at all).
            let mut preview = outcomes;
            for outcome in &mut preview {
                outcome.token = 0;
            }
            return Ok(preview);
        }

        // The retention trim runs once, in the same transaction, after the last
        // row is numbered (so the prediction cannot be moved out from under it).
        let cut = match last_req.as_ref() {
            Some(req) => match self.trim_changes_on(&mut c, req.predicted) {
                Ok(cut) => cut,
                Err(error) => {
                    let _ = c.rollback();
                    return Err(BatchError::op(provenance.last, error));
                }
            },
            None => None,
        };
        let bookmark = match self.commit(&mut c) {
            Ok(bookmark) => bookmark,
            Err(error) => return Err(BatchError::op(provenance.last, error)),
        };
        self.engine.record_bookmark(bookmark);
        if let Some(cut) = cut {
            self.change_floor
                .store(cut, std::sync::atomic::Ordering::Release);
        }
        if let Some(req) = last_req.as_ref() {
            self.change_epoch
                .store(req.predicted, std::sync::atomic::Ordering::Release);
        }
        if touched_ontology {
            // The batch's ontology ops wrote their version bumps inside the
            // transaction (OW-14/T-OW-49); refresh the served token from the
            // committed records. A failure here is post-commit (`applied: true`).
            if let Err(error) = self.refresh_ontology_wiki_versions() {
                return Err(BatchError {
                    failed_op: provenance.last,
                    invariant: None,
                    applied: true,
                    error,
                });
            }
            self.mark_ontology_dirty();
        }

        // Derived/annotation side effects, in op order, after the one commit.
        // A failure here is reported with `applied == true`: the graph
        // transaction already landed. **M4 (C4b):** the refusal names the
        // **emitting op**, never this loop's flattened effect index (one op can
        // contribute several effects).
        let mut lexical_calls = 0usize;
        for effect in effects {
            let failed_op = effect.op();
            let result = match effect {
                BatchPostEffect::Lexical {
                    wiki, doc, pairs, ..
                } => {
                    lexical_calls += 1;
                    let fail_at = self
                        .lexical_fail_at
                        .load(std::sync::atomic::Ordering::Acquire);
                    if fail_at != 0 && fail_at == lexical_calls {
                        self.lexical_fail_at
                            .store(0, std::sync::atomic::Ordering::Release);
                        Err(SpikeError::Store(StoreError::ValidationError(
                            "forced lexical side-effect failure".into(),
                        )))
                    } else {
                        self.engine.replace_lexical_doc(&wiki, &doc, &pairs)
                    }
                }
                BatchPostEffect::LexicalClear { doc, .. } => {
                    self.engine.replace_lexical_doc("", &doc, &[])
                }
                BatchPostEffect::Communities { locs, .. } => self.mark_communities_stale(&locs),
            };
            if let Err(error) = result {
                return Err(BatchError {
                    failed_op,
                    invariant: None,
                    applied: true,
                    error,
                });
            }
        }
        Ok(outcomes)
    }

    /// **C1** — execute one op on the batch's shared transaction. The change
    /// request it returns is the row it wrote (if any); the caller collects its
    /// token.
    #[allow(clippy::too_many_arguments)]
    fn apply_batch_op(
        &self,
        c: &mut relate::Connection,
        op: &BatchOp,
        index: usize,
        next_seq: &mut u64,
        provenance: &mut BatchProvenance,
        pre_batch_fact_seq: &HashMap<(String, String), Option<u64>>,
        effects: &mut Vec<BatchPostEffect>,
        touched_ontology: &mut bool,
    ) -> SpikeResult<(BatchResult, Option<ChangeReq>)> {
        let mut next_req = |kind: &str, spec: ChangeSpec| {
            *next_seq += 1;
            let mut spec = spec;
            spec.kind = kind.to_string();
            self.change_req_at(spec, *next_seq)
        };
        match op {
            BatchOp::CreateDocument {
                wiki_id,
                title,
                tags,
                author,
            } => {
                let req = next_req(
                    "create_document",
                    ChangeSpec {
                        kind: String::new(),
                        wiki_id: Some(wiki_id.0.clone()),
                        node_ids: Vec::new(),
                        edge_ids: Vec::new(),
                    },
                );
                let (doc, _) = self.create_document_tx(
                    c,
                    wiki_id,
                    title,
                    tags,
                    author.as_deref(),
                    Some(req.clone()),
                )?;
                provenance.doc.insert(doc.document_id.0.clone(), index);
                Ok((BatchResult::Document(doc), Some(req)))
            }
            BatchOp::UpdateDocument {
                document_id,
                graph,
                vectors,
                base_revision,
                title,
                tags,
            } => {
                let req = next_req(
                    "update_document",
                    ChangeSpec {
                        kind: String::new(),
                        wiki_id: None,
                        node_ids: graph.nodes.iter().map(|n| n.node_id.0.clone()).collect(),
                        edge_ids: graph
                            .edges
                            .iter()
                            .map(|edge| crate::EdgeIdRef::of(edge).encode())
                            .collect(),
                    },
                );
                let (doc, _) = self.update_document_tx(
                    c,
                    document_id,
                    graph,
                    vectors,
                    *base_revision,
                    title.as_deref(),
                    tags.as_deref(),
                    Some(req.clone()),
                    true,
                    true,
                )?;
                let doc_tags = doc.tags.join(" ");
                let pairs = doc
                    .graph
                    .nodes
                    .iter()
                    .map(|node| {
                        let value = node.value.clone().unwrap_or_default();
                        (
                            node.node_id.0.clone(),
                            format!("{value} {} {doc_tags}", doc.title)
                                .trim()
                                .to_string(),
                        )
                    })
                    .collect();
                effects.push(BatchPostEffect::Lexical {
                    op: index,
                    wiki: doc.wiki_id.0.clone(),
                    doc: doc.document_id.0.clone(),
                    pairs,
                });
                effects.push(BatchPostEffect::Communities {
                    op: index,
                    locs: doc
                        .graph
                        .nodes
                        .iter()
                        .map(|node| loc_key(&doc.document_id, &node.node_id))
                        .collect(),
                });
                provenance.doc.insert(doc.document_id.0.clone(), index);
                *touched_ontology = true;
                Ok((BatchResult::Document(doc), Some(req)))
            }
            BatchOp::DeleteDocument { document_id } => {
                let req = next_req(
                    "delete_document",
                    ChangeSpec {
                        kind: String::new(),
                        wiki_id: None,
                        node_ids: Vec::new(),
                        edge_ids: Vec::new(),
                    },
                );
                self.delete_document_tx(c, document_id, true, Some(req.clone()))?;
                effects.push(BatchPostEffect::LexicalClear {
                    op: index,
                    doc: document_id.0.clone(),
                });
                provenance.doc.insert(document_id.0.clone(), index);
                *touched_ontology = true;
                Ok((BatchResult::DocumentDeleted(document_id.clone()), Some(req)))
            }
            BatchOp::CreateFact {
                wiki_id,
                document_id,
                node_id,
                fact_key,
                value,
                citations,
                authorship,
            } => {
                let req = next_req(
                    "create_fact",
                    ChangeSpec {
                        kind: String::new(),
                        wiki_id: Some(wiki_id.0.clone()),
                        node_ids: Vec::new(),
                        edge_ids: Vec::new(),
                    },
                );
                let (fact, _) = self.create_fact_tx(
                    c,
                    wiki_id,
                    document_id,
                    node_id.as_ref(),
                    fact_key,
                    value,
                    citations,
                    authorship,
                    Some(req.clone()),
                )?;
                provenance
                    .fact
                    .insert((wiki_id.0.clone(), fact_key.clone()), index);
                Ok((BatchResult::Fact(fact), Some(req)))
            }
            BatchOp::UpdateFact {
                wiki_id,
                fact_key,
                request,
                authorship,
                precondition,
            } => {
                let req = next_req(
                    "update_fact",
                    ChangeSpec {
                        kind: String::new(),
                        wiki_id: Some(wiki_id.0.clone()),
                        node_ids: Vec::new(),
                        edge_ids: Vec::new(),
                    },
                );
                let snapshot = pre_batch_fact_seq
                    .get(&(wiki_id.0.clone(), fact_key.clone()))
                    .copied();
                let (fact, _) = self.update_fact_tx(
                    c,
                    wiki_id,
                    fact_key,
                    request,
                    authorship,
                    Some(req.clone()),
                    *precondition,
                    snapshot,
                )?;
                provenance
                    .fact
                    .insert((wiki_id.0.clone(), fact_key.clone()), index);
                Ok((BatchResult::Fact(fact), Some(req)))
            }
            BatchOp::DeleteFact {
                wiki_id,
                fact_key,
                precondition,
            } => {
                let req = next_req(
                    "delete_fact",
                    ChangeSpec {
                        kind: String::new(),
                        wiki_id: Some(wiki_id.0.clone()),
                        node_ids: Vec::new(),
                        edge_ids: Vec::new(),
                    },
                );
                let snapshot = pre_batch_fact_seq
                    .get(&(wiki_id.0.clone(), fact_key.clone()))
                    .copied();
                let (fact, _) = self.delete_fact_tx(
                    c,
                    wiki_id,
                    fact_key,
                    Some(req.clone()),
                    *precondition,
                    snapshot,
                )?;
                provenance
                    .fact
                    .insert((wiki_id.0.clone(), fact_key.clone()), index);
                Ok((BatchResult::FactDeleted(fact), Some(req)))
            }
            BatchOp::AssignOntologyInstance {
                entity,
                type_name,
                identity,
                supplied,
            } => {
                // **OW-6/OW-9** — the batch's instance write derives the wiki
                // from the document exactly as the single write does.
                let document_id = match identity {
                    OntologyIdentity::Node { document_id, .. } => DocumentId(document_id.clone()),
                    OntologyIdentity::Relationship(edge) => {
                        DocumentId(edge.source_document_id.0.clone())
                    }
                };
                let wiki = self.doc_wiki_on(c, &document_id)?.ok_or_else(|| {
                    SpikeError::Store(StoreError::ValidationError(format!(
                        "ontology instance document {} does not exist or carries no wiki",
                        document_id.0
                    )))
                })?;
                let instance = self.assign_ontology_instance_tx(
                    c, &wiki, *entity, type_name, identity, supplied,
                )?;
                let key = match identity {
                    OntologyIdentity::Node {
                        document_id,
                        node_id,
                    } => format!("{document_id}/{node_id}"),
                    OntologyIdentity::Relationship(edge) => edge.encode(),
                };
                provenance.annotation.insert(key, index);
                *touched_ontology = true;
                // The single write's token is relate's bookmark, not a journal
                // entry; the batch reports `0` until C3 fixes the wire model.
                Ok((BatchResult::OntologyInstance(instance), None))
            }
            BatchOp::ApproveFact {
                wiki_id,
                fact_key,
                reason,
                caller,
                authorship,
                replaces,
            } => {
                // §12.1's two rows, in order: the attestation's
                // `create_document` row, then the fact's `update_fact` row. The
                // op's token is the **fact row's** seq (the row a chained
                // precondition uses); the attestation's row keeps its own.
                let create_req = next_req(
                    "create_document",
                    ChangeSpec {
                        kind: String::new(),
                        wiki_id: Some(wiki_id.0.clone()),
                        node_ids: Vec::new(),
                        edge_ids: Vec::new(),
                    },
                );
                let update_req = next_req(
                    "update_fact",
                    ChangeSpec {
                        kind: String::new(),
                        wiki_id: Some(wiki_id.0.clone()),
                        node_ids: Vec::new(),
                        edge_ids: Vec::new(),
                    },
                );
                let (fact, attestation) = self.approve_fact_tx(
                    c,
                    wiki_id,
                    fact_key,
                    reason,
                    caller,
                    authorship,
                    replaces,
                    Some(create_req.clone()),
                    Some(update_req.clone()),
                )?;
                // The attestation document's derived/annotation side effects,
                // in op order with the rest (a document write's own pair). The
                // indexed text is the node value + the document's title + its
                // tags — exactly the shape `rebuild_lexical` indexes.
                let tags = [ATTESTATION_TAG, ATTESTATION_ASSERTION_TAG].join(" ");
                let pairs = vec![(
                    attestation.node_id.0.clone(),
                    format!(
                        "{reason} {title} {tags}",
                        title = attestation_title(fact_key, reason),
                    )
                    .trim()
                    .to_string(),
                )];
                effects.push(BatchPostEffect::Lexical {
                    op: index,
                    wiki: wiki_id.0.clone(),
                    doc: attestation.document_id.0.clone(),
                    pairs,
                });
                effects.push(BatchPostEffect::Communities {
                    op: index,
                    locs: vec![loc_key(&attestation.document_id, &attestation.node_id)],
                });
                provenance
                    .fact
                    .insert((wiki_id.0.clone(), fact_key.clone()), index);
                provenance
                    .doc
                    .insert(attestation.document_id.0.clone(), index);
                *touched_ontology = true;
                Ok((
                    BatchResult::FactApproved { fact, attestation },
                    Some(update_req),
                ))
            }
        }
    }

    /// **C2** — validate the transaction's final state. The invariants:
    ///
    /// 1. every fact's home document exists and belongs to the fact's wiki;
    /// 2. every fact's home is a live node — or the derived `fact-<key>`
    ///    synthetic location the create path has always allowed;
    /// 3. every citation resolves to a live `:N` row (the L9 predicate, the
    ///    same one `createFact`/`updateFact` use);
    /// 4. every annotation identity still exists (§6.4's identity predicate,
    ///    reused with the batch transaction so its own writes are visible).
    ///
    /// Native constraints and the reserved sets are enforced by relate during
    /// apply (the batch has no declaration/migration ops in v1). Reference
    /// states are intentionally **not** blocking: a `link` may be `Broken` and
    /// an `embed` `Stale`; the consistency report names them (spec §3.3).
    fn validate_batch_state_on(
        &self,
        c: &mut relate::Connection,
        provenance: &BatchProvenance,
    ) -> SpikeResult<Vec<BatchViolation>> {
        let mut violations = Vec::new();
        let facts = self.engine.write(
            c,
            "MATCH (f:Fact) RETURN f.wiki_id AS wiki, f.fact_key AS key, \
                    f.document_id AS doc, f.node_id AS node, f.citations AS cites",
            BTreeMap::new(),
        )?;
        for row in &facts.rows {
            let wiki = as_str(&row[0]).unwrap_or_default();
            let key = as_str(&row[1]).unwrap_or_default();
            let document_id = DocumentId(as_str(&row[2]).unwrap_or_default());
            let node_id = NodeId(as_str(&row[3]).unwrap_or_default());
            let fact_op = provenance.fact.get(&(wiki.clone(), key.clone())).copied();
            let op = fact_op
                .or_else(|| provenance.doc.get(&document_id.0).copied())
                .unwrap_or(provenance.last);

            match self.doc_wiki_on(c, &document_id)? {
                None => {
                    violations.push(BatchViolation {
                        op,
                        invariant: "fact_home_document",
                        detail: format!(
                            "fact {wiki}/{key} is homed in document {} which does not exist",
                            document_id.0
                        ),
                    });
                    continue;
                }
                Some(home_wiki) if home_wiki != wiki => {
                    violations.push(BatchViolation {
                        op,
                        invariant: "fact_home_wiki",
                        detail: format!(
                            "fact {wiki}/{key} is homed in document {} of wiki {home_wiki}",
                            document_id.0
                        ),
                    });
                    continue;
                }
                Some(_) => {}
            }
            // A presented home must still resolve; the derived `fact-<key>`
            // location is the one synthetic home the create path allows.
            if node_id.0 != format!("fact-{key}")
                && !self.node_exists_on(c, &document_id, &node_id)?
            {
                violations.push(BatchViolation {
                    op,
                    invariant: "fact_home_node",
                    detail: format!(
                        "fact {wiki}/{key} is homed at {}/{} which does not exist",
                        document_id.0, node_id.0
                    ),
                });
                continue;
            }
            let citations = citations_from_value(&row[4]);
            if let Some((cited_doc, cited_node)) =
                self.first_unresolved_citation_on(c, &citations)?
            {
                let op = fact_op
                    .or_else(|| provenance.doc.get(&cited_doc.0).copied())
                    .unwrap_or(op);
                violations.push(BatchViolation {
                    op,
                    invariant: "citation_resolves",
                    detail: format!(
                        "fact {wiki}/{key} cites {}/{} which does not resolve",
                        cited_doc.0, cited_node.0
                    ),
                });
            }
        }

        // The §6.4 scan is the one annotation-identity implementation (it also
        // reports undeclared columns/required values, so the final state is
        // fully valid). Run on the open transaction, not a fresh connection.
        for detail in self
            .collect_ontology_validation_errors_on(c)?
            .into_values()
            .flatten()
        {
            let op = provenance.attribute(&detail);
            violations.push(BatchViolation {
                op,
                invariant: "annotation_identity",
                detail,
            });
        }
        Ok(violations)
    }

    /// **ER-02 W4 — decision 2 (mark broken).** Flip every committed edge that
    /// targets the retired fact's home node inside the caller's open transaction:
    /// a `Link`/`Crosslink` becomes `Broken`, an `Embed` becomes `Stale` (the
    /// archive propagation's own split, `propagate_target_archive_on`), and each
    /// source document's revision bumps. The edge is **kept** — the consistency
    /// report names it instead of the store silently dropping the reference.
    fn mark_fact_references_broken_on(
        &self,
        c: &mut relate::Connection,
        fact_doc: &DocumentId,
        fact_node: &NodeId,
    ) -> SpikeResult<()> {
        let mut p = BTreeMap::new();
        p.insert("td".to_string(), Value::String(fact_doc.0.as_str().into()));
        p.insert("tn".to_string(), Value::String(fact_node.0.as_str().into()));
        let rows = self.engine.write(
            c,
            "MATCH (e:Edge {tgt_doc: $td, tgt_node: $tn}) \
             WHERE e.kind IN ['Link', 'Embed', 'Crosslink'] \
             RETURN e.doc_id AS src_doc, e.src_node AS sn, e.tgt_node AS tn, e.kind AS kind",
            p,
        )?;
        let mut docs: Vec<String> = Vec::new();
        for row in &rows.rows {
            let src_doc = as_str(&row[0]).unwrap_or_default();
            let sn = as_str(&row[1]).unwrap_or_default();
            let tn = as_str(&row[2]).unwrap_or_default();
            let kind = as_str(&row[3]).unwrap_or_default();
            let new_state = if kind == "Embed" { "Stale" } else { "Broken" };
            let mut pe = BTreeMap::new();
            pe.insert("doc".to_string(), Value::String(src_doc.as_str().into()));
            pe.insert("sn".to_string(), Value::String(sn.as_str().into()));
            pe.insert("tn".to_string(), Value::String(tn.as_str().into()));
            pe.insert("kind".to_string(), Value::String(kind.as_str().into()));
            pe.insert("state".to_string(), Value::String(new_state.into()));
            self.engine.write(
                c,
                "MATCH (e:Edge {doc_id: $doc, src_node: $sn, tgt_node: $tn, kind: $kind}) \
                 SET e.state = $state",
                pe,
            )?;
            if !docs.contains(&src_doc) {
                docs.push(src_doc);
            }
        }
        for doc in docs {
            let mut pd = BTreeMap::new();
            pd.insert("doc".to_string(), Value::String(doc.as_str().into()));
            pd.insert("now".to_string(), Value::String(now().as_str().into()));
            self.engine.write(
                c,
                "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now",
                pd,
            )?;
        }
        Ok(())
    }

    /// The **M4** on-transaction form: the caller's open transaction is the
    /// propagation's transaction too, so a propagation fault rolls the mutation
    /// back instead of refusing a committed write after the fact.
    fn propagate_fact_staleness_on(
        &self,
        c: &mut relate::Connection,
        fact_doc: &DocumentId,
        fact_node: &NodeId,
    ) -> SpikeResult<()> {
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(fact_doc.0.as_str().into()));
        p.insert(
            "node".to_string(),
            Value::String(fact_node.0.as_str().into()),
        );
        let r = self.engine.write(
            c,
            "MATCH (e:Edge {tgt_doc: $doc, tgt_node: $node}) \
             WHERE e.kind IN ['Embed', 'Crosslink'] \
             RETURN e.doc_id AS doc, e.src_node AS src, e.kind AS kind ORDER BY doc, src",
            p,
        )?;
        let mut docs: Vec<String> = Vec::new();
        for row in &r.rows {
            let doc = as_str(&row[0]).unwrap_or_default();
            let src = as_str(&row[1]).unwrap_or_default();
            let kind = as_str(&row[2]).unwrap_or_default();
            let snapshot = self.node_value_opt_on(c, &doc, &src)?;
            let is_snapshot = kind == "Embed" || snapshot.is_some();
            if !is_snapshot {
                continue;
            }
            let mut pe = BTreeMap::new();
            pe.insert("doc".to_string(), Value::String(doc.as_str().into()));
            pe.insert("src".to_string(), Value::String(src.as_str().into()));
            pe.insert("td".to_string(), Value::String(fact_doc.0.as_str().into()));
            pe.insert("tn".to_string(), Value::String(fact_node.0.as_str().into()));
            self.engine.write(
                c,
                "MATCH (e:Edge {doc_id: $doc, src_node: $src, tgt_doc: $td, tgt_node: $tn}) \
                 SET e.state = 'Stale'",
                pe,
            )?;
            if !docs.contains(&doc) {
                docs.push(doc);
            }
        }
        for doc in docs {
            let mut pd = BTreeMap::new();
            pd.insert("doc".to_string(), Value::String(doc.as_str().into()));
            pd.insert("now".to_string(), Value::String(now().as_str().into()));
            self.engine.write(
                c,
                "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now",
                pd,
            )?;
        }
        Ok(())
    }

    /// U13b / R-1 + R-2 — **the usability law** at this store's configured
    /// width (`RelateEngine::dim`). A provider-produced vector enters the graph
    /// or the ANN only if its length equals the width and every coordinate is
    /// finite with a non-zero norm; anything else is a named `StoreError` — never
    /// a silent empty `Ok`, never a panic. **D-41:** a length mismatch is
    /// `EmbeddingDimensionMismatch { stored, provider }` (both widths named);
    /// non-finite/zero-norm stays `EmbeddingUnavailable` (the unusable class).
    /// This is the one predicate every boundary calls (`set_node_embedding`, the
    /// served CRUD embed loop, `embed_query`, and the façade's `vector_search`),
    /// so the rule cannot drift per site.
    pub fn ensure_usable_embedding(&self, vector: &[f32]) -> SpikeResult<()> {
        match check_provider_vector(vector, self.engine.dim()) {
            Ok(()) => Ok(()),
            Err(e) => {
                // D-41: a width mismatch is the store/provider incompatibility
                // cause — never the reachability latch (the provider answered).
                if matches!(e, StoreError::EmbeddingDimensionMismatch { .. }) {
                    self.set_status_incompatible(true);
                }
                Err(SpikeError::Store(e))
            }
        }
    }

    /// Set one node's embedding (the phase-4 facade's `swap_snapshot` path).
    pub fn set_node_embedding(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
        vector: &[f32],
    ) -> SpikeResult<()> {
        // U13b / R-1 + R-2: the width/finite/non-zero law runs **before** any
        // write, so a provider-produced vector that fails it names the outcome
        // (`EmbeddingDimensionMismatch` for a width, `EmbeddingUnavailable` for
        // R-2) instead of being stored verbatim or reaching relate's coercion as
        // an anonymous 502.
        self.ensure_usable_embedding(vector)?;
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        p.insert("node".to_string(), Value::String(node_id.0.as_str().into()));
        p.insert(
            "vec".to_string(),
            Value::List(
                vector
                    .iter()
                    .map(|f| Value::Float(*f as f64))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        // §4.5.3a.2/U12: the `binary` field is derived from the full vector at
        // write time and stored beside it (one string property, `dim:hex`), so
        // the coarse pass never has to rebuild it from the vector at query time.
        p.insert(
            "sig".to_string(),
            Value::String(crate::relate::binary_signature(vector).as_str().into()),
        );
        self.engine.write(
            &mut c,
            &format!(
                "MATCH (n:N {{doc_id: $doc, node_id: $node}}) \
                 SET n.embedding = vector($vec, {}, FLOAT32), n.binary_sig = $sig",
                self.engine.dim()
            ),
            p,
        )?;
        Ok(())
    }

    /// §4.5.3a.2 — read one node's derived `binary` field (the `dim:hex` sign
    /// code). `None` when the node carries no signature (a legacy row or a node
    /// without an embedding).
    pub fn binary_signature_of(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> SpikeResult<Option<String>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        p.insert("node".to_string(), Value::String(node_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (n:N {doc_id: $doc, node_id: $node}) RETURN n.binary_sig AS sig",
            p,
        )?;
        Ok(r.rows.first().and_then(|row| as_str(&row[0])))
    }

    /// §4.5.3a.2 — drop one node's derived `binary` field. The field is a
    /// rebuildable index, so this is the maintenance seam for a stale/legacy
    /// row; [`Self::rebuild_binary_signatures`] restores it from the full vector.
    pub fn clear_binary_signature(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> SpikeResult<()> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        p.insert("node".to_string(), Value::String(node_id.0.as_str().into()));
        self.engine.write(
            &mut c,
            "MATCH (n:N {doc_id: $doc, node_id: $node}) SET n.binary_sig = null",
            p,
        )?;
        Ok(())
    }

    /// §4.5.3a.2 — rebuild the derived `binary` field for every node that has a
    /// full embedding, from that embedding. Returns the number of signatures
    /// written. The binary field is never a second source of truth: this pure
    /// projection is always sufficient to restore it.
    pub fn rebuild_binary_signatures(&self) -> SpikeResult<u64> {
        let mut c = self.engine.connection()?;
        let r = self.engine.write(
            &mut c,
            "MATCH (n:N) RETURN n.doc_id AS doc, n.node_id AS node, n.embedding AS vec",
            BTreeMap::new(),
        )?;
        let mut rows: Vec<Value> = Vec::new();
        for row in &r.rows {
            let (Some(doc), Some(node)) = (as_str(&row[0]), as_str(&row[1])) else {
                continue;
            };
            let Some(vector) = crate::relate::vector_coords(&row[2]) else {
                continue;
            };
            let mut m = BTreeMap::new();
            m.insert("doc".to_string(), Value::String(doc.as_str().into()));
            m.insert("node".to_string(), Value::String(node.as_str().into()));
            m.insert(
                "sig".to_string(),
                Value::String(crate::relate::binary_signature(&vector).as_str().into()),
            );
            rows.push(Value::Map(m.into()));
        }
        if rows.is_empty() {
            return Ok(0);
        }
        let mut p = BTreeMap::new();
        p.insert("rows".to_string(), Value::List(rows.clone().into()));
        self.engine.write(
            &mut c,
            "UNWIND $rows AS r MATCH (n:N {doc_id: r.doc, node_id: r.node}) \
             SET n.binary_sig = r.sig",
            p,
        )?;
        Ok(rows.len() as u64)
    }

    /// §4.4.3 re-sync: point the reference node's snapshot at its target's
    /// canonical value, flip the embed fresh, and bump the document. The body is
    /// one transaction with a bounded retry on relate's write-write conflict, so
    /// concurrent re-syncs of the same embed all succeed.
    pub fn re_sync_embed(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> SpikeResult<Document> {
        for _ in 0..16 {
            match self.try_re_sync_embed(document_id, node_id) {
                Ok(doc) => return Ok(doc),
                Err(SpikeError::Relate(relate::Error::Conflict)) => continue,
                Err(e) => return Err(e),
            }
        }
        Err(SpikeError::Store(StoreError::ConflictError))
    }

    fn try_re_sync_embed(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> SpikeResult<Document> {
        let mut c = self.engine.connection()?;
        {
            let mut p = BTreeMap::new();
            p.insert(
                "doc".to_string(),
                Value::String(document_id.0.as_str().into()),
            );
            let exists =
                self.engine
                    .write(&mut c, "MATCH (d:Doc {doc_id: $doc}) RETURN 1 AS ok", p)?;
            if exists.rows.is_empty() {
                return Err(SpikeError::Store(StoreError::DocumentNotFound));
            }
        }
        c.begin()?;
        let outcome = (|| -> SpikeResult<()> {
            let mut p = BTreeMap::new();
            p.insert(
                "doc".to_string(),
                Value::String(document_id.0.as_str().into()),
            );
            p.insert("node".to_string(), Value::String(node_id.0.as_str().into()));
            let edge = self.engine.write(
                &mut c,
                "MATCH (e:Edge {doc_id: $doc, src_node: $node}) \
                 WHERE e.kind IN ['Embed', 'Crosslink'] \
                 RETURN e.tgt_doc AS td, e.tgt_node AS tn ORDER BY e.ord LIMIT 1",
                p.clone(),
            )?;
            let row = edge
                .rows
                .first()
                .ok_or(SpikeError::Store(StoreError::ValidationError(
                    "reference node has no embed edge".into(),
                )))?;
            let td = as_str(&row[0]).unwrap_or_default();
            let tn = as_str(&row[1]).unwrap_or_default();
            let canonical = self.target_canonical(&td, &tn)?.ok_or(SpikeError::Store(
                StoreError::ValidationError("embed target has no canonical value".into()),
            ))?;
            let mut pv = BTreeMap::new();
            pv.insert(
                "doc".to_string(),
                Value::String(document_id.0.as_str().into()),
            );
            pv.insert("node".to_string(), Value::String(node_id.0.as_str().into()));
            pv.insert(
                "value".to_string(),
                Value::String(canonical.as_str().into()),
            );
            self.engine.write(
                &mut c,
                "MATCH (n:N {doc_id: $doc, node_id: $node}) SET n.value = $value",
                pv,
            )?;
            let mut pe = BTreeMap::new();
            pe.insert(
                "doc".to_string(),
                Value::String(document_id.0.as_str().into()),
            );
            pe.insert("src".to_string(), Value::String(node_id.0.as_str().into()));
            pe.insert("td".to_string(), Value::String(td.as_str().into()));
            pe.insert("tn".to_string(), Value::String(tn.as_str().into()));
            self.engine.write(
                &mut c,
                "MATCH (e:Edge {doc_id: $doc, src_node: $src, tgt_doc: $td, tgt_node: $tn}) \
                 SET e.state = 'Fresh'",
                pe,
            )?;
            let mut pd = BTreeMap::new();
            pd.insert(
                "doc".to_string(),
                Value::String(document_id.0.as_str().into()),
            );
            pd.insert("now".to_string(), Value::String(now().as_str().into()));
            self.engine.write(
                &mut c,
                "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now",
                pd,
            )?;
            Ok(())
        })();
        match outcome {
            Ok(()) => {
                let bookmark = c.commit()?;
                self.engine.record_bookmark(bookmark);
            }
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        }
        self.get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))
    }

    // ------------------------------------------------------------------
    // Reference resolution (§4.2.6)
    // ------------------------------------------------------------------

    pub fn resolve_references(
        &self,
        roots: &[(DocumentId, NodeId)],
        options: &ResolveOptions,
    ) -> SpikeResult<Vec<ResolvedFact>> {
        self.require_wiki(&options.wiki_id)?;
        if !(1..=5).contains(&options.max_hops) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "maxHops must be in 1..=5".into(),
            )));
        }
        let mut result = Vec::new();
        let mut order = 0u64;
        let mut memo: HashMap<(DocumentId, NodeId), String> = HashMap::new();
        for root in roots {
            let mut path = Vec::new();
            self.resolve_node(
                root,
                0,
                options.max_hops,
                &mut path,
                &mut order,
                &mut result,
                &mut memo,
            )?;
        }
        Ok(result)
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_node(
        &self,
        node: &(DocumentId, NodeId),
        hops: u64,
        max_hops: u64,
        path: &mut Vec<(DocumentId, NodeId)>,
        order: &mut u64,
        result: &mut Vec<ResolvedFact>,
        memo: &mut HashMap<(DocumentId, NodeId), String>,
    ) -> SpikeResult<String> {
        if hops > max_hops {
            return Err(SpikeError::Store(StoreError::HopLimitExceeded));
        }
        if path.contains(node) {
            return Err(SpikeError::Store(StoreError::CycleDetected));
        }
        if let Some(v) = memo.get(node) {
            return Ok(v.clone());
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(node.0 .0.as_str().into()));
        p.insert("node".to_string(), Value::String(node.1 .0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (n:N {doc_id: $doc, node_id: $node}) \
             RETURN n.kind AS kind, n.value AS value, n.target_doc AS td, n.target_node AS tn",
            p,
        )?;
        let row = r
            .rows
            .first()
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        let kind = parse_node_kind(&as_str(&row[0]).unwrap_or_default());
        path.push(node.clone());
        let value = if kind == NodeKind::Reference {
            let (td, tn) = match (as_str(&row[2]), as_str(&row[3])) {
                (Some(d), Some(n)) if !d.is_empty() && !n.is_empty() => (d, n),
                _ => {
                    path.pop();
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "reference node has no target".into(),
                    )));
                }
            };
            self.resolve_node(
                &(DocumentId(td), NodeId(tn)),
                hops + 1,
                max_hops,
                path,
                order,
                result,
                memo,
            )?
        } else {
            as_str(&row[1]).unwrap_or_default()
        };
        *order += 1;
        result.push(ResolvedFact {
            node: node.clone(),
            value: value.clone(),
            resolution_order: *order,
        });
        memo.insert(node.clone(), value.clone());
        path.pop();
        Ok(value)
    }

    pub fn propose_candidate_fact(
        &self,
        wiki_id: &WikiId,
        candidate: &CandidateFact,
        authorship: &Authorship,
    ) -> SpikeResult<ProposalOutcome> {
        self.require_wiki(wiki_id)?;
        let reject = |field: &str, message: &str| ProposalOutcome {
            accepted: false,
            fact: None,
            rejection: Some(Rejection {
                code: "schema".into(),
                field: field.into(),
                message: message.into(),
            }),
        };
        if candidate.fact_key.trim().is_empty() {
            return Ok(reject("fact_key", "fact key must be non-empty"));
        }
        if candidate.value.trim().is_empty() {
            return Ok(reject("value", "fact value must be non-empty"));
        }
        if candidate.citations.is_empty() {
            return Ok(reject("citations", "fact requires at least one citation"));
        }
        // **L9 (B2)** — the proposal path uses the same dedup-first batched
        // resolution as create/update.
        let citations = self.resolve_citations(&candidate.citations)?;
        let fact = self.create_fact(
            wiki_id,
            &citations[0].0,
            None,
            &candidate.fact_key,
            &candidate.value,
            &citations,
            authorship,
        )?;
        Ok(ProposalOutcome {
            accepted: true,
            fact: Some(fact),
            rejection: None,
        })
    }

    /// `mergeFacts`: the canonical fact keeps its key/value/location, gains the
    /// union of the members' citations, a fresh `updated_at`, and the
    /// **highest-authority member's whole `Authorship`** (ties by first
    /// appearance in `fact_keys`). The presented argument is required but never
    /// sets the record's provenance (the landed surface ignores it).
    ///
    /// **ER-02 W3 (C4):** the merged row's stored `last_seq` resets to the
    /// sentinel `0` — like the plain in-process update, this path records no
    /// change row, so an outstanding wire `precondition` can never be satisfied
    /// by a write the change feed cannot show.
    pub fn merge_facts(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        _authorship: &Authorship,
    ) -> SpikeResult<Fact> {
        if fact_keys.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "factKeys must be non-empty".into(),
            )));
        }
        if !fact_keys.contains(&options.canonical_key) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "canonicalKey must be among factKeys".into(),
            )));
        }
        // **R9 — the unchecked merge joins the fact/home serialization point.**
        // It rewrites the canonical row's `citations` (the column the document
        // delete/rewrite gates scan) and, unlike `merge_facts_checked`, holds no
        // `change_lock`, so without this guard its read-union-write cycle could
        // straddle a document delete's scan. It cannot *create* a dangling home
        // (no `CREATE`, no home write) and cannot *remove* a citation (the union
        // is over committed member rows), which is why R8c left it out; the lock
        // closes the residual interleave class, not an integrity hole.
        let _home_guard = self.lock_fact_home();
        // §3.7 route 4 (A2): an unknown wiki is NOT `WikiNotFound` — the landed
        // contract pins the `fact_store` map's missing-wiki arm, 400
        // `validation_error` ("no facts exist in this wiki"), which the count
        // check below answers. The legacy engine's measured behaviour.
        let mut c = self.engine.connection()?;
        let mut pw = BTreeMap::new();
        pw.insert(
            "wiki".to_string(),
            Value::String(options.wiki_id.0.as_str().into()),
        );
        let count = self.engine.write(
            &mut c,
            "MATCH (f:Fact {wiki_id: $wiki}) RETURN count(f) AS n",
            pw,
        )?;
        if count
            .rows
            .first()
            .and_then(|row| as_i64(&row[0]))
            .unwrap_or(0)
            == 0
        {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "no facts exist in this wiki".into(),
            )));
        }

        let mut members = Vec::new();
        for key in fact_keys {
            members.push(self.get_fact(&options.wiki_id, key)?);
        }
        let canonical = members
            .iter()
            .find(|f| f.fact_key == options.canonical_key)
            .cloned()
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        for f in &members {
            if f.value != canonical.value {
                return Err(SpikeError::Store(StoreError::ConflictError));
            }
        }
        let mut citations: Vec<(DocumentId, NodeId)> = Vec::new();
        for f in &members {
            for cite in &f.citations {
                if !citations.contains(cite) {
                    citations.push(cite.clone());
                }
            }
        }
        if citations.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "fact requires at least one citation".into(),
            )));
        }
        let merged_authorship = members
            .iter()
            .map(|f| f.authorship)
            .reduce(|best, cand| {
                if cand.authority > best.authority {
                    cand
                } else {
                    best
                }
            })
            .unwrap_or(canonical.authorship);

        let mut p = BTreeMap::new();
        p.insert(
            "wiki".to_string(),
            Value::String(options.wiki_id.0.as_str().into()),
        );
        p.insert(
            "key".to_string(),
            Value::String(options.canonical_key.as_str().into()),
        );
        p.insert("cites".to_string(), citations_value(&citations));
        p.insert("now".to_string(), Value::String(now().as_str().into()));
        p.insert(
            "src".to_string(),
            Value::String(authorship_source_str(merged_authorship.source).into()),
        );
        p.insert(
            "auth".to_string(),
            Value::String(authorship_authority_str(merged_authorship.authority).into()),
        );
        self.engine.write(
            &mut c,
            "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) \
             SET f.citations = $cites, f.updated_at = $now, f.last_seq = 0, \
                 f.auth_source = $src, f.auth_authority = $auth",
            p,
        )?;
        self.get_fact(&options.wiki_id, &options.canonical_key)
    }

    // ------------------------------------------------------------------
    // Triples
    // ------------------------------------------------------------------

    pub fn add_triple(
        &self,
        subject: &(DocumentId, NodeId),
        relation: &str,
        object: &(DocumentId, NodeId),
        wiki_id: &WikiId,
    ) -> SpikeResult<Triple> {
        self.require_wiki(wiki_id)?;
        if relation.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "relation must be non-empty".into(),
            )));
        }
        if !self.doc_exists(&subject.0)? || !self.doc_exists(&object.0)? {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        }
        if !self.node_exists(&subject.0, &subject.1)? || !self.node_exists(&object.0, &object.1)? {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "node does not exist in document".into(),
            )));
        }
        let now = now();
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(subject.0 .0.as_str().into()),
        );
        let ord = c
            .query_with_params(
                "MATCH (e:Edge {doc_id: $doc}) RETURN coalesce(max(e.ord), -1) + 1 AS n",
                p,
            )?
            .rows
            .first()
            .and_then(|row| as_i64(&row[0]))
            .unwrap_or(0);
        let mut p = BTreeMap::new();
        p.insert(
            "id".to_string(),
            Value::String(
                format!(
                    "{}/{}->{}/{}:Relation",
                    subject.0 .0, subject.1 .0, object.0 .0, object.1 .0
                )
                .as_str()
                .into(),
            ),
        );
        p.insert(
            "doc".to_string(),
            Value::String(subject.0 .0.as_str().into()),
        );
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        p.insert(
            "sd".to_string(),
            Value::String(subject.0 .0.as_str().into()),
        );
        p.insert(
            "sn".to_string(),
            Value::String(subject.1 .0.as_str().into()),
        );
        p.insert("td".to_string(), Value::String(object.0 .0.as_str().into()));
        p.insert("tn".to_string(), Value::String(object.1 .0.as_str().into()));
        p.insert("rt".to_string(), Value::String(relation.into()));
        p.insert("ord".to_string(), Value::Int(ord));
        p.insert("now".to_string(), Value::String(now.as_str().into()));
        p.insert("cross".to_string(), Value::Bool(subject.0 != object.0));
        self.engine.write(
            &mut c,
            "CREATE (:Edge {edge_id: $id, doc_id: $doc, wiki_id: $wiki, \
                            src_doc: $sd, src_node: $sn, tgt_doc: $td, tgt_node: $tn, \
                            kind: 'Relation', state: null, cross_wiki: $cross, \
                            relation_type: $rt, ord: $ord, created_at: $now})",
            p,
        )?;
        let mut pd = BTreeMap::new();
        pd.insert(
            "doc".to_string(),
            Value::String(subject.0 .0.as_str().into()),
        );
        pd.insert("now".to_string(), Value::String(now.as_str().into()));
        self.engine.write(
            &mut c,
            "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now",
            pd,
        )?;
        Ok(Triple {
            subject: subject.clone(),
            relation: relation.to_string(),
            object: object.clone(),
            relation_type: relation.to_string(),
            created_at: now,
        })
    }

    pub fn get_triples(
        &self,
        node: &(DocumentId, NodeId),
        options: &GetTriplesFilter,
    ) -> SpikeResult<Vec<Triple>> {
        self.require_wiki(&options.wiki_id)?;
        if !self.node_exists(&node.0, &node.1)? && !self.known_exists(&node.0, &node.1)? {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "node does not exist in document".into(),
            )));
        }
        if let Some(rt) = &options.relation_type {
            if rt.is_empty() {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "relationType must be non-empty".into(),
                )));
            }
        }
        let mut out = Vec::new();
        if matches!(
            options.direction,
            TripleDirection::Out | TripleDirection::Both
        ) {
            out.extend(self.query_triple_rows(
                "MATCH (e:Edge {wiki_id: $wiki, kind: 'Relation', src_doc: $doc, src_node: $node}) \
                 RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                        e.relation_type AS rt, e.created_at AS created \
                 ORDER BY e.ord",
                [
                    ("wiki", options.wiki_id.0.clone()),
                    ("doc", node.0.0.clone()),
                    ("node", node.1.0.clone()),
                ],
            )?);
        }
        if matches!(
            options.direction,
            TripleDirection::In | TripleDirection::Both
        ) {
            out.extend(self.query_triple_rows(
                "MATCH (e:Edge {wiki_id: $wiki, kind: 'Relation', tgt_doc: $doc, tgt_node: $node}) \
                 RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                        e.relation_type AS rt, e.created_at AS created \
                 ORDER BY e.doc_id, e.ord",
                [
                    ("wiki", options.wiki_id.0.clone()),
                    ("doc", node.0.0.clone()),
                    ("node", node.1.0.clone()),
                ],
            )?);
        }
        if let Some(rt) = &options.relation_type {
            out.retain(|t| &t.relation_type == rt);
        }
        Ok(out)
    }

    pub fn query_triples(
        &self,
        pattern: &TriplePattern,
        options: &QueryTriplesOptions,
    ) -> SpikeResult<Vec<Triple>> {
        self.require_wiki(&options.wiki_id)?;
        if let Some(limit) = options.limit {
            if !(1..=100).contains(&limit) {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "limit must be in 1..=100".into(),
                )));
            }
        }
        let mut out = self.query_triple_rows(
            "MATCH (e:Edge {wiki_id: $wiki, kind: 'Relation'}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.relation_type AS rt, e.created_at AS created \
             ORDER BY e.doc_id, e.ord",
            [("wiki", options.wiki_id.0.clone())],
        )?;
        if let Some(s) = &pattern.subject {
            out.retain(|t| &t.subject == s);
        }
        if let Some(r) = &pattern.relation {
            out.retain(|t| &t.relation_type == r);
        }
        if let Some(o) = &pattern.object {
            out.retain(|t| &t.object == o);
        }
        if let Some(limit) = options.limit {
            out.truncate(limit as usize);
        }
        Ok(out)
    }

    fn query_triple_rows<const N: usize>(
        &self,
        query: &str,
        params: [(&str, String); N],
    ) -> SpikeResult<Vec<Triple>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        for (k, v) in params {
            p.insert(k.to_string(), Value::String(v.as_str().into()));
        }
        let r = self.engine.write(&mut c, query, p)?;
        Ok(r.rows.iter().map(|row| triple_from_row(row)).collect())
    }

    // ------------------------------------------------------------------
    // Agent-memory surface
    // ------------------------------------------------------------------

    pub fn get_profile_summary(&self, wiki_id: &WikiId) -> SpikeResult<ProfileSummary> {
        self.require_wiki(wiki_id)?;
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (f:Fact {wiki_id: $wiki}) RETURN f.fact_key AS k, f.value AS v ORDER BY k",
            p,
        )?;
        let summary = r
            .rows
            .iter()
            .map(|row| {
                format!(
                    "{}: {}",
                    as_str(&row[0]).unwrap_or_default(),
                    as_str(&row[1]).unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        Ok(ProfileSummary {
            wiki_id: wiki_id.clone(),
            summary,
            regenerated_at: now(),
            fact_count: r.rows.len() as u64,
        })
    }

    // ------------------------------------------------------------------
    // Communities
    // ------------------------------------------------------------------

    pub fn declare_community(
        &self,
        node_ids: &[(DocumentId, NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> SpikeResult<Community> {
        // §3.7 route 1 (A2): an unknown `wikiId` is **accepted silently** — the
        // wiki is never looked up (the legacy engine's measured behaviour; the
        // contract pins it). `get_community_context` reads the wiki from the
        // community record, so `WikiNotFound` cannot fire (F-2 / NEG-5).
        if node_ids.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "a community requires at least one member node".into(),
            )));
        }
        if options.summary.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "community summary must be non-empty".into(),
            )));
        }
        let n = self.engine.next_id("id")?;
        let community_id = format!("comm-{n}");
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "id".to_string(),
            Value::String(community_id.as_str().into()),
        );
        p.insert(
            "wiki".to_string(),
            Value::String(options.wiki_id.0.as_str().into()),
        );
        p.insert(
            "summary".to_string(),
            Value::String(options.summary.as_str().into()),
        );
        p.insert("members".to_string(), members_value(node_ids));
        p.insert(
            "src".to_string(),
            Value::String(authorship_source_str(authorship.source).into()),
        );
        p.insert(
            "auth".to_string(),
            Value::String(authorship_authority_str(authorship.authority).into()),
        );
        self.engine.write(
            &mut c,
            "CREATE (c:Community {community_id: $id, wiki_id: $wiki, summary: $summary, \
                                  state: 'Fresh', members: $members, auth_source: $src, \
                                  auth_authority: $auth})",
            p,
        )?;
        self.get_community(&CommunityId(community_id))
    }

    pub fn get_community(&self, community_id: &CommunityId) -> SpikeResult<Community> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "id".to_string(),
            Value::String(community_id.0.as_str().into()),
        );
        let r = self.engine.write(
            &mut c,
            "MATCH (c:Community {community_id: $id}) \
             RETURN c.community_id AS id, c.wiki_id AS wiki, c.summary AS summary, \
                    c.members AS members, c.state AS state, c.auth_source AS src, \
                    c.auth_authority AS auth",
            p,
        )?;
        r.rows
            .first()
            .map(|row| community_from_row(row))
            .ok_or(SpikeError::Store(StoreError::CommunityNotFound))
    }

    pub fn list_communities(&self, wiki_id: &WikiId) -> SpikeResult<Vec<Community>> {
        self.require_wiki(wiki_id)?;
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (c:Community {wiki_id: $wiki}) \
             RETURN c.community_id AS id, c.wiki_id AS wiki, c.summary AS summary, \
                    c.members AS members, c.state AS state, c.auth_source AS src, \
                    c.auth_authority AS auth ORDER BY id",
            p,
        )?;
        Ok(r.rows.iter().map(|row| community_from_row(row)).collect())
    }

    pub fn update_community_summary(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> SpikeResult<Community> {
        if summary.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "community summary must be non-empty".into(),
            )));
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "id".to_string(),
            Value::String(community_id.0.as_str().into()),
        );
        p.insert("summary".to_string(), Value::String(summary.into()));
        p.insert(
            "src".to_string(),
            Value::String(authorship_source_str(authorship.source).into()),
        );
        p.insert(
            "auth".to_string(),
            Value::String(authorship_authority_str(authorship.authority).into()),
        );
        let r = self.engine.write(
            &mut c,
            "MATCH (c:Community {community_id: $id}) \
             SET c.summary = $summary, c.auth_source = $src, c.auth_authority = $auth \
             RETURN c.community_id AS id",
            p,
        )?;
        if r.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::CommunityNotFound));
        }
        self.get_community(community_id)
    }

    pub fn community_state(&self, community_id: &CommunityId) -> SpikeResult<CommunityState> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "id".to_string(),
            Value::String(community_id.0.as_str().into()),
        );
        let r = self.engine.write(
            &mut c,
            "MATCH (c:Community {community_id: $id}) RETURN c.state AS state",
            p,
        )?;
        match r.rows.first() {
            None => Err(SpikeError::Store(StoreError::CommunityNotFound)),
            Some(row) => Ok(parse_community_state(&as_str(&row[0]).unwrap_or_default())),
        }
    }

    pub fn re_derive_community(&self, community_id: &CommunityId) -> SpikeResult<Community> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "id".to_string(),
            Value::String(community_id.0.as_str().into()),
        );
        let r = self.engine.write(
            &mut c,
            "MATCH (c:Community {community_id: $id}) SET c.state = 'Fresh' \
             RETURN c.community_id AS id",
            p,
        )?;
        if r.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::CommunityNotFound));
        }
        self.get_community(community_id)
    }

    pub fn get_community_context(
        &self,
        community_id: &CommunityId,
    ) -> SpikeResult<CommunityContext> {
        let community = self.get_community(community_id)?;
        let state = self.community_state(community_id)?;
        Ok(CommunityContext {
            community_id: community.community_id,
            wiki_id: community.wiki_id,
            summary: community.summary,
            members: community.members,
            state,
        })
    }

    fn mark_communities_stale(&self, locs: &[String]) -> SpikeResult<()> {
        if locs.is_empty() {
            return Ok(());
        }
        let mut c = self.engine.connection()?;
        self.mark_communities_stale_on(&mut c, locs)
    }

    /// The **M4** on-transaction form of [`Self::mark_communities_stale`].
    fn mark_communities_stale_on(
        &self,
        c: &mut relate::Connection,
        locs: &[String],
    ) -> SpikeResult<()> {
        if locs.is_empty() {
            return Ok(());
        }
        let r = c.query("MATCH (c:Community) RETURN c.community_id AS id, c.members AS members")?;
        for row in &r.rows {
            let members = as_str_list(&row[1]);
            if !members.iter().any(|m| locs.contains(m)) {
                continue;
            }
            let id = as_str(&row[0]).unwrap_or_default();
            let mut p = BTreeMap::new();
            p.insert("id".to_string(), Value::String(id.as_str().into()));
            self.engine.write(
                c,
                "MATCH (c:Community {community_id: $id}) SET c.state = 'Stale'",
                p,
            )?;
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Entity resolution
    // ------------------------------------------------------------------

    pub fn resolve_entities(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> SpikeResult<ResolutionResult> {
        if entity_ids.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "entityIds must be non-empty".into(),
            )));
        }
        for (doc, _) in entity_ids {
            let mut c = self.engine.connection()?;
            let mut p = BTreeMap::new();
            p.insert("doc".to_string(), Value::String(doc.0.as_str().into()));
            let r = self
                .engine
                .write(&mut c, "MATCH (d:Doc {doc_id: $doc}) RETURN 1 AS ok", p)?;
            if r.rows.is_empty() {
                return Err(SpikeError::Store(StoreError::DocumentNotFound));
            }
        }
        let canonical = match &options.canonical_id {
            Some(c) => {
                if !entity_ids.contains(c) {
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "canonicalId must be among entityIds".into(),
                    )));
                }
                c.clone()
            }
            None => entity_ids[0].clone(),
        };
        let recorded = match &options.canonical_id {
            Some(_) => *authorship,
            None => Authorship {
                source: AuthorshipSource::System,
                authority: Authority::System,
            },
        };

        let mut merged = Vec::new();
        let mut aliases = Vec::new();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<()> {
            let canonical_key = loc_key(&canonical.0, &canonical.1);
            let mut p = BTreeMap::new();
            p.insert(
                "key".to_string(),
                Value::String(canonical_key.as_str().into()),
            );
            self.engine
                .write(&mut c, "MATCH (a:Alias {key: $key}) DELETE a", p)?;

            for e in entity_ids {
                if *e == canonical {
                    continue;
                }
                merged.push(EntityPair {
                    from: e.clone(),
                    to: canonical.clone(),
                });
                aliases.push(Alias {
                    alias: e.clone(),
                    canonical: canonical.clone(),
                });
                let key = loc_key(&e.0, &e.1);
                // Path compression: every alias that pointed at `e` now points
                // directly at the canonical.
                let mut pr = BTreeMap::new();
                pr.insert("from".to_string(), Value::String(key.as_str().into()));
                pr.insert(
                    "to".to_string(),
                    Value::String(canonical_key.as_str().into()),
                );
                self.engine.write(
                    &mut c,
                    "MATCH (a:Alias {canonical: $from}) SET a.canonical = $to",
                    pr,
                )?;
                let mut pe = BTreeMap::new();
                pe.insert("key".to_string(), Value::String(key.as_str().into()));
                pe.insert(
                    "canonical".to_string(),
                    Value::String(canonical_key.as_str().into()),
                );
                self.engine.write(
                    &mut c,
                    "MERGE (a:Alias {key: $key}) SET a.canonical = $canonical",
                    pe,
                )?;
                // A node that stops being canonical loses its authorship entry.
                let mut pc = BTreeMap::new();
                pc.insert("key".to_string(), Value::String(key.as_str().into()));
                self.engine
                    .write(&mut c, "MATCH (n:Canonical {key: $key}) DELETE n", pc)?;
            }

            let mut pk = BTreeMap::new();
            pk.insert(
                "key".to_string(),
                Value::String(canonical_key.as_str().into()),
            );
            pk.insert(
                "src".to_string(),
                Value::String(authorship_source_str(recorded.source).into()),
            );
            pk.insert(
                "auth".to_string(),
                Value::String(authorship_authority_str(recorded.authority).into()),
            );
            self.engine.write(
                &mut c,
                "MERGE (n:Canonical {key: $key}) \
                 SET n.auth_source = $src, n.auth_authority = $auth",
                pk,
            )?;
            Ok(())
        })();
        match outcome {
            Ok(()) => {
                let bookmark = c.commit()?;
                self.engine.record_bookmark(bookmark);
            }
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        }
        Ok(ResolutionResult {
            merged,
            aliases,
            canonical_id: canonical,
        })
    }

    pub fn entity_alias_canonical(
        &self,
        entity: &(DocumentId, NodeId),
    ) -> SpikeResult<Option<(DocumentId, NodeId)>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "key".to_string(),
            Value::String(loc_key(&entity.0, &entity.1).as_str().into()),
        );
        let r = self.engine.write(
            &mut c,
            "MATCH (a:Alias {key: $key}) RETURN a.canonical AS canonical",
            p,
        )?;
        Ok(r.rows.first().and_then(|row| {
            as_str(&row[0]).and_then(|s| {
                let (d, n) = s.split_once('\u{1f}')?;
                Some((DocumentId(d.to_string()), NodeId(n.to_string())))
            })
        }))
    }

    pub fn entity_canonical_authorship(
        &self,
        canonical: &(DocumentId, NodeId),
    ) -> SpikeResult<Option<Authorship>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "key".to_string(),
            Value::String(loc_key(&canonical.0, &canonical.1).as_str().into()),
        );
        let r = self.engine.write(
            &mut c,
            "MATCH (n:Canonical {key: $key}) \
             RETURN n.auth_source AS src, n.auth_authority AS auth",
            p,
        )?;
        Ok(r.rows.first().map(|row| Authorship {
            source: parse_authorship_source(&as_str(&row[0]).unwrap_or_default()),
            authority: parse_authorship_authority(&as_str(&row[1]).unwrap_or_default()),
        }))
    }

    // ------------------------------------------------------------------
    // §A2 — the four CHECKED operations over the adapter (U1b, ADDITIVE)
    //
    // `docs/specs/a2-override-routes-spec.md` §5.2 pins the four checked
    // operations and their body-level requirement: the `presented` `Authorship`
    // is compared with the value the record will carry, and the comparison and
    // the carrier mutation share **one critical section**, so a differing
    // presentation is refused before anything is written.
    //
    // The adapter's critical section is a **relate explicit transaction**
    // (`Connection::begin()` … `commit()` / `rollback()`): the capture, the
    // comparison and every carrier statement run on the one connection inside
    // the one transaction, so a concurrent committed change that would
    // invalidate the comparison surfaces as relate's `Error::Conflict` at
    // commit (retryable) rather than as a silent lost update, and a refusal
    // `rollback`s — no carrier write survives, no revision moves, no bookmark
    // advances and no `:Change` row is recorded. **Named gap:** the adapter's
    // plain surfaces above are per-statement auto-commit reads-then-writes; the
    // checked copies are the ones that carry the atomicity, which is why they
    // are separate entry points (the landed `Store` split is the same).
    //
    // These are called ONLY from the adapter's `RagStore` impl
    // (`src/relate/port.rs`) and mirror the landed `Store`'s four checked
    // operations (`src/store/mod.rs`). The plain surfaces are untouched, so
    // every moved `relate_*` test keeps its behaviour. The returned `u64` is
    // the `seq` of THIS call's own commit (the `relate:<n>` bookmark), never a
    // re-read of the store head.
    // ------------------------------------------------------------------

    /// Record a commit's bookmark and return the `seq` it published — the
    /// `u64` the four checked operations return. `relate`'s bookmark is
    /// `relate:<n>`; a commit that reports no bookmark (defensive: both the
    /// in-memory and the durable stores do report one) falls back to the store
    /// head rather than inventing a value.
    /// §5.2 route 1 — `declare_community_checked`, the **vacuous** guard: the
    /// community id is store-generated, so there is no pre-image and
    /// `would_record` **is** `presented`. The declaration therefore cannot
    /// refuse; the equality is stated so a reader does not have to infer the
    /// route's vacuity from a missing comparison.
    pub fn declare_community_checked(
        &self,
        node_ids: &[(DocumentId, NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> SpikeResult<(Community, u64)> {
        // §3.7 route 1 (A2): the same silent dangling-wiki acceptance as
        // `declare_community` — the wiki is never looked up.
        if node_ids.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "a community requires at least one member node".into(),
            )));
        }
        if options.summary.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "community summary must be non-empty".into(),
            )));
        }
        // §5.2 route 1: no comparison operand — the record does not exist yet.
        let would_record = *authorship;
        debug_assert!(
            would_record == *authorship,
            "route 1 is vacuous by absence of a pre-image: `would_record` is `presented`"
        );
        let _guard = self.change_lock.lock().unwrap();
        let req = self.next_change_req(ChangeSpec {
            kind: "declare_community".to_string(),
            wiki_id: Some(options.wiki_id.0.clone()),
            node_ids: node_ids.iter().map(|(_, n)| n.0.clone()).collect(),
            edge_ids: Vec::new(),
        });
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<String> {
            let n = self.engine.next_id_on(&mut c, "id")?;
            let community_id = format!("comm-{n}");
            let mut p = BTreeMap::new();
            p.insert(
                "id".to_string(),
                Value::String(community_id.as_str().into()),
            );
            p.insert(
                "wiki".to_string(),
                Value::String(options.wiki_id.0.as_str().into()),
            );
            p.insert(
                "summary".to_string(),
                Value::String(options.summary.as_str().into()),
            );
            p.insert("members".to_string(), members_value(node_ids));
            p.insert(
                "src".to_string(),
                Value::String(authorship_source_str(would_record.source).into()),
            );
            p.insert(
                "auth".to_string(),
                Value::String(authorship_authority_str(would_record.authority).into()),
            );
            self.engine.write(
                &mut c,
                "CREATE (c:Community {community_id: $id, wiki_id: $wiki, summary: $summary, \
                                      state: 'Fresh', members: $members, auth_source: $src, \
                                      auth_authority: $auth})",
                p,
            )?;
            Ok(community_id)
        })();
        let community_id = match outcome {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        self.write_change_on(&mut c, &req)?;
        let cut = self.trim_changes_on(&mut c, req.predicted)?;
        let bookmark = self.commit(&mut c)?;
        let seq = self.finish_change(&req, bookmark, cut)?;
        let community = self.get_community(&CommunityId(community_id))?;
        Ok((community, seq))
    }

    /// §5.2 route 2 — `update_community_summary_checked`: `would_record` is the
    /// record's **CURRENT** `authorship`, captured and compared against
    /// `presented` in the same transaction that writes the summary. A
    /// differing presentation is `ValidationError` before any write; the
    /// transaction is rolled back, so nothing lands.
    pub fn update_community_summary_checked(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> SpikeResult<(Community, u64)> {
        if summary.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "community summary must be non-empty".into(),
            )));
        }
        let _guard = self.change_lock.lock().unwrap();
        let current_community = self.get_community(community_id)?;
        let req = self.next_change_req(ChangeSpec {
            kind: "update_community_summary".to_string(),
            wiki_id: Some(current_community.wiki_id.0.clone()),
            node_ids: current_community
                .members
                .iter()
                .map(|(_, n)| n.0.clone())
                .collect(),
            edge_ids: Vec::new(),
        });
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<()> {
            let mut p = BTreeMap::new();
            p.insert(
                "id".to_string(),
                Value::String(community_id.0.as_str().into()),
            );
            let current = self.engine.write(
                &mut c,
                "MATCH (c:Community {community_id: $id}) \
                 RETURN c.auth_source AS src, c.auth_authority AS auth",
                p,
            )?;
            let row = current
                .rows
                .first()
                .ok_or(SpikeError::Store(StoreError::CommunityNotFound))?;
            // §5.2 route 2 / §5.3 item 6: the record's CURRENT value is the
            // comparison operand, and equality is on BOTH components.
            let would_record = Authorship {
                source: parse_authorship_source(&as_str(&row[0]).unwrap_or_default()),
                authority: parse_authorship_authority(&as_str(&row[1]).unwrap_or_default()),
            };
            if would_record != *authorship {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "presented authorship does not match the record's authorship".into(),
                )));
            }
            let mut pw = BTreeMap::new();
            pw.insert(
                "id".to_string(),
                Value::String(community_id.0.as_str().into()),
            );
            pw.insert("summary".to_string(), Value::String(summary.into()));
            pw.insert(
                "src".to_string(),
                Value::String(authorship_source_str(authorship.source).into()),
            );
            pw.insert(
                "auth".to_string(),
                Value::String(authorship_authority_str(authorship.authority).into()),
            );
            self.engine.write(
                &mut c,
                "MATCH (c:Community {community_id: $id}) \
                 SET c.summary = $summary, c.auth_source = $src, c.auth_authority = $auth \
                 RETURN c.community_id AS id",
                pw,
            )?;
            Ok(())
        })();
        if let Err(e) = outcome {
            let _ = c.rollback();
            return Err(e);
        }
        self.write_change_on(&mut c, &req)?;
        let cut = self.trim_changes_on(&mut c, req.predicted)?;
        let bookmark = self.commit(&mut c)?;
        let seq = self.finish_change(&req, bookmark, cut)?;
        let community = self.get_community(community_id)?;
        Ok((community, seq))
    }

    /// §5.2 route 3 — `resolve_entities_checked`: on `canonicalId: Some(c)` the
    /// canonical key's CURRENT entry is captured and compared
    /// (`Some(a) ⇒ a`, `None ⇒ presented`); on the engine-chosen `None` branch
    /// the operand is the pinned `{System, System}` constant. The capture, the
    /// comparison and every alias/canonical write share the one transaction, so
    /// a refusal leaves no alias mapping repointed and no canonical written.
    pub fn resolve_entities_checked(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> SpikeResult<(ResolutionResult, Authorship, u64)> {
        if entity_ids.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "entityIds must be non-empty".into(),
            )));
        }
        let canonical = match &options.canonical_id {
            Some(c) => {
                if !entity_ids.contains(c) {
                    return Err(SpikeError::Store(StoreError::ValidationError(
                        "canonicalId must be among entityIds".into(),
                    )));
                }
                c.clone()
            }
            None => entity_ids[0].clone(),
        };
        let _guard = self.change_lock.lock().unwrap();
        let wiki = match entity_ids.first() {
            Some((doc, _)) => self.doc_wiki_of(doc)?,
            None => None,
        };
        let req = self.next_change_req(ChangeSpec {
            kind: "resolve_entities".to_string(),
            wiki_id: wiki,
            node_ids: entity_ids.iter().map(|(_, n)| n.0.clone()).collect(),
            edge_ids: Vec::new(),
        });
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<(ResolutionResult, Authorship)> {
            for (doc, _) in entity_ids {
                let mut p = BTreeMap::new();
                p.insert("doc".to_string(), Value::String(doc.0.as_str().into()));
                let r =
                    self.engine
                        .write(&mut c, "MATCH (d:Doc {doc_id: $doc}) RETURN 1 AS ok", p)?;
                if r.rows.is_empty() {
                    return Err(SpikeError::Store(StoreError::DocumentNotFound));
                }
            }
            let canonical_key = loc_key(&canonical.0, &canonical.1);
            let mut pc = BTreeMap::new();
            pc.insert(
                "key".to_string(),
                Value::String(canonical_key.as_str().into()),
            );
            let current = self.engine.write(
                &mut c,
                "MATCH (n:Canonical {key: $key}) \
                 RETURN n.auth_source AS src, n.auth_authority AS auth",
                pc,
            )?;
            let entry: Option<Authorship> = current.rows.first().map(|row| Authorship {
                source: parse_authorship_source(&as_str(&row[0]).unwrap_or_default()),
                authority: parse_authorship_authority(&as_str(&row[1]).unwrap_or_default()),
            });
            let recorded = match &options.canonical_id {
                Some(_) => entry.unwrap_or(*authorship),
                None => Authorship {
                    source: AuthorshipSource::System,
                    authority: Authority::System,
                },
            };
            if recorded != *authorship {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "presented authorship does not match the record's authorship".into(),
                )));
            }
            let mut merged = Vec::new();
            let mut aliases = Vec::new();
            let mut p = BTreeMap::new();
            p.insert(
                "key".to_string(),
                Value::String(canonical_key.as_str().into()),
            );
            self.engine
                .write(&mut c, "MATCH (a:Alias {key: $key}) DELETE a", p)?;
            for e in entity_ids {
                if *e == canonical {
                    continue;
                }
                merged.push(EntityPair {
                    from: e.clone(),
                    to: canonical.clone(),
                });
                aliases.push(Alias {
                    alias: e.clone(),
                    canonical: canonical.clone(),
                });
                let key = loc_key(&e.0, &e.1);
                // Path compression: every alias that pointed at `e` now points
                // directly at the canonical.
                let mut pr = BTreeMap::new();
                pr.insert("from".to_string(), Value::String(key.as_str().into()));
                pr.insert(
                    "to".to_string(),
                    Value::String(canonical_key.as_str().into()),
                );
                self.engine.write(
                    &mut c,
                    "MATCH (a:Alias {canonical: $from}) SET a.canonical = $to",
                    pr,
                )?;
                let mut pe = BTreeMap::new();
                pe.insert("key".to_string(), Value::String(key.as_str().into()));
                pe.insert(
                    "canonical".to_string(),
                    Value::String(canonical_key.as_str().into()),
                );
                self.engine.write(
                    &mut c,
                    "MERGE (a:Alias {key: $key}) SET a.canonical = $canonical",
                    pe,
                )?;
                // A node that stops being canonical loses its authorship entry.
                let mut pd = BTreeMap::new();
                pd.insert("key".to_string(), Value::String(key.as_str().into()));
                self.engine
                    .write(&mut c, "MATCH (n:Canonical {key: $key}) DELETE n", pd)?;
            }
            let mut pk = BTreeMap::new();
            pk.insert(
                "key".to_string(),
                Value::String(canonical_key.as_str().into()),
            );
            pk.insert(
                "src".to_string(),
                Value::String(authorship_source_str(recorded.source).into()),
            );
            pk.insert(
                "auth".to_string(),
                Value::String(authorship_authority_str(recorded.authority).into()),
            );
            self.engine.write(
                &mut c,
                "MERGE (n:Canonical {key: $key}) \
                 SET n.auth_source = $src, n.auth_authority = $auth",
                pk,
            )?;
            Ok((
                ResolutionResult {
                    merged,
                    aliases,
                    canonical_id: canonical.clone(),
                },
                recorded,
            ))
        })();
        let (result, recorded) = match outcome {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        self.write_change_on(&mut c, &req)?;
        let cut = self.trim_changes_on(&mut c, req.predicted)?;
        let bookmark = self.commit(&mut c)?;
        let seq = self.finish_change(&req, bookmark, cut)?;
        Ok((result, recorded, seq))
    }

    /// §5.2 route 4 — `merge_facts_checked`: the R-C `max` is **recomputed from
    /// the members and compared inside the same transaction that carries the
    /// canonical fact's write** (one critical section over the re-read, the
    /// `max`, the comparison and the write). The merge's older refusals — the
    /// empty/unknown wiki arms, the members' existence, the conflicting-values
    /// `ConflictError` and the zero-citation invariant — keep their landed
    /// order ahead of the guard, so the equality guard is the LAST refusal.
    pub fn merge_facts_checked(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        authorship: &Authorship,
    ) -> SpikeResult<(Fact, u64)> {
        if fact_keys.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "factKeys must be non-empty".into(),
            )));
        }
        if !fact_keys.contains(&options.canonical_key) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "canonicalKey must be among factKeys".into(),
            )));
        }
        // §3.7 route 4 (A2): an unknown wiki is NOT `WikiNotFound` — the landed
        // contract pins the `fact_store` map's missing-wiki arm, 400
        // `validation_error` ("no facts exist in this wiki"), which the count
        // check below answers. The legacy engine's measured behaviour.
        let mutated_at = now();
        let _guard = self.change_lock.lock().unwrap();
        // **R9 — the checked merge takes the fact/home serialization point** on
        // the same terms as `delete_fact`: it rewrites the canonical row's
        // `citations` (the column the document gates scan), so it runs in one
        // critical section with the delete/rewrite fact gates. `change_lock`
        // already serializes it against every change-aware fact path; this guard
        // extends that ordering to the unchecked document paths, which take only
        // `fact_home_lock`. Order unchanged: `change_lock` → `fact_home_lock`.
        let _home_guard = self.lock_fact_home();
        let mut req = self.next_change_req(ChangeSpec {
            kind: "merge_facts".to_string(),
            wiki_id: Some(options.wiki_id.0.clone()),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        });
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<String> {
            let mut pw = BTreeMap::new();
            pw.insert(
                "wiki".to_string(),
                Value::String(options.wiki_id.0.as_str().into()),
            );
            let count = self.engine.write(
                &mut c,
                "MATCH (f:Fact {wiki_id: $wiki}) RETURN count(f) AS n",
                pw,
            )?;
            if count
                .rows
                .first()
                .and_then(|row| as_i64(&row[0]))
                .unwrap_or(0)
                == 0
            {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "no facts exist in this wiki".into(),
                )));
            }
            // The members are re-read INSIDE this transaction: the `max` the
            // guard compares is recomputed from these rows, never from the
            // caller's argument and never from a read outside the critical
            // section.
            let mut members: Vec<Fact> = Vec::new();
            for key in fact_keys {
                let mut p = BTreeMap::new();
                p.insert(
                    "wiki".to_string(),
                    Value::String(options.wiki_id.0.as_str().into()),
                );
                p.insert("key".to_string(), Value::String(key.as_str().into()));
                let r = self.engine.write(
                    &mut c,
                    "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) \
                     RETURN f.fact_key AS key, f.value AS value, f.document_id AS doc, \
                            f.node_id AS node, f.updated_at AS updated, f.citations AS cites, \
                            f.auth_source AS src, f.auth_authority AS auth",
                    p,
                )?;
                let row = r
                    .rows
                    .first()
                    .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
                members.push(fact_from_row(row));
            }
            let canonical = members
                .iter()
                .find(|f| f.fact_key == options.canonical_key)
                .cloned()
                .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
            for f in &members {
                if f.value != canonical.value {
                    return Err(SpikeError::Store(StoreError::ConflictError));
                }
            }
            let mut citations: Vec<(DocumentId, NodeId)> = Vec::new();
            for f in &members {
                for cite in &f.citations {
                    if !citations.contains(cite) {
                        citations.push(cite.clone());
                    }
                }
            }
            if citations.is_empty() {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "fact requires at least one citation".into(),
                )));
            }
            // The guard's operand, in the same critical section: the R-C `max`
            // over the members' whole `Authorship` (ties keep the first
            // appearance), compared with `presented`.
            let would_record = members
                .iter()
                .map(|f| f.authorship)
                .reduce(|best, cand| {
                    if cand.authority > best.authority {
                        cand
                    } else {
                        best
                    }
                })
                .unwrap_or(canonical.authorship);
            if would_record != *authorship {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "presented authorship does not match the record's authorship".into(),
                )));
            }
            let mut p = BTreeMap::new();
            p.insert(
                "wiki".to_string(),
                Value::String(options.wiki_id.0.as_str().into()),
            );
            p.insert(
                "key".to_string(),
                Value::String(options.canonical_key.as_str().into()),
            );
            p.insert("cites".to_string(), citations_value(&citations));
            p.insert("now".to_string(), Value::String(mutated_at.as_str().into()));
            p.insert(
                "src".to_string(),
                Value::String(authorship_source_str(would_record.source).into()),
            );
            p.insert(
                "auth".to_string(),
                Value::String(authorship_authority_str(would_record.authority).into()),
            );
            self.engine.write(
                &mut c,
                "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) \
                 SET f.citations = $cites, f.updated_at = $now, \
                     f.auth_source = $src, f.auth_authority = $auth",
                p,
            )?;
            Ok(canonical.node_id.0.clone())
        })();
        let node_id = match outcome {
            Ok(v) => v,
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        };
        req.spec.node_ids = vec![node_id];
        self.write_change_on(&mut c, &req)?;
        let cut = self.trim_changes_on(&mut c, req.predicted)?;
        let bookmark = self.commit(&mut c)?;
        let seq = self.finish_change(&req, bookmark, cut)?;
        let fact = self.get_fact(&options.wiki_id, &options.canonical_key)?;
        Ok((fact, seq))
    }

    // ------------------------------------------------------------------
    // Graph mode (§4.5.2)
    // ------------------------------------------------------------------

    /// Resolved reference roots (the graph leg's ranked list, score 1.0).
    pub fn graph_leg(
        &self,
        wiki: Option<&WikiId>,
        max_hops: u64,
        top_k: usize,
    ) -> SpikeResult<Vec<(DocumentId, NodeId)>> {
        Ok(self
            .graph_query(wiki, max_hops, top_k)?
            .0
            .into_iter()
            .map(|r| (r.document_id, r.node_id))
            .collect())
    }

    /// Load the graph leg's inputs once per query: every node (kind/value/embedded
    /// target) and every reference edge (in `ord` order, so the first edge for a
    /// reference node is the landed `ORDER BY e.ord LIMIT 1` choice). Two scans
    /// replace the per-root/per-hop re-queries in `graph_walk`.
    fn load_graph_snapshot(&self) -> SpikeResult<GraphSnapshot> {
        let mut c = self.engine.connection()?;
        let nodes_r = self.engine.write(
            &mut c,
            "MATCH (n:N) RETURN n.doc_id AS doc, n.node_id AS id, n.kind AS kind, \
             n.value AS value, n.target_doc AS td, n.target_node AS tn",
            BTreeMap::new(),
        )?;
        let mut nodes: HashMap<(String, String), SnapshotNode> = HashMap::new();
        for row in &nodes_r.rows {
            let doc = as_str(&row[0]).unwrap_or_default();
            let id = as_str(&row[1]).unwrap_or_default();
            let target = match (as_str(&row[4]), as_str(&row[5])) {
                (Some(td), Some(tn)) if !td.is_empty() && !tn.is_empty() => {
                    Some((DocumentId(td), NodeId(tn)))
                }
                _ => None,
            };
            nodes.insert(
                (doc, id),
                SnapshotNode {
                    kind: parse_node_kind(&as_str(&row[2]).unwrap_or_default()),
                    value: as_str(&row[3]),
                    target,
                },
            );
        }

        let edges_r = self.engine.write(
            &mut c,
            "MATCH (e:Edge) WHERE e.kind IN ['Link', 'Embed', 'Crosslink'] \
             RETURN e.doc_id AS doc, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
             e.kind AS kind, e.state AS state ORDER BY e.ord",
            BTreeMap::new(),
        )?;
        let mut edges: HashMap<(String, String), Vec<SnapshotEdge>> = HashMap::new();
        for row in &edges_r.rows {
            let doc = as_str(&row[0]).unwrap_or_default();
            let src = as_str(&row[1]).unwrap_or_default();
            edges.entry((doc, src)).or_default().push(SnapshotEdge {
                target: (
                    DocumentId(as_str(&row[2]).unwrap_or_default()),
                    NodeId(as_str(&row[3]).unwrap_or_default()),
                ),
                kind: parse_edge_kind(&as_str(&row[4]).unwrap_or_default()),
                state: parse_reference_state(&as_str(&row[5]).unwrap_or_default()),
            });
        }
        Ok(GraphSnapshot { nodes, edges })
    }

    pub fn graph_query(
        &self,
        wiki: Option<&WikiId>,
        max_hops: u64,
        top_k: usize,
    ) -> SpikeResult<GraphQueryOutcome> {
        let snapshot = self.load_graph_snapshot()?;
        self.graph_query_from_snapshot(&snapshot, wiki, max_hops, top_k)
    }

    fn graph_query_from_snapshot(
        &self,
        snapshot: &GraphSnapshot,
        wiki: Option<&WikiId>,
        max_hops: u64,
        top_k: usize,
    ) -> SpikeResult<GraphQueryOutcome> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        let roots_q = match wiki {
            Some(w) => {
                p.insert("wiki".to_string(), Value::String(w.0.as_str().into()));
                "MATCH (n:N {wiki_id: $wiki}) WHERE n.kind = 'Reference' \
                 RETURN n.doc_id AS doc, n.node_id AS id ORDER BY doc, id"
            }
            None => {
                "MATCH (n:N) WHERE n.kind = 'Reference' \
                     RETURN n.doc_id AS doc, n.node_id AS id ORDER BY doc, id"
            }
        };
        let r = self.engine.write(&mut c, roots_q, p)?;
        let roots: Vec<(DocumentId, NodeId)> = r
            .rows
            .iter()
            .map(|row| {
                (
                    DocumentId(as_str(&row[0]).unwrap_or_default()),
                    NodeId(as_str(&row[1]).unwrap_or_default()),
                )
            })
            .collect();

        let mut steps = Vec::new();
        let mut citations: Vec<(DocumentId, NodeId)> = Vec::new();
        let mut blocked: Vec<BlockedBy> = Vec::new();
        let mut resolved: Vec<(DocumentId, NodeId)> = Vec::new();
        for root in &roots {
            let mut path = Vec::new();
            if self
                .graph_walk(
                    snapshot,
                    root,
                    max_hops,
                    0,
                    &mut path,
                    &mut steps,
                    &mut citations,
                    &mut blocked,
                )?
                .is_some()
            {
                resolved.push(root.clone());
            }
        }
        let mut seen_c = std::collections::HashSet::new();
        citations.retain(|c| seen_c.insert(c.clone()));
        let mut seen_b = std::collections::HashSet::new();
        blocked.retain(|b| seen_b.insert((b.document_id.clone(), b.node_id.clone())));
        resolved.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        resolved.truncate(top_k);
        let empty = resolved.is_empty();
        let results = resolved
            .into_iter()
            .map(|(d, n)| RagResultItem {
                snippet: snapshot
                    .nodes
                    .get(&(d.0.clone(), n.0.clone()))
                    .and_then(|node| node.value.clone())
                    .unwrap_or_default(),
                document_id: d,
                node_id: n,
                score: 1.0,
                source: Source::Local,
                parent: None,
                stale: None,
            })
            .collect();
        let blocked_by = if empty && !blocked.is_empty() {
            Some(blocked)
        } else {
            None
        };
        Ok((results, steps, citations, blocked_by))
    }

    #[allow(clippy::too_many_arguments)]
    fn graph_walk(
        &self,
        snapshot: &GraphSnapshot,
        node: &(DocumentId, NodeId),
        max_hops: u64,
        hops: u64,
        path: &mut Vec<(DocumentId, NodeId)>,
        steps: &mut Vec<GraphTraceStep>,
        citations: &mut Vec<(DocumentId, NodeId)>,
        blocked: &mut Vec<BlockedBy>,
    ) -> SpikeResult<Option<String>> {
        if hops > max_hops {
            return Err(SpikeError::Store(StoreError::HopLimitExceeded));
        }
        if path.contains(node) {
            return Err(SpikeError::Store(StoreError::CycleDetected));
        }
        let row = snapshot
            .nodes
            .get(&(node.0 .0.clone(), node.1 .0.clone()))
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        match row.kind {
            NodeKind::Reference => {
                let edge = snapshot
                    .edges
                    .get(&(node.0 .0.clone(), node.1 .0.clone()))
                    .and_then(|edges| edges.first());
                let (target, edge_kind, state) = match edge {
                    Some(edge) => (
                        edge.target.clone(),
                        edge.kind,
                        edge.state.unwrap_or(ReferenceState::Resolved),
                    ),
                    None => match row.target.clone() {
                        Some(target) => (target, EdgeKind::Link, ReferenceState::Resolved),
                        None => {
                            blocked.push(BlockedBy {
                                document_id: node.0.clone(),
                                node_id: node.1.clone(),
                                state: ReferenceState::Broken,
                            });
                            return Ok(None);
                        }
                    },
                };
                if matches!(state, ReferenceState::Broken | ReferenceState::Stale) {
                    blocked.push(BlockedBy {
                        document_id: node.0.clone(),
                        node_id: node.1.clone(),
                        state,
                    });
                    return Ok(None);
                }
                path.push(node.clone());
                steps.push(GraphTraceStep {
                    from: node.clone(),
                    to: target.clone(),
                    edge: edge_kind,
                    state,
                });
                let value = self.graph_walk(
                    snapshot,
                    &target,
                    max_hops,
                    hops + 1,
                    path,
                    steps,
                    citations,
                    blocked,
                )?;
                path.pop();
                Ok(value)
            }
            NodeKind::Fact | NodeKind::Content => {
                if row.kind == NodeKind::Fact && !citations.contains(node) {
                    citations.push(node.clone());
                }
                Ok(row.value.clone())
            }
            NodeKind::Community => Ok(None),
        }
    }

    // ------------------------------------------------------------------
    // Paged wiki reads and the change feed (phase-1 cursor surface)
    // ------------------------------------------------------------------

    /// `GET /wikis/:id/nodes` — ordered by `(documentId, nodeId)`, cursor =
    /// the last returned key. Returns `(items, total, next_cursor)`.
    pub fn list_wiki_nodes(
        &self,
        wiki_id: &WikiId,
        page: u64,
        page_size: u64,
    ) -> SpikeResult<(Vec<Node>, u64)> {
        self.require_wiki(wiki_id)?;
        if page < 1 || !(1..=100).contains(&page_size) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "page must be >= 1 and page_size must be in 1..=100".into(),
            )));
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (n:N {wiki_id: $wiki}) \
             RETURN n.doc_id AS doc, n.node_id AS id, n.kind AS kind, n.value AS value, \
                    n.fact_key AS fk, n.target_doc AS td, n.target_node AS tn \
             ORDER BY doc, id",
            p,
        )?;
        let mut rows: Vec<(String, String, Node)> = r
            .rows
            .iter()
            .map(|row| {
                let doc = as_str(&row[0]).unwrap_or_default();
                let id = as_str(&row[1]).unwrap_or_default();
                let node = Node {
                    document_id: DocumentId(doc.clone()),
                    node_id: NodeId(id.clone()),
                    kind: parse_node_kind(&as_str(&row[2]).unwrap_or_default()),
                    value: as_str(&row[3]),
                    fact_key: as_str(&row[4]),
                    target: match (as_str(&row[5]), as_str(&row[6])) {
                        (Some(d), Some(n)) if !d.is_empty() && !n.is_empty() => {
                            Some((DocumentId(d), NodeId(n)))
                        }
                        _ => None,
                    },
                };
                (doc, id, node)
            })
            .collect();
        rows.sort_by(|a, b| (a.0.as_str(), a.1.as_str()).cmp(&(b.0.as_str(), b.1.as_str())));
        let total = rows.len() as u64;
        let start = (page.saturating_sub(1) as usize).saturating_mul(page_size as usize);
        let items = rows
            .into_iter()
            .skip(start)
            .take(page_size as usize)
            .map(|(_, _, node)| node)
            .collect();
        Ok((items, total))
    }

    /// `GET /wikis/:id/edges` — ordered by the edge identity, same page shape.
    pub fn list_wiki_edges(
        &self,
        wiki_id: &WikiId,
        page: u64,
        page_size: u64,
    ) -> SpikeResult<(Vec<Edge>, u64)> {
        self.require_wiki(wiki_id)?;
        if page < 1 || !(1..=100).contains(&page_size) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "page must be >= 1 and page_size must be in 1..=100".into(),
            )));
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (e:Edge {wiki_id: $wiki}) \
             RETURN e.edge_id AS id, e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, \
                    e.tgt_node AS tn, e.kind AS kind, e.state AS state, \
                    e.cross_wiki AS cross, e.relation_type AS rt ORDER BY id",
            p,
        )?;
        let mut rows: Vec<(String, Edge)> = r
            .rows
            .iter()
            .map(|row| {
                (
                    as_str(&row[0]).unwrap_or_default(),
                    edge_from_row(&row[1..]),
                )
            })
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        let total = rows.len() as u64;
        let start = (page.saturating_sub(1) as usize).saturating_mul(page_size as usize);
        let items = rows
            .into_iter()
            .skip(start)
            .take(page_size as usize)
            .map(|(_, edge)| edge)
            .collect();
        Ok((items, total))
    }

    // ------------------------------------------------------------------
    // `WIKI-EXPORT` — the per-wiki graph export (`GET /wikis/:id/export`,
    // `route_bijection()` row 45; `docs/specs/wiki-export-review.md`)
    // ------------------------------------------------------------------

    /// **WX-3 — the committed change head, read on the caller's connection.**
    ///
    /// `max(Meta{name:'head'}.seq, max(:Change.seq))` — the same pair (and the
    /// same `max`) [`Self::restore_change_meta`] restores from at open, so a
    /// **trimmed** `:Change` row can never rewind it. `write_change_on` writes
    /// the row **and** the head inside the writer's transaction, so a commit on
    /// the served surface that changes a byte the watermark claims cannot land
    /// without moving this value.
    ///
    /// **`commit_epoch()`/`last_token()` is deliberately NOT used** (F-1): that
    /// is an `AtomicU64` written by `record_bookmark` **after** the commit and
    /// seeded from the change head at open, so it can overstate a page and is
    /// not monotone across a restart.
    ///
    /// **A read failure is propagated, not swallowed:** a fenced handle or a
    /// storage error must reach the caller as the §11 `persistence_unavailable`
    /// (503), never as a silent `0` that would let a page claim a state it did
    /// not read (a `0 == 0` sandwich would then "agree" with no content read).
    fn export_watermark_on(&self, c: &mut relate::Connection) -> SpikeResult<u64> {
        let mut head: u64 = 0;
        let r = self.engine.write(
            c,
            "MATCH (m:Meta {name: 'head'}) RETURN m.seq AS seq",
            BTreeMap::new(),
        )?;
        if let Some(seq) = r.rows.first().and_then(|row| as_i64(&row[0])) {
            head = head.max(seq.max(0) as u64);
        }
        let r = self.engine.write(
            c,
            "MATCH (h:Change) RETURN coalesce(max(h.seq), 0) AS seq",
            BTreeMap::new(),
        )?;
        if let Some(seq) = r.rows.first().and_then(|row| as_i64(&row[0])) {
            head = head.max(seq.max(0) as u64);
        }
        Ok(head)
    }

    /// **OW-14/OW-15 — this wiki's annotation rows as `instance` items.**
    ///
    /// The set is the wiki's own annotation rows, read through the per-wiki
    /// accessor's labels (OW-9), and the order is the pinned
    /// `(entity, type, documentId, nodeId|edgeKey)`. It is the same set and the
    /// same order `GET /ontology/instances?wikiId=…&type=…` serves, family by
    /// family: documents, then facts, then instances (the caller concatenates in
    /// that order). `:instance` rows are the only family the commit watermark
    /// does not claim (an annotation writes no `:Change` row — OW-6), which is
    /// why the page carries the second token `ontology_version` (OW-14/H-2).
    ///
    /// A wiki with no declared type (hence no annotation it could own) scans
    /// nothing and returns no item — the kind is additive, absent rather than
    /// empty.
    fn export_wiki_instances_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
    ) -> SpikeResult<Vec<ExportItem>> {
        let term = wiki_term(wiki).unwrap_or_default();
        // Distinct `(entity, type)` declarations in this wiki, ordered by the
        // pinned tuple's first two terms. A type declared as both a node and a
        // relationship is two declarations and two scans, in `node` then
        // `relationship` order.
        let mut pairs: Vec<(OntologyEntity, String)> = self
            .ontology_types()
            .into_iter()
            .filter(|d| d.wiki_id == wiki)
            .map(|d| (d.entity, d.name))
            .collect();
        pairs.sort();
        pairs.dedup();
        let mut keyed: Vec<(String, ExportItem)> = Vec::new();
        for (entity, type_name) in pairs {
            let mut declarations: Vec<OntologyPropertyDeclaration> = self
                .ontology_properties()
                .into_iter()
                .filter(|d| d.wiki_id == wiki && d.entity == entity && d.type_name == type_name)
                .collect();
            declarations.sort_by(|a, b| a.name.cmp(&b.name));
            let mut names: Vec<String> = declarations.iter().map(|d| d.name.clone()).collect();
            names.sort();
            names.dedup();
            let label = wiki_annotation_label(&term, entity, &type_name);
            let mut projected: Vec<String> = vec![
                "v.entity AS entity".to_string(),
                "v.doc_id AS doc_id".to_string(),
                "v.node_id AS node_id".to_string(),
                "v.src_doc AS src_doc".to_string(),
                "v.src_node AS src_node".to_string(),
                "v.tgt_doc AS tgt_doc".to_string(),
                "v.tgt_node AS tgt_node".to_string(),
                "v.kind AS kind".to_string(),
                "v.relation_type AS relation_type".to_string(),
            ];
            for (index, name) in names.iter().enumerate() {
                projected.push(format!("v.{name} AS p{index}"));
            }
            let mut params = BTreeMap::new();
            params.insert("entity".to_string(), Value::String(entity.as_str().into()));
            let query = format!(
                "MATCH (v:{label}) WHERE v.entity = $entity RETURN {} \
                 ORDER BY v.doc_id, v.node_id, v.src_doc, v.src_node, \
                          v.tgt_doc, v.tgt_node, v.kind, v.relation_type",
                projected.join(", ")
            );
            let rows = self.engine.write(c, &query, params)?;
            for row in &rows.rows {
                let doc = as_str(&row[1]).unwrap_or_default();
                let node = as_str(&row[2]).unwrap_or_default();
                // **OW-14 / OW-S2b (AR2-16)** — re-sort in Rust by the pinned
                // `(entity, type, documentId, nodeId|edgeKey)` tuple, exactly as
                // the document and fact families re-sort their id lists. The
                // engine's `ORDER BY` is the same order, but the export does not
                // trust it: the cursor's addressing depends on it.
                let mut key = format!("{}\u{0}{type_name}\u{0}", entity.as_str());
                let identity = match entity {
                    OntologyEntity::Node => {
                        key.push_str(&doc);
                        key.push('\u{0}');
                        key.push_str(&node);
                        OntologyIdentity::Node {
                            document_id: doc,
                            node_id: node,
                        }
                    }
                    OntologyEntity::Relationship => {
                        let edge = EdgeIdRef {
                            source_document_id: DocumentId(doc),
                            source_node_id: NodeId(node),
                            target_document_id: DocumentId(as_str(&row[5]).unwrap_or_default()),
                            target_node_id: NodeId(as_str(&row[6]).unwrap_or_default()),
                            kind: parse_edge_kind(&as_str(&row[7]).unwrap_or_default()),
                            relation_type: as_str(&row[8]),
                        };
                        for term in [
                            &edge.source_document_id.0,
                            &edge.source_node_id.0,
                            &edge.target_document_id.0,
                            &edge.target_node_id.0,
                        ] {
                            key.push_str(term);
                            key.push('\u{0}');
                        }
                        key.push_str(edge_kind_str(edge.kind));
                        key.push('\u{0}');
                        key.push_str(edge.relation_type.as_deref().unwrap_or(""));
                        OntologyIdentity::Relationship(edge)
                    }
                };
                let mut properties = BTreeMap::new();
                for declaration in &declarations {
                    let index = names
                        .iter()
                        .position(|name| name == &declaration.name)
                        .expect("a projected property name");
                    properties.insert(
                        declaration.name.clone(),
                        stored_value_to_json(&row[9 + index]),
                    );
                }
                keyed.push((
                    key,
                    ExportItem::Instance {
                        entity,
                        type_name: type_name.clone(),
                        identity: identity.to_wire(),
                        properties,
                        wiki_id: wiki.to_string(),
                    },
                ));
            }
        }
        // The pinned order, enforced here rather than assumed from the engine.
        keyed.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(keyed.into_iter().map(|(_, item)| item).collect())
    }

    /// **WX-3/WX-7 — one page of the per-wiki export.**
    ///
    /// The page is built in the order **token → content → token** on **one**
    /// connection: `w1 = ` the committed head, then the page's content (the wiki
    /// record, the two ordered id lists that fix the item stream, and the window
    /// of items — one document read at a time), then `w2`. The token is reported
    /// **only when `w1 == w2`**: a commit that lands inside the window triggers
    /// a bounded retry ([`EXPORT_SNAPSHOT_ATTEMPTS`] attempts) and then the
    /// honest `retry: true` outcome — never a `503` (F-13/S-EX-11).
    ///
    /// **An item that disappears inside the window is the same outcome
    /// (E1b/H-1).** A served delete that commits between the ordered id-list
    /// read and the item body read leaves a row the page may not serve; that is
    /// *the window moving*, so the attempt is answered `retry` (the loop re-runs
    /// against fresh lists and the honest `200 {retry:true, …}` stands after the
    /// bound), **not** the FS-9 `502`. `502` stays reserved for a row that is
    /// there and cannot be decoded.
    ///
    /// No transaction wraps the page and none wraps a document (N-2(a)): a
    /// document write is a change-rowing **served** mutation, so it cannot land
    /// inside a window where `w1 == w2` — the sandwich, not a transaction, is
    /// what excludes the tear. Nothing is written: no `:Change` row, no cursor
    /// advance, no lock held past the call.
    ///
    /// The item stream is **documents** (`document_id` ascending, the store's
    /// string order) then **facts** (`fact_key` ascending), in **one** ordinal
    /// space: a cursor at ordinal *n* resumes at item *n* of the concatenation
    /// (WX-4/WX-7/WX-8).
    pub fn export_wiki_page(
        &self,
        wiki_id: &WikiId,
        query: &ExportQuery,
    ) -> SpikeResult<ExportPage> {
        self.export_page_attempts
            .store(0, std::sync::atomic::Ordering::Release);
        let mut last = None;
        for _ in 0..EXPORT_SNAPSHOT_ATTEMPTS {
            self.export_page_attempts
                .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            let page = self.export_wiki_page_once(wiki_id, query)?;
            if !page.retry {
                return Ok(page);
            }
            last = Some(page);
        }
        // The window never closed: nothing was served, so nothing is claimed.
        // The same cursor comes back and the consumer must not read it as
        // progress (WX-7). `EXPORT_SNAPSHOT_ATTEMPTS` is at least one, so a
        // retry page is always in hand here.
        last.ok_or(SpikeError::Store(StoreError::EngineError))
    }

    fn export_wiki_page_once(
        &self,
        wiki_id: &WikiId,
        query: &ExportQuery,
    ) -> SpikeResult<ExportPage> {
        let mut c = self.engine.connection()?;
        self.require_wiki_on(&mut c, wiki_id)?;

        // --- token (WX-3) ---------------------------------------------------
        let w1 = self.export_watermark_on(&mut c)?;
        // **OW-14/OW-S2b (AR2-01) — the second token is read BEFORE the content.**
        // An annotation (or declaration) landing between this read and the tail
        // changes `o2`, and the page retries; it can never serve `items` read at
        // one version with another version's token.
        let o1 = self.export_ontology_version(&wiki_id.0);
        // E1b/H-3: the seam makes the store "move" for this attempt. It is a
        // *reading* only — the next attempt reads the real head again.
        let window_moves = self
            .export_window_move_attempts
            .try_update(
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
                |left| left.checked_sub(1),
            )
            .is_ok();

        // --- content --------------------------------------------------------
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let wiki_row = self.engine.write(
            &mut c,
            "MATCH (w:Wiki {wiki_id: $wiki}) RETURN w.wiki_id AS id, w.name AS name",
            p.clone(),
        )?;
        let Some(row) = wiki_row.rows.first() else {
            return Err(SpikeError::Store(StoreError::WikiNotFound));
        };
        let wiki = Wiki {
            wiki_id: WikiId(as_str(&row[0]).unwrap_or_default()),
            name: as_str(&row[1]).unwrap_or_default(),
        };

        // The two ordered id lists fix the item stream's ordinals. Only ids are
        // materialised here; a document's bytes are read one at a time below.
        let documents = self.engine.write(
            &mut c,
            "MATCH (d:Doc {wiki_id: $wiki}) RETURN d.doc_id AS id ORDER BY id",
            p.clone(),
        )?;
        let mut document_ids: Vec<String> = documents
            .rows
            .iter()
            .filter_map(|row| as_str(&row[0]))
            .collect();
        document_ids.sort_unstable();
        // The same home-document join the E1 fact read uses, so the export's
        // fact set and `counts.facts` agree with `GET /wikis/:id/facts`.
        let facts = self.engine.write(
            &mut c,
            "MATCH (f:Fact {wiki_id: $wiki}) MATCH (d:Doc {doc_id: f.document_id}) \
             RETURN f.fact_key AS key ORDER BY key",
            p,
        )?;
        let mut fact_keys: Vec<String> = facts
            .rows
            .iter()
            .filter_map(|row| as_str(&row[0]))
            .collect();
        fact_keys.sort_unstable();

        // OW-14/OW-15 — the third item family. It is materialised in full
        // because the item ordinal fixes the whole stream's addressing (the
        // same reason the document/fact id lists are): the window is sliced
        // from it below. Annotations are read through the per-wiki accessor's
        // labels, in the pinned `(entity, type, documentId, nodeId|edgeKey)`
        // order.
        let instances = self.export_wiki_instances_on(&mut c, &wiki_id.0)?;

        let documents_total = document_ids.len();
        let facts_total = fact_keys.len();
        let instances_total = instances.len();
        let total = documents_total + facts_total + instances_total;
        let families_done = documents_total + facts_total;

        // WX-7: a cursor whose watermark differs from the freshly-read one
        // restarts at ordinal 0; an ordinal at/past the end is an empty,
        // complete page (never a 404/416).
        let start = match query.cursor {
            Some(cursor) if cursor.watermark == w1 => {
                usize::try_from(cursor.ordinal).unwrap_or(usize::MAX)
            }
            _ => 0,
        }
        .min(total);
        let end = start.saturating_add(query.limit as usize).min(total);

        let mut items: Vec<ExportItem> = Vec::with_capacity(end - start);
        // E1b/H-1: a row that is **gone** between the ordered id list and the
        // body read is the window moving (a served delete committed), not an
        // unreadable row — the `torn` flag retries instead of answering 502.
        let mut torn = false;
        let document_stop = end.min(documents_total);
        for id in &document_ids[start.min(documents_total)..document_stop] {
            // One document at a time — never the wiki (INV-EX-4/G6).
            //
            // E1b/H-3: the seam stands where a served delete would — the row is
            // gone by the time the body is read, so the `None` arm below is the
            // one under test.
            let document = if self.take_export_row_vanish_for_test() {
                None
            } else {
                self.get_document_on(&mut c, &DocumentId(id.clone()))?
            };
            let Some(document) = document else {
                torn = true;
                break;
            };
            let value = serde_json::to_value(&document)
                .map_err(|_| SpikeError::Store(StoreError::EngineError))?;
            items.push(ExportItem::Document { document: value });
        }

        let fact_start = start.saturating_sub(documents_total).min(facts_total);
        let fact_stop = end.saturating_sub(documents_total).min(facts_total);
        if !torn && fact_start < fact_stop {
            let mut window: Vec<Fact> = Vec::with_capacity(fact_stop - fact_start);
            for key in &fact_keys[fact_start..fact_stop] {
                let mut fk = BTreeMap::new();
                fk.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
                fk.insert("key".to_string(), Value::String(key.as_str().into()));
                let r = self.engine.write(
                    &mut c,
                    "MATCH (f:Fact {wiki_id: $wiki, fact_key: $key}) \
                     RETURN f.fact_key AS key, f.value AS value, f.document_id AS doc, \
                            f.node_id AS node, f.updated_at AS updated, f.citations AS cites, \
                            f.auth_source AS src, f.auth_authority AS auth",
                    fk,
                )?;
                let Some(row) = r.rows.first() else {
                    // The same E1b/H-1 rule as the document window: a fact row
                    // that vanished inside the window is a moved window.
                    torn = true;
                    break;
                };
                window.push(fact_from_row(row));
            }
            if !torn {
                // The E1 projection's two batched inputs: the cited documents'
                // wikis (one lookup) and the attestation records at the window's
                // candidate coordinates (one lookup on this same connection).
                // **E1b/M-1:** both run on the page's own connection — the
                // sandwich may not open a second one between its two reads.
                let cited = self.wiki_ids_for_documents_on(
                    &mut c,
                    &crate::facts::citation_documents(&window),
                )?;
                let mut coordinates: Vec<(DocumentId, NodeId)> = Vec::new();
                for fact in &window {
                    coordinates.extend(crate::facts::attestation_candidates(fact));
                }
                let attestations = self.attestations_at_on(&mut c, &coordinates)?;
                for fact in &window {
                    let view = crate::facts::project_fact_attested(
                        wiki_id,
                        &cited,
                        fact,
                        crate::facts::attestation_of(wiki_id, fact, &attestations),
                    );
                    items.push(ExportItem::Fact { fact: view });
                }
            }
        }

        // OW-14/OW-15 — the instance window. The family sits after documents and
        // facts in the one ordinal space, in the pinned order.
        if !torn {
            let instance_start = start.saturating_sub(families_done).min(instances_total);
            let instance_stop = end.saturating_sub(families_done).min(instances_total);
            items.extend(instances[instance_start..instance_stop].iter().cloned());
        }

        // --- the wiki's validity snapshot and its ontology block (OW-14/H-9) --
        // The snapshot runs the §6.4 sweep into a local value when the registry is
        // dirty and **never** clears the flag or overwrites the cached list
        // (T-OW-50). The block is this wiki's registry, in the block's own
        // snake_case spelling, built at `o1` — the version the content was read
        // under. `ontology_version` is its `version`, the page's second token.
        let (valid, errors) = self.validity_snapshot_on(&mut c, &wiki_id.0)?;
        let ontology = self.export_ontology_for(&wiki_id.0, o1, valid, errors)?;
        let ontology_version = ontology.version;

        // --- token again (WX-3) ---------------------------------------------
        let w2 = self.export_watermark_on(&mut c)?;
        // E1b/H-3: the seam's bump lands on the second reading, exactly where a
        // commit inside the window would.
        let w2 = if window_moves {
            w2.saturating_add(1)
        } else {
            w2
        };
        // **OW-14/OW-S2b (AR2-01) — the second token's tail read.** An annotation
        // (or declaration) committing inside the build moves `o2` while `w2` may
        // equal `w1`; that is the *ontology* window moving, so the page retries
        // rather than pairing stale `items` with the new token.
        let mut o2 = self.export_ontology_version(&wiki_id.0);
        if self.take_export_ontology_move_for_test() {
            o2 = o2.saturating_add(1);
        }

        let counts = ExportCounts {
            documents: documents_total as u64,
            facts: facts_total as u64,
            instances: instances_total as u64,
        };

        let retry = w1 != w2 || o1 != o2 || torn;
        let cursor = if !retry && end < total {
            Some(format!("{w1}:{end}"))
        } else {
            None
        };
        let (watermark, complete) = if retry {
            // The store moved under this page (or a row in it vanished): nothing
            // is served, the request's own cursor comes back, and the consumer
            // must not treat it as progress (WX-7/S-EX-11).
            (w2.to_string(), false)
        } else {
            (w1.to_string(), end >= total)
        };
        Ok(ExportPage {
            format: EXPORT_FORMAT,
            format_version: EXPORT_FORMAT_VERSION,
            wiki_id: wiki_id.0.clone(),
            wiki,
            watermark,
            ontology_version,
            limit: query.limit,
            cursor: if retry {
                query
                    .cursor
                    .as_ref()
                    .map(|cursor| format!("{}:{}", cursor.watermark, cursor.ordinal))
            } else {
                cursor
            },
            complete,
            retry,
            counts,
            ontology,
            items: if retry { Vec::new() } else { items },
        })
    }

    /// One attempt of [`Self::export_row_vanish_for_test`]'s seam: `true` when
    /// this attempt must treat the window as moved.
    fn take_export_row_vanish_for_test(&self) -> bool {
        self.export_row_vanish_attempts
            .try_update(
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
                |left| left.checked_sub(1),
            )
            .is_ok()
    }

    /// One attempt of [`Self::force_export_ontology_move_for_test`]'s seam: `true`
    /// when this attempt's second ontology-version read must stand one higher.
    fn take_export_ontology_move_for_test(&self) -> bool {
        self.export_ontology_move_attempts
            .try_update(
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
                |left| left.checked_sub(1),
            )
            .is_ok()
    }

    /// Record one change event carrying the landed frame's metadata (`wikiId`,
    /// `nodeIds`, `edgeIds`, ISO `timestamp`). U2b: the row is written in its
    /// **own** transaction with its `seq` stamped from that commit's bookmark,
    /// so the returned value equals the row's `seq` and the feed's cursor.
    ///
    /// relate rejects nested list properties, so the two id arrays are stored as
    /// JSON text and parsed back on read.
    pub fn record_change(
        &self,
        kind: &str,
        wiki_id: Option<&str>,
        node_ids: &[String],
        edge_ids: &[String],
    ) -> SpikeResult<u64> {
        let _guard = self.change_lock.lock().unwrap();
        let req = self.next_change_req(ChangeSpec {
            kind: kind.to_string(),
            wiki_id: wiki_id.map(str::to_string),
            node_ids: node_ids.to_vec(),
            edge_ids: edge_ids.to_vec(),
        });
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<()> {
            self.write_change_on(&mut c, &req)?;
            Ok(())
        })();
        if let Err(e) = outcome {
            let _ = c.rollback();
            return Err(e);
        }
        let cut = self.trim_changes_on(&mut c, req.predicted)?;
        let bookmark = self.commit(&mut c)?;
        self.finish_change(&req, bookmark, cut)
    }

    /// The landed `epoch()` analogue: the latest recorded change sequence. An
    /// unchanged value means nothing was appended, so an open subscription can
    /// skip its tail scan (one atomic load per interval while caught up).
    pub fn change_epoch(&self) -> u64 {
        self.change_epoch.load(std::sync::atomic::Ordering::Acquire)
    }

    /// The retained change rows after `since` (exclusive), in sequence order,
    /// with the landed frame's metadata.
    pub fn changes_since(&self, since: u64) -> SpikeResult<Vec<ChangeRow>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("since".to_string(), Value::Int(since as i64));
        let r = self.engine.write(
            &mut c,
            "MATCH (h:Change) WHERE h.seq > $since RETURN h.seq AS seq, h.wiki_id AS wiki_id, \
             h.kind AS kind, h.node_ids AS node_ids, h.edge_ids AS edge_ids, h.at AS at \
             ORDER BY seq",
            p,
        )?;
        Ok(r.rows
            .iter()
            .filter_map(|row| {
                Some(ChangeRow {
                    seq: as_i64(&row[0])? as u64,
                    wiki_id: as_str(&row[1]),
                    kind: as_str(&row[2]).unwrap_or_default(),
                    node_ids: parse_id_array(as_str(&row[3]).as_deref()),
                    edge_ids: parse_id_array(as_str(&row[4]).as_deref()),
                    timestamp: as_str(&row[5]).unwrap_or_default(),
                })
            })
            .collect())
    }

    /// The retained-window floor: the highest change sequence discarded by the
    /// retention policy (0 when nothing has been trimmed).
    pub fn retention_floor(&self) -> u64 {
        self.change_floor.load(std::sync::atomic::Ordering::Acquire)
    }

    /// Retain at most `n` change rows (0 = unbounded). The bound is applied by
    /// the mutation's own transaction (C-3), never by a separate commit.
    pub fn set_change_retention(&self, n: u64) {
        self.change_retention
            .store(n, std::sync::atomic::Ordering::Release);
    }

    /// The current change cursor (the latest recorded change's sequence).
    pub fn change_cursor(&self) -> SpikeResult<u64> {
        let mut c = self.engine.connection()?;
        let r = self.engine.write(
            &mut c,
            "MATCH (h:Change) RETURN coalesce(max(h.seq), 0) AS seq",
            BTreeMap::new(),
        )?;
        Ok(r.rows.first().and_then(|row| as_i64(&row[0])).unwrap_or(0) as u64)
    }

    // ------------------------------------------------------------------
    // ragQuery / ragStream / audit / status
    // ------------------------------------------------------------------

    /// The landed option validation, exposed for the `RagStore` façade: the
    /// validation errors (400) must surface **before** the READY gate (503), the
    /// same order the legacy store applies. Total over the landed option set.
    pub fn validate_query(&self, query: &str, options: &RagQueryOptions) -> Result<(), StoreError> {
        match validate_rag_options(query, options) {
            Ok(()) => Ok(()),
            Err(SpikeError::Store(e)) => Err(e),
            Err(_) => Err(StoreError::EngineError),
        }
    }

    /// FS-9 / §11 **malformed result**: no `RagResultItem.score` may leave the
    /// engine unless it is finite. A `NaN`/`±inf` score would serialize as JSON
    /// `null` (measured on serde_json 1.0.151 — `to_value` coerces non-finite
    /// f64 rather than erroring), silently violating §4.5's `score: number`
    /// shape; the engine boundary rejects it here as `StoreError::EngineError`
    /// (502 / `engine_error`) instead (P-9). This is the one pre-emission check
    /// every mode/leg runs — flat/vector scores come from relate's hit rows (a
    /// zero-norm or under/overflowing cosine is non-finite), graph/hybrid
    /// literals are finite by construction. O(n) over the already-merged result
    /// set, outside every per-item hot loop.
    fn ensure_finite_scores(results: &[RagResultItem]) -> SpikeResult<()> {
        if results.iter().any(|r| !r.score.is_finite()) {
            return Err(SpikeError::Store(StoreError::EngineError));
        }
        Ok(())
    }

    pub async fn rag_query(
        &self,
        query: &str,
        options: &RagQueryOptions,
        provider: Option<&dyn EmbeddingProvider>,
    ) -> SpikeResult<RagResult> {
        validate_rag_options(query, options)?;
        let mode = options.mode.unwrap_or(QueryMode::Flat);
        let top_k = options.top_k.unwrap_or(10) as usize;

        // §4.5.3 multi-query fan-out (HIGH-4): when `multiQuery: {enabled, n}` is
        // on, deterministically expand the query into `n` variants and run the
        // chosen mode for each. The merge is by stable `(documentId, nodeId)`
        // identity in first-seen order; citations are merged and deduped by the
        // same rule; the trace is the first variant's. This is the landed legacy
        // algorithm (git 7cd23b8^:src/store/mod.rs, `expand_query_variants` /
        // `term_popularity` and `rag_query`'s fan-out/merge) ported to the
        // adapter's graph/vector/lexical legs.
        let variants: Vec<String> = match options.multi_query {
            Some(mq) if mq.enabled => self.expand_query_variants(query, mq.n, options)?,
            _ => vec![query.to_string()],
        };

        // The graph leg's inputs do not depend on the query text, so build the
        // read snapshot once per `ragQuery` and reuse it across every variant and
        // across the hybrid leg — never once per leg-per-variant.
        let graph_snapshot = if matches!(mode, QueryMode::Graph | QueryMode::Hybrid) {
            Some(self.load_graph_snapshot()?)
        } else {
            None
        };

        let mut merged_results: Vec<RagResultItem> = Vec::new();
        let mut merged_citations: Vec<(DocumentId, NodeId)> = Vec::new();
        let mut seen: HashSet<(DocumentId, NodeId)> = HashSet::new();
        let mut seen_citations: HashSet<(DocumentId, NodeId)> = HashSet::new();
        let mut blocked_any: Vec<BlockedBy> = Vec::new();
        let mut trace: Option<RagTrace> = None;

        for variant in &variants {
            let (results, variant_trace, citations, blocked) = self
                .run_query_variant(
                    variant,
                    mode,
                    top_k,
                    options,
                    provider,
                    graph_snapshot.as_ref(),
                )
                .await?;
            if trace.is_none() {
                trace = Some(variant_trace);
            }
            for item in results {
                if seen.insert((item.document_id.clone(), item.node_id.clone())) {
                    merged_results.push(item);
                }
            }
            for citation in citations {
                if seen_citations.insert(citation.clone()) {
                    merged_citations.push(citation);
                }
            }
            blocked_any.extend(blocked);
        }
        let trace = trace.expect("every mode produces a trace");

        // §4.5.3 compression is applied **once**, after the merge, against the
        // caller's query (never per variant), exactly as the legacy pipeline.
        let results = self.apply_compression(
            merged_results,
            query,
            options.compression.unwrap_or(crate::CompressionMode::None),
        );
        // `blocked_by` only surfaces when the merged (compressed) result set is
        // empty and at least one variant was blocked (§4.5.2).
        let blocked_by = if results.is_empty() && !blocked_any.is_empty() {
            Some(blocked_any)
        } else {
            None
        };
        let results = self.apply_expand(results, options);
        let result = RagResult {
            query: query.to_string(),
            results,
            engine: "gnosis".into(),
            citations: merged_citations,
            trace,
            blocked_by,
        };
        // FS-9: reject a malformed (non-finite-score) result before it is
        // audited or returned — never a panic in `encode_result`.
        Self::ensure_finite_scores(&result.results)?;
        self.append_audit(query, options, mode, result.results.len() as u64)?;
        Ok(result)
    }

    /// Run exactly one query variant for the chosen mode, returning its results,
    /// trace, citations and blocked set. `mode: Hybrid` populates `citations`
    /// from its graph leg (the union of the legs' cited `(documentId, nodeId)`;
    /// the lexical/vector legs cite nothing), matching Graph mode's dedup rule.
    #[allow(clippy::type_complexity)]
    async fn run_query_variant(
        &self,
        query: &str,
        mode: QueryMode,
        top_k: usize,
        options: &RagQueryOptions,
        provider: Option<&dyn EmbeddingProvider>,
        graph_snapshot: Option<&GraphSnapshot>,
    ) -> SpikeResult<(
        Vec<RagResultItem>,
        RagTrace,
        Vec<(DocumentId, NodeId)>,
        Vec<BlockedBy>,
    )> {
        let wiki = options.wiki_id.as_ref();
        let wiki_str = wiki.map(|w| w.0.as_str());
        match mode {
            QueryMode::Graph => {
                let snapshot = graph_snapshot.expect("graph mode builds its snapshot");
                let (results, steps, citations, blocked_by) = self.graph_query_from_snapshot(
                    snapshot,
                    wiki,
                    options.max_hops.unwrap_or(3),
                    top_k,
                )?;
                Ok((
                    results,
                    RagTrace::Graph(steps),
                    citations,
                    blocked_by.unwrap_or_default(),
                ))
            }
            QueryMode::Flat => {
                let hits = self.engine.bm25_opt(wiki_str, query, top_k)?;
                let results = hits
                    .into_iter()
                    .map(|h| self.item_with_snippet(h))
                    .collect();
                let trace = RagTrace::Flat(TraceDescriptor {
                    mode,
                    engine: "gnosis".into(),
                    top_k: top_k as u64,
                    source: Source::Local,
                });
                Ok((results, trace, Vec::new(), Vec::new()))
            }
            QueryMode::Vector => {
                let provider =
                    provider.ok_or(SpikeError::Store(StoreError::EmbeddingUnavailable))?;
                let qvec = embed_query(self, query, options, provider).await?;
                // §4.5.3a.3: `binaryFirstPass` takes the coarse-to-fine path —
                // Hamming over the `binary` field narrows the pool, then the full
                // cosine re-ranks it. The default path is unchanged.
                let hits = if options.binary_first_pass == Some(true) {
                    self.engine.vector_binary_first_pass(
                        wiki_str,
                        &qvec,
                        top_k,
                        binary_candidate_pool(options, top_k),
                    )?
                } else {
                    self.engine.vector_opt(wiki_str, &qvec, top_k)?
                };
                let results = hits
                    .into_iter()
                    .map(|h| self.item_with_snippet(h))
                    .collect();
                let trace = RagTrace::Vector(TraceDescriptor {
                    mode,
                    engine: "gnosis".into(),
                    top_k: top_k as u64,
                    source: Source::Local,
                });
                Ok((results, trace, Vec::new(), Vec::new()))
            }
            QueryMode::Hybrid => {
                let snapshot = graph_snapshot.expect("hybrid mode builds its snapshot");
                let (graph_results, _steps, graph_citations, graph_blocked) = self
                    .graph_query_from_snapshot(
                        snapshot,
                        wiki,
                        options.max_hops.unwrap_or(3),
                        top_k,
                    )?;
                let graph: Vec<(String, String)> = graph_results
                    .iter()
                    .map(|r| (r.document_id.0.clone(), r.node_id.0.clone()))
                    .collect();
                let lexical = self.engine.bm25_opt(wiki_str, query, top_k)?;
                let mut lists = vec![
                    graph,
                    lexical
                        .iter()
                        .map(|h| (h.document_id.clone(), h.node_id.clone()))
                        .collect(),
                ];
                // The landed hybrid degrades the vector leg to empty when the
                // provider is absent; it is not a query failure.
                if let Some(p) = provider {
                    let qvec = embed_query(self, query, options, p).await?;
                    let dense = if options.binary_first_pass == Some(true) {
                        self.engine.vector_binary_first_pass(
                            wiki_str,
                            &qvec,
                            top_k,
                            binary_candidate_pool(options, top_k),
                        )?
                    } else {
                        self.engine.vector_opt(wiki_str, &qvec, top_k)?
                    };
                    lists.push(
                        dense
                            .iter()
                            .map(|h| (h.document_id.clone(), h.node_id.clone()))
                            .collect(),
                    );
                }
                let fused = rrf(&lists, top_k);
                let score = 1.0 / 61.0;
                let results = fused
                    .into_iter()
                    .map(|(d, n)| RagResultItem {
                        snippet: self
                            .node_value_opt(&d, &n)
                            .unwrap_or_default()
                            .unwrap_or_default(),
                        document_id: DocumentId(d),
                        node_id: NodeId(n),
                        score,
                        source: Source::Local,
                        parent: None,
                        stale: None,
                    })
                    .collect();
                let trace = RagTrace::Hybrid(HybridTrace {
                    mode,
                    engine: "gnosis".into(),
                    legs: vec!["graph".into(), "vector".into(), "lexical".into()],
                    top_k: top_k as u64,
                    source: Source::Local,
                });
                Ok((
                    results,
                    trace,
                    graph_citations,
                    graph_blocked.unwrap_or_default(),
                ))
            }
        }
    }

    /// §4.5.3 multi-query expansion (HIGH-4) — the landed legacy algorithm
    /// (`git 7cd23b8^:src/store/mod.rs`, `expand_query_variants`): fan the query
    /// out into `n` variants (the query + successive document-popularity
    /// expansion terms), excluding terms already present. An expansion with
    /// nothing distinct to add (`n > 1`) → `MultiQueryExpansionFailed` (FS-19);
    /// otherwise the last variant pads to `n`.
    fn expand_query_variants(
        &self,
        query: &str,
        n: u64,
        options: &RagQueryOptions,
    ) -> SpikeResult<Vec<String>> {
        let n = n.max(1) as usize;
        let mut variants = vec![query.to_string()];
        if n <= 1 {
            return Ok(variants);
        }
        let mut used: HashSet<String> = tokenize(query).into_iter().collect();
        let ranked =
            self.term_popularity(options.wiki_id.as_ref(), options.filters.as_ref(), &used)?;
        let mut current = query.to_string();
        let mut added = false;
        for (term, _) in ranked {
            if variants.len() >= n {
                break;
            }
            current = format!("{} {}", current, term);
            used.insert(term);
            variants.push(current.clone());
            added = true;
        }
        // Real multi-query failure path: with n > 1 and no distinct term to fan
        // out to, the expansion cannot run → `MultiQueryExpansionFailed` (FS-19).
        if !added {
            return Err(SpikeError::Store(StoreError::MultiQueryExpansionFailed));
        }
        while variants.len() < n {
            variants.push(current.clone());
        }
        Ok(variants)
    }

    /// §4.5.3 — the deterministically-ranked indexable terms of the (optional)
    /// wiki's candidate docs (title/tags/node value/factKey), descending by
    /// frequency (ties alphabetical), excluding `exclude`. The port of the
    /// legacy `term_popularity`; the wiki predicate keeps the expansion honest
    /// (only terms held by documents in the scoped wiki). `filters` is applied
    /// as `node_matches_filters` did: a node participates when its kind matches
    /// and (for edge filters) it owns at least one matching reference edge.
    fn term_popularity(
        &self,
        wiki: Option<&WikiId>,
        filters: Option<&QueryAuditFilters>,
        exclude: &HashSet<String>,
    ) -> SpikeResult<Vec<(String, usize)>> {
        let mut c = self.engine.connection()?;

        // Documents (title + tags), wiki-scoped.
        let mut dp = BTreeMap::new();
        let docs_q = match wiki {
            Some(_) => {
                dp.insert(
                    "wiki".to_string(),
                    Value::String(wiki.map(|w| w.0.clone()).unwrap_or_default().into()),
                );
                "MATCH (d:Doc {wiki_id: $wiki}) RETURN d.doc_id AS id, d.title AS title, d.tags AS tags"
            }
            None => "MATCH (d:Doc) RETURN d.doc_id AS id, d.title AS title, d.tags AS tags",
        };
        let docs = self.engine.write(&mut c, docs_q, dp)?;
        let mut by_doc: HashMap<String, String> = HashMap::new();
        for row in &docs.rows {
            let id = as_str(&row[0]).unwrap_or_default();
            let title = as_str(&row[1]).unwrap_or_default();
            let tags = as_str_list(&row[2]).join(" ");
            by_doc.insert(id, format!("{title} {tags}"));
        }

        // Nodes (kind/value/factKey), wiki-scoped.
        let mut np = BTreeMap::new();
        let nodes_q = match wiki {
            Some(_) => {
                np.insert(
                    "wiki".to_string(),
                    Value::String(wiki.map(|w| w.0.clone()).unwrap_or_default().into()),
                );
                "MATCH (n:N {wiki_id: $wiki}) RETURN n.doc_id AS doc, n.node_id AS id, \
                 n.kind AS kind, n.value AS value, n.fact_key AS fk"
            }
            None => {
                "MATCH (n:N) RETURN n.doc_id AS doc, n.node_id AS id, \
                 n.kind AS kind, n.value AS value, n.fact_key AS fk"
            }
        };
        let nodes = self.engine.write(&mut c, nodes_q, np)?;

        // Edges, wiki-scoped: only needed when an edge filter is set.
        let needs_edges = filters
            .map(|f| f.edge_type.is_some() || f.state.is_some() || f.target.is_some())
            .unwrap_or(false);
        let mut matching_edge_sources: HashSet<(String, String)> = HashSet::new();
        if needs_edges {
            let mut ep = BTreeMap::new();
            let edges_q = match wiki {
                Some(_) => {
                    ep.insert(
                        "wiki".to_string(),
                        Value::String(wiki.map(|w| w.0.clone()).unwrap_or_default().into()),
                    );
                    "MATCH (e:Edge {wiki_id: $wiki}) RETURN e.src_doc AS sd, e.src_node AS sn, \
                     e.tgt_doc AS td, e.tgt_node AS tn, e.kind AS kind, e.state AS state"
                }
                None => {
                    "MATCH (e:Edge) RETURN e.src_doc AS sd, e.src_node AS sn, \
                     e.tgt_doc AS td, e.tgt_node AS tn, e.kind AS kind, e.state AS state"
                }
            };
            let edges = self.engine.write(&mut c, edges_q, ep)?;
            for row in &edges.rows {
                let kind = parse_edge_kind(&as_str(&row[4]).unwrap_or_default());
                if !matches!(kind, EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink) {
                    continue;
                }
                let state = parse_reference_state(&as_str(&row[5]).unwrap_or_default());
                let ok = filters
                    .map(|f| {
                        f.edge_type.map(|et| et == kind).unwrap_or(true)
                            && f.state.map(|st| Some(st) == state).unwrap_or(true)
                            && f.target
                                .as_ref()
                                .map(|(td, tn)| {
                                    as_str(&row[2]).as_deref() == Some(td.0.as_str())
                                        && as_str(&row[3]).as_deref() == Some(tn.0.as_str())
                                })
                                .unwrap_or(true)
                    })
                    .unwrap_or(true);
                if ok {
                    matching_edge_sources.insert((
                        as_str(&row[0]).unwrap_or_default(),
                        as_str(&row[1]).unwrap_or_default(),
                    ));
                }
            }
        }

        let node_kind_filter = filters.and_then(|f| f.node_kind);
        let mut freq: HashMap<String, usize> = HashMap::new();
        for row in &nodes.rows {
            let doc = as_str(&row[0]).unwrap_or_default();
            let id = as_str(&row[1]).unwrap_or_default();
            let Some(text) = by_doc.get_mut(&doc) else {
                continue;
            };
            let kind = parse_node_kind(&as_str(&row[2]).unwrap_or_default());
            if let Some(wanted) = node_kind_filter {
                if kind != wanted {
                    continue;
                }
            }
            if needs_edges && !matching_edge_sources.contains(&(doc.clone(), id)) {
                continue;
            }
            if let Some(v) = as_str(&row[3]) {
                text.push(' ');
                text.push_str(&v);
            }
            if let Some(f) = as_str(&row[4]) {
                text.push(' ');
                text.push_str(&f);
            }
        }

        for text in by_doc.values() {
            for token in tokenize(text) {
                if exclude.contains(&token) {
                    continue;
                }
                *freq.entry(token).or_insert(0) += 1;
            }
        }
        let mut ranked: Vec<(String, usize)> = freq.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Ok(ranked)
    }

    pub async fn rag_stream(
        &self,
        query: &str,
        options: &RagQueryOptions,
        provider: Option<&dyn EmbeddingProvider>,
    ) -> SpikeResult<RagStream> {
        // Validation errors surface before the stream (the landed shape), while a
        // per-query failure becomes an `Error` chunk + `Done`.
        validate_rag_options(query, options)?;
        let outcome = self.rag_query(query, options, provider).await;
        let chunks = match outcome {
            // FS-9: the guard also sits at the emission site, so a `Result`
            // chunk can never carry a non-finite score (the stream contract is
            // an `Error` chunk, never a panic and never a partially-emitted
            // result). `rag_query` already rejects this; the check is the
            // stream's own invariant, not a duplicate path.
            Ok(result) => match Self::ensure_finite_scores(&result.results) {
                Ok(()) => vec![RagChunk::Result(result), RagChunk::Done],
                Err(e) => vec![RagChunk::Error(store_error_of(e)), RagChunk::Done],
            },
            Err(e) => vec![RagChunk::Error(store_error_of(e)), RagChunk::Done],
        };
        Ok(Box::pin(futures::stream::iter(chunks)))
    }

    pub fn get_query_audit_log(&self) -> SpikeResult<Vec<QueryAuditEntry>> {
        let mut c = self.engine.connection()?;
        let r = c.query(
            "MATCH (a:Audit) RETURN a.query AS query, a.filters AS filters, a.mode AS mode, \
             a.result_count AS count, a.timestamp AS ts, a.requester AS requester \
             ORDER BY a.ord",
        )?;
        Ok(r.rows
            .iter()
            .map(|row| QueryAuditEntry {
                query: as_str(&row[0]).unwrap_or_default(),
                filters: as_str(&row[1])
                    .and_then(|s| serde_json::from_str::<QueryAuditFilters>(&s).ok()),
                mode: parse_query_mode(&as_str(&row[2]).unwrap_or_default()),
                result_count: as_i64(&row[3]).unwrap_or(0).max(0) as u64,
                timestamp: as_str(&row[4]).unwrap_or_default(),
                requester: as_str(&row[5]).unwrap_or_default(),
            })
            .collect())
    }

    fn append_audit(
        &self,
        query: &str,
        options: &RagQueryOptions,
        mode: QueryMode,
        result_count: u64,
    ) -> SpikeResult<()> {
        let mut c = self.engine.connection()?;
        let ord = c
            .query("MATCH (a:Audit) RETURN coalesce(max(a.ord), -1) + 1 AS n")?
            .rows
            .first()
            .and_then(|row| as_i64(&row[0]))
            .unwrap_or(0);
        let filters = options
            .filters
            .as_ref()
            .and_then(|f| serde_json::to_string(f).ok())
            .unwrap_or_default();
        let mut p = BTreeMap::new();
        p.insert("q".to_string(), Value::String(query.into()));
        p.insert("f".to_string(), Value::String(filters.as_str().into()));
        p.insert("m".to_string(), Value::String(query_mode_str(mode).into()));
        p.insert("n".to_string(), Value::Int(result_count as i64));
        p.insert("ts".to_string(), Value::String(now().as_str().into()));
        p.insert(
            "r".to_string(),
            Value::String(
                options
                    .requester
                    .clone()
                    .unwrap_or_default()
                    .as_str()
                    .into(),
            ),
        );
        p.insert("ord".to_string(), Value::Int(ord));
        self.engine.write(
            &mut c,
            "CREATE (:Audit {query: $q, filters: $f, mode: $m, result_count: $n, \
                             timestamp: $ts, requester: $r, ord: $ord})",
            p,
        )?;
        Ok(())
    }

    /// The latest recorded **change** sequence (D-2's commit token / the feed's
    /// cursor), if any change landed. Since U1c this is the dedicated journal-entry
    /// counter, not relate's global commit bookmark (which also counts
    /// schema/probe/audit commits and would make the cursor holey).
    pub fn last_token(&self) -> Option<u64> {
        let v = self.change_epoch.load(std::sync::atomic::Ordering::Acquire);
        if v == 0 {
            None
        } else {
            Some(v)
        }
    }

    /// Without a wired provider the landed boot is `UNAVAILABLE` and the vector
    /// leg is not usable (the honesty rule: `vector` is not claimed when the leg
    /// cannot embed). `get_engine_status_with(true)` is the provider-wired read.
    pub fn get_engine_status(&self) -> EngineStatus {
        self.get_engine_status_with(false)
    }

    /// The transport marks a configured-but-unreachable non-core subsystem
    /// (the embedding provider): the landed `Degraded` state, cause
    /// `Unreachable`.
    pub fn set_status_degraded(&self, degraded: bool) {
        self.status_degraded
            .store(degraded, std::sync::atomic::Ordering::Release);
    }

    /// U13b / R-3 — the **additive** `Degraded` cause: the wired provider
    /// answered but failed the boot's capability probe. Kept as its own latch
    /// (rather than folded into `set_status_degraded`) so the two causes carry
    /// distinct, byte-stable `lastError` sentences and no existing call site or
    /// assertion moves. Both latches are derived flags, never data.
    pub fn set_status_unusable(&self, unusable: bool) {
        self.status_unusable
            .store(unusable, std::sync::atomic::Ordering::Release);
    }

    /// **D-41 — the fourth, additive `Degraded` cause:** the store's persisted
    /// vector width differs from the provider's. Set at the durable boot (the
    /// persisted index width vs the measured provider width) and at the
    /// embedding boundary when a provider vector's length differs from the
    /// store's width. It is **never** set by, or cleared by, a provider
    /// reachability outcome: a width mismatch is structural, so it outranks
    /// `Unusable`/`Unreachable` in `status_last_error` and a successful embed
    /// does not clear it.
    pub fn set_status_incompatible(&self, incompatible: bool) {
        self.status_incompatible
            .store(incompatible, std::sync::atomic::Ordering::Release);
    }

    /// **D-41 — the store's vector width** (the persisted index's width on a
    /// durable store; the configured width in memory). The boot compares it with
    /// the provider's measured width.
    pub fn vector_dim(&self) -> usize {
        self.engine.dim()
    }

    /// U14 — the **runtime reachability** latch at the adapter's provider
    /// crossing. A provider embed that fails with `EmbeddingUnavailable`
    /// (FS-13: unreachable/refused/timed-out) marks the configured provider
    /// unreachable, so the status projection reports `Degraded` + the existing
    /// `the configured embedding provider is unreachable` sentence instead of a
    /// green status over a failing leg. A subsequent **successful** embed clears
    /// only this latch.
    ///
    /// It deliberately does **not** clear `set_status_unusable`: that latch is
    /// R-3's boot verdict about the provider's vectors (a capability fact, not a
    /// statement about the last request), so a later success must not erase it.
    /// R-1/R-2 rejections (a provider that answered with an unusable vector) do
    /// not move this latch either — the provider is reachable; the request still
    /// refuses at the boundary. **D-41:** a width mismatch is
    /// `EmbeddingDimensionMismatch`, not `EmbeddingUnavailable`, so it cannot
    /// flip the unreachable latch even by accident; the boundary raises the
    /// distinct `Incompatible` cause instead (`set_status_incompatible`).
    pub(crate) async fn embed_with_latch(
        &self,
        provider: &dyn EmbeddingProvider,
        text: &str,
    ) -> SpikeResult<Vec<f32>> {
        match provider.embed(text).await {
            Ok(vector) => {
                self.set_status_degraded(false);
                Ok(vector)
            }
            Err(e) => {
                if matches!(e, StoreError::EmbeddingUnavailable) {
                    self.set_status_degraded(true);
                }
                Err(SpikeError::Store(e))
            }
        }
    }

    /// The one authority for the `Degraded` sentence. Cause precedence (D-41):
    /// the invalid ontology registry (O5 §6.5, an inconsistent registry blocks
    /// every instance write and needs a repair) over **`Incompatible`** (the
    /// store's persisted vector width differs from the provider's — structural,
    /// so it never clears) over `Unusable` (a wired provider that cannot embed)
    /// over `Unreachable` (a configured provider that does not answer); `None` on
    /// a non-degraded store. The four literals are fixed and byte-stable
    /// (`V-8.2`/`V-8.3`, O5's third sentence and D-41's fourth).
    pub fn status_last_error(&self) -> Option<String> {
        if self.ontology_invalid() {
            return Some("the ontology registry is invalid".to_string());
        }
        let incompatible = self
            .status_incompatible
            .load(std::sync::atomic::Ordering::Acquire);
        if incompatible {
            return Some("the store's vector width does not match the provider's".to_string());
        }
        let unusable = self
            .status_unusable
            .load(std::sync::atomic::Ordering::Acquire);
        let degraded = self
            .status_degraded
            .load(std::sync::atomic::Ordering::Acquire);
        if unusable {
            Some("the configured embedding provider cannot produce usable embeddings".to_string())
        } else if degraded {
            Some("the configured embedding provider is unreachable".to_string())
        } else {
            None
        }
    }

    pub fn get_engine_status_with(&self, embedding: bool) -> EngineStatus {
        let degraded = self
            .status_degraded
            .load(std::sync::atomic::Ordering::Acquire);
        let unusable = self
            .status_unusable
            .load(std::sync::atomic::Ordering::Acquire);
        let incompatible = self
            .status_incompatible
            .load(std::sync::atomic::Ordering::Acquire);
        // O5 §6.5: `valid:false` never reads `Ready`; the producer (not the
        // faithful `health` projection) performs the downgrade.
        let ontology_invalid = self.ontology_invalid();
        let not_usable = degraded || unusable || incompatible || ontology_invalid;
        EngineStatus {
            state: if not_usable {
                EngineState::Degraded
            } else if embedding {
                EngineState::Ready
            } else {
                EngineState::Unavailable
            },
            version: env!("CARGO_PKG_VERSION").to_string(),
            subsystems: EngineSubsystems {
                store: true,
                graph: true,
                lexical: true,
                // A Degraded boot has no usable vector leg: the provider may be
                // wired (capability) but is unreachable or cannot produce
                // usable embeddings (no index/embedding).
                vector: embedding && !not_usable,
                embedding,
                reranker: false,
            },
            // U11 (2026-12-09) + U13b (R-3): the truthful cause, one authority.
            // `Degraded` has two producers on the served path — the provider
            // probe (`Unreachable`) and the boot's capability probe
            // (`Unusable`) — and `status_last_error` picks the fixed literal by
            // cause precedence. The old generic sentence blamed a subsystem this
            // projection can report as wired (`embedding:true` in the
            // provider-wired read below).
            last_error: self.status_last_error(),
            durability: self.durability_axis().to_string(),
        }
    }

    // ------------------------------------------------------------------
    // Retrieval
    // ------------------------------------------------------------------

    pub fn bm25(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: usize,
    ) -> SpikeResult<Vec<RagResultItem>> {
        let hits = self.engine.bm25(&wiki_id.0, query, top_k)?;
        Ok(hits
            .into_iter()
            .map(|h| self.item_with_snippet(h))
            .collect())
    }

    pub fn vector(
        &self,
        wiki_id: &WikiId,
        query_vector: &[f32],
        top_k: usize,
    ) -> SpikeResult<Vec<RagResultItem>> {
        let hits = self.engine.vector(&wiki_id.0, query_vector, top_k)?;
        Ok(hits
            .into_iter()
            .map(|h| self.item_with_snippet(h))
            .collect())
    }

    /// §4.5.3a.3 — the coarse-to-fine binary first pass (U12): Hamming over the
    /// `binary` field narrows the pool, then the full cosine re-ranks it. The
    /// returned set is the full-cosine top-`top_k` **restricted to the pool**;
    /// nodes without a signature are excluded, never a panic.
    pub fn vector_binary_first_pass(
        &self,
        wiki_id: Option<&WikiId>,
        query_vector: &[f32],
        top_k: usize,
        candidate_pool: usize,
    ) -> SpikeResult<Vec<RagResultItem>> {
        let hits = self.engine.vector_binary_first_pass(
            wiki_id.map(|w| w.0.as_str()),
            query_vector,
            top_k,
            candidate_pool,
        )?;
        Ok(hits
            .into_iter()
            .map(|h| self.item_with_snippet(h))
            .collect())
    }

    pub fn hybrid(
        &self,
        wiki_id: &WikiId,
        query: &str,
        query_vector: &[f32],
        top_k: usize,
    ) -> SpikeResult<Vec<(DocumentId, NodeId)>> {
        let graph: Vec<(String, String)> = self
            .graph_leg(Some(wiki_id), 3, top_k)?
            .into_iter()
            .map(|(d, n)| (d.0, n.0))
            .collect();
        let lexical = self.engine.bm25(&wiki_id.0, query, top_k)?;
        let dense = self.engine.vector(&wiki_id.0, query_vector, top_k)?;
        let lists = vec![
            graph,
            lexical
                .iter()
                .map(|h| (h.document_id.clone(), h.node_id.clone()))
                .collect(),
            dense
                .iter()
                .map(|h| (h.document_id.clone(), h.node_id.clone()))
                .collect(),
        ];
        Ok(rrf(&lists, top_k)
            .into_iter()
            .map(|(d, n)| (DocumentId(d), NodeId(n)))
            .collect())
    }

    // ------------------------------------------------------------------
    // Internals
    // ------------------------------------------------------------------

    fn item_with_snippet(&self, h: crate::relate::Hit) -> RagResultItem {
        let snippet = self
            .node_value_opt(&h.document_id, &h.node_id)
            .unwrap_or_default()
            .unwrap_or_default();
        RagResultItem {
            document_id: DocumentId(h.document_id),
            node_id: NodeId(h.node_id),
            score: h.score,
            snippet,
            source: Source::Local,
            parent: None,
            stale: None,
        }
    }

    fn parent_for(&self, doc: &DocumentId, node: &NodeId) -> crate::RagParent {
        let mut c = self.engine.connection().ok();
        let mut title = String::new();
        if let Some(c) = c.as_mut() {
            let mut p = BTreeMap::new();
            p.insert("doc".to_string(), Value::String(doc.0.as_str().into()));
            if let Ok(r) =
                self.engine
                    .write(c, "MATCH (d:Doc {doc_id: $doc}) RETURN d.title AS title", p)
            {
                title = r
                    .rows
                    .first()
                    .and_then(|row| as_str(&row[0]))
                    .unwrap_or_default();
            }
        }
        let stale = self.reference_is_stale(doc, node).unwrap_or(false);
        crate::RagParent {
            document_id: doc.clone(),
            title,
            snippet: self
                .node_value_opt(&doc.0, &node.0)
                .unwrap_or_default()
                .unwrap_or_default(),
            stale,
        }
    }

    fn reference_is_stale(&self, doc: &DocumentId, node: &NodeId) -> SpikeResult<bool> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc.0.as_str().into()));
        p.insert("node".to_string(), Value::String(node.0.as_str().into()));
        let r = self.engine.write(
            &mut c,
            "MATCH (e:Edge {doc_id: $doc, src_node: $node}) \
             WHERE e.kind IN ['Embed', 'Crosslink'] AND e.state = 'Stale' \
             RETURN count(e) AS n",
            p,
        )?;
        Ok(r.rows.first().and_then(|row| as_i64(&row[0])).unwrap_or(0) > 0)
    }

    fn apply_compression(
        &self,
        results: Vec<RagResultItem>,
        query: &str,
        mode: crate::CompressionMode,
    ) -> Vec<RagResultItem> {
        match mode {
            crate::CompressionMode::None => results,
            crate::CompressionMode::Filter => {
                let terms: std::collections::HashSet<String> =
                    tokenize(query).into_iter().collect();
                results
                    .into_iter()
                    .filter(|r| {
                        let tokens = tokenize(&r.snippet);
                        if tokens.is_empty() {
                            return false;
                        }
                        let hits = tokens.iter().filter(|t| terms.contains(*t)).count() as f64;
                        hits / tokens.len() as f64 >= 0.25
                    })
                    .collect()
            }
            crate::CompressionMode::Extract | crate::CompressionMode::Graph => results,
        }
    }

    fn apply_expand(
        &self,
        mut results: Vec<RagResultItem>,
        options: &RagQueryOptions,
    ) -> Vec<RagResultItem> {
        if options.expand != Some(crate::ExpandMode::Parent) {
            return results;
        }
        let cap = options.max_parent_context.unwrap_or(5) as usize;
        for (i, r) in results.iter_mut().enumerate() {
            if i < cap {
                r.parent = Some(self.parent_for(&r.document_id, &r.node_id));
            }
        }
        results
    }

    fn retry_on_conflict<T>(&self, mut f: impl FnMut() -> SpikeResult<T>) -> SpikeResult<T> {
        for _ in 0..16 {
            match f() {
                Ok(v) => return Ok(v),
                Err(SpikeError::Relate(relate::Error::Conflict)) => continue,
                Err(e) => return Err(e),
            }
        }
        Err(SpikeError::Store(StoreError::ConflictError))
    }

    fn require_wiki(&self, wiki_id: &WikiId) -> SpikeResult<()> {
        let mut c = self.engine.connection()?;
        self.require_wiki_on(&mut c, wiki_id)
    }

    /// [`Self::require_wiki`] on the caller's connection.
    fn require_wiki_on(&self, c: &mut relate::Connection, wiki_id: &WikiId) -> SpikeResult<()> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(c, require_wiki_query(), p)?;
        if r.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::WikiNotFound));
        }
        Ok(())
    }

    fn known_exists(&self, doc: &DocumentId, node: &NodeId) -> SpikeResult<bool> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "key".to_string(),
            Value::String(loc_key(doc, node).as_str().into()),
        );
        let r = self
            .engine
            .write(&mut c, "MATCH (k:Known {key: $key}) RETURN 1 AS ok", p)?;
        Ok(!r.rows.is_empty())
    }

    fn doc_exists(&self, doc: &DocumentId) -> SpikeResult<bool> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc.0.as_str().into()));
        let r = self
            .engine
            .write(&mut c, "MATCH (d:Doc {doc_id: $doc}) RETURN 1 AS ok", p)?;
        Ok(!r.rows.is_empty())
    }

    fn node_exists(&self, doc: &DocumentId, node: &NodeId) -> SpikeResult<bool> {
        let mut c = self.engine.connection()?;
        self.node_exists_on(&mut c, doc, node)
    }

    /// [`Self::node_exists`] on the caller's connection (an open batch
    /// transaction sees nodes an earlier op created).
    fn node_exists_on(
        &self,
        c: &mut relate::Connection,
        doc: &DocumentId,
        node: &NodeId,
    ) -> SpikeResult<bool> {
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc.0.as_str().into()));
        p.insert("node".to_string(), Value::String(node.0.as_str().into()));
        let r = self.engine.write(
            c,
            "MATCH (n:N {doc_id: $doc, node_id: $node}) RETURN 1 AS ok",
            p,
        )?;
        Ok(!r.rows.is_empty())
    }

    fn node_value_opt(&self, doc: &str, node: &str) -> SpikeResult<Option<String>> {
        let mut c = self.engine.connection()?;
        self.node_value_opt_on(&mut c, doc, node)
    }

    fn node_value_opt_on(
        &self,
        c: &mut relate::Connection,
        doc: &str,
        node: &str,
    ) -> SpikeResult<Option<String>> {
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc.into()));
        p.insert("node".to_string(), Value::String(node.into()));
        let r = self.engine.write(
            c,
            "MATCH (n:N {doc_id: $doc, node_id: $node}) RETURN n.value AS v",
            p,
        )?;
        Ok(r.rows.first().and_then(|row| as_str(&row[0])))
    }

    fn query_edges<const N: usize>(
        &self,
        query: &str,
        params: [(&str, String); N],
    ) -> SpikeResult<Vec<Edge>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        for (k, v) in params {
            p.insert(k.to_string(), Value::String(v.as_str().into()));
        }
        let r = self.engine.write(&mut c, query, p)?;
        Ok(r.rows.iter().map(|row| edge_from_row(row)).collect())
    }

    fn target_is_live(&self, doc: &str, node: &str) -> SpikeResult<bool> {
        let mut c = self.engine.connection()?;
        self.target_is_live_on(&mut c, doc, node)
    }

    /// [`Self::target_is_live`] on the caller's connection (an open batch
    /// transaction sees an earlier op's nodes and facts).
    fn target_is_live_on(
        &self,
        c: &mut relate::Connection,
        doc: &str,
        node: &str,
    ) -> SpikeResult<bool> {
        if doc.is_empty() || node.is_empty() {
            return Ok(false);
        }
        let mut p = BTreeMap::new();
        p.insert("td".to_string(), Value::String(doc.into()));
        p.insert("tn".to_string(), Value::String(node.into()));
        // A committed fact location is live even when the hosting graph carries
        // no such node (the landed `target_is_live` checks the fact map first).
        let fact = self.engine.write(
            c,
            "MATCH (f:Fact {document_id: $td, node_id: $tn}) RETURN 1 AS live",
            p.clone(),
        )?;
        if !fact.rows.is_empty() {
            return Ok(true);
        }
        let r = self.engine.write(
            c,
            "MATCH (n:N {doc_id: $td, node_id: $tn}) MATCH (d:Doc {doc_id: $td}) \
             RETURN d.state AS state",
            p,
        )?;
        Ok(r.rows
            .first()
            .map(|row| as_str(&row[0]).as_deref() != Some("Archived"))
            .unwrap_or(false))
    }

    fn target_canonical(&self, doc: &str, node: &str) -> SpikeResult<Option<String>> {
        let mut c = self.engine.connection()?;
        self.target_canonical_on(&mut c, doc, node)
    }

    /// [`Self::target_canonical`] on the caller's connection.
    fn target_canonical_on(
        &self,
        c: &mut relate::Connection,
        doc: &str,
        node: &str,
    ) -> SpikeResult<Option<String>> {
        let mut p = BTreeMap::new();
        p.insert("td".to_string(), Value::String(doc.into()));
        p.insert("tn".to_string(), Value::String(node.into()));
        let fact = self.engine.write(
            c,
            "MATCH (f:Fact {document_id: $td, node_id: $tn}) RETURN f.value AS v",
            p.clone(),
        )?;
        if let Some(row) = fact.rows.first() {
            return Ok(as_str(&row[0]));
        }
        let r = self.engine.write(
            c,
            "MATCH (n:N {doc_id: $td, node_id: $tn}) RETURN n.value AS v",
            p,
        )?;
        Ok(r.rows.first().and_then(|row| as_str(&row[0])))
    }

    fn derive_edge_state(
        &self,
        c: &mut relate::Connection,
        edge: &Edge,
        self_doc: &DocumentId,
        nodes: &HashMap<NodeId, (Option<String>, NodeKind)>,
    ) -> SpikeResult<Option<ReferenceState>> {
        if !matches!(
            edge.kind,
            EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
        ) || edge.cross_wiki
            || edge.state.is_some()
        {
            return Ok(edge.state);
        }
        let source_value = nodes.get(&edge.source.1).and_then(|(v, _)| v.clone());
        let is_embed = matches!(edge.kind, EdgeKind::Embed)
            || (matches!(edge.kind, EdgeKind::Crosslink) && source_value.is_some());
        let (live, canonical) = if &edge.target.0 == self_doc {
            match nodes.get(&edge.target.1) {
                Some((v, _)) => (true, v.clone()),
                None => (false, None),
            }
        } else {
            (
                self.target_is_live_on(c, &edge.target.0 .0, &edge.target.1 .0)?,
                self.target_canonical_on(c, &edge.target.0 .0, &edge.target.1 .0)?,
            )
        };
        let state = if is_embed {
            if !live {
                ReferenceState::Stale
            } else {
                match (source_value, canonical) {
                    (Some(s), Some(c)) if s == c => ReferenceState::Fresh,
                    (Some(_), Some(_)) => ReferenceState::Stale,
                    _ => ReferenceState::Fresh,
                }
            }
        } else if live {
            ReferenceState::Resolved
        } else {
            ReferenceState::Broken
        };
        Ok(Some(state))
    }
}

// ===========================================================================
// `ONTOLOGY-SHOULD-HAVE` unit 1 — the rule and waiver records (§4.1/§4.6/§4.8)
// ===========================================================================
//
// Contract: `docs/specs/ontology-should-have-review.md`. The **six record
// routes** only: declare/list/retire for rules and waivers. There is **no**
// evaluation, score, ordering or aggregate here (unit 2), and no `/changes`
// row is written (§5.1's ontology-declaration token model: a declaration is a
// committed bookmark, never a feed cursor).
//
// **Serialization (§4.8).** Uniqueness is enforced by the declare path, under
// the store's declaration lock, in one transaction — there is no eighth native
// constraint (`INIT_CONSTRAINTS` stays 7). The invariant is per record type:
// a **rule** has one row per `(wiki, key)`; a **waiver** has at most one
// **live** row per `(wiki, ruleKey, subjectKey)` and its retired rows are
// history (SH-43/N-19).
impl RelateStore {
    /// The live registry facts a declare reads (SH-12/SH-44/SH-45). Read from
    /// the same caches the ontology read surface serves; the declaration lock
    /// is held by the caller so no declaration can interleave.
    fn should_registry(&self, wiki: &str) -> ShouldRegistry {
        let types = match self.ontology_types.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let properties = match self.ontology_properties.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        // **OW-10** — the rule's own wiki, never a sibling's.
        let in_scope = |declaration_wiki: &str| declaration_wiki == wiki;
        ShouldRegistry {
            node_types: types
                .into_iter()
                .filter(|declaration| {
                    in_scope(&declaration.wiki_id) && declaration.entity == OntologyEntity::Node
                })
                .map(|declaration| (declaration.name, declaration.deprecated))
                .collect(),
            properties: properties
                .into_iter()
                .filter(|declaration| {
                    in_scope(&declaration.wiki_id) && declaration.entity == OntologyEntity::Node
                })
                .map(|declaration| {
                    (
                        declaration.type_name,
                        declaration.name,
                        declaration.value_type.as_str().to_string(),
                    )
                })
                .collect(),
        }
    }

    /// The declaration lock (§4.8). It is the store's authored-record
    /// serialization point (the same mutex the ontology declarations take), so
    /// the check-then-insert cannot straddle a concurrent declaration.
    fn lock_should_declarations(&self) -> std::sync::MutexGuard<'_, ()> {
        match self.ontology_lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn should_rule_rows_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        only_key: Option<&str>,
    ) -> SpikeResult<Vec<ShouldRule>> {
        let query = match only_key {
            Some(_) => SHOULD_RULE_ROW_QUERY_LIMITED,
            None => SHOULD_RULE_ROW_QUERY,
        };
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki.into()));
        if let Some(key) = only_key {
            p.insert("key".to_string(), Value::String(key.into()));
        }
        let r = self.engine.write(c, query, p)?;
        Ok(r.rows
            .iter()
            .filter_map(|row| should_rule_from_row(row, wiki))
            .collect())
    }

    fn count_live_should_rules_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
    ) -> SpikeResult<u64> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki.into()));
        let r = self.engine.write(
            c,
            "MATCH (r:ShouldRule {wiki_id: $wiki}) WHERE r.retired_at IS NULL \
             RETURN count(r) AS n",
            p,
        )?;
        Ok(r.rows
            .first()
            .and_then(|row| as_i64(&row[0]))
            .filter(|n| *n >= 0)
            .unwrap_or(0) as u64)
    }

    fn should_waiver_rows_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        rule_key: Option<&str>,
        identity: Option<&RuleSubject>,
    ) -> SpikeResult<Vec<ShouldWaiver>> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki.into()));
        let query = if let Some(subject) = identity {
            if let Some(key) = rule_key {
                p.insert("key".to_string(), Value::String(key.into()));
            }
            match subject {
                RuleSubject::Node {
                    document_id,
                    node_id,
                } => {
                    p.insert(
                        "doc".to_string(),
                        Value::String(document_id.as_str().into()),
                    );
                    p.insert("node".to_string(), Value::String(node_id.as_str().into()));
                    SHOULD_WAIVER_NODE_IDENTITY_QUERY
                }
                RuleSubject::Fact { wiki_id, fact_key } => {
                    p.insert("swiki".to_string(), Value::String(wiki_id.as_str().into()));
                    p.insert("fkey".to_string(), Value::String(fact_key.as_str().into()));
                    SHOULD_WAIVER_FACT_IDENTITY_QUERY
                }
            }
        } else if let Some(key) = rule_key {
            p.insert("key".to_string(), Value::String(key.into()));
            SHOULD_WAIVER_ROWS_BY_RULE_QUERY
        } else {
            SHOULD_WAIVER_ROWS_QUERY
        };
        let r = self.engine.write(c, query, p)?;
        Ok(r.rows
            .iter()
            .filter_map(|row| should_waiver_from_row(row, wiki))
            .collect())
    }

    /// SH-1/SH-34 — declare a rule. Identical live content is a no-op; changed
    /// content under a live key is 409; a retired key is terminal (409); a new
    /// key is inserted unless the wiki already holds SH-30's 32 live rules.
    pub fn declare_should_rule(
        &self,
        wiki_id: &WikiId,
        new: &NewRule,
    ) -> SpikeResult<ShouldWriteOutcome<RuleView>> {
        let _guard = self.lock_should_declarations();
        let registry = self.should_registry(&wiki_id.0);
        let mut c = self.engine.connection()?;
        c.begin()?;
        let plan = (|| -> SpikeResult<ShouldRulePlan> {
            self.require_wiki_on(&mut c, wiki_id)?;
            let arm = validate_new_rule(new, &registry)?;
            let hash = rule_content_hash(&arm, &new.kind, &new.params, SHOULD_SEVERITY);
            let rows = self.should_rule_rows_on(&mut c, &wiki_id.0, Some(&new.rule_key))?;
            if let Some(existing) = rows.first() {
                if existing.retired_at.is_some() {
                    return Ok(ShouldRulePlan::Conflict(format!(
                        "rule key '{}' is retired; a rule key is terminal",
                        new.rule_key
                    )));
                }
                if existing.content_hash == hash {
                    return Ok(ShouldRulePlan::Unchanged(existing.clone()));
                }
                return Ok(ShouldRulePlan::Conflict(format!(
                    "rule key '{}' is already live with different content",
                    new.rule_key
                )));
            }
            let live = self.count_live_should_rules_on(&mut c, &wiki_id.0)?;
            if live >= SHOULD_MAX_LIVE_RULES as u64 {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "a wiki may hold at most {SHOULD_MAX_LIVE_RULES} live rules; this wiki has \
                     {live} — retire one before declaring another"
                ))));
            }
            let record = ShouldRule {
                wiki_id: wiki_id.0.clone(),
                rule_key: new.rule_key.clone(),
                arm: arm.clone(),
                kind: new.kind.clone(),
                params: new.params.clone(),
                severity: SHOULD_SEVERITY.to_string(),
                authorship: new.authorship,
                caller: new.caller.clone(),
                created_at: now(),
                retired_at: None,
                retired_by: None,
                content_hash: hash,
            };
            self.insert_should_rule_on(&mut c, &record)?;
            Ok(ShouldRulePlan::Applied(record))
        })();
        match plan {
            Ok(ShouldRulePlan::Unchanged(record)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::Unchanged {
                    record: record.view(&registry),
                })
            }
            Ok(ShouldRulePlan::Conflict(message)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::Conflict { message })
            }
            Ok(ShouldRulePlan::NotFound(message)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::NotFound { message })
            }
            Ok(ShouldRulePlan::Applied(record)) => {
                let token = self.commit_should_write(&mut c)?;
                Ok(ShouldWriteOutcome::Applied {
                    record: record.view(&registry),
                    token,
                })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    fn insert_should_rule_on(
        &self,
        c: &mut relate::Connection,
        record: &ShouldRule,
    ) -> SpikeResult<()> {
        let mut p = should_rule_params(record);
        p.insert("uid".to_string(), Value::String(record.uid().into()));
        self.engine.write(c, SHOULD_RULE_INSERT, p)?;
        Ok(())
    }

    /// SH-35 — retire a rule: a tombstone, never a delete. Retiring an already
    /// retired rule is `applied:false`; an unknown key is 404.
    pub fn retire_should_rule(
        &self,
        wiki_id: &WikiId,
        rule_key: &str,
        caller: &str,
        authorship: &Authorship,
    ) -> SpikeResult<ShouldWriteOutcome<RuleView>> {
        let _guard = self.lock_should_declarations();
        let registry = self.should_registry(&wiki_id.0);
        let mut c = self.engine.connection()?;
        c.begin()?;
        let plan = (|| -> SpikeResult<ShouldRulePlan> {
            self.require_wiki_on(&mut c, wiki_id)?;
            validate_rule_key(rule_key)?;
            let rows = self.should_rule_rows_on(&mut c, &wiki_id.0, Some(rule_key))?;
            let Some(existing) = rows.first() else {
                return Ok(ShouldRulePlan::NotFound(format!(
                    "rule '{rule_key}' not found in wiki {}",
                    wiki_id.0
                )));
            };
            if existing.retired_at.is_some() {
                return Ok(ShouldRulePlan::Unchanged(existing.clone()));
            }
            let stamp = RetireStamp {
                caller: caller.to_string(),
                authorship: *authorship,
            };
            let at = now();
            let mut p = BTreeMap::new();
            p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
            p.insert("key".to_string(), Value::String(rule_key.into()));
            p.insert("at".to_string(), Value::String(at.as_str().into()));
            p.insert("caller".to_string(), Value::String(caller.into()));
            p.insert(
                "src".to_string(),
                Value::String(authorship_source_str(authorship.source).into()),
            );
            p.insert(
                "auth".to_string(),
                Value::String(authorship_authority_str(authorship.authority).into()),
            );
            self.engine.write(&mut c, SHOULD_RULE_RETIRE, p)?;
            let mut retired = existing.clone();
            retired.retired_at = Some(at);
            retired.retired_by = Some(stamp);
            Ok(ShouldRulePlan::Applied(retired))
        })();
        match plan {
            Ok(ShouldRulePlan::Unchanged(record)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::Unchanged {
                    record: record.view(&registry),
                })
            }
            Ok(ShouldRulePlan::NotFound(message)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::NotFound { message })
            }
            Ok(ShouldRulePlan::Conflict(message)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::Conflict { message })
            }
            Ok(ShouldRulePlan::Applied(record)) => {
                let token = self.commit_should_write(&mut c)?;
                Ok(ShouldWriteOutcome::Applied {
                    record: record.view(&registry),
                    token,
                })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// §5.3 — the paged rule list. `counts` describes the wiki (E1-4), never
    /// the page or the `includeRetired` filter; `rules` is `ruleKey` ascending.
    pub fn list_should_rules(
        &self,
        wiki_id: &WikiId,
        include_retired: bool,
        limit: u64,
        offset: u64,
    ) -> SpikeResult<RulePage> {
        self.require_wiki(wiki_id)?;
        let mut c = self.engine.connection()?;
        let rows = self.should_rule_rows_on(&mut c, &wiki_id.0, None)?;
        let registry = self.should_registry(&wiki_id.0);
        let total = rows.len() as u64;
        let retired = rows.iter().filter(|r| r.retired_at.is_some()).count() as u64;
        let live = total.saturating_sub(retired);
        let mut per_key: BTreeMap<&str, u64> = BTreeMap::new();
        for row in &rows {
            *per_key.entry(row.rule_key.as_str()).or_insert(0) += 1;
        }
        let duplicate_keys = per_key.values().filter(|n| **n > 1).count() as u64;
        let rules: Vec<RuleView> = rows
            .iter()
            .filter(|row| include_retired || row.retired_at.is_none())
            .skip(usize::try_from(offset).unwrap_or(usize::MAX))
            .take(usize::try_from(limit).unwrap_or(usize::MAX))
            .map(|row| row.view(&registry))
            .collect();
        Ok(RulePage {
            wiki_id: wiki_id.0.clone(),
            rules,
            counts: RuleCounts {
                live,
                retired,
                cap: SHOULD_MAX_LIVE_RULES as u64,
                total,
            },
            limit,
            offset,
            integrity: Integrity { duplicate_keys },
        })
    }

    /// SH-42/SH-43 — declare a waiver. Identity-addressed, not terminal: a live
    /// row answers `applied:false` (same content) or 409 (different content); a
    /// declare when only retired rows exist creates a **new live row**. No
    /// subject-domain validation (E1-5) and no cap (SH-43).
    pub fn declare_should_waiver(
        &self,
        wiki_id: &WikiId,
        new: &NewWaiver,
    ) -> SpikeResult<ShouldWriteOutcome<WaiverView>> {
        let _guard = self.lock_should_declarations();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let plan = (|| -> SpikeResult<ShouldWaiverPlan> {
            self.require_wiki_on(&mut c, wiki_id)?;
            let subject = validate_new_waiver(new)?;
            let hash = waiver_content_hash(&subject, &new.reason);
            let rows = self.should_waiver_rows_on(
                &mut c,
                &wiki_id.0,
                Some(&new.rule_key),
                Some(&subject),
            )?;
            if let Some(live) = rows.iter().find(|row| row.retired_at.is_none()) {
                if live.content_hash == hash {
                    return Ok(ShouldWaiverPlan::Unchanged(live.clone()));
                }
                return Ok(ShouldWaiverPlan::Conflict(
                    "a live waiver for this subject exists with different content".to_string(),
                ));
            }
            let record = ShouldWaiver {
                wiki_id: wiki_id.0.clone(),
                rule_key: new.rule_key.clone(),
                subject,
                reason: new.reason.clone(),
                authorship: new.authorship,
                caller: new.caller.clone(),
                created_at: now(),
                retired_at: None,
                retired_by: None,
                content_hash: hash,
            };
            self.insert_should_waiver_on(&mut c, &record)?;
            Ok(ShouldWaiverPlan::Applied(record))
        })();
        match plan {
            Ok(ShouldWaiverPlan::Unchanged(record)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::Unchanged {
                    record: record.view(),
                })
            }
            Ok(ShouldWaiverPlan::Conflict(message)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::Conflict { message })
            }
            Ok(ShouldWaiverPlan::NotFound(message)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::NotFound { message })
            }
            Ok(ShouldWaiverPlan::Applied(record)) => {
                let token = self.commit_should_write(&mut c)?;
                Ok(ShouldWriteOutcome::Applied {
                    record: record.view(),
                    token,
                })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    fn insert_should_waiver_on(
        &self,
        c: &mut relate::Connection,
        record: &ShouldWaiver,
    ) -> SpikeResult<()> {
        let mut p = should_waiver_params(record);
        p.insert("uid".to_string(), Value::String(record.uid().into()));
        self.engine.write(c, SHOULD_WAIVER_INSERT, p)?;
        Ok(())
    }

    /// SH-43/SH-38 — retire the live row of an identity. A history-only
    /// identity is `applied:false`; an identity with no row at all is 404.
    pub fn retire_should_waiver(
        &self,
        wiki_id: &WikiId,
        rule_key: &str,
        subject: &RuleSubject,
        caller: &str,
        authorship: &Authorship,
    ) -> SpikeResult<ShouldWriteOutcome<WaiverView>> {
        let _guard = self.lock_should_declarations();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let plan = (|| -> SpikeResult<ShouldWaiverPlan> {
            self.require_wiki_on(&mut c, wiki_id)?;
            validate_rule_key(rule_key)?;
            let rows =
                self.should_waiver_rows_on(&mut c, &wiki_id.0, Some(rule_key), Some(subject))?;
            let Some(existing) = rows.iter().find(|row| row.retired_at.is_none()) else {
                // L3 — history-only: the no-op answers with the **newest**
                // tombstone (the latest acceptance/retirement), not the oldest.
                // Selection is by `createdAt` rather than by row order so the
                // answer does not depend on the query's ORDER BY.
                return match rows.iter().max_by(|a, b| a.created_at.cmp(&b.created_at)) {
                    Some(retired) => Ok(ShouldWaiverPlan::Unchanged(retired.clone())),
                    None => Ok(ShouldWaiverPlan::NotFound(format!(
                        "no waiver row for rule '{rule_key}' on subject '{}'",
                        subject.describe()
                    ))),
                };
            };
            let stamp = RetireStamp {
                caller: caller.to_string(),
                authorship: *authorship,
            };
            let at = now();
            let mut p = BTreeMap::new();
            p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
            p.insert("key".to_string(), Value::String(rule_key.into()));
            match subject {
                RuleSubject::Node {
                    document_id,
                    node_id,
                } => {
                    p.insert(
                        "doc".to_string(),
                        Value::String(document_id.as_str().into()),
                    );
                    p.insert("node".to_string(), Value::String(node_id.as_str().into()));
                }
                RuleSubject::Fact { wiki_id, fact_key } => {
                    p.insert("swiki".to_string(), Value::String(wiki_id.as_str().into()));
                    p.insert("fkey".to_string(), Value::String(fact_key.as_str().into()));
                }
            }
            let query = match subject {
                RuleSubject::Node { .. } => SHOULD_WAIVER_NODE_RETIRE,
                RuleSubject::Fact { .. } => SHOULD_WAIVER_FACT_RETIRE,
            };
            p.insert("at".to_string(), Value::String(at.as_str().into()));
            p.insert("caller".to_string(), Value::String(caller.into()));
            p.insert(
                "src".to_string(),
                Value::String(authorship_source_str(authorship.source).into()),
            );
            p.insert(
                "auth".to_string(),
                Value::String(authorship_authority_str(authorship.authority).into()),
            );
            self.engine.write(&mut c, query, p)?;
            let mut retired = existing.clone();
            retired.retired_at = Some(at);
            retired.retired_by = Some(stamp);
            Ok(ShouldWaiverPlan::Applied(retired))
        })();
        match plan {
            Ok(ShouldWaiverPlan::Unchanged(record)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::Unchanged {
                    record: record.view(),
                })
            }
            Ok(ShouldWaiverPlan::NotFound(message)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::NotFound { message })
            }
            Ok(ShouldWaiverPlan::Conflict(message)) => {
                let _ = c.rollback();
                Ok(ShouldWriteOutcome::Conflict { message })
            }
            Ok(ShouldWaiverPlan::Applied(record)) => {
                let token = self.commit_should_write(&mut c)?;
                Ok(ShouldWriteOutcome::Applied {
                    record: record.view(),
                    token,
                })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// §5.6 — the paged waiver list: newest first by `createdAt`, optionally
    /// filtered by `ruleKey`. `counts` describes the wiki (and its rule, when
    /// given) — never the page or the filter (E1-4). `integrity.duplicateKeys`
    /// counts identities with more than one **live** row only (§4.8/N-19).
    ///
    /// **The served array is one row per identity** (§4.8's winner rule + the
    /// unit-1 decision recorded in `engine-wire-contract.md` §14.11): among an
    /// identity's **live** rows only the lowest-`createdAt` one is served, and
    /// its **retired** rows are served when `includeRetired` is on. A corrupt
    /// pair of live rows therefore cannot double-count in the list — it shows
    /// up in `integrity.duplicateKeys` (and in `counts`, which counts **rows**),
    /// never as two rows of the page.
    pub fn list_should_waivers(
        &self,
        wiki_id: &WikiId,
        rule_key: Option<&str>,
        include_retired: bool,
        limit: u64,
        offset: u64,
    ) -> SpikeResult<WaiverPage> {
        self.require_wiki(wiki_id)?;
        let mut c = self.engine.connection()?;
        let rows = self.should_waiver_rows_on(&mut c, &wiki_id.0, rule_key, None)?;
        let total = rows.len() as u64;
        let retired = rows.iter().filter(|r| r.retired_at.is_some()).count() as u64;
        let live = total.saturating_sub(retired);
        let mut per_identity: BTreeMap<String, u64> = BTreeMap::new();
        let mut winner: BTreeMap<String, usize> = BTreeMap::new();
        for (index, row) in rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.retired_at.is_none())
        {
            let identity = should_waiver_identity(row);
            *per_identity.entry(identity.clone()).or_insert(0) += 1;
            winner
                .entry(identity)
                .and_modify(|current| {
                    if row.created_at < rows[*current].created_at {
                        *current = index;
                    }
                })
                .or_insert(index);
        }
        let duplicate_keys = per_identity.values().filter(|n| **n > 1).count() as u64;
        let waivers: Vec<WaiverView> = rows
            .iter()
            .enumerate()
            .filter(|(index, row)| match row.retired_at {
                Some(_) => include_retired,
                None => winner
                    .get(&should_waiver_identity(row))
                    .is_some_and(|chosen| chosen == index),
            })
            .skip(usize::try_from(offset).unwrap_or(usize::MAX))
            .take(usize::try_from(limit).unwrap_or(usize::MAX))
            .map(|(_, row)| row.view())
            .collect();
        Ok(WaiverPage {
            wiki_id: wiki_id.0.clone(),
            waivers,
            counts: WaiverCounts {
                live,
                retired,
                total,
            },
            limit,
            offset,
            integrity: Integrity { duplicate_keys },
        })
    }

    // -----------------------------------------------------------------------
    // `ONTOLOGY-SHOULD-HAVE` unit 2 — the incomplete view (§5.5, SH-17…SH-46)
    // -----------------------------------------------------------------------

    /// `GET /wikis/:id/incomplete` — the derived, fully ranked incomplete view.
    ///
    /// **One bounded set of reads, no per-candidate call (SH-32):** the live
    /// rule set (one read), the live waivers (one read), then — on the request's
    /// own connection — the **additive whole-wiki reads** this unit lands
    /// (`should_nodes_on`, `should_edges_on`, `should_facts_on`, one statement
    /// each, SH-32's "named unit work"), **one** merged document scan (`tags` +
    /// the stored attestation bindings, L-3) and one batched instance read per
    /// **declared custom type** a live rule names (deduped, L-1). Reads grow with
    /// the candidate set, never with `limit` — D3-2's accepted cost, measured by
    /// SH-47's bench (`tests/should_have_view_bench.rs`).
    ///
    /// **Nothing is cached and nothing is written (SH-26):** the whole
    /// evaluation runs here, per request, over the snapshot `evaluate` receives.
    /// `watermark` is the commit read at evaluation start (`change_cursor`); a
    /// concurrent write during the evaluation is not excluded (RR-2, SH-29).
    pub fn incomplete_view(
        &self,
        wiki_id: &WikiId,
        query: &IncompleteQuery,
    ) -> SpikeResult<IncompletePage> {
        self.require_wiki(wiki_id)?;
        let watermark = self.change_cursor()?;
        let registry = self.should_registry(&wiki_id.0);
        // SH-29/L-5/N-21 — an unknown or typo'd `type` is a 400 naming it, never
        // a silent `candidates: 0`. Addressability is the declare path's rule: a
        // built-in node token or a declared custom node type (SH-3), and the one
        // known-but-unaddressable token (`Community`) answers the declare path's
        // own sentence (L-4).
        if let Some(type_name) = &query.type_filter {
            if let Some(message) = incomplete::type_refusal(type_name, &registry) {
                return Err(SpikeError::Store(StoreError::ValidationError(message)));
            }
        }

        // SH-18 — retired rules and waivers are excluded from every evaluation.
        let mut c = self.engine.connection()?;
        let rules: Vec<ShouldRule> = self
            .should_rule_rows_on(&mut c, &wiki_id.0, None)?
            .into_iter()
            .filter(|rule| rule.retired_at.is_none())
            .collect();
        let waivers: Vec<ShouldWaiver> = self
            .should_waiver_rows_on(&mut c, &wiki_id.0, None, None)?
            .into_iter()
            .filter(|waiver| waiver.retired_at.is_none())
            .collect();

        // SH-19 — with no live rule there is no candidate set at all: every
        // subject is complete, and the answer is a zeroed empty page.
        if rules.is_empty() {
            return Ok(IncompletePage {
                wiki_id: wiki_id.0.clone(),
                order: incomplete::INCOMPLETE_ORDER.to_string(),
                watermark: watermark.to_string(),
                limit: query.limit,
                offset: query.offset,
                candidates: 0,
                total: 0,
                waived: 0,
                by_type: BTreeMap::new(),
                by_subject_kind: incomplete::SubjectKindCounts { node: 0, fact: 0 },
                items: Vec::new(),
            });
        }

        // SH-32 — the whole-wiki snapshot, on the one connection opened above:
        // one read per entity kind (the additive whole-wiki accessor this unit
        // lands, with SH-47's bench). It never grows with `limit`.
        let nodes = self.should_nodes_on(&mut c, wiki_id)?;
        let edges = self.should_edges_on(&mut c, wiki_id)?;
        let facts = self.should_facts_on(&mut c, wiki_id)?;
        let node_set: HashSet<(String, String)> = nodes
            .iter()
            .map(|node| (node.document_id.0.clone(), node.node_id.0.clone()))
            .collect();

        // SH-44 — candidate enumeration, per arm, with the presence guard: a
        // rule whose type is absent from the registry (hard-removed) contributes
        // **no** candidates and its accessor is **not** called (it errors on an
        // undeclared type, so calling it would turn a dead rule into a failed
        // read). The enumeration order is the rules' (`ruleKey` ascending), and
        // a subject enumerated by several rules is one candidate evaluated
        // against all of them.
        //
        // L-1 — the **instance read is issued once per declared type**, not once
        // per (rule, type) pair: the declared types are collected first and the
        // batched read runs after the rule loop, so two rules on one type share
        // one statement (the census `should_instances_on` documents).
        let mut candidates: BTreeMap<incomplete::CandidateKey, BTreeSet<String>> = BTreeMap::new();
        let mut instances: HashMap<(String, String, String), BTreeMap<String, JsonValue>> =
            HashMap::new();
        let mut declared_types: BTreeSet<String> = BTreeSet::new();
        for rule in &rules {
            match &rule.arm {
                RuleArm::Fact => {
                    for fact in &facts {
                        candidates
                            .entry(incomplete::CandidateKey::Fact(fact.fact_key.clone()))
                            .or_default();
                    }
                }
                RuleArm::Node { type_name } => {
                    if SHOULD_BUILTIN_NODE_TOKENS.contains(&type_name.as_str()) {
                        for node in &nodes {
                            if node_kind_str(node.kind) == type_name {
                                candidates
                                    .entry(incomplete::CandidateKey::Node(
                                        node.document_id.0.clone(),
                                        node.node_id.0.clone(),
                                    ))
                                    .or_default()
                                    .insert(type_name.clone());
                            }
                        }
                    } else if registry
                        .node_types
                        .iter()
                        .any(|(declared, _)| declared == type_name)
                    {
                        declared_types.insert(type_name.clone());
                    }
                }
            }
        }
        for type_name in &declared_types {
            for ((document_id, node_id), properties) in
                self.should_instances_on(&mut c, &wiki_id.0, type_name)?
            {
                // SH-4: a node subject is a live graph node in this wiki — an
                // annotation whose node is gone (or lives in another wiki) is not
                // a candidate.
                if !node_set.contains(&(document_id.clone(), node_id.clone())) {
                    continue;
                }
                candidates
                    .entry(incomplete::CandidateKey::Node(
                        document_id.clone(),
                        node_id.clone(),
                    ))
                    .or_default()
                    .insert(type_name.clone());
                instances.insert((type_name.clone(), document_id, node_id), properties);
            }
        }

        let (doc_tags, attestations) = self.should_doc_scan_on(&mut c, wiki_id)?;
        let input = incomplete::EvaluationInput {
            wiki_id: wiki_id.0.clone(),
            rules,
            waivers,
            nodes,
            edges,
            facts,
            doc_tags,
            attestations,
            instances,
            candidates: candidates
                .into_iter()
                .map(|(key, types)| incomplete::Candidate { key, types })
                .collect(),
            registry,
        };
        let mut page = incomplete::evaluate(&input, query);
        page.watermark = watermark.to_string();
        Ok(page)
    }

    /// SH-32's additive whole-wiki read — **nodes**, one statement on the
    /// request's own connection (the accessor `list_wiki_nodes` keeps its U4
    /// paged shape; this is the view's batch, named unit work per SH-32). The
    /// evaluation never depends on the row order (it keys by coordinate), so no
    /// `ORDER BY` is paid here.
    fn should_nodes_on(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
    ) -> SpikeResult<Vec<Node>> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            c,
            "MATCH (n:N {wiki_id: $wiki}) \
             RETURN n.doc_id AS doc, n.node_id AS id, n.kind AS kind, n.value AS value, \
                    n.fact_key AS fk, n.target_doc AS td, n.target_node AS tn",
            p,
        )?;
        Ok(r.rows
            .iter()
            .filter_map(|row| {
                let document_id = as_str(&row[0])?;
                Some(node_from_row(&row[1..], &DocumentId(document_id)))
            })
            .collect())
    }

    /// SH-32's additive whole-wiki read — **edges**, one statement.
    fn should_edges_on(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
    ) -> SpikeResult<Vec<Edge>> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            c,
            "MATCH (e:Edge {wiki_id: $wiki}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt",
            p,
        )?;
        Ok(r.rows.iter().map(|row| edge_from_row(row)).collect())
    }

    /// SH-44 — the wiki's `:Fact` rows, one statement (the `:Fact` row is the
    /// candidate's identity; a deleted home document does not remove the fact,
    /// which is why this reads the rows directly rather than the paged
    /// `list_facts`' doc-joined shape).
    fn should_facts_on(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
    ) -> SpikeResult<Vec<Fact>> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            c,
            "MATCH (f:Fact {wiki_id: $wiki}) \
             RETURN f.fact_key AS key, f.value AS value, f.document_id AS doc, \
                    f.node_id AS node, f.updated_at AS updated, f.citations AS cites, \
                    f.auth_source AS src, f.auth_authority AS auth",
            p,
        )?;
        Ok(r.rows.iter().map(|row| fact_from_row(row)).collect())
    }

    /// SH-44's batched instance read — every **node** annotation of one declared
    /// custom type, in one statement on the request's connection (the paged
    /// `list_ontology_instances` accessor keeps its O3 shape; this is the view's
    /// own batch, the SH-32 "named unit work"). Only called after the type's
    /// presence is confirmed, so the absent-type case never reaches it.
    fn should_instances_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        type_name: &str,
    ) -> SpikeResult<HashMap<(String, String), BTreeMap<String, JsonValue>>> {
        let mut names: Vec<String> = self
            .ontology_properties()
            .into_iter()
            .filter(|d| {
                d.type_name == type_name
                    && d.entity == OntologyEntity::Node
                    && (d.wiki_id.is_empty() || d.wiki_id == wiki)
            })
            .map(|d| d.name)
            .collect();
        names.sort();
        names.dedup();
        let mut projected: Vec<String> = vec![
            "v.doc_id AS doc_id".to_string(),
            "v.node_id AS node_id".to_string(),
        ];
        for (index, name) in names.iter().enumerate() {
            projected.push(format!("v.{name} AS p{index}"));
        }
        let mut params = BTreeMap::new();
        let mut labels = vec![annotation_label(OntologyEntity::Node, type_name)];
        if let Some(term) = wiki_term(wiki) {
            labels.push(wiki_annotation_label(
                &term,
                OntologyEntity::Node,
                type_name,
            ));
        }
        params.insert(
            "labels".to_string(),
            Value::List(
                labels
                    .iter()
                    .map(|label| Value::String(label.as_str().into()))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        let query = format!(
            "MATCH (v) WHERE any(l IN labels(v) WHERE l IN $labels) AND v.entity = 'node' \
             RETURN {}",
            projected.join(", ")
        );
        let r = self.engine.write(c, &query, params)?;
        let mut out = HashMap::new();
        for row in &r.rows {
            let (Some(document_id), Some(node_id)) = (as_str(&row[0]), as_str(&row[1])) else {
                continue;
            };
            let mut properties = BTreeMap::new();
            for (index, name) in names.iter().enumerate() {
                properties.insert(name.clone(), stored_value_to_json(&row[2 + index]));
            }
            out.insert((document_id, node_id), properties);
        }
        Ok(out)
    }

    /// SH-13/SH-9/SH-10 — the wiki's `:Doc` rows, read **once** (L-3's merge of
    /// the two document scans this unit first landed). One statement yields both
    /// whole-wiki document facts the evaluation needs:
    ///
    /// * the citing documents' `tags` (the `citingFilter.documentTag` input,
    ///   SH-15/SH-13), and
    /// * the **set-valued** fiat binding — `factKey → every document whose stored
    ///   `(attests_wiki, attests_fact)` binds it` — read from the stored binding
    ///   on the attestation documents themselves, never through the per-record
    ///   projection `attestation_of` (`src/facts/mod.rs:442`), which returns one
    ///   record home-first and would let a superseded second attestation count.
    ///   The `attestation` tag is cosmetic and never consulted (a caller-created
    ///   tagged document is inert).
    fn should_doc_scan_on(
        &self,
        c: &mut relate::Connection,
        wiki_id: &WikiId,
    ) -> SpikeResult<DocScan> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = self.engine.write(
            c,
            "MATCH (d:Doc {wiki_id: $wiki}) \
             RETURN d.doc_id AS doc, d.tags AS tags, d.attests_wiki AS aw, \
                    d.attests_fact AS af",
            p,
        )?;
        let mut tags: HashMap<String, Vec<String>> = HashMap::new();
        let mut bindings: HashMap<String, BTreeSet<String>> = HashMap::new();
        for row in &r.rows {
            let Some(doc) = as_str(&row[0]) else {
                continue;
            };
            tags.insert(doc.clone(), as_str_list(&row[1]));
            // The binding predicate is the two-column one, kept exactly: an
            // `attests_fact` without this wiki's half is inert (and `approveFact`
            // is its only writer, so it cannot be produced).
            if as_str(&row[2]).as_deref() == Some(wiki_id.0.as_str()) {
                if let Some(fact) = as_str(&row[3]) {
                    bindings.entry(fact).or_default().insert(doc);
                }
            }
        }
        Ok((tags, bindings))
    }

    /// §4.8/N-19 test seam — insert a **live** `:ShouldWaiver` row for an
    /// existing identity with an explicit `createdAt`, standing in for a store
    /// written outside the engine. Two live rows for one identity are
    /// unreachable through the declare path (it answers `applied:false` or
    /// `409`), so the `integrity.duplicateKeys` counter and the winner rule
    /// have no other way to be exercised. No production caller.
    #[doc(hidden)]
    pub fn seed_should_waiver_row_for_test(
        &self,
        wiki_id: &WikiId,
        rule_key: &str,
        subject: &RuleSubject,
        reason: &str,
        created_at: &str,
    ) -> SpikeResult<()> {
        if created_at.is_empty() {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "the test seam requires an explicit createdAt".into(),
            )));
        }
        let record = ShouldWaiver {
            wiki_id: wiki_id.0.clone(),
            rule_key: rule_key.to_string(),
            subject: subject.clone(),
            reason: reason.to_string(),
            authorship: Authorship {
                source: AuthorshipSource::System,
                authority: Authority::System,
            },
            caller: "test-seam".to_string(),
            created_at: created_at.to_string(),
            retired_at: None,
            retired_by: None,
            content_hash: waiver_content_hash(subject, reason),
        };
        let mut c = self.engine.connection()?;
        c.begin()?;
        let outcome = (|| -> SpikeResult<()> {
            self.insert_should_waiver_on(&mut c, &record)?;
            Ok(())
        })();
        if let Err(e) = outcome {
            let _ = c.rollback();
            return Err(e);
        }
        self.commit_should_write(&mut c)?;
        Ok(())
    }

    /// Commit a rule/waiver write and return its commit bookmark as a decimal
    /// token (§5.1). No `/changes` row was written, so this is a bookmark and
    /// never a feed cursor.
    fn commit_should_write(&self, c: &mut relate::Connection) -> SpikeResult<u64> {
        let bookmark = self.commit(c)?;
        self.engine.record_bookmark(bookmark.clone());
        Ok(bookmark
            .as_deref()
            .and_then(RelateEngine::commit_seq_of)
            .unwrap_or(0))
    }
}

// ===========================================================================
// `WIKI-COMPILATION-SETTINGS` — the opaque per-wiki settings record
// (`docs/specs/wiki-compilation-settings-review.md` §4/§5; errata E2)
// ===========================================================================
//
// The **record** routes only: declare/list/retire. A setting is a relate row
// labelled `:WikiSetting` — a first-class record keyed by `(wikiId, settingKey)`
// with **at most one live row**, its retired rows history (the waiver branch).
// `schemaId` is **ownership** (a different one under a live key is a 409) and
// `schemaVersion`/`settings` are **content** (a change under the same owner is
// the `D-4(C)` atomic replace — tombstone and new live row in ONE transaction).
// No `/changes` row is written (`W-6`/`D-3`), and the engine never interprets,
// defaults or executes a setting (`WCS-4`, `INV-1`…`INV-9`).
impl RelateStore {
    fn setting_rows_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        only_key: Option<&str>,
    ) -> SpikeResult<Vec<WikiSetting>> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki.into()));
        let query = match only_key {
            Some(key) => {
                p.insert("key".to_string(), Value::String(key.into()));
                SETTING_ROW_QUERY_LIMITED
            }
            None => SETTING_ROW_QUERY,
        };
        let r = self.engine.write(c, query, p)?;
        Ok(r.rows
            .iter()
            .filter_map(|row| wiki_setting_from_row(row, wiki))
            .collect())
    }

    fn count_live_settings_on(&self, c: &mut relate::Connection, wiki: &str) -> SpikeResult<u64> {
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki.into()));
        let r = self.engine.write(
            c,
            "MATCH (s:WikiSetting {wiki_id: $wiki}) WHERE s.retired_at IS NULL \
             RETURN count(s) AS n",
            p,
        )?;
        Ok(r.rows
            .first()
            .and_then(|row| as_i64(&row[0]))
            .filter(|n| *n >= 0)
            .unwrap_or(0) as u64)
    }

    /// `WCS-5`/`W-4`/`W-2` — declare a setting. The branches, in order:
    /// a live row under the same `schemaId` with the same content is
    /// `applied:false`; a live row under the **same** `schemaId` with changed
    /// content is the `D-4(C)` **atomic replace** (tombstone + new live row in
    /// one transaction); a live row under a **different** `schemaId` is the
    /// `409 conflict` of ownership (`E2-1`), the holder unmoved; otherwise a new
    /// live row is inserted unless the wiki already holds the 16-live cap.
    pub fn declare_wiki_setting(
        &self,
        wiki_id: &WikiId,
        new: &NewSetting,
    ) -> SpikeResult<SettingsWriteOutcome<WikiSettingView>> {
        let _guard = self.lock_should_declarations();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let plan = (|| -> SpikeResult<SettingsPlan> {
            self.require_wiki_on(&mut c, wiki_id)?;
            validate_new_setting(new)?;
            let hash = settings_content_hash(&new.schema_id, new.schema_version, &new.settings);
            let rows = self.setting_rows_on(&mut c, &wiki_id.0, Some(&new.setting_key))?;
            if let Some(live) = rows.iter().find(|row| row.retired_at.is_none()) {
                if live.schema_id != new.schema_id {
                    return Ok(SettingsPlan::Conflict(format!(
                        "settingKey '{}' is held by a different schemaId; ownership transfer is \
                         retire + declare",
                        new.setting_key
                    )));
                }
                if live.content_hash == hash {
                    return Ok(SettingsPlan::Unchanged(live.clone()));
                }
                // `D-4(C)` — the tombstone and the new live row commit together.
                self.retire_live_setting_on(&mut c, &wiki_id.0, &new.setting_key, &new.authorship)?;
                let record = self.new_setting_row(wiki_id, new, hash);
                self.insert_wiki_setting_on(&mut c, &record)?;
                return Ok(SettingsPlan::Applied(record));
            }
            let live = self.count_live_settings_on(&mut c, &wiki_id.0)?;
            if live >= SETTINGS_MAX_LIVE as u64 {
                return Err(SpikeError::Store(StoreError::ValidationError(format!(
                    "a wiki may hold at most {SETTINGS_MAX_LIVE} live settings; this wiki has \
                     {live} — retire one before declaring another"
                ))));
            }
            let record = self.new_setting_row(wiki_id, new, hash);
            self.insert_wiki_setting_on(&mut c, &record)?;
            Ok(SettingsPlan::Applied(record))
        })();
        match plan {
            Ok(SettingsPlan::Unchanged(record)) => {
                let _ = c.rollback();
                Ok(SettingsWriteOutcome::Unchanged {
                    record: record.view(),
                })
            }
            Ok(SettingsPlan::Conflict(message)) => {
                let _ = c.rollback();
                Ok(SettingsWriteOutcome::Conflict { message })
            }
            Ok(SettingsPlan::NotFound(message)) => {
                let _ = c.rollback();
                Ok(SettingsWriteOutcome::NotFound { message })
            }
            Ok(SettingsPlan::Applied(record)) => {
                let token = self.commit_should_write(&mut c)?;
                Ok(SettingsWriteOutcome::Applied {
                    record: record.view(),
                    token,
                })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    fn new_setting_row(&self, wiki_id: &WikiId, new: &NewSetting, hash: String) -> WikiSetting {
        WikiSetting {
            wiki_id: wiki_id.0.clone(),
            setting_key: new.setting_key.clone(),
            schema_id: new.schema_id.clone(),
            schema_version: new.schema_version,
            settings: new.settings.clone(),
            authorship: new.authorship,
            caller: new.caller.clone(),
            created_at: now(),
            retired_at: None,
            retired_by: None,
            content_hash: hash,
        }
    }

    /// The one tombstone statement (the live row only). Shared by the replace
    /// and the retire route so both write the same fields. `WCS-8`: the
    /// tombstone records the retire's presented **authorship**; `caller` is a
    /// decode-layer presence check only and is not part of the record's
    /// `retiredBy` (`§4.1` types it `{source, authority}`).
    fn retire_live_setting_on(
        &self,
        c: &mut relate::Connection,
        wiki: &str,
        setting_key: &str,
        authorship: &Authorship,
    ) -> SpikeResult<String> {
        let at = now();
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki.into()));
        p.insert("key".to_string(), Value::String(setting_key.into()));
        p.insert("at".to_string(), Value::String(at.as_str().into()));
        p.insert(
            "src".to_string(),
            Value::String(authorship_source_str(authorship.source).into()),
        );
        p.insert(
            "auth".to_string(),
            Value::String(authorship_authority_str(authorship.authority).into()),
        );
        self.engine.write(c, SETTING_RETIRE, p)?;
        Ok(at)
    }

    fn insert_wiki_setting_on(
        &self,
        c: &mut relate::Connection,
        record: &WikiSetting,
    ) -> SpikeResult<()> {
        let mut p = wiki_setting_params(record);
        p.insert(
            "uid".to_string(),
            Value::String(
                format!(
                    "{}\u{1f}{}\u{1f}{}",
                    record.wiki_id, record.setting_key, record.created_at
                )
                .into(),
            ),
        );
        self.engine.write(c, SETTING_INSERT, p)?;
        Ok(())
    }

    /// `WCS-5`/`W-8` — retire a setting: a tombstone, never a delete. Retiring
    /// an already-retired key is `applied:false` (the newest tombstone); a key
    /// with **no row at all** is `404 not_found`.
    pub fn retire_wiki_setting(
        &self,
        wiki_id: &WikiId,
        setting_key: &str,
        // `WCS-8`: `caller` is a decode-layer presence check only — the engine
        // records the retire's **authorship** and never arbitrates the caller.
        _caller: &str,
        authorship: &Authorship,
    ) -> SpikeResult<SettingsWriteOutcome<WikiSettingView>> {
        let _guard = self.lock_should_declarations();
        let mut c = self.engine.connection()?;
        c.begin()?;
        let plan = (|| -> SpikeResult<SettingsPlan> {
            self.require_wiki_on(&mut c, wiki_id)?;
            validate_setting_key(setting_key)?;
            let rows = self.setting_rows_on(&mut c, &wiki_id.0, Some(setting_key))?;
            let Some(existing) = rows.iter().find(|row| row.retired_at.is_none()) else {
                // History-only: the no-op answers with the newest tombstone; no
                // row at all is the 404.
                return match rows.iter().max_by(|a, b| a.created_at.cmp(&b.created_at)) {
                    Some(retired) => Ok(SettingsPlan::Unchanged(retired.clone())),
                    None => Ok(SettingsPlan::NotFound(format!(
                        "setting '{setting_key}' not found in wiki {}",
                        wiki_id.0
                    ))),
                };
            };
            let at = self.retire_live_setting_on(&mut c, &wiki_id.0, setting_key, authorship)?;
            let mut retired = existing.clone();
            retired.retired_at = Some(at);
            retired.retired_by = Some(*authorship);
            Ok(SettingsPlan::Applied(retired))
        })();
        match plan {
            Ok(SettingsPlan::Unchanged(record)) => {
                let _ = c.rollback();
                Ok(SettingsWriteOutcome::Unchanged {
                    record: record.view(),
                })
            }
            Ok(SettingsPlan::Conflict(message)) => {
                let _ = c.rollback();
                Ok(SettingsWriteOutcome::Conflict { message })
            }
            Ok(SettingsPlan::NotFound(message)) => {
                let _ = c.rollback();
                Ok(SettingsWriteOutcome::NotFound { message })
            }
            Ok(SettingsPlan::Applied(record)) => {
                let token = self.commit_should_write(&mut c)?;
                Ok(SettingsWriteOutcome::Applied {
                    record: record.view(),
                    token,
                })
            }
            Err(e) => {
                let _ = c.rollback();
                Err(e)
            }
        }
    }

    /// `W-5` — the paged list. `counts` describes the **wiki** (every row, not
    /// the page and not `includeRetired`); `includeRetired` filters only the
    /// array. Ordering: `settingKey` ascending; **within one key the live row
    /// first, then the retired rows newest-first by `createdAt`, then
    /// `retiredAt`, then row identity** (`E2-3`). `integrity.duplicateKeys`
    /// counts only keys with more than one **live** row.
    pub fn list_wiki_settings(
        &self,
        wiki_id: &WikiId,
        include_retired: bool,
        limit: u64,
        offset: u64,
    ) -> SpikeResult<SettingsPage> {
        self.require_wiki(wiki_id)?;
        let mut c = self.engine.connection()?;
        let mut rows = self.setting_rows_on(&mut c, &wiki_id.0, None)?;
        rows.sort_by(|a, b| {
            a.setting_key
                .cmp(&b.setting_key)
                // `false` (a live row) sorts before `true` (a tombstone).
                .then_with(|| a.retired_at.is_some().cmp(&b.retired_at.is_some()))
                .then_with(|| b.created_at.cmp(&a.created_at))
                .then_with(|| b.retired_at.cmp(&a.retired_at))
                // `W-5`/`E2-3` (as amended 2026-12-23): the last term is the
                // **content hash**, a total-order guarantee rather than an
                // exercised branch — `created_at` is nanosecond resolution, so two
                // rows of one key never tie on it, and "row identity" would be
                // degenerate here because identity is a function of `created_at`.
                .then_with(|| a.content_hash.cmp(&b.content_hash))
        });
        let total = rows.len() as u64;
        let retired = rows.iter().filter(|row| row.retired_at.is_some()).count() as u64;
        let live = total.saturating_sub(retired);
        let mut per_key: BTreeMap<&str, u64> = BTreeMap::new();
        for row in rows.iter().filter(|row| row.retired_at.is_none()) {
            *per_key.entry(row.setting_key.as_str()).or_insert(0) += 1;
        }
        let duplicate_keys = per_key.values().filter(|n| **n > 1).count() as u64;
        let settings: Vec<WikiSettingView> = rows
            .iter()
            .filter(|row| include_retired || row.retired_at.is_none())
            .skip(usize::try_from(offset).unwrap_or(usize::MAX))
            .take(usize::try_from(limit).unwrap_or(usize::MAX))
            .map(|row| row.view())
            .collect();
        Ok(SettingsPage {
            wiki_id: wiki_id.0.clone(),
            settings,
            counts: SettingsCounts {
                live,
                retired,
                cap: SETTINGS_MAX_LIVE as u64,
                total,
            },
            limit,
            offset,
            integrity: SettingsIntegrity { duplicate_keys },
        })
    }
}

enum SettingsPlan {
    Applied(WikiSetting),
    Unchanged(WikiSetting),
    Conflict(String),
    NotFound(String),
}

const SETTING_ROW_QUERY: &str = "MATCH (s:WikiSetting {wiki_id: $wiki}) \
     RETURN s.setting_key AS setting_key, s.schema_id AS schema_id, \
            s.schema_version AS schema_version, s.settings AS settings, \
            s.auth_source AS auth_source, s.auth_authority AS auth_authority, \
            s.caller AS caller, s.created_at AS created_at, s.retired_at AS retired_at, \
            s.retired_by_source AS rb_source, s.retired_by_authority AS rb_authority, \
            s.content_hash AS content_hash \
     ORDER BY s.setting_key, s.created_at DESC";

const SETTING_ROW_QUERY_LIMITED: &str =
    "MATCH (s:WikiSetting {wiki_id: $wiki, setting_key: $key}) \
     RETURN s.setting_key AS setting_key, s.schema_id AS schema_id, \
            s.schema_version AS schema_version, s.settings AS settings, \
            s.auth_source AS auth_source, s.auth_authority AS auth_authority, \
            s.caller AS caller, s.created_at AS created_at, s.retired_at AS retired_at, \
            s.retired_by_source AS rb_source, s.retired_by_authority AS rb_authority, \
            s.content_hash AS content_hash \
     ORDER BY s.created_at DESC";

const SETTING_INSERT: &str =
    "CREATE (s:WikiSetting {uid: $uid, wiki_id: $wiki, setting_key: $key, \
     schema_id: $schema_id, schema_version: $schema_version, settings: $settings, \
     auth_source: $auth_source, auth_authority: $auth_authority, caller: $caller, \
     created_at: $created_at, retired_at: null, \
     retired_by_source: null, retired_by_authority: null, content_hash: $content_hash})";

const SETTING_RETIRE: &str =
    "MATCH (s:WikiSetting {wiki_id: $wiki, setting_key: $key}) WHERE s.retired_at IS NULL \
     SET s.retired_at = $at, s.retired_by_source = $src, \
         s.retired_by_authority = $auth";

fn wiki_setting_params(record: &WikiSetting) -> BTreeMap<String, Value> {
    let mut p = BTreeMap::new();
    p.insert(
        "wiki".to_string(),
        Value::String(record.wiki_id.as_str().into()),
    );
    p.insert(
        "key".to_string(),
        Value::String(record.setting_key.as_str().into()),
    );
    p.insert(
        "schema_id".to_string(),
        Value::String(record.schema_id.as_str().into()),
    );
    p.insert(
        "schema_version".to_string(),
        Value::Int(record.schema_version),
    );
    p.insert(
        "settings".to_string(),
        Value::String(canonical_setting_text(&record.settings).into()),
    );
    p.insert(
        "auth_source".to_string(),
        Value::String(authorship_source_str(record.authorship.source).into()),
    );
    p.insert(
        "auth_authority".to_string(),
        Value::String(authorship_authority_str(record.authorship.authority).into()),
    );
    p.insert(
        "caller".to_string(),
        Value::String(record.caller.as_str().into()),
    );
    p.insert(
        "created_at".to_string(),
        Value::String(record.created_at.as_str().into()),
    );
    p.insert(
        "content_hash".to_string(),
        Value::String(record.content_hash.as_str().into()),
    );
    p
}

fn canonical_setting_text(settings: &JsonValue) -> String {
    crate::relate::settings::settings_canonical(settings)
}

/// `WCS-8` — the tombstone's `retiredBy` is the A1 record (`{source,
/// authority}`), present only when both columns are present.
fn setting_retired_by_from_row(
    source: Option<String>,
    authority: Option<String>,
) -> Option<Authorship> {
    let source = source?;
    let authority = authority?;
    Some(Authorship {
        source: parse_authorship_source(&source),
        authority: parse_authorship_authority(&authority),
    })
}

fn wiki_setting_from_row(row: &[Value], wiki: &str) -> Option<WikiSetting> {
    let setting_key = as_str(&row[0])?;
    let schema_version = as_i64(&row[2])?;
    Some(WikiSetting {
        wiki_id: wiki.to_string(),
        setting_key,
        schema_id: as_str(&row[1]).unwrap_or_default(),
        schema_version,
        // WCS-7: the stored column is the **canonical** serialisation; parsing
        // it back preserves every value (including integer-vs-fractional number
        // kinds) and serves the same bytes on every read.
        settings: as_str(&row[3])
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_else(|| JsonValue::Object(serde_json::Map::new())),
        authorship: Authorship {
            source: parse_authorship_source(&as_str(&row[4]).unwrap_or_default()),
            authority: parse_authorship_authority(&as_str(&row[5]).unwrap_or_default()),
        },
        caller: as_str(&row[6]).unwrap_or_default(),
        created_at: as_str(&row[7]).unwrap_or_default(),
        retired_at: as_str(&row[8]),
        retired_by: setting_retired_by_from_row(as_str(&row[9]), as_str(&row[10])),
        content_hash: as_str(&row[11]).unwrap_or_default(),
    })
}

/// The two in-transaction declaration plans. `Conflict`/`NotFound` carry the
/// pinned message so the handler can render the §5.2/§5.4/§5.6 body without a
/// new `StoreError` variant or wire code.
enum ShouldRulePlan {
    Applied(ShouldRule),
    Unchanged(ShouldRule),
    Conflict(String),
    NotFound(String),
}

enum ShouldWaiverPlan {
    Applied(ShouldWaiver),
    Unchanged(ShouldWaiver),
    Conflict(String),
    NotFound(String),
}

impl ShouldRule {
    fn uid(&self) -> String {
        format!("{}\u{1f}{}", self.wiki_id, self.rule_key)
    }
}

impl ShouldWaiver {
    fn uid(&self) -> String {
        format!(
            "{}\u{1f}{}\u{1f}{}",
            self.wiki_id,
            self.rule_key,
            self.subject.identity_key()
        )
    }
}

impl RuleSubject {
    /// The in-row identity term (field-wise, never a path segment — SH-25's
    /// field-wise discipline applied to storage).
    fn identity_key(&self) -> String {
        match self {
            Self::Node {
                document_id,
                node_id,
            } => format!("node\u{1f}{document_id}\u{1f}{node_id}"),
            Self::Fact { wiki_id, fact_key } => format!("fact\u{1f}{wiki_id}\u{1f}{fact_key}"),
        }
    }
}

/// §4.8's waiver identity, as the list's grouping key: `(ruleKey, subjectKey)`.
/// The wiki is the list's own scope, so it is not repeated here.
fn should_waiver_identity(row: &ShouldWaiver) -> String {
    format!("{}\u{1f}{}", row.rule_key, row.subject.identity_key())
}

const SHOULD_RULE_ROW_QUERY: &str = "MATCH (r:ShouldRule {wiki_id: $wiki}) \
     RETURN r.rule_key AS rule_key, r.applies_kind AS applies_kind, \
            r.applies_type AS applies_type, r.kind AS kind, r.params AS params, \
            r.severity AS severity, r.auth_source AS auth_source, \
            r.auth_authority AS auth_authority, r.caller AS caller, \
            r.created_at AS created_at, r.retired_at AS retired_at, \
            r.retired_by_caller AS rb_caller, r.retired_by_source AS rb_source, \
            r.retired_by_authority AS rb_authority, r.content_hash AS content_hash \
     ORDER BY r.rule_key, r.created_at";

const SHOULD_RULE_ROW_QUERY_LIMITED: &str =
    "MATCH (r:ShouldRule {wiki_id: $wiki, rule_key: $key}) \
     RETURN r.rule_key AS rule_key, r.applies_kind AS applies_kind, \
            r.applies_type AS applies_type, r.kind AS kind, r.params AS params, \
            r.severity AS severity, r.auth_source AS auth_source, \
            r.auth_authority AS auth_authority, r.caller AS caller, \
            r.created_at AS created_at, r.retired_at AS retired_at, \
            r.retired_by_caller AS rb_caller, r.retired_by_source AS rb_source, \
            r.retired_by_authority AS rb_authority, r.content_hash AS content_hash \
     ORDER BY r.created_at";

const SHOULD_RULE_INSERT: &str =
    "CREATE (r:ShouldRule {uid: $uid, wiki_id: $wiki, rule_key: $key, \
     applies_kind: $applies_kind, applies_type: $applies_type, kind: $kind, \
     params: $params, severity: $severity, auth_source: $auth_source, \
     auth_authority: $auth_authority, caller: $caller, created_at: $created_at, \
     retired_at: null, retired_by_caller: null, retired_by_source: null, \
     retired_by_authority: null, content_hash: $content_hash})";

const SHOULD_RULE_RETIRE: &str =
    "MATCH (r:ShouldRule {wiki_id: $wiki, rule_key: $key}) WHERE r.retired_at IS NULL \
     SET r.retired_at = $at, r.retired_by_caller = $caller, \
         r.retired_by_source = $src, r.retired_by_authority = $auth";

// §5.6's list order (errata E2-5): **newest-first by `created_at`**, with a
// `created_at` tie broken by **`retired_at` DESC (NULL — the live row — first)**
// and then by the row's identity (`rule_key`, `subject_kind`, `subject_*`). The
// `retired_at DESC` term is what keeps the retire→re-declare pair deterministic
// on a tie: without it the live row and its tombstone sort arbitrarily, and the
// blind `sh43` cell's "the live row leads" would be a coin flip. `relate`'s
// `order_by_cmp` ranks `Null` last (`Value::order_type_rank`), so DESC puts it
// first, which is exactly the live row.
const SHOULD_WAIVER_ROWS_QUERY: &str = "MATCH (w:ShouldWaiver {wiki_id: $wiki}) RETURN \
     w.rule_key AS rule_key, w.subject_kind AS subject_kind, \
     w.subject_wiki_id AS subject_wiki_id, w.subject_document_id AS subject_document_id, \
     w.subject_node_id AS subject_node_id, w.subject_fact_key AS subject_fact_key, \
     w.reason AS reason, w.auth_source AS auth_source, \
     w.auth_authority AS auth_authority, w.caller AS caller, \
     w.created_at AS created_at, w.retired_at AS retired_at, \
     w.retired_by_caller AS rb_caller, w.retired_by_source AS rb_source, \
     w.retired_by_authority AS rb_authority, w.content_hash AS content_hash \
     ORDER BY w.created_at DESC, w.retired_at DESC, w.rule_key, w.subject_kind, \
              w.subject_document_id, w.subject_node_id, w.subject_fact_key";

const SHOULD_WAIVER_ROWS_BY_RULE_QUERY: &str =
    "MATCH (w:ShouldWaiver {wiki_id: $wiki, rule_key: $key}) RETURN \
     w.rule_key AS rule_key, w.subject_kind AS subject_kind, \
     w.subject_wiki_id AS subject_wiki_id, w.subject_document_id AS subject_document_id, \
     w.subject_node_id AS subject_node_id, w.subject_fact_key AS subject_fact_key, \
     w.reason AS reason, w.auth_source AS auth_source, \
     w.auth_authority AS auth_authority, w.caller AS caller, \
     w.created_at AS created_at, w.retired_at AS retired_at, \
     w.retired_by_caller AS rb_caller, w.retired_by_source AS rb_source, \
     w.retired_by_authority AS rb_authority, w.content_hash AS content_hash \
     ORDER BY w.created_at DESC, w.retired_at DESC, w.rule_key, w.subject_kind, \
              w.subject_document_id, w.subject_node_id, w.subject_fact_key";

const SHOULD_WAIVER_NODE_IDENTITY_QUERY: &str =
    "MATCH (w:ShouldWaiver {wiki_id: $wiki, rule_key: $key, subject_kind: 'node', \
     subject_document_id: $doc, subject_node_id: $node}) RETURN \
     w.rule_key AS rule_key, w.subject_kind AS subject_kind, \
     w.subject_wiki_id AS subject_wiki_id, w.subject_document_id AS subject_document_id, \
     w.subject_node_id AS subject_node_id, w.subject_fact_key AS subject_fact_key, \
     w.reason AS reason, w.auth_source AS auth_source, \
     w.auth_authority AS auth_authority, w.caller AS caller, \
     w.created_at AS created_at, w.retired_at AS retired_at, \
     w.retired_by_caller AS rb_caller, w.retired_by_source AS rb_source, \
     w.retired_by_authority AS rb_authority, w.content_hash AS content_hash \
     ORDER BY w.created_at";

const SHOULD_WAIVER_FACT_IDENTITY_QUERY: &str =
    "MATCH (w:ShouldWaiver {wiki_id: $wiki, rule_key: $key, subject_kind: 'fact', \
     subject_wiki_id: $swiki, subject_fact_key: $fkey}) RETURN \
     w.rule_key AS rule_key, w.subject_kind AS subject_kind, \
     w.subject_wiki_id AS subject_wiki_id, w.subject_document_id AS subject_document_id, \
     w.subject_node_id AS subject_node_id, w.subject_fact_key AS subject_fact_key, \
     w.reason AS reason, w.auth_source AS auth_source, \
     w.auth_authority AS auth_authority, w.caller AS caller, \
     w.created_at AS created_at, w.retired_at AS retired_at, \
     w.retired_by_caller AS rb_caller, w.retired_by_source AS rb_source, \
     w.retired_by_authority AS rb_authority, w.content_hash AS content_hash \
     ORDER BY w.created_at";

const SHOULD_WAIVER_INSERT: &str =
    "CREATE (w:ShouldWaiver {uid: $uid, wiki_id: $wiki, rule_key: $key, \
     subject_kind: $subject_kind, subject_wiki_id: $subject_wiki_id, \
     subject_document_id: $subject_document_id, subject_node_id: $subject_node_id, \
     subject_fact_key: $subject_fact_key, reason: $reason, \
     auth_source: $auth_source, auth_authority: $auth_authority, caller: $caller, \
     created_at: $created_at, retired_at: null, retired_by_caller: null, \
     retired_by_source: null, retired_by_authority: null, content_hash: $content_hash})";

const SHOULD_WAIVER_NODE_RETIRE: &str =
    "MATCH (w:ShouldWaiver {wiki_id: $wiki, rule_key: $key, subject_kind: 'node', \
     subject_document_id: $doc, subject_node_id: $node}) WHERE w.retired_at IS NULL \
     SET w.retired_at = $at, w.retired_by_caller = $caller, \
         w.retired_by_source = $src, w.retired_by_authority = $auth";

const SHOULD_WAIVER_FACT_RETIRE: &str =
    "MATCH (w:ShouldWaiver {wiki_id: $wiki, rule_key: $key, subject_kind: 'fact', \
     subject_wiki_id: $swiki, subject_fact_key: $fkey}) WHERE w.retired_at IS NULL \
     SET w.retired_at = $at, w.retired_by_caller = $caller, \
         w.retired_by_source = $src, w.retired_by_authority = $auth";

fn should_rule_params(record: &ShouldRule) -> BTreeMap<String, Value> {
    let mut p = BTreeMap::new();
    p.insert(
        "wiki".to_string(),
        Value::String(record.wiki_id.as_str().into()),
    );
    p.insert(
        "key".to_string(),
        Value::String(record.rule_key.as_str().into()),
    );
    p.insert(
        "applies_kind".to_string(),
        Value::String(record.arm.subject_kind().into()),
    );
    p.insert(
        "applies_type".to_string(),
        match record.arm.type_name() {
            Some(name) => Value::String(name.into()),
            None => Value::Null,
        },
    );
    p.insert(
        "kind".to_string(),
        Value::String(record.kind.as_str().into()),
    );
    p.insert(
        "params".to_string(),
        Value::String(
            serde_json::to_string(&record.params)
                .unwrap_or_else(|_| "null".to_string())
                .as_str()
                .into(),
        ),
    );
    p.insert(
        "severity".to_string(),
        Value::String(record.severity.as_str().into()),
    );
    p.insert(
        "auth_source".to_string(),
        Value::String(authorship_source_str(record.authorship.source).into()),
    );
    p.insert(
        "auth_authority".to_string(),
        Value::String(authorship_authority_str(record.authorship.authority).into()),
    );
    p.insert(
        "caller".to_string(),
        Value::String(record.caller.as_str().into()),
    );
    p.insert(
        "created_at".to_string(),
        Value::String(record.created_at.as_str().into()),
    );
    p.insert(
        "content_hash".to_string(),
        Value::String(record.content_hash.as_str().into()),
    );
    p
}

fn should_waiver_params(record: &ShouldWaiver) -> BTreeMap<String, Value> {
    let mut p = BTreeMap::new();
    p.insert(
        "wiki".to_string(),
        Value::String(record.wiki_id.as_str().into()),
    );
    p.insert(
        "key".to_string(),
        Value::String(record.rule_key.as_str().into()),
    );
    p.insert(
        "subject_kind".to_string(),
        Value::String(record.subject.subject_kind().into()),
    );
    let (swiki, doc, node, fkey) = match &record.subject {
        RuleSubject::Node {
            document_id,
            node_id,
        } => (
            None,
            Some(document_id.as_str()),
            Some(node_id.as_str()),
            None,
        ),
        RuleSubject::Fact { wiki_id, fact_key } => {
            (Some(wiki_id.as_str()), None, None, Some(fact_key.as_str()))
        }
    };
    p.insert(
        "subject_wiki_id".to_string(),
        swiki
            .map(|s| Value::String(s.into()))
            .unwrap_or(Value::Null),
    );
    p.insert(
        "subject_document_id".to_string(),
        doc.map(|s| Value::String(s.into())).unwrap_or(Value::Null),
    );
    p.insert(
        "subject_node_id".to_string(),
        node.map(|s| Value::String(s.into())).unwrap_or(Value::Null),
    );
    p.insert(
        "subject_fact_key".to_string(),
        fkey.map(|s| Value::String(s.into())).unwrap_or(Value::Null),
    );
    p.insert(
        "reason".to_string(),
        Value::String(record.reason.as_str().into()),
    );
    p.insert(
        "auth_source".to_string(),
        Value::String(authorship_source_str(record.authorship.source).into()),
    );
    p.insert(
        "auth_authority".to_string(),
        Value::String(authorship_authority_str(record.authorship.authority).into()),
    );
    p.insert(
        "caller".to_string(),
        Value::String(record.caller.as_str().into()),
    );
    p.insert(
        "created_at".to_string(),
        Value::String(record.created_at.as_str().into()),
    );
    p.insert(
        "content_hash".to_string(),
        Value::String(record.content_hash.as_str().into()),
    );
    p
}

fn retire_stamp_from_row(
    caller: Option<String>,
    source: Option<String>,
    authority: Option<String>,
) -> Option<RetireStamp> {
    let caller = caller?;
    Some(RetireStamp {
        caller,
        authorship: Authorship {
            source: parse_authorship_source(source.as_deref().unwrap_or("")),
            authority: parse_authorship_authority(authority.as_deref().unwrap_or("")),
        },
    })
}

fn should_rule_from_row(row: &[Value], wiki: &str) -> Option<ShouldRule> {
    let rule_key = as_str(&row[0])?;
    let applies_kind = as_str(&row[1]).unwrap_or_default();
    let arm = if applies_kind == "fact" {
        RuleArm::Fact
    } else {
        RuleArm::Node {
            type_name: as_str(&row[2]).unwrap_or_default(),
        }
    };
    Some(ShouldRule {
        wiki_id: wiki.to_string(),
        rule_key,
        arm,
        kind: as_str(&row[3]).unwrap_or_default(),
        // M4 — `params` is an **object** (§4.1). The write path normalises an
        // absent/`null` authored value to `{}` at decode; this read-side
        // normalisation keeps the same type for a row written before that
        // rule (or by a hand-edited store): a non-object column reads as `{}`,
        // never as the `null` SH-40 does not admit here.
        params: as_str(&row[4])
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .filter(serde_json::Value::is_object)
            .unwrap_or_else(|| serde_json::Value::Object(serde_json::Map::new())),
        severity: as_str(&row[5]).unwrap_or_else(|| SHOULD_SEVERITY.to_string()),
        authorship: Authorship {
            source: parse_authorship_source(&as_str(&row[6]).unwrap_or_default()),
            authority: parse_authorship_authority(&as_str(&row[7]).unwrap_or_default()),
        },
        caller: as_str(&row[8]).unwrap_or_default(),
        created_at: as_str(&row[9]).unwrap_or_default(),
        retired_at: as_str(&row[10]),
        retired_by: retire_stamp_from_row(as_str(&row[11]), as_str(&row[12]), as_str(&row[13])),
        content_hash: as_str(&row[14]).unwrap_or_default(),
    })
}

fn should_waiver_from_row(row: &[Value], wiki: &str) -> Option<ShouldWaiver> {
    let rule_key = as_str(&row[0])?;
    let subject_kind = as_str(&row[1]).unwrap_or_default();
    let subject = match subject_kind.as_str() {
        "fact" => RuleSubject::Fact {
            wiki_id: as_str(&row[2]).unwrap_or_default(),
            fact_key: as_str(&row[5]).unwrap_or_default(),
        },
        _ => RuleSubject::Node {
            document_id: as_str(&row[3]).unwrap_or_default(),
            node_id: as_str(&row[4]).unwrap_or_default(),
        },
    };
    Some(ShouldWaiver {
        wiki_id: wiki.to_string(),
        rule_key,
        subject,
        reason: as_str(&row[6]).unwrap_or_default(),
        authorship: Authorship {
            source: parse_authorship_source(&as_str(&row[7]).unwrap_or_default()),
            authority: parse_authorship_authority(&as_str(&row[8]).unwrap_or_default()),
        },
        caller: as_str(&row[9]).unwrap_or_default(),
        created_at: as_str(&row[10]).unwrap_or_default(),
        retired_at: as_str(&row[11]),
        retired_by: retire_stamp_from_row(as_str(&row[12]), as_str(&row[13]), as_str(&row[14])),
        content_hash: as_str(&row[15]).unwrap_or_default(),
    })
}

/// §4.5.3a.3 — the resolved coarse-pass candidate-pool cap. `binaryCandidatePool`
/// absent ⇒ the spec default 10×`top_k`; a present positive value is honored
/// (clamped only by the candidate count at the call site). `Some(0)` is already
/// an FS-3 `ValidationError` when `binaryFirstPass` is on, so the fallback here
/// is defensive.
fn binary_candidate_pool(options: &RagQueryOptions, top_k: usize) -> usize {
    match options.binary_candidate_pool {
        Some(n) if n > 0 => usize::try_from(n).unwrap_or(usize::MAX),
        _ => top_k.saturating_mul(10).max(top_k),
    }
}

fn validate_rag_options(query: &str, options: &RagQueryOptions) -> SpikeResult<()> {
    if query.trim().is_empty() {
        return Err(SpikeError::Store(StoreError::ValidationError(
            "query must be non-empty".into(),
        )));
    }
    if let Some(top_k) = options.top_k {
        if !(1..=50).contains(&top_k) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "topK must be in 1..=50".into(),
            )));
        }
    }
    if let Some(hops) = options.max_hops {
        if !(1..=5).contains(&hops) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "maxHops must be in 1..=5".into(),
            )));
        }
    }
    if let Some(filters) = &options.filters {
        if let Some(edge_type) = filters.edge_type {
            if !matches!(
                edge_type,
                EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
            ) {
                return Err(SpikeError::Store(StoreError::ValidationError(
                    "filters.edgeType must be link, embed, or crosslink".into(),
                )));
            }
        }
    }
    if let Some(mq) = &options.multi_query {
        if mq.enabled && mq.n == 0 {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "multiQuery.n must be a positive integer".into(),
            )));
        }
        // `n == 1` is a legal no-op fan-out (one variant); expansion itself
        // reports `MultiQueryExpansionFailed` when `n > 1` and there is no
        // distinct term to append (§4.5.3 / FS-19).
    }
    if let Some(true) = options.binary_first_pass {
        if options.binary_candidate_pool == Some(0) {
            return Err(SpikeError::Store(StoreError::ValidationError(
                "binaryCandidatePool must be a positive integer".into(),
            )));
        }
    }
    Ok(())
}

/// R-1 + R-2 (U13b, D-41) — the one width/usability predicate. `width == 0` with
/// an empty vector is rejected by the norm term, so the zero-length provider is
/// R-1 with `len == 0` on every non-zero store and R-2 on a (never-configured)
/// zero store.
///
/// **D-41:** a **width** mismatch is the distinct
/// `StoreError::EmbeddingDimensionMismatch { stored, provider }` (both widths
/// named), because "the provider is unreachable" is a false cause for a
/// reachable provider whose width disagrees with the store's persisted vector
/// index. Non-finite and all-zero vectors keep the **existing** R-2 mapping —
/// `EmbeddingUnavailable` (the unusable class) — so the two causes stay
/// distinguishable on the wire.
pub(crate) fn check_provider_vector(vector: &[f32], width: usize) -> Result<(), StoreError> {
    if vector.len() != width {
        return Err(StoreError::EmbeddingDimensionMismatch {
            stored: width,
            provider: vector.len(),
        });
    }
    if vector.iter().any(|v| !v.is_finite()) {
        return Err(StoreError::EmbeddingUnavailable);
    }
    let norm2: f64 = vector.iter().map(|v| (*v as f64) * (*v as f64)).sum();
    if norm2 == 0.0 || !norm2.is_finite() {
        return Err(StoreError::EmbeddingUnavailable);
    }
    Ok(())
}

async fn embed_query(
    store: &RelateStore,
    query: &str,
    options: &RagQueryOptions,
    provider: &dyn EmbeddingProvider,
) -> SpikeResult<Vec<f32>> {
    let text = if options.hyde == Some(true) {
        format!("{query} relevant passage")
    } else {
        query.to_string()
    };
    // U14: the provider call runs through the runtime reachability latch, so a
    // mid-session failure flips the status honest and a later success clears the
    // unreachable cause.
    let vector = store.embed_with_latch(provider, &text).await?;
    // R-1/R-2 at the query planner's one ingest point (vector mode, the hybrid
    // dense leg, and `hyde` alike): a bad provider vector never reaches the ANN.
    // D-41: the boundary also raises the additive `Incompatible` status cause on
    // a width mismatch.
    store.ensure_usable_embedding(&vector)?;
    Ok(vector)
}

fn store_error_of(e: SpikeError) -> StoreError {
    match e {
        SpikeError::Store(s) => s,
        _ => StoreError::EngineError,
    }
}

fn query_mode_str(m: QueryMode) -> &'static str {
    match m {
        QueryMode::Flat => "Flat",
        QueryMode::Graph => "Graph",
        QueryMode::Vector => "Vector",
        QueryMode::Hybrid => "Hybrid",
    }
}

fn parse_query_mode(s: &str) -> QueryMode {
    match s {
        "Graph" => QueryMode::Graph,
        "Vector" => QueryMode::Vector,
        "Hybrid" => QueryMode::Hybrid,
        _ => QueryMode::Flat,
    }
}

fn triple_from_row(row: &[Value]) -> Triple {
    let relation = as_str(&row[4]).unwrap_or_default();
    Triple {
        subject: (
            DocumentId(as_str(&row[0]).unwrap_or_default()),
            NodeId(as_str(&row[1]).unwrap_or_default()),
        ),
        relation: relation.clone(),
        object: (
            DocumentId(as_str(&row[2]).unwrap_or_default()),
            NodeId(as_str(&row[3]).unwrap_or_default()),
        ),
        relation_type: relation,
        created_at: as_str(&row[5]).unwrap_or_default(),
    }
}

fn tokenize(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_lowercase())
        .collect()
}

fn loc_key(doc: &DocumentId, node: &NodeId) -> String {
    format!("{}\u{1f}{}", doc.0, node.0)
}

fn members_value(members: &[(DocumentId, NodeId)]) -> Value {
    Value::List(
        members
            .iter()
            .map(|(d, n)| Value::String(loc_key(d, n).as_str().into()))
            .collect::<Vec<_>>()
            .into(),
    )
}

fn members_from_value(v: &Value) -> Vec<(DocumentId, NodeId)> {
    as_str_list(v)
        .into_iter()
        .filter_map(|key| {
            let (d, n) = key.split_once('\u{1f}')?;
            Some((DocumentId(d.to_string()), NodeId(n.to_string())))
        })
        .collect()
}

fn community_from_row(row: &[Value]) -> Community {
    Community {
        community_id: CommunityId(as_str(&row[0]).unwrap_or_default()),
        members: members_from_value(&row[3]),
        summary: as_str(&row[2]).unwrap_or_default(),
        wiki_id: WikiId(as_str(&row[1]).unwrap_or_default()),
        authorship: Authorship {
            source: parse_authorship_source(&as_str(&row[5]).unwrap_or_default()),
            authority: parse_authorship_authority(&as_str(&row[6]).unwrap_or_default()),
        },
    }
}

fn parse_community_state(s: &str) -> CommunityState {
    match s {
        "Stale" => CommunityState::Stale,
        _ => CommunityState::Fresh,
    }
}

fn require_wiki_query() -> &'static str {
    "MATCH (w:Wiki {wiki_id: $wiki}) RETURN 1 AS ok"
}

/// WI-14 — one reserved, contiguous change sequence. The import loads the epoch
/// once and numbers every row of its transaction from that base.
fn bump_seq(seq: &mut u64) -> u64 {
    *seq = seq.saturating_add(1);
    *seq
}

/// WI-6 — the stored `state` token for a restored document's **initial condition**
/// (the artifact records `Draft`/`Published`/`Archived`; no transition runs).
fn doc_state_token(state: DocState) -> &'static str {
    match state {
        DocState::Draft => "Draft",
        DocState::Published => "Published",
        DocState::Archived => "Archived",
    }
}

fn dedup(citations: &[(DocumentId, NodeId)]) -> Vec<(DocumentId, NodeId)> {
    // First-seen order is the stored order (the landed behaviour); the set makes
    // the dedup itself O(n) instead of the old `Vec::contains` scan.
    let mut seen: HashSet<&(DocumentId, NodeId)> = HashSet::with_capacity(citations.len());
    let mut out = Vec::with_capacity(citations.len());
    for c in citations {
        if seen.insert(c) {
            out.push(c.clone());
        }
    }
    out
}

/// Property values are lists of scalars in relate, so a citation is encoded as
/// `"<doc>\u{1f}<node>"` (the unit separator cannot occur in the id scheme).
fn citations_value(citations: &[(DocumentId, NodeId)]) -> Value {
    Value::List(
        citations
            .iter()
            .map(|(d, n)| Value::String(format!("{}\u{1f}{}", d.0, n.0).as_str().into()))
            .collect::<Vec<_>>()
            .into(),
    )
}

fn citations_from_value(v: &Value) -> Vec<(DocumentId, NodeId)> {
    match v {
        Value::List(items) => items
            .iter()
            .filter_map(|item| {
                let s = as_str(item)?;
                let (d, n) = s.split_once('\u{1f}')?;
                Some((DocumentId(d.to_string()), NodeId(n.to_string())))
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn fact_from_row(row: &[Value]) -> Fact {
    Fact {
        fact_key: as_str(&row[0]).unwrap_or_default(),
        value: as_str(&row[1]).unwrap_or_default(),
        document_id: DocumentId(as_str(&row[2]).unwrap_or_default()),
        node_id: NodeId(as_str(&row[3]).unwrap_or_default()),
        updated_at: as_str(&row[4]).unwrap_or_default(),
        citations: citations_from_value(&row[5]),
        authorship: Authorship {
            source: parse_authorship_source(&as_str(&row[6]).unwrap_or_default()),
            authority: parse_authorship_authority(&as_str(&row[7]).unwrap_or_default()),
        },
    }
}

/// **C4 / C4b (H1)** — the attestation document's marker tag. The tag is
/// **cosmetic**: a coordinate is an attestation iff its document carries the
/// approval's `attests_wiki`/`attests_fact` binding (written only by
/// [`RelateStore::approve_fact_tx`]) and the node resolves there. A caller can
/// create a document with this tag through the ordinary routes; it is inert.
pub(crate) const ATTESTATION_TAG: &str = "attestation";

/// **C4** — the second, cosmetic tag naming what the record is: an operator
/// assertion by fiat, never a silently-healthy substitute for a real citation.
pub(crate) const ATTESTATION_ASSERTION_TAG: &str = "operator-assertion";

/// **C4** — the attestation content node's id inside its own document (unique
/// per document; the document is per approval).
pub(crate) const ATTESTATION_NODE_ID: &str = "attestation";

/// The attestation document's title: the fact it attests and the operator's
/// reason, capped at the document-title limit (200 chars) on a character
/// boundary (a multi-byte reason is never split).
fn attestation_title(fact_key: &str, reason: &str) -> String {
    const MAX: usize = 200;
    let prefix = format!("Attestation: {fact_key} - ");
    let mut title: String = prefix.chars().take(MAX).collect();
    let room = MAX.saturating_sub(title.chars().count());
    title.extend(reason.chars().take(room));
    title
}

fn authorship_source_str(s: AuthorshipSource) -> &'static str {
    match s {
        AuthorshipSource::Human => "Human",
        AuthorshipSource::Agent => "Agent",
        AuthorshipSource::LlmHost => "LlmHost",
        AuthorshipSource::System => "System",
    }
}

fn parse_authorship_source(s: &str) -> AuthorshipSource {
    match s {
        "Agent" => AuthorshipSource::Agent,
        "LlmHost" => AuthorshipSource::LlmHost,
        "System" => AuthorshipSource::System,
        _ => AuthorshipSource::Human,
    }
}

fn authorship_authority_str(a: Authority) -> &'static str {
    match a {
        Authority::System => "System",
        Authority::Agent => "Agent",
        Authority::LlmHost => "LlmHost",
        Authority::HumanJunior => "HumanJunior",
        Authority::HumanSenior => "HumanSenior",
    }
}

fn parse_authorship_authority(s: &str) -> Authority {
    match s {
        "Agent" => Authority::Agent,
        "LlmHost" => Authority::LlmHost,
        "HumanJunior" => Authority::HumanJunior,
        "HumanSenior" => Authority::HumanSenior,
        _ => Authority::System,
    }
}

fn node_from_row(row: &[Value], document_id: &DocumentId) -> Node {
    let td = as_str(&row[4]);
    let tn = as_str(&row[5]);
    Node {
        document_id: document_id.clone(),
        node_id: NodeId(as_str(&row[0]).unwrap_or_default()),
        kind: parse_node_kind(&as_str(&row[1]).unwrap_or_default()),
        value: as_str(&row[2]),
        fact_key: as_str(&row[3]),
        target: match (td, tn) {
            (Some(d), Some(n)) if !d.is_empty() && !n.is_empty() => {
                Some((DocumentId(d), NodeId(n)))
            }
            _ => None,
        },
    }
}

fn edge_from_row(row: &[Value]) -> Edge {
    Edge {
        source: (
            DocumentId(as_str(&row[0]).unwrap_or_default()),
            NodeId(as_str(&row[1]).unwrap_or_default()),
        ),
        target: (
            DocumentId(as_str(&row[2]).unwrap_or_default()),
            NodeId(as_str(&row[3]).unwrap_or_default()),
        ),
        kind: parse_edge_kind(&as_str(&row[4]).unwrap_or_default()),
        state: parse_reference_state(&as_str(&row[5]).unwrap_or_default()),
        cross_wiki: matches!(&row[6], Value::Bool(true)),
        relation_type: as_str(&row[7]),
    }
}

fn edge_id(edge: &Edge) -> String {
    format!(
        "{}/{}->{}/{}:{}",
        edge.source.0 .0,
        edge.source.1 .0,
        edge.target.0 .0,
        edge.target.1 .0,
        edge_kind_str(edge.kind)
    )
}

/// GRAPH-OWNS-RELATION-AND-MERGE (§4.2.7.5): a `Relation` edge whose subject or
/// object node no longer exists in the (replaced) graph is pruned. A removed
/// end-point removes the triple; an edge between two retained nodes survives.
/// Only same-document endpoints are decided here — a cross-document endpoint is
/// left to the owning document's own pruning pass (the landed rule).
fn relation_edge_is_pruned(edge: &Edge, document_id: &DocumentId, nodes: &[Node]) -> bool {
    if edge.kind != EdgeKind::Relation {
        return false;
    }
    let source_vanished =
        edge.source.0 == *document_id && !nodes.iter().any(|n| n.node_id == edge.source.1);
    if source_vanished {
        return true;
    }
    edge.target.0 == *document_id && !nodes.iter().any(|n| n.node_id == edge.target.1)
}

/// Decode one JSON-encoded id array written by `record_change`.
fn parse_id_array(raw: Option<&str>) -> Vec<String> {
    raw.and_then(|s| serde_json::from_str::<Vec<String>>(s).ok())
        .unwrap_or_default()
}

/// The landed `iso_now()` shape: exactly 30 chars, 9 fractional digits, `Z`.
fn now() -> String {
    let dt = OffsetDateTime::now_utc();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:09}Z",
        dt.year(),
        u8::from(dt.month()),
        dt.day(),
        dt.hour(),
        dt.minute(),
        dt.second(),
        dt.nanosecond()
    )
}

fn node_kind_str(k: NodeKind) -> &'static str {
    match k {
        NodeKind::Content => "Content",
        NodeKind::Fact => "Fact",
        NodeKind::Reference => "Reference",
        NodeKind::Community => "Community",
    }
}

fn parse_node_kind(s: &str) -> NodeKind {
    match s {
        "Fact" => NodeKind::Fact,
        "Reference" => NodeKind::Reference,
        "Community" => NodeKind::Community,
        _ => NodeKind::Content,
    }
}

fn edge_kind_str(k: EdgeKind) -> &'static str {
    match k {
        EdgeKind::Link => "Link",
        EdgeKind::Embed => "Embed",
        EdgeKind::Crosslink => "Crosslink",
        EdgeKind::DocHead => "DocHead",
        EdgeKind::NextSection => "NextSection",
        EdgeKind::DocEnd => "DocEnd",
        EdgeKind::DocChild => "DocChild",
        EdgeKind::Relation => "Relation",
        EdgeKind::Member => "Member",
    }
}

fn parse_edge_kind(s: &str) -> EdgeKind {
    match s {
        "Embed" => EdgeKind::Embed,
        "Crosslink" => EdgeKind::Crosslink,
        "DocHead" => EdgeKind::DocHead,
        "NextSection" => EdgeKind::NextSection,
        "DocEnd" => EdgeKind::DocEnd,
        "DocChild" => EdgeKind::DocChild,
        "Relation" => EdgeKind::Relation,
        "Member" => EdgeKind::Member,
        _ => EdgeKind::Link,
    }
}

fn state_str(s: ReferenceState) -> &'static str {
    match s {
        ReferenceState::Fresh => "Fresh",
        ReferenceState::Stale => "Stale",
        ReferenceState::Resolved => "Resolved",
        ReferenceState::Broken => "Broken",
    }
}

fn parse_reference_state(s: &str) -> Option<ReferenceState> {
    match s.to_ascii_uppercase().as_str() {
        "FRESH" => Some(ReferenceState::Fresh),
        "STALE" => Some(ReferenceState::Stale),
        "RESOLVED" => Some(ReferenceState::Resolved),
        "BROKEN" => Some(ReferenceState::Broken),
        _ => None,
    }
}

fn doc_state_str(s: DocState) -> &'static str {
    match s {
        DocState::Draft => "Draft",
        DocState::Published => "Published",
        DocState::Archived => "Archived",
    }
}

fn parse_doc_state(s: &str) -> DocState {
    match s {
        "Published" => DocState::Published,
        "Archived" => DocState::Archived,
        _ => DocState::Draft,
    }
}

fn as_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.to_string()),
        _ => None,
    }
}

fn as_i64(v: &Value) -> Option<i64> {
    match v {
        Value::Int(i) => Some(*i),
        _ => None,
    }
}

fn as_str_list(v: &Value) -> Vec<String> {
    match v {
        Value::List(items) => items.iter().filter_map(as_str).collect(),
        _ => Vec::new(),
    }
}

/// Convert one already-normalized §4.1 JSON value to relate's stored `Value`.
/// The list arms are element-wise (one level, homogeneous, null-free); the
/// declaration/write validators have refused every other shape before here.
fn json_to_stored_value(value_type: OntologyValueType, value: &serde_json::Value) -> Value {
    match value_type {
        OntologyValueType::String => Value::String(value.as_str().unwrap_or_default().into()),
        OntologyValueType::Int => Value::Int(value.as_i64().unwrap_or_default()),
        OntologyValueType::Float => Value::Float(value.as_f64().unwrap_or_default()),
        OntologyValueType::Bool => Value::Bool(value.as_bool().unwrap_or_default()),
        OntologyValueType::ListString => Value::List(
            value
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .map(|item| Value::String(item.as_str().unwrap_or_default().into()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
                .into(),
        ),
        OntologyValueType::ListInt => Value::List(
            value
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .map(|item| Value::Int(item.as_i64().unwrap_or_default()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
                .into(),
        ),
        OntologyValueType::ListFloat => Value::List(
            value
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .map(|item| Value::Float(item.as_f64().unwrap_or_default()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
                .into(),
        ),
        OntologyValueType::ListBool => Value::List(
            value
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .map(|item| Value::Bool(item.as_bool().unwrap_or_default()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
                .into(),
        ),
    }
}

/// Project one stored annotation column back to JSON. A missing (`Null`) column
/// becomes JSON `null`; undeclared columns are never asked for (§4.5).
fn stored_value_to_json(value: &Value) -> serde_json::Value {
    match value {
        Value::Null => serde_json::Value::Null,
        Value::Bool(b) => serde_json::Value::Bool(*b),
        Value::Int(i) => serde_json::Value::Number((*i).into()),
        Value::Float(f) => serde_json::Number::from_f64(*f)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        Value::String(s) => serde_json::Value::String(s.to_string()),
        Value::List(items) => {
            serde_json::Value::Array(items.iter().map(stored_value_to_json).collect())
        }
        Value::Map(map) => serde_json::Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), stored_value_to_json(v)))
                .collect(),
        ),
        _ => serde_json::Value::Null,
    }
}

#[cfg(test)]
mod stage2_export_tests {
    use super::*;

    /// **OW-14 / H-9 / T-OW-50.** `validity_snapshot(wiki)` computes the §6.4
    /// findings into a local value and **neither clears the dirty flag nor
    /// rewrites the cached error list**. The cache half is made **non-vacuous**
    /// by seeding a sentinel finding: a fresh store's caches are both empty, so
    /// writing an empty map back would otherwise pass. The snapshot must return
    /// the **fresh** pair (no sentinel) while the sentinel survives in the cache.
    #[test]
    fn a_validity_snapshot_does_not_clear_the_dirty_flag_or_rewrite_the_cache() {
        let store = RelateStore::open_memory(4).expect("the in-memory adapter opens");
        let wiki = store
            .create_wiki("snapshot-wiki")
            .expect("create wiki")
            .wiki_id
            .0;
        {
            let mut slot = match store.ontology_validation_errors.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            slot.insert(wiki.clone(), vec!["sentinel-finding".to_string()]);
        }
        store.mark_ontology_dirty();
        assert!(
            store
                .ontology_dirty
                .load(std::sync::atomic::Ordering::Acquire),
            "precondition: the registry is dirty"
        );

        let (valid, errors) = store
            .validity_snapshot(&wiki)
            .expect("the snapshot computes");

        assert!(
            valid,
            "the fresh sweep has no finding, so the returned pair is the fresh one: {errors:?}"
        );
        assert!(
            !errors.iter().any(|error| error.contains("sentinel")),
            "T-OW-50: the returned pair must be the FRESH sweep, not the cached sentinel: {errors:?}"
        );
        assert!(
            store
                .ontology_dirty
                .load(std::sync::atomic::Ordering::Acquire),
            "T-OW-50: `validity_snapshot` must not clear the dirty flag"
        );
        let cached_after = match store.ontology_validation_errors.lock() {
            Ok(guard) => guard.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        assert_eq!(
            cached_after.get(&wiki),
            Some(&vec!["sentinel-finding".to_string()]),
            "T-OW-50: `validity_snapshot` must not overwrite the cached error list"
        );
    }
}
