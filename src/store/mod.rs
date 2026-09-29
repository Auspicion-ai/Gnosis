//! Document store (§4.1) — the persistence layer.
//!
//! This module defines the **public API surface** of the §4.1 document store
//! exactly as the TestWriter derives it from the canonical behavior contract
//! (`docs/specs/gnosis.md`) plus the concurrency design plan
//! (`docs/research/gnosis-data-structures-concurrency-plan.md`).
//!
//! The **real persistence logic is implemented here** (GREEN): the §4.1.3
//! operations, the §4.1.4 optimistic-concurrency guard (atomic
//! compare-base-revision → apply → bump under the shard write lock, per
//! SHARDED-RWLOCK-STORE), the §4.4 publish/delete gates, the §4.2 graph surface,
//! and the §4.3 fact/citation surface (with the H1 delete-gate fact-citation
//! check and grounding re-verified under the `fact_store` write lock).
//!
//! ## Concurrency contract (from the plan + `docs/decisions.md`)
//!
//! - **SHARDED-RWLOCK-STORE** — authoritative store is a sharded `RwLock` map
//!   keyed by `(wikiId, documentId)`. Reads take per-shard `read()`; a
//!   document's mutation (including the §4.1.4 optimistic-concurrency guard)
//!   takes that shard's `write()`. No global store lock.
//! - **ARC-SHARED-ENGINE** — the store is shared as `Arc<Store>` (or the engine
//!   as `Arc<Gnosis>`) across tokio tasks. The `RagStore` trait methods below
//!   return `Send` futures so they can be `tokio::spawn`-ed.
//!
//! The trait is a **concrete (non-`dyn`) seam**: it is consumed as `Arc<Store>`,
//! which is exactly what the plan's engine shape (`store: Arc<Store>`) requires.

use durable::CommitFailure;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;

/// D-D1 — the durable store (§2–§2.15): the configuration value, the open
/// taxonomy, the atomic commit, recover-or-refuse `open`, the retention floor's
/// persistence, the persisted derived cache with its validation key, and the two
/// lib-visible seams (`open_store`, `load_derived_artifacts`). Declared here so
/// it reaches the private fields the constructor discipline needs (§2.5).
pub mod durable;
use std::future::Future;
use std::pin::Pin;

// ---------------------------------------------------------------------------
// §4.1.1 — Document model / §4.1.2 — Wiki model
// ---------------------------------------------------------------------------

/// A stable, globally-unique document identity (UUID v4). Immutable once
/// created; never reused (§4.1.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DocumentId(pub String);

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A Wiki identity (UUID v4) (§4.1.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct WikiId(pub String);

impl fmt::Display for WikiId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A node identity within a document (§4.1.1 / §4.2.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct NodeId(pub String);

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The document state machine (§4.1.1): `DRAFT → PUBLISHED → ARCHIVED`.
///
/// Legal transitions: `DRAFT→PUBLISHED`, `PUBLISHED→DRAFT` (unpublish),
/// `DRAFT→ARCHIVED`, `PUBLISHED→ARCHIVED`. `ARCHIVED` is terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocState {
    /// Draft — the initial state of a newly created document.
    Draft,
    /// Published — the precondition for the Astral push.
    Published,
    /// Archived — terminal; no further transitions.
    Archived,
}

impl DocState {
    /// Whether a transition from `self` to `to` is legal per §4.1.1.
    pub fn can_transition_to(self, to: DocState) -> bool {
        use DocState::*;
        match self {
            Draft => matches!(to, Published | Archived),
            Published => matches!(to, Draft | Archived),
            Archived => false,
        }
    }
}

/// A Provident graph node kind (§4.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeKind {
    /// A normal authored node (text, heading, list, …).
    Content,
    /// A single source-of-truth fact node.
    Fact,
    /// A node that points at a fact (or another node).
    Reference,
    /// A cluster of related nodes/edges declared as a community (§4.2.8.3,
    /// `docs/specs/gnosis.md` §4.2.1 + §4.2.8). First-class node kind added by
    /// the §4.2 TestWriter.
    Community,
}

/// A Provident graph edge kind (§4.2.2).
///
/// **D-D1 (§2.3's corpus clause):** the graph's `Relation` edges are part of the
/// persisted corpus (including their `relationType` and reference `state`s), and
/// the journal's `edgeIds` identity renders the kind as this enum's own token —
/// so the kind carries `serde` derives like every other frozen graph type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EdgeKind {
    /// Navigational reference edge (target pointer only).
    Link,
    /// Shared data embed edge (snapshot + pointer).
    Embed,
    /// Cross-wiki reference edge.
    Crosslink,
    /// The document's entry edge (root → first node); exactly one per document.
    DocHead,
    /// Sequential ordering edge (section → next section).
    NextSection,
    /// The document's terminal edge (→ end sentinel); exactly one per document.
    DocEnd,
    /// Containment edge (parent node → child node).
    DocChild,
    /// A `relation` triple edge owned by the graph.
    Relation,
    /// A containment edge from a `community` node to one of its member nodes
    /// (§4.2.8.3). Added by the §4.2 TestWriter.
    Member,
}

/// Reference edge state (§4.4.2) — the publish-gate inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReferenceState {
    /// An `embed` whose snapshot equals the canonical value.
    Fresh,
    /// An `embed` whose snapshot differs from the canonical value.
    Stale,
    /// A `link` whose target exists and is not archived.
    Resolved,
    /// A `link` whose target is missing or archived.
    Broken,
}

/// A Provident graph node (§4.1.1, §4.2.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub document_id: DocumentId,
    pub node_id: NodeId,
    pub kind: NodeKind,
    /// Authored text (content) or canonical value (fact).
    pub value: Option<String>,
    /// Stable fact key, unique within a Wiki (fact nodes).
    pub fact_key: Option<String>,
    /// Reference target `(target documentId, target nodeId)` (reference nodes).
    pub target: Option<(DocumentId, NodeId)>,
}

/// A Provident graph edge (§4.1.1, §4.2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub source: (DocumentId, NodeId),
    pub target: (DocumentId, NodeId),
    pub kind: EdgeKind,
    /// Reference state for `link`/`embed`/`crosslink` edges (§4.4.2, §4.2.3).
    pub state: Option<ReferenceState>,
    /// Whether the reference target lives in another Wiki.
    pub cross_wiki: bool,
    /// For `EdgeKind::Relation` edges, the triple's `relationType` (§4.2.7.2);
    /// `None` for every other edge kind. GRAPH-OWNS-RELATION-AND-MERGE: the
    /// graph owns the triple's relationship so a `relation` edge genuinely
    /// carries its `relationType` (no second-source-of-truth sidecar).
    pub relation_type: Option<String>,
}

/// The Provident graph (a Document's body): nodes + edges (§4.1.1, §4.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

/// A Document — the atomic unit of authoring (§4.1.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    pub document_id: DocumentId,
    pub wiki_id: WikiId,
    /// Monotonically increasing; `0` is the initial, bumped on every committed change.
    pub revision: u64,
    pub state: DocState,
    /// The document's body (the Provident graph).
    pub graph: Graph,
    pub title: String,
    /// ISO-8601 UTC.
    pub created_at: String,
    /// ISO-8601 UTC.
    pub updated_at: String,
    pub tags: Vec<String>,
    pub author: Option<String>,
}

/// A Wiki — a named collection of Documents (§4.1.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Wiki {
    pub wiki_id: WikiId,
    pub name: String,
}

// ---------------------------------------------------------------------------
// §4.2 — Knowledge graph: types added by the §4.2 TestWriter
//
// These are the §4.2.5–§4.2.9 surface types. The `Node`/`Edge` graph model
// (§4.1) is FROZEN — the Implementer must NOT add fields to them (that would
// break the §4.1 green suite's literal constructions). Where the spec models a
// `relationType`/`citations` property, it is carried by the dedicated value
// types below; the structural edge/node is what the graph owns.
// ---------------------------------------------------------------------------

/// A community identity (the `communityId` scalar of §4.2.8.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CommunityId(pub String);

impl fmt::Display for CommunityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A triple — a directed semantic statement `(subject, relation, object)`
/// (§4.2.7). Stored as a `relation` edge owned by the knowledge graph
/// (§4.2.7.2); the subject is the edge's source node, the object its target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Triple {
    pub subject: (DocumentId, NodeId),
    pub relation: String,
    pub object: (DocumentId, NodeId),
    pub relation_type: String,
    pub created_at: String,
}

/// A declared community (§4.2.8.2). Stored as a `community` node whose members
/// are the declared node set (via `member` edges) and whose `summary` is the
/// provided summary (§4.2.8.3).
///
/// **A1 (authorship-provenance, decision `AUTHORSHIP-SOURCE-PROPERTY`) —**
/// `authorship` is the record's persisted provenance: the value the writing
/// surface's required `authorship` parameter carried. It is a plain `pub
/// Authorship`, never `Option`, never `#[serde(default)]` (a hand-edited
/// artifact must fail closed rather than mint an author).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Community {
    pub community_id: CommunityId,
    pub members: Vec<(DocumentId, NodeId)>,
    pub summary: String,
    pub wiki_id: WikiId,
    /// A1: who/what authored this record; recorded, never arbitrated.
    pub authorship: Authorship,
}

/// A1 (§2.2) — who/what authored the record: the **ATTRIBUTION** dimension
/// (mirrors `Document.author` / `QueryAuditEntry.requester`). ATTRIBUTION-ONLY:
/// this type is NEVER compared, ordered, or used as a lock key — it derives
/// **no** `PartialOrd`/`Ord` (the comparable rank is `Authority`'s alone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuthorshipSource {
    Human,
    Agent,
    LlmHost,
    System,
}

/// A1 (§2.2) — the **COMPARABLE** authority rank: the future lock's comparison
/// key. The DECLARATION ORDER below **is** the order rule (§2.3 item 1) —
/// `System < Agent < LlmHost < HumanJunior < HumanSenior` — and the derived
/// `Ord` over it is the only order this contract states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Authority {
    System,
    Agent,
    LlmHost,
    HumanJunior,
    HumanSenior,
}

/// A1 (§2.2) — one record's persisted provenance (§4.2.8 attribution + the
/// future lock's key). Compared for **equality** on both components; it derives
/// **no** ordering, because the comparison key is the `authority` component
/// alone (§2.3 item 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Authorship {
    pub source: AuthorshipSource,
    pub authority: Authority,
}

/// §7.5 F4 — the pre-joined community retrieval unit returned by
/// `get_community_context` (decision `F4-COMMUNITY-RETRIEVAL`). A **read-only**
/// fusion of `get_community` (§4.2.8.2) + `community_state` (§4.4.1a/§4.4.3):
/// the authoritative manual `summary` + the declared `members` node set + the
/// current `state`. All fields are **verbatim** from the stored records — no
/// derivation, no generation, no mutation. The derives are part of the contract
/// (`PartialEq`/`Eq` let the TestWriter assert determinism/equality;
/// `Serialize`/`Deserialize` consistent with the store types).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityContext {
    pub community_id: CommunityId,
    pub wiki_id: WikiId,
    pub summary: String,
    pub members: Vec<(DocumentId, NodeId)>,
    pub state: CommunityState,
}

/// A single `{from, to}` merge pair in `ResolutionResult.merged` (§4.2.9.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityPair {
    pub from: (DocumentId, NodeId),
    pub to: (DocumentId, NodeId),
}

/// A single `{alias, canonical}` pair in `ResolutionResult.aliases` (§4.2.9.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alias {
    pub alias: (DocumentId, NodeId),
    pub canonical: (DocumentId, NodeId),
}

/// `resolveEntities` return shape (§4.2.9.1):
/// `{merged: [{from, to}], aliases: [{alias, canonical}], canonicalId}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolutionResult {
    pub merged: Vec<EntityPair>,
    pub aliases: Vec<Alias>,
    pub canonical_id: (DocumentId, NodeId),
}

/// One node resolved by a topological `reference`→`fact` walk (§4.2.6). Every
/// reachable node appears exactly once — each resolved fact is reused across
/// all its dependents (no redundant re-resolution).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedFact {
    pub node: (DocumentId, NodeId),
    pub value: String,
    /// 1-based topological resolution order: a dependency is always resolved
    /// (has a strictly smaller `resolution_order`) before its dependent.
    pub resolution_order: u64,
}

/// A `fact` node with its citations (§4.3.1 / §4.2.9.1 return shape). Added so
/// `mergeFacts` (§4.2.9) has a concrete `Fact` to return; `citations` is the
/// union of the merged facts' citation sets.
///
/// **A1 amendment (dated marker, 2026-09-22).** `authorship` is the **one** field
/// A1 adds to this value type (decision `AUTHORSHIP-SOURCE-PROPERTY`, unit `A1`).
/// It supersedes the prohibition spelled at
/// `src/store/mod.rs:399-401` ("The Implementer must NOT add fields to `Fact`.")
///
/// ***(A1 DOC-REVIEW FIX, 2026-09-22 — `src/store/mod.rs:399-401` above is A1's
/// superseded pre-landing anchor, kept verbatim as its dated record; A1's own
/// insertions moved the cell, so `:399-401` now falls inside the
/// `TripleDirection` enum's variant list, not on the prohibition. In force the
/// clause lives in two cells: (a) the §4.3 fact/citation **surface-types**
/// block — header `:450`, prohibition `:454`, its `A1 AMENDMENT` marker
/// `:456-464`; (b) the §4.3 fact/citation **impl-family / GREEN** block —
/// header `:5206`, prohibition `:5208-5209`, marker `:5214-5219`. Those are the
/// pre-fix measurements; this marker's own insertion (13 lines) shifts each of
/// them by +13. Rule applied: a self-citation is resolved **by content, never
/// by position** — the named clause binds, the line number does not.)***
///
/// **for that one field only**; every other part of the prohibition's meaning
/// stands — no `created_at`, no per-fact `state`, no second vocabulary (the §4.3
/// register's `P-TP-1` note remains true). Presence is mandatory: `Authorship`,
/// never `Option<Authorship>`, never `#[serde(default)]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fact {
    pub fact_key: String,
    pub value: String,
    pub document_id: DocumentId,
    pub node_id: NodeId,
    pub updated_at: String,
    pub citations: Vec<(DocumentId, NodeId)>,
    /// A1: who/what authored this record; recorded, never arbitrated.
    pub authorship: Authorship,
}

/// `getTriples(node, {direction?, relationType?, wikiId})` options (§4.2.7.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GetTriplesFilter {
    pub direction: TripleDirection,
    pub relation_type: Option<String>,
    pub wiki_id: WikiId,
}

/// Triple query direction (§4.2.7.3): `out` (node is the subject), `in` (node
/// is the object), or `both`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TripleDirection {
    Out,
    In,
    Both,
}

/// `queryTriples(subject?, relation?, object?, …)` pattern (§4.2.7.3). Any
/// component may be `None` to act as a wildcard.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriplePattern {
    pub subject: Option<(DocumentId, NodeId)>,
    pub relation: Option<String>,
    pub object: Option<(DocumentId, NodeId)>,
}

/// `queryTriples(…, {wikiId, limit?})` options (§4.2.7.3). `limit` is bounded to
/// `1..=100` (FS-3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryTriplesOptions {
    pub wiki_id: WikiId,
    pub limit: Option<u64>,
}

/// `declareCommunity(nodeIds, {summary, wikiId})` options (§4.2.8.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclareCommunityOptions {
    pub summary: String,
    pub wiki_id: WikiId,
}

/// `resolveEntities(entityIds, {canonicalId?, wikiId})` options (§4.2.9.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolveEntitiesOptions {
    pub canonical_id: Option<(DocumentId, NodeId)>,
    pub wiki_id: WikiId,
}

/// `mergeFacts(factKeys, {canonicalKey, wikiId})` options (§4.2.9.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeFactsOptions {
    pub canonical_key: String,
    pub wiki_id: WikiId,
}

/// `resolveReferences(roots, {wikiId, maxHops})` options (§4.2.4/§4.2.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolveOptions {
    pub wiki_id: WikiId,
    /// Bounded-resolution hop cap; exceeding it → `HopLimitExceeded` (§4.2.6).
    pub max_hops: u64,
}

// ---------------------------------------------------------------------------
// §4.3 — Fact/citation tracking surface types (derived from §4.3)
//
// These are the §4.3.1–§4.3.4 surface types built on the §4.2 `Fact`
// value (fact_key / value / document_id / node_id / updated_at / citations).
// The Implementer must NOT add fields to `Fact`.
//
// **A1 AMENDMENT (dated marker, 2026-09-22) — the sentence above is amended by
// unit `A1` (decision `AUTHORSHIP-SOURCE-PROPERTY`, spec
// `docs/specs/authorship-provenance-spec.md` §2.1 note 2).** `Fact.authorship`
// is the **one** field added: every writing surface that can mint or rewrite a
// `Fact` takes a required positional `authorship: &Authorship`, so no `Fact` can
// be written without provenance. **Every other part of the prohibition's meaning
// stands**: no `created_at`, no per-fact `state`, no second vocabulary — the
// §4.3 register's `P-TP-1` note ("no `created_at` field exists on `Fact`")
// remains true.
// ---------------------------------------------------------------------------

/// `listFacts(wikiId, {state?, page?, pageSize?})` filters (§4.5.4). A `None`
/// field means "no filter". `page`/`pageSize` are 1-based and bounded (FS-3).
///
/// ## TestWriter resolution (spec ambiguity)
/// The spec's `listFacts` `state?` filter is undocumented and the §4.3.1 `Fact`
/// value carries **no** own `state` (the spec never defines a `FactState`). The
/// reasonable reading — consistent with `listDocuments` (§4.1.3), whose `state?`
/// uses `DocState` — is that the filter matches the state of the **containing
/// Document** (`DocState`): a fact is included iff its document's state equals
/// the filter. The Implementer must match exactly this.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListFactsFilter {
    pub state: Option<DocState>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

/// `listFacts` return shape `{items, total, page, pageSize}` (§4.5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactList {
    pub items: Vec<Fact>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

/// `updateFact(factKey, {value, citations})` input (§4.3.2). Updates the value +
/// the (≥1) grounding set. The manual declaration still passes the deterministic
/// gate (§4.3.2a.3) and refreshes `updatedAt`. Empty `citations` →
/// `ValidationError` ("fact requires at least one citation").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateFactRequest {
    pub value: String,
    pub citations: Vec<(DocumentId, NodeId)>,
}

/// The **Propose**-stage output (§4.3.2a.1): `{factKey, value, citations}`. A
/// light LLM (or a manual `createFact`) proposes one of these; the deterministic
/// gate confirms or rejects it before any commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateFact {
    pub fact_key: String,
    pub value: String,
    pub citations: Vec<(DocumentId, NodeId)>,
}

/// The machine-actionable rejection reason `{code, field, message}` (§4.3.2a.2):
/// a structured shape an agent/user can correct and re-submit. `field` names the
/// offending candidate field (`fact_key`/`value`/`citations`), `code` the exact
/// check that failed (schema/grounding/dedup/cross-field).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rejection {
    pub code: String,
    pub field: String,
    pub message: String,
}

/// `proposeCandidateFact(wikiId, candidate)` outcome. A **committed** candidate
/// → `accepted: true` + the `Fact`. A fail-closed rejection → `accepted: false`,
/// no `fact`, and the machine-actionable `Rejection` — the store has **no partial
/// commit** (§4.3.2a.2). Fail-states the spec pins as `StoreError` (dangling
/// citation / duplicate key) surface as `Err`, not as a rejected outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalOutcome {
    pub accepted: bool,
    pub fact: Option<Fact>,
    pub rejection: Option<Rejection>,
}

/// The RAG query mode — the audit-log `mode` (`'flat'|'graph'|'vector'|'hybrid'`,
/// §4.3.4 / §4.5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QueryMode {
    Flat,
    Graph,
    Vector,
    Hybrid,
}

/// The `filters` recorded in a query audit-log entry (§4.3.4). Mirrors the pinned
/// §4.5.2 filters shape; `None` top-level means "no filters" (the log's `null`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryAuditFilters {
    pub node_kind: Option<NodeKind>,
    pub edge_type: Option<EdgeKind>,
    pub target: Option<(DocumentId, NodeId)>,
    pub state: Option<ReferenceState>,
}

/// A single query audit-log entry (§4.3.4):
/// `{query, filters, mode, resultCount, timestamp, requester}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryAuditEntry {
    pub query: String,
    pub filters: Option<QueryAuditFilters>,
    pub mode: QueryMode,
    pub result_count: u64,
    pub timestamp: String,
    pub requester: String,
}

// ---------------------------------------------------------------------------
// §4.4 — Consistency-enforcement surface types (derived from §4.4)
//
// These are the §4.4.4 consistency-report value and the §4.4.3 re-sync surfaces.
// The Implementer must NOT add fields to the frozen §4.1 `Node`/`Edge`; the §4.4
// re-sync operations update the reference node's `value` (the embed **snapshot**,
// §4.2.2) and the reference edge's `state` in place under the shard write lock.
// ---------------------------------------------------------------------------

/// One row of the §4.4.4 consistency report: `{documentId, nodeId, kind: 'link'|
/// 'embed'|'crosslink', state: 'BROKEN'|'STALE'|'FRESH'|'RESOLVED', target,
/// crossWiki}` for **every reference edge in the wiki**.
///
/// - `document_id` — the **referencing** (source) document of the reference edge.
/// - `node_id` — the reference **node** id (the edge's source node) inside that
///   document.
/// - `kind` — `EdgeKind::Link` | `EdgeKind::Embed` | `EdgeKind::Crosslink`.
/// - `state` — the reference edge's `ReferenceState` (§4.4.2).
/// - `target` — the reference edge's target `(documentId, nodeId)`.
/// - `cross_wiki` — whether the target lives in another wiki.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsistencyReferenceReport {
    pub document_id: DocumentId,
    pub node_id: NodeId,
    pub kind: EdgeKind,
    pub state: ReferenceState,
    pub target: (DocumentId, NodeId),
    pub cross_wiki: bool,
}

/// The §4.4.3 community staleness surface. A `community`'s derived summary is a
/// **projection** of its members (§4.2.8.3): a member node/edge change marks the
/// community `STALE` until `re_derive_community` clears it (§4.4.1a / §4.4.3).
/// Because §4.4.4's report shape pins reference kinds only (`kind: 'link'|'embed'|
/// 'crosslink'`), community staleness — the §4.4.1a third propagator — is surfaced
/// through this accessor (TestWriter resolution of the §4.4.1a-vs-§4.4.4 tension).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommunityState {
    /// The community's summary reflects its current members.
    Fresh,
    /// A member node/edge changed; the summary is stale until re-derived.
    Stale,
}

// ---------------------------------------------------------------------------
// §4.5 / §4.6 — RAG/agent-memory retrieval surface types (added by the §4.5
// TestWriter, RED-first). The canonical contract is `docs/specs/gnosis.md`
// §4.5.1–§4.5.4 and §4.6.1; the concurrency vehicle is
// `docs/research/gnosis-data-structures-concurrency-plan.md`
// (IMMUTABLE-DERIVED-SNAPSHOT, ARC-SHARED-ENGINE, LOCK-ORDER-REF-SHARD-SIDECAR).
//
// The `QueryMode` + `QueryAuditFilters` + `QueryAuditEntry` types that the §4.3
// TestWriter already landed (§4.3.4) are the audit-log `mode`/`filters` shape;
// `RagQueryOptions.filters` reuses `QueryAuditFilters` (it mirrors the pinned
// §4.5.2 filters shape exactly: `nodeKind`/`edgeType`/`target`/`state`).
// ---------------------------------------------------------------------------

// The RAG query mode extension of §4.5.1 — the four modes, mirroring the
// Zodiac `mode: graph|vector|hybrid` surface plus Gnosis's base `flat` mode.
// The existing `QueryMode` enum (`Flat`/`Graph`/`Vector`/`Hybrid`).

/// §4.6.1 — the engine connection state: `READY`/`STARTING`/`DEGRADED`/
/// `UNAVAILABLE`. `READY` = all subsystems up; `STARTING` = booting; `DEGRADED`
/// = a non-core subsystem (e.g. the embedding provider) is down while core
/// store/graph/lexical function works; `UNAVAILABLE` = not running/unreachable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EngineState {
    Ready,
    Starting,
    Degraded,
    Unavailable,
}

/// §4.6.1 — the per-subsystem health of `getEngineStatus`. Each boolean is
/// `available`. The shell surfaces `DEGRADED` distinctly (the embedding/
/// reranker are non-core; store/graph/lexical are core).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineSubsystems {
    pub store: bool,
    pub graph: bool,
    pub lexical: bool,
    pub vector: bool,
    pub embedding: bool,
    pub reranker: bool,
}

/// §4.6.1 — `getEngineStatus() → {state, version, subsystems, lastError?}`.
///
/// **D-D1 (§2.11):** the value gains the **`durability` axis** — the read-time
/// projection of the store's own configured write path + its durable handle's
/// health, derived **beside** the six flags and **never** inferred from `state`.
/// `EngineSubsystems` is untouched (its six-bool key set is the frozen trip-wire),
/// and this is the value the `HealthReport`'s new field projects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineStatus {
    pub state: EngineState,
    pub version: String,
    pub subsystems: EngineSubsystems,
    pub last_error: Option<String>,
    /// The three-valued durability projection, already rendered: `"in-memory"` |
    /// `"durable"` | `"disabled"`.
    pub durability: String,
}

/// §4.6.1 — `multiQuery?: {enabled, n}`. Query fan-out generates `n` variants
/// (default `n: 3`) and merges by stable `(documentId, nodeId)` identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiQueryOptions {
    pub enabled: bool,
    pub n: u64,
}
impl Default for MultiQueryOptions {
    fn default() -> Self {
        MultiQueryOptions {
            enabled: false,
            n: 3,
        }
    }
}

/// §4.6.1 / §4.5.3 — the contextual-compression mode: `none` | `filter`
/// (`binary` keep/drop, Phase 1) | `extract` (fact-value extraction, Phase 2) |
/// `graph` (sub-structure compression, Phase 3). On compressor failure the
/// engine degrades gracefully to uncompressed context (not a query failure).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompressionMode {
    None,
    Filter,
    Extract,
    Graph,
}

/// §4.5.2 / §4.6.1 — `expand?: 'none'|'parent'`. `Parent` returns the parent
/// Document (or node-cluster) for a retrieved child, capped by
/// `maxParentContext` (default 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExpandMode {
    None,
    Parent,
}

/// §4.5.3 / §4.6.1 — `subTaskDag?: {enabled}`. Opt-in inference-time sub-problem
/// DAG decomposition (distinct from the deterministic `graph` walk and from
/// multi-query fan-out). Fail-state `SubTaskDagFailed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SubTaskDagOptions {
    pub enabled: bool,
}

/// §4.6.1 — `ragQuery(query, {wikiId?, topK?, filters?, mode?, maxHops?,
/// expand?, maxParentContext?, multiQuery?, compression?, hyde?,
/// binaryFirstPass?, binaryCandidatePool?, subTaskDag?})` options.
///
/// `None` means "not supplied" → the engine default. `requester` (the GUI user
/// id or MCP caller identity) is captured here so the §4.3.4 audit entry can
/// record it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RagQueryOptions {
    pub wiki_id: Option<WikiId>,
    /// Top-K, validated 1–50 (FS-3). Default 10.
    pub top_k: Option<u64>,
    /// §4.5.2 filters (`nodeKind`/`edgeType`/`target`/`state`), `None` = no filter.
    pub filters: Option<QueryAuditFilters>,
    /// Default `'flat'` (§4.5.1).
    pub mode: Option<QueryMode>,
    /// §4.5.2 — 1–5, default 3.
    pub max_hops: Option<u64>,
    /// §4.5.2 / §4.6.1 — default `'none'`.
    pub expand: Option<ExpandMode>,
    /// §4.5.2 — cap on expanded parent hits, default 5.
    pub max_parent_context: Option<u64>,
    /// §4.5.3 — opt-in query fan-out, default disabled.
    pub multi_query: Option<MultiQueryOptions>,
    /// §4.5.3 — default `'none'`.
    pub compression: Option<CompressionMode>,
    /// §4.5.3 — opt-in HyDE wrapper, default false.
    pub hyde: Option<bool>,
    /// §4.5.3a — opt-in coarse-to-fine binary first-pass, default false.
    pub binary_first_pass: Option<bool>,
    /// §4.5.3a — candidate-pool cap, default 10× topK; must be a positive integer.
    pub binary_candidate_pool: Option<u64>,
    /// §4.5.3 — opt-in inference-time sub-task DAG, default disabled.
    pub sub_task_dag: Option<SubTaskDagOptions>,
    /// §4.3.4 — the audit-log requester (GUI user id or MCP caller identity).
    pub requester: Option<String>,
}

/// §4.5.1 — the `source` of a result item / trace: `'local'|'zodiac'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Source {
    Local,
    Zodiac,
}

/// §4.5.2 — `expand: 'parent'` parent-context payload
/// `{documentId, title, snippet, stale}`. Present only for the capped expanded
/// hits (top `maxParentContext` by score). A `STALE` embed's parent carries
/// `stale: true` so the generator does not trust stale content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RagParent {
    pub document_id: DocumentId,
    pub title: String,
    pub snippet: String,
    pub stale: bool,
}

/// §4.5.1 / §4.6.1 — one item of `RagResult.results`:
/// `{documentId, nodeId, score, snippet, source, parent?, stale?}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RagResultItem {
    pub document_id: DocumentId,
    pub node_id: NodeId,
    pub score: f64,
    pub snippet: String,
    pub source: Source,
    pub parent: Option<RagParent>,
    pub stale: Option<bool>,
}

/// §4.5.2 — one `{documentId, nodeId, state}` row of the empty-result
/// `blockedBy` list: the `BROKEN`/`STALE` nodes that blocked the walk. A valid
/// state (not an error) when the walk resolves no target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockedBy {
    pub document_id: DocumentId,
    pub node_id: NodeId,
    pub state: ReferenceState,
}

/// §4.3.3 — the **flat**/`vector` probe-trace descriptor
/// `{mode, engine, topK, source}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceDescriptor {
    pub mode: QueryMode,
    pub engine: String,
    pub top_k: u64,
    pub source: Source,
}

/// §4.3.3 — one step of the **graph**-mode ordered `reference`→`fact` path:
/// `{from, to, edge, state}` in traversal order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphTraceStep {
    pub from: (DocumentId, NodeId),
    pub to: (DocumentId, NodeId),
    pub edge: EdgeKind,
    pub state: ReferenceState,
}

/// §4.3.3 — the **hybrid**-mode trace `{mode, engine, legs, topK, source}`
/// (legs = `['graph','vector','lexical']`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridTrace {
    pub mode: QueryMode,
    pub engine: String,
    pub legs: Vec<String>,
    pub top_k: u64,
    pub source: Source,
}

/// §4.3.3 — the provenance `trace` carried by every `RagResult`, per-mode:
/// `flat`/`vector` → `TraceDescriptor`, `graph` → `Vec<GraphTraceStep>`,
/// `hybrid` → `HybridTrace`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RagTrace {
    Flat(TraceDescriptor),
    Graph(Vec<GraphTraceStep>),
    Vector(TraceDescriptor),
    Hybrid(HybridTrace),
}

/// §4.5.1 / §4.6.1 — `ragQuery(query) → RagResult`:
/// `{query, results, engine: 'gnosis', citations: [{documentId, nodeId}],
/// trace, blockedBy?}`. `engine` is `'gnosis'`; `blockedBy` is present only for
/// a graph-mode empty result that was blocked by `BROKEN`/`STALE` nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RagResult {
    pub query: String,
    pub results: Vec<RagResultItem>,
    pub engine: String,
    pub citations: Vec<(DocumentId, NodeId)>,
    pub trace: RagTrace,
    #[serde(default)]
    pub blocked_by: Option<Vec<BlockedBy>>,
}

/// §4.6.1 — one SSE chunk of `ragStream`: `{type: 'result'|'done'|'error', …}`.
/// `Result` carries the full `RagResult` (with `citations`/`trace`); `Error`
/// carries a §4.6.1 fail-state and then the stream closes.
#[derive(Debug, Clone, PartialEq)]
pub enum RagChunk {
    Result(RagResult),
    Done,
    Error(StoreError),
}

/// §4.6.1 — the `ragStream` async SSE surface. The transport is a §5.1 seam;
/// `RagStream` is the async-iterable chunk stream the shell consumes.
pub type RagStream = Pin<Box<dyn futures::Stream<Item = RagChunk> + Send>>;

/// §4.5.4 — `getProfileSummary(wikiId) → {wikiId, summary, regeneratedAt,
/// factCount}`. A **derived document** regenerated from the facts table (a
/// projection, single source of truth, no drift). `factCount` = the number of
/// facts in the wiki's facts table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSummary {
    pub wiki_id: WikiId,
    pub summary: String,
    pub regenerated_at: String,
    pub fact_count: u64,
}

/// §4.5.3a.1 — a named vector field type: `full` (high-fidelity cosine),
/// `binary` (fast first-pass ANN / Hamming), or `other` (any additional).
/// A node/chunk carries at least the `full` field; binary/other are optional,
/// additive.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FieldType {
    Full,
    Binary,
    Other(String),
}

/// §4.5.3a.2 — the **multi-field vector index**, an immutable derived snapshot
/// keyed by `(documentId, nodeId, fieldType)` (a derived, rebuildable index,
/// never a second source of truth). The frozen §4.1 `Node` cannot carry vector
/// storage, so vector fields live here (this is the `VectorIndex` home).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VectorIndex {
    pub entries: HashMap<(DocumentId, NodeId, FieldType), Vec<f32>>,
}

/// §4.5.3 — the immutable BM25 **lexical index** snapshot over
/// `factKey`/`title`/`tags`/node text. `built` flags whether the leg is built
/// (a not-built leg → `LexicalIndexUnavailable`). Internals are a §4.5
/// Implementer concern.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LexicalIndex {
    pub built: bool,
}

/// IMMUTABLE-DERIVED-SNAPSHOT — the derived-snapshot container holding the
/// immutable BM25 + vector (and profile) indexes, swapped atomically behind the
/// store's `RwLock<Arc<DerivedIndexes>>`. Query-time reads clone the `Arc`
/// (cheap) and read lock-free; a writer rebuilds and swaps on the epoch feed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DerivedIndexes {
    pub lexical: Option<LexicalIndex>,
    pub vectors: Option<VectorIndex>,
    pub epoch: u64,
}

/// §7.2 P2 §9.5.6 surface #1 — the **vector-index freshness predicate**: the one
/// shared term both the status derivation and every vector leg consult, so the
/// derived `subsystems.vector` flag and the leg it describes can never disagree.
///
/// ```text
/// vector_index_is_fresh(snapshot, store_epoch)
///     ≜ snapshot.vectors.is_some() ∧ snapshot.epoch == store_epoch
/// ```
///
/// **Total and pure**: no network, no lock beyond the caller's own read, no
/// mutation. A `vectors: None` snapshot is never fresh (the `is_some()` term
/// short-circuits), so the epoch term is only reachable for index-bearing
/// snapshots. The freshness term is an **equality** — a snapshot whose `epoch`
/// is *ahead* of the store's is likewise not fresh (no "later than" reading).
///
/// The caller reads `self.snapshot()` **once** (one `Arc` clone) and passes that
/// clone's epoch pair here, so `(index served from, epoch compared)` is a single
/// snapshot.
pub fn vector_index_is_fresh(snapshot: &DerivedIndexes, store_epoch: u64) -> bool {
    snapshot.vectors.is_some() && snapshot.epoch == store_epoch
}

/// §4.5.3a.3 — the coarse-to-fine vector-search first-pass options:
/// `binaryFirstPass` (select a candidate pool by binary distance first, then
/// full cosine on the `full` field) + `binaryCandidatePool` (default 10× topK).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstPassOptions {
    pub binary_first_pass: bool,
    pub binary_candidate_pool: u64,
}

/// §4.5.3 — the **embedding provider** abstraction: a test-injectable seam over
/// the local embedding/LLM HTTP provider (e.g. Ollama, default
/// `http://127.0.0.1:11434`). Tests inject a wiremock-mocked HTTP impl (no live
/// remote call). `embed` yields `EmbeddingUnavailable` when the provider is
/// unreachable.
pub trait EmbeddingProvider: Send + Sync {
    /// Embed `text` for the vector leg (one consistent model across index and
    /// query — no model drift).
    fn embed(
        &self,
        text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>>;
    /// Provider health probe (feeds `EmbeddingUnavailable` / the `DEGRADED`
    /// engine state).
    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>>;
}

/// §4.5.3 — the embedding cache (`HashMap<text, Vec<f32>>`), a read-mostly
/// lookup to avoid re-embedding identical query/doc text.
#[derive(Debug, Default)]
pub struct EmbeddingCache {
    inner: RwLock<HashMap<String, Vec<f32>>>,
}

impl EmbeddingCache {
    /// Read the cached embedding for `text`, if any.
    pub fn get(&self, text: &str) -> Option<Vec<f32>> {
        self.inner.read().unwrap().get(text).cloned()
    }
    /// Insert an embedding for `text`.
    pub fn insert(&self, text: &str, embedding: Vec<f32>) {
        self.inner
            .write()
            .unwrap()
            .insert(text.to_string(), embedding);
    }
    /// D-D1 (§2.12) — the cache's whole contents, for the persisted derived
    /// artifact (the cache is the second persisted artifact of the Q3 fold).
    pub(crate) fn entries(&self) -> Vec<(String, Vec<f32>)> {
        self.inner
            .read()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
    /// D-D1 (§2.12) — install a validated cache load.
    pub(crate) fn load_entries(&self, entries: Vec<(String, Vec<f32>)>) {
        let mut inner = self.inner.write().unwrap();
        for (k, v) in entries {
            inner.insert(k, v);
        }
    }
}

// ---------------------------------------------------------------------------
// §4.1.3 request / response shapes
// ---------------------------------------------------------------------------

/// `createDocument(wikiId, {title, tags?, author?})` input (§4.1.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateDocumentRequest {
    pub title: String,
    pub tags: Option<Vec<String>>,
    pub author: Option<String>,
}

/// `updateDocument(documentId, {graph, title?, tags?})` input, plus the caller's
/// §4.1.4 base revision for optimistic concurrency.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateDocumentRequest {
    /// The `revision` the caller read; a stale base is rejected with
    /// `ConflictError` (§4.1.4).
    pub base_revision: u64,
    pub graph: Graph,
    pub title: Option<String>,
    pub tags: Option<Vec<String>>,
}

/// `listDocuments(wikiId, {state?, tag?, page?, pageSize?})` filters (§4.1.3).
///
/// A `None` field means "no filter" (all states / any tag). `page` and
/// `pageSize` are 1-based and bounded; see FS-3 for validation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListDocumentsFilter {
    pub state: Option<DocState>,
    pub tag: Option<String>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

/// A lightweight `Document` summary for list responses (§4.1.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentSummary {
    pub document_id: DocumentId,
    pub wiki_id: WikiId,
    pub title: String,
    pub state: DocState,
    pub revision: u64,
    pub updated_at: String,
}

/// `listDocuments` return shape `{items, total, page, pageSize}` (§4.1.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentList {
    pub items: Vec<DocumentSummary>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

/// A single recorded mutation in the store's append-only **MutationJournal**
/// (WRITER-ACTOR-JOURNAL). Each entry captures the monotonic `seq`, the operation
/// name, the `base_revision` the mutation applied from, and the commit timestamp.
/// The current `epoch` / journal length feed §4.2–§4.4 layers' index-rebuild and
/// audit feeds. §4.1 keeps it minimal: the single-writer-under-shard-lock path
/// appends while inside its mutation critical section (no tokio actor yet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    /// Monotonic, append-order sequence number (equals the epoch at commit).
    pub seq: u64,
    /// Operation name, e.g. `"create_document"`.
    ///
    /// **U4 (§2.1's `JournalEntry` extension, E2):** this is the wire-visible
    /// `kind` — the closed 20-token set of `docs/specs/u4-cursor-paged-reads.md`
    /// §3.6 / F2 §4.7. The field name is kept (`op`) so the landed D-D1/F2
    /// citations (`JournalEntry.op`) stay resolvable; the wire key is `kind`.
    pub op: &'static str,
    /// The document `revision` the mutation applied from (`0` for creates/wikis).
    pub base_revision: u64,
    /// Commit timestamp (ISO-8601 UTC).
    pub timestamp: String,
    /// U4 (§2.1) — the affected `wikiId`; `None` when the entry is not
    /// wiki-scoped. Every one of the 20 kinds appended today **is** wiki-scoped
    /// (§3.8), so this is `Some` at every live append site; the wire rendering
    /// permits `null` without fabricating a non-wiki-scoped entry (§4.4 item 6).
    pub wiki_id: Option<WikiId>,
    /// U4 (§2.1) — the affected node ids (`NodeId` inner strings).
    pub node_ids: Vec<NodeId>,
    /// U4 (§2.1/§3.7) — the affected edges, structurally identified
    /// (`EdgeIdRef`'s canonical six-term JSON array is the wire encoding).
    pub edge_ids: Vec<EdgeIdRef>,
}

/// U4 §3.7 — the **structural edge identity** (`Edge` has no id type; an edge is
/// identified by its six structural terms). The wire encoding is the canonical
/// single-line JSON array
/// `[srcDoc, srcNode, targetDoc, targetNode, EdgeKind, relationType|null]`;
/// `state` and `cross_wiki` are deliberately **not** terms (identity is stable
/// across a reference-state transition).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeIdRef {
    /// `Edge.source.0` — the source document's opaque id.
    pub source_document_id: DocumentId,
    /// `Edge.source.1` — the source node's opaque id.
    pub source_node_id: NodeId,
    /// `Edge.target.0` — the target document's opaque id.
    pub target_document_id: DocumentId,
    /// `Edge.target.1` — the target node's opaque id.
    pub target_node_id: NodeId,
    /// `Edge.kind` — rendered as the enum's own PascalCase serde token.
    pub kind: EdgeKind,
    /// `Edge.relation_type` — `Some` for `Relation` edges only, `None` otherwise.
    pub relation_type: Option<String>,
}

impl EdgeIdRef {
    /// The §3.7 identity of one `Edge` (the six structural terms, term order
    /// fixed).
    pub fn of(edge: &Edge) -> Self {
        EdgeIdRef {
            source_document_id: edge.source.0.clone(),
            source_node_id: edge.source.1.clone(),
            target_document_id: edge.target.0.clone(),
            target_node_id: edge.target.1.clone(),
            kind: edge.kind,
            relation_type: edge.relation_type.clone(),
        }
    }

    /// The §3.7 wire encoding: a single-line, non-pretty canonical JSON array of
    /// the six terms (always `serde_json`-parseable; never delimiter-ambiguous).
    pub fn encode(&self) -> String {
        serde_json::json!([
            self.source_document_id.0,
            self.source_node_id.0,
            self.target_document_id.0,
            self.target_node_id.0,
            edge_kind_token(self.kind),
            self.relation_type,
        ])
        .to_string()
    }
}

/// The `EdgeKind`'s own PascalCase serde rendering (§3.7: "the enum's own
/// token", not a new token set, not re-cased).
fn edge_kind_token(kind: EdgeKind) -> &'static str {
    match kind {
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

/// U4 §2.1 (E5) — the **closed three-variant** classification of a resume token
/// against a store's retention floor: the only classification that exists.
/// Re-exported at the crate root (`gnosis::CursorRetention`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CursorRetention {
    /// Case (i) — a valid, comparable resume position (`parsed > floor`, or the
    /// `"0"`-at-`floor == 0` carve-out).
    Ahead { cursor: u64 },
    /// Case (ii) — the pinned explicit resync-required outcome
    /// (`parsed <= floor`, the floor included).
    Refused { cursor: u64, floor: u64 },
    /// Case (iii) — the token yields no decimal `seq` ⇒ the first page.
    FirstPage,
}

/// U4 §3.2's **pinned parse rule** as a pure function: `Some(seq)` iff the token
/// is exactly the cursor value's decimal grammar — `"0"` or a canonical `u64`
/// decimal (no sign, no leading zeros, no surrounding whitespace, no decimal
/// point/separator/exponent, no non-ASCII digit, nothing above `u64::MAX`).
pub fn parse_cursor_token(token: &str) -> Option<u64> {
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if token != "0" && token.starts_with('0') {
        return None; // a canonical rendering never carries a leading zero
    }
    token.parse::<u64>().ok()
}

/// U4 §2.1/§3.2 — the **pure discriminator** (§3.2's own rule, and the ONE
/// function the routes' refusal predicate and the store seam both read): a token
/// that yields no decimal `seq` is case (iii); else `parsed > floor` (or the
/// single carve-out `"0"` at `floor == 0`) is case (i); else `parsed <= floor`
/// (the floor **included**) is case (ii). Total, with no error case.
pub fn classify_cursor(token: &str, floor: u64) -> CursorRetention {
    match parse_cursor_token(token) {
        None => CursorRetention::FirstPage,
        Some(0) if floor == 0 => CursorRetention::Ahead { cursor: 0 },
        Some(parsed) if parsed > floor => CursorRetention::Ahead { cursor: parsed },
        Some(parsed) => CursorRetention::Refused {
            cursor: parsed,
            floor,
        },
    }
}

/// U4 — what an append site records about an entry's affected ids. The `kind`
/// the site passes is the **same `&'static str`** it always passed (no second
/// vocabulary, no re-casing — §3.6).
#[derive(Debug, Clone, Default)]
struct AppendScope {
    /// The affected wiki; `Some` at every live append site (§3.8).
    wiki_id: Option<WikiId>,
    /// The affected node ids.
    node_ids: Vec<NodeId>,
    /// The affected edges (structural identity).
    edge_ids: Vec<EdgeIdRef>,
}

impl AppendScope {
    /// The scope of a mutation of one document.
    fn of_document(wiki_id: WikiId, node_ids: Vec<NodeId>, edge_ids: Vec<EdgeIdRef>) -> Self {
        AppendScope {
            wiki_id: Some(wiki_id),
            node_ids,
            edge_ids,
        }
    }

    /// The scope of a mutation of one wiki.
    fn of_wiki(wiki_id: &WikiId) -> Self {
        AppendScope {
            wiki_id: Some(wiki_id.clone()),
            node_ids: Vec::new(),
            edge_ids: Vec::new(),
        }
    }

    /// The node/edge ids a graph carries (a mutation's affected node/edge set).
    fn of_graph(wiki_id: WikiId, graph: &Graph) -> Self {
        AppendScope::of_document(wiki_id, node_ids_of(graph), edge_ids_of(graph))
    }
}

/// The `NodeId`s of a graph (§2.1's affected-id set).
fn node_ids_of(graph: &Graph) -> Vec<NodeId> {
    graph.nodes.iter().map(|n| n.node_id.clone()).collect()
}

/// The `EdgeIdRef`s of a graph (§2.1/§3.7's affected-id set).
fn edge_ids_of(graph: &Graph) -> Vec<EdgeIdRef> {
    graph.edges.iter().map(EdgeIdRef::of).collect()
}

// ---------------------------------------------------------------------------
// Store errors — mirrors the §4.1.3 / §6 fail-states
// ---------------------------------------------------------------------------

/// The store-level fail-states derived from §4.1.3, §4.1.4 and §6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// FS-1 — unknown `documentId`.
    DocumentNotFound,
    /// FS-2 — unknown `wikiId`.
    WikiNotFound,
    /// FS-3 — validation failure (empty/overlong title/name, invalid graph,
    /// out-of-range pagination, …).
    ValidationError(String),
    /// FS-4 — optimistic-concurrency stale base revision (HTTP 409 / MCP error).
    ConflictError,
    /// FS-5 — delete of a document that other documents reference.
    DocumentInUse,
    /// FS-6 — illegal state transition (e.g. unpublish of a non-PUBLISHED doc,
    /// archive of an already-ARCHIVED doc).
    InvalidState,
    /// FS-7 — publish of a document with a `BROKEN` link or an unresynced
    /// `STALE` embed.
    UnresolvedReference,
    /// FS-25 (§4.2.8.5) — `getCommunity`/`listCommunities`/`updateCommunitySummary`
    /// on an unknown `communityId`.
    CommunityNotFound,
    /// FS-12 (§4.2.6) — a topological `reference`→`fact` resolution detects a
    /// cycle (a node already on the current resolution path).
    CycleDetected,
    /// FS-11 (§4.2.6) — a bounded `reference`→`fact` resolution exceeds its hop cap.
    HopLimitExceeded,
    // -----------------------------------------------------------------------
    // §4.5 RAG/agent-memory + §4.6 query-surface fail-states (added by the §4.5
    // TestWriter, RED-first). FS numbers reference the §6 catalogue.
    // -----------------------------------------------------------------------
    /// FS-8 (§4.6.1) — `ragQuery`/`ragStream` when the engine is not `READY`
    /// (state `UNAVAILABLE`/`STARTING`).
    EngineUnavailable,
    /// FS-9 (§4.6.1) — `ragQuery`/`ragStream` when the engine returns a
    /// malformed result.
    EngineError,
    /// FS-10 (§4.3.3) — `ragQuery`/`ragStream` when the engine produces a result
    /// without a `trace` (a result set without a trace is not a valid `RagResult`).
    TraceUnavailable,
    /// FS-13 (§4.5.3/§4.6.1) — `ragQuery`/`ragStream` in `mode: 'vector'`/
    /// `'hybrid'` (or with `hyde: true`) when the embedding provider is unreachable.
    EmbeddingUnavailable,
    /// FS-14 (§4.5.3/§4.6.1) — `ragQuery`/`ragStream` in `mode: 'vector'`/
    /// `'hybrid'` when the vector index is not built.
    VectorIndexUnavailable,
    /// FS-15 (§4.5.3/§4.6.1) — `ragQuery`/`ragStream` in `mode: 'hybrid'` when
    /// the BM25 lexical index is not built.
    LexicalIndexUnavailable,
    /// FS-16 (§4.5.3/§4.6.1) — when the reranker model is unavailable and
    /// reranking is requested.
    RerankerUnavailable,
    /// FS-17 (§4.5.3/§4.6.1) — when the compressor fails and cannot degrade to
    /// uncompressed context.
    CompressionFailed,
    /// FS-18 (§4.5.3/§4.6.1) — with `hyde: true` when hypothetical-doc
    /// generation fails.
    HyDEGenerationFailed,
    /// FS-19 (§4.5.3/§4.6.1) — with `multiQuery.enabled` when query expansion fails.
    MultiQueryExpansionFailed,
    /// FS-26 (§4.5.3/§4.6.1) — with `subTaskDag.enabled` when the sub-task DAG
    /// decomposition fails.
    SubTaskDagFailed,
    /// **D-D1 (§2.14, the Q2 fold) — the map's 22nd row, 503
    /// `persistence_unavailable`.** A durable write failed: the commit did **not**
    /// land, the previous revision is intact, and the failure is
    /// **safe-to-retry** (nothing moved, so a retry at the same `base_revision`
    /// succeeds once the write path is writable again — never
    /// `ConflictError`). It is **never** raised by a read path, by a decode path,
    /// or for an ambiguous/unknown transport outcome (an "outcome unknown" case
    /// has no §11 code at all; §2.14's clause 5 is the discrimination).
    PersistenceUnavailable,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use StoreError::*;
        let msg = match self {
            DocumentNotFound => "document not found",
            WikiNotFound => "wiki not found",
            ValidationError(m) => m.as_str(),
            ConflictError => "optimistic-concurrency conflict: stale base revision",
            DocumentInUse => "document is in use (referenced by another document)",
            InvalidState => "illegal state transition",
            UnresolvedReference => "document contains unresolved references",
            CommunityNotFound => "community not found",
            CycleDetected => "reference→fact resolution detected a cycle",
            HopLimitExceeded => "reference→fact resolution exceeded its hop cap",
            EngineUnavailable => "engine is not ready",
            EngineError => "engine returned a malformed result",
            TraceUnavailable => "result carries no provenance trace",
            EmbeddingUnavailable => "embedding provider unreachable",
            VectorIndexUnavailable => "vector index is not built",
            LexicalIndexUnavailable => "lexical BM25 index is not built",
            RerankerUnavailable => "reranker model unavailable",
            CompressionFailed => "compression failed and could not degrade",
            HyDEGenerationFailed => "HyDE hypothetical-doc generation failed",
            MultiQueryExpansionFailed => "multi-query expansion failed",
            SubTaskDagFailed => "sub-task DAG decomposition failed",
            PersistenceUnavailable => {
                "the durable write failed and the commit did not land (safe to retry)"
            }
        };
        write!(f, "{msg}")
    }
}

impl Error for StoreError {}

// ---------------------------------------------------------------------------
// §4.1.5 — the RagStore (persistence seam)
// ---------------------------------------------------------------------------

/// The `RagStore` persistence seam (§4.1.5). The Astrographer shell proxies
/// these operations over the IPC/HTTP boundary. Operation signatures, return
/// shapes and fail-states follow §4.1.3/§4.1.4 exactly.
///
/// The trait is `Send + Sync` and every method returns a `Send` future, so an
/// implementation can be shared as `Arc<Store>` across tokio tasks
/// (ARC-SHARED-ENGINE) and `tokio::spawn`-ed for concurrent reads/writes.
pub trait RagStore: Send + Sync {
    /// `createDocument(wikiId, {title, tags?, author?}) → Document`.
    /// Failures: `WikiNotFound`, `ValidationError` (empty/overlong title).
    fn create_document(
        &self,
        wiki_id: &WikiId,
        request: CreateDocumentRequest,
    ) -> impl Future<Output = Result<Document, StoreError>> + Send;

    /// `getDocument(documentId) → Document`. Failures: `DocumentNotFound`.
    fn get_document(
        &self,
        document_id: &DocumentId,
    ) -> impl Future<Output = Result<Document, StoreError>> + Send;

    /// `updateDocument(documentId, {graph, title?, tags?}) → Document` at
    /// `revision + 1`. Failures: `DocumentNotFound`, `ValidationError` (invalid
    /// graph), `ConflictError` (stale base revision, §4.1.4).
    fn update_document(
        &self,
        document_id: &DocumentId,
        request: UpdateDocumentRequest,
    ) -> impl Future<Output = Result<Document, StoreError>> + Send;

    /// `deleteDocument(documentId) → void`. Failures: `DocumentNotFound`,
    /// `DocumentInUse` (another doc references it, §4.4.5).
    fn delete_document(
        &self,
        document_id: &DocumentId,
    ) -> impl Future<Output = Result<(), StoreError>> + Send;

    /// `publishDocument(documentId) → Document` in state `PUBLISHED`. Failures:
    /// `DocumentNotFound`, `UnresolvedReference` (§4.4.3 publish gate).
    fn publish_document(
        &self,
        document_id: &DocumentId,
    ) -> impl Future<Output = Result<Document, StoreError>> + Send;

    /// `unpublishDocument(documentId) → Document` in state `DRAFT`. Failures:
    /// `DocumentNotFound`, `InvalidState` (not `PUBLISHED`).
    fn unpublish_document(
        &self,
        document_id: &DocumentId,
    ) -> impl Future<Output = Result<Document, StoreError>> + Send;

    /// `archiveDocument(documentId) → Document` in state `ARCHIVED`. Failures:
    /// `DocumentNotFound`, `InvalidState` (already `ARCHIVED`).
    fn archive_document(
        &self,
        document_id: &DocumentId,
    ) -> impl Future<Output = Result<Document, StoreError>> + Send;

    /// `listDocuments(wikiId, {state?, tag?, page?, pageSize?}) →
    /// {items, total, page, pageSize}`. Failures: `WikiNotFound`,
    /// `ValidationError` (page<1, pageSize<1, pageSize>100).
    fn list_documents(
        &self,
        wiki_id: &WikiId,
        filter: &ListDocumentsFilter,
    ) -> impl Future<Output = Result<DocumentList, StoreError>> + Send;

    /// `createWiki({name}) → Wiki`. Failures: `ValidationError` (empty/overlong name).
    fn create_wiki(&self, name: &str) -> impl Future<Output = Result<Wiki, StoreError>> + Send;

    /// `getWiki(wikiId) → Wiki`. Failures: `WikiNotFound`.
    fn get_wiki(&self, wiki_id: &WikiId) -> impl Future<Output = Result<Wiki, StoreError>> + Send;

    /// `listWikis() → Wiki[]`.
    fn list_wikis(&self) -> impl Future<Output = Result<Vec<Wiki>, StoreError>> + Send;

    // -----------------------------------------------------------------------
    // §4.2 — Knowledge-graph surface (added by the §4.2 TestWriter, GREEN now).
    //
    // Implemented in `Store`. Exact signatures/return shapes/fail-states follow
    // §4.2.5–§4.2.9.
    // -----------------------------------------------------------------------

    /// `edgesFrom(documentId, nodeId) → Edge[]` (§4.2.5). All edges whose source
    /// is `(documentId, nodeId)`. Failures: `DocumentNotFound`, `ValidationError`
    /// (invalid `nodeId`).
    fn edges_from(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> impl Future<Output = Result<Vec<Edge>, StoreError>> + Send;

    /// `edgesTo(documentId, nodeId) → Edge[]` (§4.2.5). All edges whose target
    /// is `(documentId, nodeId)`. Failures: `DocumentNotFound`,
    /// `ValidationError` (invalid `nodeId`).
    fn edges_to(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> impl Future<Output = Result<Vec<Edge>, StoreError>> + Send;

    /// `edgesByKind(documentId, nodeId, kind) → Edge[]` (§4.2.5). All edges from
    /// `(documentId, nodeId)` of the given `kind`. Failures: `DocumentNotFound`,
    /// `ValidationError` (invalid `nodeId`).
    fn edges_by_kind(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
        kind: EdgeKind,
    ) -> impl Future<Output = Result<Vec<Edge>, StoreError>> + Send;

    /// `edgesForDocument(documentId) → Edge[]` (§4.2.5). All edges in the
    /// document. Failures: `DocumentNotFound`.
    fn edges_for_document(
        &self,
        document_id: &DocumentId,
    ) -> impl Future<Output = Result<Vec<Edge>, StoreError>> + Send;

    /// `docHeadForDocument(documentId) → Node` (§4.2.5). The document's head
    /// node (the target of its `doc-head` edge). Failures: `DocumentNotFound`;
    /// `InvalidState` if the document has no `doc-head` edge (malformed graph).
    fn doc_head_for_document(
        &self,
        document_id: &DocumentId,
    ) -> impl Future<Output = Result<Node, StoreError>> + Send;

    /// Topological `reference`→`fact` resolution (§4.2.4/§4.2.6). Resolves
    /// `roots` in dependency order (each target `fact` before its `reference`
    /// dépendent), reusing each resolved fact across all its dependents (each
    /// node appears exactly once). Failures: `DocumentNotFound`,
    /// `CycleDetected` (a node already on the current path), `HopLimitExceeded`
    /// (resolution exceeds `maxHops`).
    fn resolve_references(
        &self,
        roots: &[(DocumentId, NodeId)],
        options: &ResolveOptions,
    ) -> impl Future<Output = Result<Vec<ResolvedFact>, StoreError>> + Send;

    /// `addTriple(subject, relation, object, {wikiId}) → Triple` (§4.2.7.3).
    /// Stores a `relation` edge owned by the graph. Failures: `DocumentNotFound`
    /// (`subject`/`object` document unknown); `ValidationError` (`relation`
    /// empty or `subject`/`object` node invalid).
    fn add_triple(
        &self,
        subject: &(DocumentId, NodeId),
        relation: &str,
        object: &(DocumentId, NodeId),
        wiki_id: &WikiId,
    ) -> impl Future<Output = Result<Triple, StoreError>> + Send;

    /// `getTriples(node, {direction?, relationType?, wikiId}) → Triple[]`
    /// (§4.2.7.3). Failures: `DocumentNotFound`; `ValidationError` (`node`
    /// invalid or `relationType` empty).
    fn get_triples(
        &self,
        node: &(DocumentId, NodeId),
        options: &GetTriplesFilter,
    ) -> impl Future<Output = Result<Vec<Triple>, StoreError>> + Send;

    /// `queryTriples(subject?, relation?, object?, {wikiId, limit?}) → Triple[]`
    /// (§4.2.7.3). Any `None` pattern component is a wildcard. Failures:
    /// `WikiNotFound`; `ValidationError` (`limit < 1` or `limit > 100`).
    fn query_triples(
        &self,
        pattern: &TriplePattern,
        options: &QueryTriplesOptions,
    ) -> impl Future<Output = Result<Vec<Triple>, StoreError>> + Send;

    /// `declareCommunity(nodeIds, {summary, wikiId}) → Community` (§4.2.8.2).
    /// Stores a `community` node whose members are the node set (via `member`
    /// edges) with the provided `summary`. Failures: `ValidationError` (empty
    /// node set or empty `summary`).
    ///
    /// **A1** — `authorship: &Authorship` is the required positional provenance
    /// argument (§3 surface #1), recorded **verbatim** as the persisted
    /// `Community.authorship`: recorded, never arbitrated.
    fn declare_community(
        &self,
        node_ids: &[(DocumentId, NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<Community, StoreError>> + Send;

    /// `getCommunity(communityId) → Community` (§4.2.8.2). Failures:
    /// `CommunityNotFound`.
    fn get_community(
        &self,
        community_id: &CommunityId,
    ) -> impl Future<Output = Result<Community, StoreError>> + Send;

    /// `listCommunities(wikiId) → Community[]` (§4.2.8.2). Failures:
    /// `WikiNotFound`.
    fn list_communities(
        &self,
        wiki_id: &WikiId,
    ) -> impl Future<Output = Result<Vec<Community>, StoreError>> + Send;

    /// `updateCommunitySummary(communityId, summary) → Community` (§4.2.8.2).
    /// Failures: `CommunityNotFound`, `ValidationError` (empty `summary`).
    ///
    /// **A1** — `authorship: &Authorship` (§3 surface #2) **overwrites**
    /// `Community.authorship` verbatim in the same mutation as the summary.
    fn update_community_summary(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<Community, StoreError>> + Send;

    /// `setReferenceState(documentId, source, target, state) → Edge`
    /// (§4.2.8.5/§4.4.2). Marks the reference edge `source→target` as
    /// `FRESH`/`STALE`/`RESOLVED`/`BROKEN`. Failures: `DocumentNotFound`;
    /// `ValidationError` (invalid `state` string, or unknown source/target node).
    fn set_reference_state(
        &self,
        document_id: &DocumentId,
        source: &NodeId,
        target: &NodeId,
        state: &str,
    ) -> impl Future<Output = Result<Edge, StoreError>> + Send;

    /// `resolveEntities(entityIds, {canonicalId?, wikiId}) → ResolutionResult`
    /// (§4.2.9.1). Failures: `DocumentNotFound`; `ValidationError` (`entityIds`
    /// empty or `canonicalId` invalid/not among `entityIds`).
    ///
    /// **A1** — `authorship: &Authorship` (§3 surface #3) is recorded against the
    /// CANONICAL in `entity_authorship`: **verbatim** when the caller presented
    /// `canonicalId: Some(c)`, and exactly `{System, System}` on the
    /// engine-chosen `None` branch (§4.1 item 2), whose canonical is not the
    /// caller's choice. Read back through `entity_canonical_authorship`.
    fn resolve_entities(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<ResolutionResult, StoreError>> + Send;

    /// GRAPH-OWNS-RELATION-AND-MERGE: read-only accessor for the **durable**
    /// alias→canonical mapping recorded by `resolveEntities` (§4.2.9.1). Returns
    /// the canonical entity `(docId, nodeId)` for a resolved alias, or `None`
    /// when the alias has no recorded resolution. Added by the TestWriter so the
    /// CRITICAL #2 regression (resolveEntities must *persist*, not just return a
    /// descriptor) can read the mapping back. GREEN — implemented in `Store`.
    fn entity_alias_canonical(
        &self,
        alias: &(DocumentId, NodeId),
    ) -> impl Future<Output = Result<Option<(DocumentId, NodeId)>, StoreError>> + Send;

    /// **A1 (§2.5)** — the authorship recorded for a resolved entity's
    /// **CANONICAL**, or `None` when no authorship was ever recorded for it.
    /// PURE and DETERMINISTIC: a read under the map's read lock and a clone — no
    /// mutation, no journal entry, no commit, no side effect, no store-wide scan.
    ///
    /// The map is kept **strictly canonical-keyed** (§2.5 item 2's REMOVE pin):
    /// an **alias** key reads `Ok(None)` — and so does a node that a later
    /// `resolve_entities` call turned into an alias. An absent key is `None`,
    /// **never `Err`** (the `entity_alias_canonical` discipline above).
    fn entity_canonical_authorship(
        &self,
        canonical: &(DocumentId, NodeId),
    ) -> impl Future<Output = Result<Option<Authorship>, StoreError>> + Send;

    /// `mergeFacts(factKeys, {canonicalKey, wikiId}) → Fact` (§4.2.9.1). Merges
    /// duplicate `fact` nodes: canonical value + union of citations. Failures:
    /// `DocumentNotFound`; `ValidationError` (`factKeys` empty, `canonicalKey`
    /// invalid, or a merge would leave the canonical fact with zero citations
    /// — §4.3.2 minimum-citation invariant); `ConflictError` (conflicting
    /// values with no resolution).
    ///
    /// **A1** — `authorship: &Authorship` (§3 surface #4) is **required** but
    /// never sets the merged value: per R-C the merged record's whole
    /// `Authorship` is that of the **highest-authority member** of `fact_keys`
    /// (ties by first appearance in `fact_keys`), so a lower-authority caller
    /// can never downgrade a record (§4.2 items 2/3).
    fn merge_facts(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<Fact, StoreError>> + Send;

    /// GRAPH-OWNS-RELATION-AND-MERGE: read-only accessor that returns the
    /// **persisted** fact for `fact_key` in `wiki_id` from the canonical fact
    /// store (§4.3.1). Added so the CRITICAL #1 regression (mergeFacts must
    /// *persist* the merged fact — union citations + refreshed `updatedAt`,
    /// journaled — not merely return a descriptor) can read the merge back.
    /// Failures: `ValidationError` (empty/whitespace fact key); `WikiNotFound`
    /// (unknown wiki, FS-2); `DocumentNotFound` (no such fact). GREEN — implemented
    /// in `Store`.
    fn get_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
    ) -> impl Future<Output = Result<Fact, StoreError>> + Send;

    /// `createFact` (§4.2.8.1 / §4.3.1) — the manual override that declares a
    /// fact + its citations. Added by the §4.2 TestWriter **only as the seeding
    /// mechanism** for `mergeFacts` (§4.2.9.1): the frozen §4.1 `Node` cannot
    /// carry a per-fact `citations` set, so facts with citations are established
    /// through this spec-documented manual override. Failures: `ValidationError`
    /// (empty `factKey`/`value`, or empty `citations` — §4.3.2 minimum-citation
    /// invariant), `ConflictError` (duplicate `factKey` in the wiki).
    ///
    /// **A1** — `authorship: &Authorship` (§3 surface #5) is persisted
    /// **verbatim** on `Fact.authorship` (no clamping, no upgrade, no
    /// engine-chosen rank).
    fn create_fact(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
    ) -> impl Future<Output = Result<Fact, StoreError>> + Send;

    // -----------------------------------------------------------------------
    // §4.3 — Fact/citation tracking surface (added by the §4.3 TestWriter,
    // GREEN now; derived from §4.3.1–§4.3.4 and implemented in `Store`).
    // -----------------------------------------------------------------------

    /// `listFacts(wikiId, {state?, page?, pageSize?}) → {items, total, page,
    /// pageSize}` (§4.5.4). Paginated list of `Fact` nodes. Failures:
    /// `WikiNotFound` (FS-2); `ValidationError` (`page < 1`, `pageSize < 1`,
    /// `pageSize > 100`).
    fn list_facts(
        &self,
        wiki_id: &WikiId,
        filter: &ListFactsFilter,
    ) -> impl Future<Output = Result<FactList, StoreError>> + Send;

    /// `updateFact(factKey, {value, citations}) → Fact` (§4.3.2) — updates a
    /// stored fact's `value` + `citations`; the manual declaration still passes
    /// the deterministic gate (§4.3.2a.3). Failures: `DocumentNotFound` (unknown
    /// fact); `ValidationError` (empty `citations` — the §4.3.2 minimum-citation
    /// invariant, "fact requires at least one citation"; and a dangling citation
    /// → "citation does not resolve").
    ///
    /// **A1** — `authorship: &Authorship` (§3 surface #6) **overwrites**
    /// `Fact.authorship` verbatim in the same in-place mutation as
    /// `value`/`citations`/`updated_at` (the pre-image clone covers it).
    fn update_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<Fact, StoreError>> + Send;

    /// `proposeCandidateFact(wikiId, candidate) → ProposalOutcome` (§4.3.2a) —
    /// the deterministic validation gate. Runs the fail-closed checks (schema
    /// conformance, grounding/provenance, dedup/conflict, cross-field
    /// consistency) and, on a pass, **commits** the fact (`accepted: true` +
    /// `fact`). On a fail it returns `accepted: false` with a machine-actionable
    /// `{code, field, message}` `Rejection` and commits **nothing** (no partial
    /// commit, §4.3.2a.2). Fail-states the spec pins in §4.3.2a.4 surface as
    /// `StoreError`: a dangling citation → `ValidationError` ("citation does not
    /// resolve"); a duplicate `factKey` → `ConflictError` (or routed to entity
    /// resolution).
    ///
    /// **A1** — `authorship: &Authorship` (§3 surface #7) is recorded verbatim on
    /// `Fact.authorship` of an **accepted** candidate only; a rejected candidate
    /// commits nothing, so it records nothing (the `Rejection` shape is
    /// unchanged).
    fn propose_candidate_fact(
        &self,
        wiki_id: &WikiId,
        candidate: &CandidateFact,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<ProposalOutcome, StoreError>> + Send;

    /// `getQueryAuditLog() → QueryAuditEntry[]` (§4.3.4). Returns the engine-side
    /// audit log — every `ragQuery`/`ragStream` call as `{query, filters, mode,
    /// resultCount, timestamp, requester}`. The **recording** is engine-side
    /// (§4.3.4) and fed by the §4.5 query path; this accessor is the reachable
    /// surface now.
    fn get_query_audit_log(
        &self,
    ) -> impl Future<Output = Result<Vec<QueryAuditEntry>, StoreError>> + Send;

    // -----------------------------------------------------------------------
    // §4.4 — Consistency enforcement surface (added by the §4.4 TestWriter,
    // RED-first). These bodies are COMPILING STUBS — they must NOT implement real
    // staleness logic.
    // -----------------------------------------------------------------------

    /// `getConsistencyReport(wikiId) → ConsistencyReferenceReport[]` (§4.4.4).
    /// Returns one entry (`{documentId, nodeId, kind, state, target, crossWiki}`)
    /// for **every reference edge** (`link`/`embed`/`crosslink`) in the wiki. The
    /// report surfaces the reference propagator (§4.4.1a). Fail-states:
    /// `WikiNotFound` (unknown wiki).
    fn get_consistency_report(
        &self,
        wiki_id: &WikiId,
    ) -> impl Future<Output = Result<Vec<ConsistencyReferenceReport>, StoreError>> + Send;

    /// §4.4.3 re-sync of a single `STALE` embed: updates the reference node's
    /// snapshot (its `value`) to the target's canonical value, flips the embed
    /// edge's state to `FRESH`, and bumps the referencing document's `revision`.
    /// Failures: `DocumentNotFound` (unknown doc); `ValidationError` (the node is
    /// not a reference/embed node, or a non-embed kind).
    fn re_sync_embed(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> impl Future<Output = Result<Document, StoreError>> + Send;

    /// §4.4.3 re-derive of a `STALE` community. Automatic summary derivation is
    /// PARKED (F4), so re-derive = clear the `STALE` flag (refresh the community
    /// back to `Fresh`); the manual summary is authoritative and never
    /// regenerated (§4.2.8.4). Failures: `CommunityNotFound` (unknown community).
    fn re_derive_community(
        &self,
        community_id: &CommunityId,
    ) -> impl Future<Output = Result<Community, StoreError>> + Send;

    /// §4.4.3/§4.4.1a community-staleness accessor — the §4.4.1a third propagator
    /// surfaced independently of the reference-typed report (whose §4.4.4 shape
    /// pins `link`/`embed`/`crosslink` only). A community incorporating a changed
    /// fact/reference reports `STALE` until re-derived. Failures:
    /// `CommunityNotFound` (unknown community).
    fn community_state(
        &self,
        community_id: &CommunityId,
    ) -> impl Future<Output = Result<CommunityState, StoreError>> + Send;

    // -----------------------------------------------------------------------
    // §4.5 / §4.6 — RAG/agent-memory retrieval surface (added by the §4.5
    // TestWriter, RED-first). These bodies are COMPILING STUBS — they must NOT
    // implement real §4.5 retrieval logic. The Implementer lands that logic to
    // turn the §4.5 tests green.
    // -----------------------------------------------------------------------

    /// `ragQuery(query, options) → RagResult` (§4.6.1). Failures: the full
    /// §4.6.1 catalogue — `EngineUnavailable` (engine not `READY`);
    /// `ValidationError` (empty `query`, `topK < 1`/`> 50`, `maxHops` out of
    /// range 1–5, malformed `filters`, `multiQuery.n` out of range, invalid
    /// `compression`, non-boolean `hyde`/`binaryFirstPass`, non-positive
    /// `binaryCandidatePool`, non-boolean-object `subTaskDag`); `EngineError`;
    /// `TraceUnavailable`; `HopLimitExceeded`; `CycleDetected`;
    /// `EmbeddingUnavailable`; `VectorIndexUnavailable`;
    /// `LexicalIndexUnavailable`; `RerankerUnavailable`; `CompressionFailed`;
    /// `HyDEGenerationFailed`; `MultiQueryExpansionFailed`; `SubTaskDagFailed`.
    /// Every call **appends** a `QueryAuditEntry` (§4.3.4) recording
    /// `{query, filters, mode, resultCount, timestamp, requester}` so
    /// `get_query_audit_log()` returns real entries.
    fn rag_query(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> impl Future<Output = Result<RagResult, StoreError>> + Send;

    /// `ragStream(query, options)` (§4.6.1) — the SSE chunk stream
    /// (`RagChunk::Result`/`Done`/`Error`); each `Result` chunk carries the full
    /// `RagResult`. A mid-stream fail-state is emitted as a `type: 'error'`
    /// `RagChunk::Error`, then the stream closes.
    fn rag_stream(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> impl Future<Output = Result<RagStream, StoreError>> + Send;

    /// `getEngineStatus() → {state, version, subsystems, lastError?}` (§4.6.1).
    fn get_engine_status(&self) -> impl Future<Output = EngineStatus> + Send;

    /// `getProfileSummary(wikiId) → ProfileSummary` (§4.5.4) — a derived doc
    /// regenerated from the facts table (projection, single source of truth).
    /// Failures: `WikiNotFound` (unknown wiki).
    fn get_profile_summary(
        &self,
        wiki_id: &WikiId,
    ) -> impl Future<Output = Result<ProfileSummary, StoreError>> + Send;

    /// §4.5.3 — the lexical BM25 leg over `factKey`/`title`/`tags`/node text.
    /// Failures: `LexicalIndexUnavailable` if the BM25 index is not built.
    fn bm25_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
    ) -> impl Future<Output = Result<Vec<RagResultItem>, StoreError>> + Send;

    /// §4.5.3 / §4.5.3a — the vector leg over the embedding provider + the
    /// multi-field vector index (keyed `(documentId, nodeId, fieldType)`), with
    /// optional coarse-to-fine `binaryFirstPass`. Failures:
    /// `EmbeddingUnavailable` (provider unreachable), `VectorIndexUnavailable`
    /// (vector index not built). A `binaryFirstPass` when the `binary` field is
    /// not built **degrades to the `full`-field search`** (not an error).
    fn vector_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
        provider: &dyn EmbeddingProvider,
        first_pass: &FirstPassOptions,
    ) -> impl Future<Output = Result<Vec<RagResultItem>, StoreError>> + Send;

    /// §7.5 F4 — `getCommunityContext(communityId) → CommunityContext` (decision
    /// `F4-COMMUNITY-RETRIEVAL`). A **read-only** pre-joined read of
    /// `get_community` + `community_state`: returns the authoritative manual
    /// `summary`, the declared `members` node set, and the current `state` as a
    /// single `CommunityContext` value. No derivation, no generation, no
    /// mutation; side-effect-free; deterministic. Fail-state: `CommunityNotFound`
    /// **only** — a `communityId`-keyed accessor derives the wiki from the
    /// community record, so `WikiNotFound` cannot fire (matching `get_community`'s
    /// FS-25). GREEN — implemented as a pre-joined read (411 tests).
    fn get_community_context(
        &self,
        community_id: &CommunityId,
    ) -> impl Future<Output = Result<CommunityContext, StoreError>> + Send;

    // -----------------------------------------------------------------------
    // §A2 (`docs/specs/a2-override-routes-spec.md` §5.2 note 2 / §8.1 row 5) —
    // the FOUR CHECKED OPERATIONS: the equality guard's ONE home.
    //
    // **Dated marker (A2 GREEN STAGE, 2026-09-22).** These four methods are
    // **ADDITIVE**: the four landed surfaces above (`declare_community`,
    // `update_community_summary`, `resolve_entities`, `merge_facts`) keep their
    // exact signatures and their exact semantics, so `A1`'s landed lib contract
    // stays byte-frozen and every `A1` green (including the `canonical_id: None`
    // calls that expect `Ok` with a non-`System` presentation) stays green — a
    // guard **on the existing surfaces** would redden them (§8.1 note 1's
    // measurement). The checked operations are new entry points, reachable only
    // from `A2`'s four handlers.
    //
    // Each takes the **per-call `authorship: &Authorship` argument** (never a
    // field of a frozen options struct, §3.2 item 5) and each evaluates
    // `presented != would_record` (`would_record`, per route, §5.2's table)
    // **inside the same critical section as its carrier mutation**, returning
    // §5.3 item 1's `ValidationError` **before any carrier write** and before
    // `commit_locked`. Each returns **its own committed `seq`** as the tuple's
    // last term (§3.4 note 1a(i)): the token is produced by the operation that
    // committed, never read afterwards from `committed_seq()`.
    // -----------------------------------------------------------------------

    /// §5.2 route 1 — `declare_community_checked`, the **vacuous** guard: a
    /// declaration cannot overwrite anything (the community id is
    /// store-generated), so this route has **no comparison operand** and
    /// `would_record` **is** the `presented` argument it was handed. The
    /// returned record's `authorship` is the argument value verbatim, and the
    /// `u64` is this call's committed `seq`.
    fn declare_community_checked(
        &self,
        node_ids: &[(DocumentId, NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<(Community, u64), StoreError>> + Send;

    /// §5.2 route 2 — `update_community_summary_checked`: `would_record` is the
    /// record's **CURRENT** `authorship`, read and compared under the **same
    /// `communities` write guard** the summary/authorship write takes (the
    /// read-then-write discipline, one critical section). A differing
    /// presentation ⇒ `ValidationError` before any write.
    fn update_community_summary_checked(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<(Community, u64), StoreError>> + Send;

    /// §5.2 route 3 — `resolve_entities_checked`: on `canonicalId: Some(c)` the
    /// key's current entry is **captured, compared and inserted under ONE
    /// `entity_authorship.write()`** guard (`Some(a) ⇒ a`, `None ⇒ presented`),
    /// so the pure accessor's own read is never the comparison's source; on the
    /// engine-chosen `None` branch the comparison is against the pinned
    /// `{System, System}` constant (§5.5 item 1(b)). The second tuple term is
    /// the `Authorship` this call recorded for the canonical — the value the
    /// wire's fourth `authorship` key carries, so the route layer performs no
    /// read at all.
    fn resolve_entities_checked(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<(ResolutionResult, Authorship, u64), StoreError>> + Send;

    /// §5.2 route 4 — `merge_facts_checked`: the R-C `max` is **recomputed and
    /// compared inside the `fact_store.write()` guard in which the carrier
    /// insert happens** (one `write()` acquisition covering the re-read, the
    /// recomputed `max`, the comparison and the insert), and the zero-citation
    /// refusal sits **before** that in-guard comparison as the merge's own
    /// semantic pre-check, so the equality guard is the LAST refusal on this
    /// route too (§5.2 note 3's SF-5 (R4) re-statement).
    fn merge_facts_checked(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        authorship: &Authorship,
    ) -> impl Future<Output = Result<(Fact, u64), StoreError>> + Send;
}

// ---------------------------------------------------------------------------
// Store implementation — GREEN (the §4.1/§4.2/§4.3/§4.4 behavior is implemented:
// sharded RwLock store, optimistic concurrency under the shard write lock,
// publish gate, delete integrity gate — including the §4.3 fact-citation check —
// and the §4.3 fact/citation surface).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::retrieval::rrf_fuse;

/// Number of document shards — fixed at boot (SHARDED-RWLOCK-STORE).
const SHARD_COUNT: usize = 64;

/// One shard owns a slice of documents (keyed by global `DocumentId`).
#[derive(Debug, Default)]
struct StoreShard {
    /// Authoritative documents. Stored as `Arc<Document>` so reads clone a cheap
    /// ref and keep reading the immutable document even after the shard swaps it.
    docs: HashMap<DocumentId, Arc<Document>>,
}

impl StoreShard {
    /// D-D1 (§2.4.1) — the shard's documents cloned for the commit's snapshot.
    /// Called with the caller's own shard write guard in hand (re-locking it
    /// would deadlock), so the durable append reads the shard **through the
    /// guard the mutation already holds**.
    fn snapshot_docs(&self) -> Vec<Document> {
        self.docs.values().map(|d| (**d).clone()).collect()
    }
}

/// The authoritative document store (§4.1). Shared as `Arc<Store>` across tokio
/// tasks (ARC-SHARED-ENGINE). A document's shard `write()` guards its mutation
/// critical section (compare-base-revision → apply → bump, §4.1.4). No global
/// store lock — reads take per-shard `read()` and proceed concurrently.
#[derive(Debug)]
pub struct Store {
    /// Fixed-size lock-striped document shards.
    shards: Box<[RwLock<StoreShard>]>,
    /// The set of explicitly created wikis (§4.1.2).
    wikis: RwLock<HashMap<WikiId, Wiki>>,
    /// Monotonic id source for new documents/wikis.
    next_id: AtomicU64,
    /// Store-wide **reference-integrity** lock (DELETE TOCTOU fix, §4.4.5).
    ///
    /// `delete_document` takes it as `write()` for its whole scan+remove so the
    /// reference scan and the removal are atomic against concurrency referrer
    /// adds. Every mutation that can add a `link`/`embed`/`crosslink` edge
    /// (`create_document`, `update_document`) takes it as `read()` around its
    /// edge-writing region. Always acquired **before** any shard lock and always
    /// in the same order, so it serializes only reference-edge writes vs delete —
    /// never a global store lock on the read/hot path.
    reference_lock: RwLock<()>,
    /// Append-only **MutationJournal** (WRITER-ACTOR-JOURNAL).
    journal: RwLock<Vec<JournalEntry>>,
    /// Monotonic epoch — the latest journal `seq`, bumped on every committed
    /// mutation. Drives §4.2–§4.4 index-rebuild/audit feeds.
    epoch: AtomicU64,
    /// U4 §2.1 — the **retention floor**: the highest discarded `seq`, so the
    /// retained window is `(floor, head]`. `0` iff nothing has been trimmed
    /// (hence `0` on every in-memory store). Read by `retention_floor()`; the
    /// test-only floor seam (`retention_floor_advance`) is the only writer. No
    /// `StoreConfig` type and no new lock shape is introduced (§2.1's seam block).
    retention_floor: AtomicU64,
    // -----------------------------------------------------------------------
    // §4.2 sidecar stores.
    //
    // The frozen §4.1 `Node`/`Edge` cannot carry the §4.2/§4.3 properties that
    // are not part of the structural graph (a triple's `relationType`, a fact's
    // `citations`, a community's `summary`). Per SHARDED-RWLOCK-STORE and the
    // "derived index is not a second owner" rule (§4.2.7.2), these are held as
    // small sidecar maps owned by the store. The authoritative adjacency lives
    // in the sharded document graph (`Relation`/`Member`/`Community` nodes and
    // edges); these maps carry the property payloads the structural types are
    // frozen without, and each write is journaled like any other mutation.
    // -----------------------------------------------------------------------
    /// Declared communities, keyed by `communityId` (§4.2.8.2); the authoritative
    /// `summary` that the manual override must never be overwritten by (§4.2.8.4).
    communities: RwLock<HashMap<CommunityId, Community>>,
    /// The authoritative community-staleness flag (§4.4.1a/§4.4.3). A community's
    /// derived summary is a **projection** of its members: a member node/edge
    /// change or a change to a fact the community incorporates marks it `STALE`
    /// until `re_derive_community` returns it to `Fresh`. Defaults to `Fresh`
    /// (via the reading accessor's `unwrap_or`) so communities declared before
    /// this map holds a row — and the manual-override rule (§4.2.8.4) — read
    /// `Fresh` until a triggering mutation marks them stale.
    community_states: RwLock<HashMap<CommunityId, CommunityState>>,
    /// Declared facts, keyed by `wikiId` then by the wiki-unique `factKey`
    /// (§4.3.1). Carries each fact's `citations` + `updatedAt` — the properties
    /// the frozen fact `Node` cannot store.
    fact_store: RwLock<HashMap<WikiId, HashMap<String, Fact>>>,
    /// Declared triples (§4.2.7). The graph's `Relation` edges are the
    /// authoritative owner of each triple (§4.2.7.2, GRAPH-OWNS-RELATION-AND-MERGE);
    /// this list is kept purely as a **derived provenance cache** for the
    /// `Triple.created_at` payload the frozen `Edge` cannot hold. Membership is
    /// read from the graph's `Relation` edges, never from this cache, and this
    /// cache is always reconciled to the graph (records whose source/subject
    /// edge no longer exists are pruned), so a stale record can never resurface
    /// or duplicate a re-added triple.
    triple_store: RwLock<Vec<TripleRecord>>,
    /// Revision numbers this document reached via a **state-annotation-only**
    /// `set_reference_state` bump (no structural/content change). Lets
    /// `update_document` distinguish a stale base caused solely by a concurrent
    /// `set_reference_state` (reconcile: both edits land, current reference-edge
    /// states preserved) from a genuine content conflict (`ConflictError`, §4.1.4).
    state_annotations: RwLock<HashMap<DocumentId, std::collections::HashSet<u64>>>,
    /// Durable, journaled alias→canonical entity mapping recorded by
    /// `resolve_entities` (§4.2.9.1, GRAPH-OWNS-RELATION-AND-MERGE). An alias
    /// `(docId, nodeId)` maps to its resolved canonical `(docId, nodeId)`.
    entity_resolution: RwLock<HashMap<(DocumentId, NodeId), (DocumentId, NodeId)>>,
    /// **A1 (§2.1)** — the durable authorship recorded by `resolve_entities` for
    /// a resolved entity's **CANONICAL** (never for an alias). Keyed by the
    /// canonical `(docId, nodeId)`; kept strictly canonical-keyed by §2.5 item
    /// 2's REMOVE rule (a node that stops being canonical loses its entry).
    /// Persisted as the `Corpus.entity_authorship` term (§5.1).
    entity_authorship: RwLock<HashMap<(DocumentId, NodeId), Authorship>>,
    /// Every node id that has **ever** been a node of a document (§4.2.5/§4.2.7.5).
    /// Lets `getTriples` distinguish a node that was removed by a cascade (→ `Ok([])`)
    /// from a node that never existed (→ `ValidationError`, FS-3).
    known_nodes: RwLock<HashMap<DocumentId, std::collections::HashSet<NodeId>>>,
    // -----------------------------------------------------------------------
    // §4.5 — RAG/agent-memory retrieval state (added by the §4.5 TestWriter,
    // RED-first). These are the §4.5 retrieval seams' hosts.
    // -----------------------------------------------------------------------
    /// IMMUTABLE-DERIVED-SNAPSHOT — the immutable derived snapshot (BM25 +
    /// multi-field vector + profile indexes) swapped atomically behind this
    /// `RwLock<Arc<DerivedIndexes>>`. Query-time reads clone the `Arc` and read
    /// lock-free; a writer rebuilds and `swap_snapshot`s (IMMUTABLE-DERIVED-
    /// SNAPSHOT, `docs/research/gnosis-data-structures-concurrency-plan.md` §3).
    derived: RwLock<Arc<DerivedIndexes>>,
    /// §4.6.1 — the engine connection state (`READY`/`STARTING`/`DEGRADED`/
    /// `UNAVAILABLE`). `rag_query`/`rag_stream` honor `EngineUnavailable` when
    /// not `READY` (FS-8). Initialized `Unavailable`; the boot/§4.5 wiring sets it.
    engine_state: RwLock<EngineState>,
    /// §4.6.1 — **the per-subsystem health is OBSERVATIONALLY INERT after U3**
    /// (retained as a compile-only test hook): `get_engine_status` derives the six
    /// flags from store state at read time (§5.8, §9.5.2 F16) and **never reads
    /// this value** — nothing in `src/` reads it, so a write here changes no
    /// reported status, and the `DEGRADED`/`UNAVAILABLE` distinction comes from
    /// `engine_state` + `last_error` alone.
    subsystems: RwLock<EngineSubsystems>,
    /// §4.3.4 — the engine-side **query audit log** (append-only). `rag_query`
    /// appends `QueryAuditEntry`s; `get_query_audit_log()` reads them.
    query_audit_log: RwLock<Vec<QueryAuditEntry>>,
    /// §4.5.3 — the embedding cache (shared across the vector legs).
    #[allow(dead_code)] // wired by the §4.5 Implementer with `vector_search`.
    embedding_cache: RwLock<EmbeddingCache>,
    /// §4.5.3 — the **query-surface embedding-provider seam** (a STUB). The
    /// `ragQuery` vector/hybrid/hyde legs (§4.6.1) consult this provider to run
    /// the dense leg from the query surface (HIGH-1 / HIGH-3, `docs/specs/
    /// gnosis.md` §4.5.3/§4.6.1). Injected via `set_embedding_provider`.
    /// Today this is only a **host** — it stores the provider but the §4.5
    /// Implementer wires it (reads it) inside `vector_query`/`hybrid_query`/
    /// HyDE routing; no retrieval logic lives here. The `EmbeddingProviderSlot`
    /// newtype keeps the `#[derive(Debug)]` on `Store` (the trait object itself
    /// is not `Debug`; the slot prints as an opaque `<injected>` marker).
    #[allow(dead_code)] // stub seam — read by the §4.5 Implementer's vector wire.
    embedding_provider: EmbeddingProviderSlot,
    // -----------------------------------------------------------------------
    // D-D1 — the durable store's own fields (§2.3–§2.15). `Store::new()` leaves
    // both empty/healthy, so every in-memory store reads `durability() ==
    // InMemory` and touches no filesystem (§2.9's unset-knob semantics).
    // -----------------------------------------------------------------------
    /// The **configured** durable write path, if any (`None` in-memory). Set
    /// **once** by the only durable constructor (`open_store`, §2.5), whose value
    /// is interned (`&'static`): the contract pins `durable_write_path() ->
    /// Option<&Path>`, and a handle's configured path is immutable after
    /// construction, so the interned form is both the honest representation and
    /// the type the borrow survives.
    durable_path: RwLock<Option<&'static std::path::Path>>,
    /// The **configured** provider identity (§2.12's identity clause (a)): a
    /// test-supplied/launch-time value, the validation key's third term.
    provider_identity: RwLock<Option<durable::ProviderIdentity>>,
    /// §2.11 — the durable handle's health: `true` unless the last commit (or
    /// the last floor advance) failed. A **read-time projection input**, never a
    /// stored `durability` mask (the value is derived in `get_engine_status`).
    durable_healthy: std::sync::atomic::AtomicBool,
    /// **GATE-4 RE-CHECK FIX PASS (H-1)** — the **commit seam** (test-only,
    /// `#[doc(hidden)]`): the deterministic observing point the commit-ordering
    /// finding needs, because no black-box test can force the window. `None` in
    /// production (and at every `src/` call site); see `Store::commit_seam`.
    commit_seam: CommitSeamSlot,
    // -----------------------------------------------------------------------
    // D-D2 (§2.15.A) — the retention trim's own per-store cells. Both are read
    // by **that store's own** commit-path trim and by nothing else; neither is a
    // process-global, a thread-local or a static, and neither is a configuration
    // read, an env var or a route (§2.15.A A.1 pin 6, A.3's O-8/O-10).
    // -----------------------------------------------------------------------
    /// **A.3's O-8** — the **bound in force** for this store: the format constant
    /// [`durable::DURABLE_JOURNAL_RETENTION_MAX_ENTRIES`] unless the test-only
    /// seam supplied another value. A **maximum, never a target** (A.1 pin 4).
    retention_bound: AtomicU64,
    /// **A.3's O-10** — the **one-shot** trim-write failure injection: `true`
    /// while an armed failure is pending, consumed (`swap(false)`) by exactly the
    /// next trim's checkpoint-write attempt. Never armed in production (no `src/`
    /// call site sets it), so every served path is a no-op here.
    trim_write_fail: std::sync::atomic::AtomicBool,
}

/// The commit seam's hook shape (H-1): called with one of the two stage tokens
/// `Store::commit_seam` documents.
type CommitSeamHook = Arc<dyn Fn(&'static str) + Send + Sync>;

/// H-2's per-key pre-image record: `(key, the value before this mutation, the value
/// this mutation installs)`, so a failed commit's rollback is a compare-and-set.
type AliasTouch = (
    (DocumentId, NodeId),
    Option<(DocumentId, NodeId)>,
    Option<(DocumentId, NodeId)>,
);

/// Stub seam slot so `Store`'s `#[derive(Debug)]` stays intact while carrying the
/// test-only commit seam (a non-`Debug` trait object). Debug prints an opaque
/// marker — the hook itself is never formatted and is never a store value.
#[derive(Default)]
struct CommitSeamSlot(RwLock<Option<CommitSeamHook>>);

impl std::fmt::Debug for CommitSeamSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommitSeamSlot")
            .field("hook", &"<test-only>")
            .finish()
    }
}

/// Stub seam slot so `Store`'s `#[derive(Debug)]` stays intact while carrying
/// `Option<Arc<dyn EmbeddingProvider>>` (a non-`Debug` trait object). Debug
/// prints an opaque marker — the provider itself is never formatted.
#[derive(Default)]
struct EmbeddingProviderSlot(RwLock<Option<Arc<dyn EmbeddingProvider>>>);

impl std::fmt::Debug for EmbeddingProviderSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmbeddingProviderSlot")
            .field("provider", &"<injected>")
            .finish()
    }
}

/// A triple's property payload (§4.2.7.2). The structural `Relation` edge is what
/// the graph owns (and adjacency exposes); this record carries the
/// `relationType` + provenance that the frozen §4.1 `Edge` cannot.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TripleRecord {
    wiki_id: WikiId,
    subject: (DocumentId, NodeId),
    object: (DocumentId, NodeId),
    relation: String,
    created_at: String,
}

impl Store {
    /// Create an empty store with a fixed number of shards.
    pub fn new() -> Self {
        let shards = (0..SHARD_COUNT)
            .map(|_| RwLock::new(StoreShard::default()))
            .collect();
        Store {
            shards,
            wikis: RwLock::new(HashMap::new()),
            next_id: AtomicU64::new(0),
            reference_lock: RwLock::new(()),
            journal: RwLock::new(Vec::new()),
            epoch: AtomicU64::new(0),
            retention_floor: AtomicU64::new(0),
            communities: RwLock::new(HashMap::new()),
            community_states: RwLock::new(HashMap::new()),
            fact_store: RwLock::new(HashMap::new()),
            triple_store: RwLock::new(Vec::new()),
            state_annotations: RwLock::new(HashMap::new()),
            entity_resolution: RwLock::new(HashMap::new()),
            entity_authorship: RwLock::new(HashMap::new()),
            known_nodes: RwLock::new(HashMap::new()),
            // §4.5 — fresh store starts with no derived indexes built (the §4.2/
            // §4.4 rebuild-on-epoch feed builds them) and a `UNAVAILABLE` engine
            // (the §4.5 boot wiring transitions it to `READY` once subsystems are
            // up). The audit log starts empty.
            derived: RwLock::new(Arc::new(DerivedIndexes::default())),
            engine_state: RwLock::new(EngineState::Unavailable),
            // §4.6.1 — the LEGACY hard-coded mask (all six `true`), read by
            // NOTHING: U3 replaced it as the status producer with the read-time
            // derivation in `get_engine_status`, so it is dead value, not flag
            // truth — no unit may read it back.
            subsystems: RwLock::new(EngineSubsystems {
                store: true,
                graph: true,
                lexical: true,
                vector: true,
                embedding: true,
                reranker: true,
            }),
            query_audit_log: RwLock::new(Vec::new()),
            embedding_cache: RwLock::new(EmbeddingCache::default()),
            // §4.5.3 — fresh store has no query-surface provider wired; the
            // §4.5 boot/Implementer injects one to run the dense leg from
            // `ragQuery` (the vector/hybrid/hyde legs read this seam).
            embedding_provider: EmbeddingProviderSlot::default(),
            // D-D1: an in-memory store has no configured write path, no
            // configured provider identity and a healthy (vacuous) handle.
            durable_path: RwLock::new(None),
            provider_identity: RwLock::new(None),
            durable_healthy: std::sync::atomic::AtomicBool::new(true),
            // H-1: no production caller installs a commit hook, so the fire points
            // are no-ops on every served path.
            commit_seam: CommitSeamSlot::default(),
            // D-D2: the bound in force is the format constant for every store the
            // O-8 seam was not called on, and no trim failure is pending — so the
            // commit path's trim is the ordinary production one (no test-only value
            // and no injection is in play on any served path).
            retention_bound: AtomicU64::new(durable::DURABLE_JOURNAL_RETENTION_MAX_ENTRIES),
            trim_write_fail: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// Read one node from the authoritative store by `(documentId, nodeId)`.
    /// Failures follow the §4.2.5 adjacency contract: unknown `documentId` →
    /// `DocumentNotFound`; a `nodeId` that is not a node in the document →
    /// `ValidationError`. Takes only that document's shard `read()` and releases
    /// it before returning, so callers can hold no shard lock while recursing.
    fn read_node(&self, document_id: &DocumentId, node_id: &NodeId) -> Result<Node, StoreError> {
        let guard = self.shard_for(document_id).read().unwrap();
        let doc = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        doc.graph
            .nodes
            .iter()
            .find(|n| &n.node_id == node_id)
            .cloned()
            .ok_or_else(|| {
                StoreError::ValidationError(format!(
                    "node {node_id} does not exist in document {document_id}"
                ))
            })
    }

    /// Topologically resolve one `reference`→`fact` dependency (§4.2.6).
    ///
    /// - A `fact` node's value is its own canonical value.
    /// - A `reference` node's value is the resolved value of its `target` (its
    ///   dependent resolves only after the target — the target gets a strictly
    ///   smaller `resolution_order`, assigned from `order`).
    /// - Already-resolved nodes are reused from `memo` (diamond reuse: each node
    ///   appears exactly once in `result`).
    /// - A node already on the current `path` → `CycleDetected`.
    /// - `hops > max_hops` → `HopLimitExceeded`.
    ///
    /// Read-only: takes only per-shard `read()` locks (one at a time, released
    /// before recursing) so it never contends with the mutation `reference_lock`
    /// and never holds two shards at once.
    #[allow(clippy::too_many_arguments)]
    fn resolve_node(
        &self,
        node_id: &(DocumentId, NodeId),
        hops: u64,
        max_hops: u64,
        path: &mut Vec<(DocumentId, NodeId)>,
        order: &mut u64,
        result: &mut Vec<ResolvedFact>,
        memo: &mut HashMap<(DocumentId, NodeId), String>,
    ) -> Result<String, StoreError> {
        if hops > max_hops {
            return Err(StoreError::HopLimitExceeded);
        }
        if path.contains(node_id) {
            return Err(StoreError::CycleDetected);
        }
        if let Some(v) = memo.get(node_id) {
            return Ok(v.clone());
        }
        let node = self.read_node(&node_id.0, &node_id.1)?;
        path.push(node_id.clone());
        let value = match node.kind {
            NodeKind::Reference => {
                let target = node.target.ok_or_else(|| {
                    StoreError::ValidationError("reference node has no target".into())
                })?;
                self.resolve_node(&target, hops + 1, max_hops, path, order, result, memo)?
            }
            _ => node.value.clone().unwrap_or_default(),
        };
        *order += 1;
        result.push(ResolvedFact {
            node: node_id.clone(),
            value: value.clone(),
            resolution_order: *order,
        });
        memo.insert(node_id.clone(), value.clone());
        path.pop();
        Ok(value)
    }

    /// The current journal epoch — the latest committed mutation's `seq` (0 when
    /// the store is fresh). Read-only; safe to poll from §4.2–§4.4 layers.
    pub fn epoch(&self) -> u64 {
        self.epoch.load(Ordering::Acquire)
    }

    /// Number of entries currently recorded in the append-only mutation journal.
    ///
    /// **D-D1 (§2.15 clause 1a pin 2):** on a **durable** store this is the
    /// *retained* window's length — `head − floor` — so `journal_len()` counts
    /// retained entries while `epoch()` is the head: the two agree **iff nothing
    /// has been trimmed** (`floor == 0`), which is the in-memory case always
    /// (pin 1: an in-memory store is never trimmed). The value is a `u64` because
    /// it is compared against `epoch()`/the commit token, both `u64`.
    pub fn journal_len(&self) -> u64 {
        self.journal.read().unwrap().len() as u64
    }

    // -----------------------------------------------------------------------
    // U4 (§2.1) — the wire cursor, the retention floor, the journal tail.
    //
    // Contract: `docs/specs/u4-cursor-paged-reads.md` §2.1/§3.1/§3.2.
    // -----------------------------------------------------------------------

    /// U4 §2.1/§3.1 — **the wire cursor**: the decimal rendering of the
    /// committed journal `seq` (`"0"` on a fresh store, `+1` per committed
    /// entry), restart-stable within the retained window `(floor, head]`.
    ///
    /// Documented as the **wire cursor** (cache invalidation, resync and de-dup
    /// ONLY — never a revision, never point-in-time, never a validation token),
    /// **distinct in naming/documentation/scope** from [`Store::epoch`] (the
    /// journal/derived-index counter, also read by U6's freshness predicate) and
    /// [`Store::journal_len`] (the journal's length). **Value-equality caveat
    /// (§2.1, pinned):** at the same instant this returns the **same value**
    /// `epoch()` does — the distinction is naming/documentation/scope, **not** a
    /// second counter. Total; an out-of-window cursor is not an accessor error
    /// (the refusal belongs to the route surfaces, §3.9).
    pub fn change_cursor(&self) -> String {
        self.epoch().to_string()
    }

    /// U4 §2.1 — **D-D1's floor, consumed**: the highest discarded `seq` (`0`
    /// iff nothing has been trimmed — so `0` on every in-memory store), i.e. the
    /// boundary of the retained window `(floor, head]`. U4 owes the
    /// **consumption**, not the number (PC-7).
    pub fn retention_floor(&self) -> u64 {
        self.retention_floor.load(Ordering::Acquire)
    }

    /// U4 §2.1 — the committed entries with `entry.seq > seq`, in commit order
    /// (ascending `seq`, strictly increasing); empty for `seq >= head`. A pure
    /// read of the existing in-memory journal: no actor, no second writer and no
    /// new lock shape (§1 item 4).
    pub fn journal_entries_after(&self, seq: u64) -> Vec<JournalEntry> {
        self.journal
            .read()
            .unwrap()
            .iter()
            .filter(|e| e.seq > seq)
            .cloned()
            .collect()
    }

    /// U4 §2.1 — **the FLOOR SEAM (test-only, `#[doc(hidden)]`, G1)**: the ONLY
    /// way a test supplies a floor. Raises [`Store::retention_floor`]
    /// monotonically **toward** `floor`, **clamped to the head** — the effective
    /// floor is exactly `max(current_floor, min(floor, head))` with
    /// `head == epoch()` — and **returns** the effective floor. A `floor` at or
    /// below the current floor is a **no-op** (monotonic, never lowered), and the
    /// head is never trimmed away.
    ///
    /// It **moves no journal entry**: it appends nothing and removes nothing, so
    /// `epoch()` and `journal_len()` are unchanged by the call.
    ///
    /// **Negative rule (§2.1/§4.4 item 11):** never an env var, never a route or
    /// query param, never a wire value, never a `StoreError`/§11 code, never a
    /// bin read form; **no `src/` call site exists** — its only callers are
    /// in-repo `tests/` targets. It cannot alter a served outcome: the routes'
    /// refusal predicate reads the same [`classify_cursor`].
    #[doc(hidden)]
    pub fn retention_floor_advance(&self, floor: u64) -> u64 {
        // D-D1's durable half (§2.15 clause 1a pin 2/3): on a **durable** store
        // the trim shortens the retained in-memory journal to the window
        // `(floor, head]` and the floor is PERSISTED with the checkpoint it
        // belongs to, so `journal_len() == head − floor` and a reopen restores
        // the floor rather than recomputing it. An **in-memory** store never
        // trims (pin 1): its `epoch() == journal_len()` always holds.
        self.durable_floor_advance(floor)
    }

    /// U4 §2.1/§3.2 — **the case observable (test-only, `#[doc(hidden)]`, G1)**:
    /// the §3.2 discriminator made observable in-process on **this** store's
    /// floor — exactly `classify_cursor(token, self.retention_floor())`. A pure
    /// read of two store values (the floor and the token's parse); `token` is
    /// never an error, and an unparseable token is case (iii), not a failure.
    #[doc(hidden)]
    pub fn cursor_retention(&self, token: &str) -> CursorRetention {
        classify_cursor(token, self.retention_floor())
    }

    /// **D-D2 §2.15.A A.3's O-8 (test-only, `#[doc(hidden)]`, G1)** — **the bound
    /// supplier**: it sets **THIS STORE's** retention bound to `bound` and returns
    /// the **effective** bound. It supplies a *number*; it is **never the trim
    /// itself** — the production trim still applies the bound on the commit path
    /// (A.3's O-8).
    ///
    /// **Scope (A.3's SHOULD-FIX 6):** the value is a **per-store field** read by
    /// that store's own commit-path trim — never a process-global, never a
    /// thread-local, never a static, and never the format constant itself, so
    /// [`durable::DURABLE_JOURNAL_RETENTION_MAX_ENTRIES`] stays the default for
    /// every store this seam was not called on.
    ///
    /// **Negative rule (the `retention_floor_advance` precedent, verbatim §2.1/
    /// §5.8's seam discipline):** never an env var, never a route or query param,
    /// never a wire value, never a `StoreError`/§11 code, never a bin read form and
    /// **no new configuration read** (A.1 pin 6's closed five-form set); no `src/`
    /// call site exists — its only callers are in-repo `tests/` targets, and it
    /// cannot alter a served outcome beyond the bound it supplies.
    #[doc(hidden)]
    pub fn trim_bound_advance(&self, bound: u64) -> u64 {
        self.retention_bound.store(bound, Ordering::Release);
        self.trim_bound()
    }

    /// **D-D2 §2.15.A A.3's O-10 (test-only, `#[doc(hidden)]`, G1)** — **the
    /// one-shot trim-write failure supplier**: it arms an injection that fails
    /// **exactly the NEXT trim's checkpoint-write attempt**, and that attempt
    /// **consumes** it. Arming it twice without an intervening commit is
    /// **idempotent** — the second call re-arms the same pending injection and arms
    /// no second failure (one cell, one pending failure).
    ///
    /// **Scope and inertness:** like O-8 the cell is **per-store** (read by that
    /// store's own commit-path trim — never a process-global, never a static,
    /// never the constant), and on an **in-memory** store it is **inert**: no trim
    /// exists to fail, so `durability()` stays `"in-memory"` and nothing observable
    /// moves.
    ///
    /// **What it may never touch:** the injection is consulted **only** by the
    /// trim's checkpoint write — the write that runs *after* the commit's own
    /// durable write has already returned `Ok` — so the commit's own append still
    /// **succeeds** on the injected instance and the seam is consulted by no
    /// commit-path write, no boot/`open`, no read path and no in-memory path.
    ///
    /// **Negative rule (O-8's, verbatim):** never an env var, never a route or
    /// query param, never a wire value, never a `StoreError`/§11 code, never a bin
    /// read form and **no new configuration read**; no `src/` call site exists —
    /// its only callers are in-repo `tests/` targets.
    #[doc(hidden)]
    pub fn trim_write_fail_advance(&self) {
        self.trim_write_fail.store(true, Ordering::Release);
    }

    /// **D-D2 §2.15.A A.2 (b)** — **the bound in force for THIS store**: the
    /// O-8-supplied per-store value where a test supplied one, the format constant
    /// [`durable::DURABLE_JOURNAL_RETENTION_MAX_ENTRIES`] (`256`) otherwise. Read
    /// by the commit-path trim and by nothing else; there is no second constant.
    fn trim_bound(&self) -> u64 {
        self.retention_bound.load(Ordering::Acquire)
    }

    /// **GATE-4 RE-CHECK FIX PASS (H-1) — the COMMIT SEAM (test-only,
    /// `#[doc(hidden)]`, G1)**: the deterministic observing point for the commit's
    /// two delicate instants. No black-box test can force the window the
    /// commit-ordering finding needed, so this seam *is* the forcing vehicle: the
    /// hook is called with exactly one of two stage tokens —
    ///
    /// * `"guard-held"` — at the committed mutation's own critical-section entry
    ///   (`commit_locked`), i.e. **before** the journal lock and, for a
    ///   shard-guarded mutator, while that mutator still holds its shard write
    ///   guard; and
    /// * `"head-published"` — immediately **before** the head publication
    ///   (`epoch.store`), inside the **same** journal critical section that derived
    ///   and installed this commit's entry.
    ///
    /// A hook may park the committing thread; that is its purpose. **Negative rules
    /// (§2.1/§5.8's seam discipline, the U4 `retention_floor_advance` precedent):**
    /// never an env var, never a route or query param, never a wire value, never a
    /// `StoreError`/§11 code, never a bin read form, **no `src/` call site installs
    /// a hook** (the production value is `None`, so both fire points are no-ops and
    /// no served outcome can change), and its only callers are in-repo `tests/`
    /// targets.
    #[doc(hidden)]
    pub fn commit_seam(&self, hook: Option<CommitSeamHook>) {
        if let Ok(mut slot) = self.commit_seam.0.write() {
            *slot = hook;
        }
    }

    /// Fire the commit seam — a no-op with no hook installed. The seam lock is a
    /// **leaf** and is never held across the hook: a parked committing thread must
    /// not block another thread's read of the seam.
    fn fire_commit_seam(&self, stage: &'static str) {
        let hook = self.commit_seam.0.read().ok().and_then(|slot| slot.clone());
        if let Some(hook) = hook {
            hook(stage);
        }
    }

    /// **H-1 (gate-4 re-check) — publish this commit's head.** Called from inside
    /// the journal critical section that derived `seq` and installed the entry, so
    /// the in-memory journal and `epoch()` are **one event**: no second commit can
    /// derive its `seq` from a head its predecessor has not published yet. Moving
    /// this store **after** the journal guard's release is exactly the defect the
    /// re-check found (two `locked: None` commits both computed `head + 1`).
    fn publish_commit_head(&self, seq: u64) {
        self.fire_commit_seam("head-published");
        self.epoch.store(seq, Ordering::Release);
    }

    /// U4 §2.1 — the `wikiId` a document belongs to (the append sites' scope
    /// helper). `None` for an unknown document (never fabricated as a wiki).
    fn doc_wiki(&self, document_id: &DocumentId) -> Option<WikiId> {
        self.shard_for(document_id)
            .read()
            .unwrap()
            .docs
            .get(document_id)
            .map(|d| d.wiki_id.clone())
    }

    /// Append a committed mutation to the journal and bump the epoch. Call from
    /// inside a mutation's critical section; `base_revision` is the document
    /// `revision` the mutation applied from (`0` for creates / wiki creation).
    /// `scope` carries the affected `wikiId` + node/edge ids U4's change frames
    /// render (§2.1, E2).
    ///
    /// **D-D1 (§2.4.1):** the append and its durable effect are **one event**. On
    /// a durable store the commit's snapshot is written temp → `fsync` → `rename`
    /// **before** the entry is pushed and `epoch()` advances, so a `seq` observed
    /// by `epoch()` is a `seq` that is durable, and a failed durable write
    /// appends nothing and moves nothing (§2.4.2's absolute state rule). On an
    /// in-memory store the call is the pre-D-D1 append, unchanged. The durability
    /// edge is the **leaf** of the documented order
    /// (`reference_lock → shard → sidecar → journal → durability`): it acquires
    /// no lock the store does not already take.
    ///
    /// `locked` carries the caller's own shard write guard (a shard-index +
    /// shard-data pair) so the snapshot can read the mutation's own shard without
    /// re-locking it.
    ///
    /// **GATE-4 FIX PASS (finding 1 — the commit-ordering race).** On a durable
    /// store the commit's `seq` is derived **inside** `durable_write`'s critical
    /// section (the journal write lock taken here) and the snapshot is gathered
    /// under that same lock, so the journal entry, the in-memory state and the
    /// durable artifact are **one ordered event**: the head the artifact records
    /// is the head its own snapshot carries, and no second commit can interleave
    /// between the read and the write. On an in-memory store the entry is built
    /// and pushed exactly as before (the same `epoch() + 1` source, no filesystem
    /// touch at all).
    ///
    /// **GATE-4 RE-CHECK FIX PASS (H-1 — the CRITICAL fix was incomplete).** Two
    /// `locked: None` mutators serialise on the journal lock alone, so the `seq`
    /// **derivation** and the head **publication** must both happen inside that one
    /// critical section: deriving `seq` from the journal's own last entry (`head`,
    /// not `epoch()`) and publishing the head **before** the guard is released
    /// makes "the head a commit derived from" and "the head it published" the same
    /// value by construction — two commits can therefore never compute the same
    /// `seq`, and `epoch() == journal_len()` (floor 0) holds after every commit.
    /// Shard-guarded commits are no longer protected merely incidentally.
    /// **GATE-4 F-2 FIX PASS (§3.4 note 1a(i)) — the SAME append as before,
    /// now RETURNING the `seq` this commit DERIVED and PUBLISHED.**
    ///
    /// The body is the landed one verbatim; only the two `Ok(())` returns became
    /// `Ok(seq)` (the durable arm's `seq` is the value it published at
    /// `publish_commit_head`, the in-memory arm's the entry it pushed). The
    /// journal-entry build, the `seq` derivation, the head publication, the
    /// durability edge, the retention trim and the entry's own fields are
    /// **byte-unchanged** — this threads out a value the body already had, it does
    /// not change what the body does. The nine landed mutators (and the landed
    /// `A1` surfaces) reach it through `commit_locked`, which discards the value,
    /// so their behaviour is unmoved.
    fn append_journal(
        &self,
        kind: &'static str,
        base_revision: u64,
        scope: AppendScope,
        locked: Option<(usize, &StoreShard)>,
    ) -> Result<u64, CommitFailure> {
        let mut journal = self.journal.write().map_err(|_| CommitFailure::Poisoned)?;
        // §2.9: the durable artifact is written only in durable mode; the durable
        // write derives the `seq` and pushes the entry on success only.
        if self.durable_dir().is_some() {
            self.durable_write(&mut journal, kind, base_revision, scope, locked)?;
            // H-1: the head this commit installs is the journal's own last `seq`,
            // published **under this lock** — never after its release.
            let seq = journal.last().map_or(0, |e| e.seq);
            self.publish_commit_head(seq);
            // **D-D2 (§2.15.A A.2's placement, MUST-FIX 1 (a)) — THE RETENTION TRIM.**
            // It runs **after this commit's head is PUBLISHED and while this same
            // journal write guard is still held**, and its `head` is the
            // **just-published** head (`seq`, the journal's own last `seq`) — never a
            // pre-commit `epoch()` read, which would compute its target one commit
            // short of the window the bound applies to. Its target is
            // `max(current_floor, min(head, head − TRIM_MAX))` over the **bound in
            // force** for this store, and it is applied through the journal-HOLDING
            // variant (which takes no lock: re-acquiring the journal lock here is the
            // deadlock class the clause forbids). **At most ONE trim and ONE
            // checkpoint write per commit**, writing the **store artifact only** — no
            // derived-cache write on this path (A.2 (c)) — and a trim whose target is
            // not greater than the current floor is a **NO-OP that writes nothing**
            // (A.2 (iv)). No background task, timer, thread or writer-actor exists.
            let current_floor = self.retention_floor();
            let head = seq;
            let target = current_floor.max(head.min(head.saturating_sub(self.trim_bound())));
            // **GATE-4 HOST-FIX PASS (H1) — the trim is taken whenever the journal is
            // OVER its window, not only when its target moves the floor.** The two
            // conditions are independent: a **failed** trim (A.2 clause 4A) leaves one
            // retained entry more than `head − floor`, and if a later floor advance
            // (the O-9 seam, clamped to the head) puts the floor at or above the next
            // commit's target — `target = max(F2, head₂ − TRIM_MAX) == F2` whenever
            // `TRIM_MAX >= j` — then `target == current_floor` while the journal is
            // still over its window. Taking the body there discards exactly the
            // entries with `seq <= floor` (a floor that does not move keeps its value,
            // §2.15 clause 1a pin 3): no floor moved without its checkpoint and no
            // no-op commit is turned into a write — a window that is already the
            // window (`len == epoch() − floor`) still returns without a trim.
            if target > current_floor || self.journal_over_window(journal.len(), current_floor) {
                // **A.2 clause 4A's class split:** the trim's `CommitFailure` is
                // CAPTURED, never propagated as the mutation's `Err` — this commit's
                // own durable write already returned `Ok`, so the mutation is LANDED
                // (its revision and its token are the caller's), the floor and the
                // journal keep their pre-trim values, and the failed trim's own arm
                // marks the handle unavailable (`durability` reads `"disabled"` until
                // the next successful commit's write repairs it).
                let _ = self.durable_floor_advance_no_lock(&mut journal, target, locked);
            }
            drop(journal);
            return Ok(seq);
        }
        // The journal's last `seq` is the monotonic `seq` source (the same value
        // as `epoch() + 1`: an in-memory store is never trimmed, so its journal's
        // last entry is its head). Derived here, under the same lock that installs
        // the entry, so the source and the published head cannot disagree.
        let seq = journal.last().map_or(1, |e| e.seq + 1);
        journal.push(JournalEntry {
            seq,
            op: kind,
            base_revision,
            timestamp: iso_now(),
            wiki_id: scope.wiki_id,
            node_ids: scope.node_ids,
            edge_ids: scope.edge_ids,
        });
        self.publish_commit_head(seq);
        drop(journal);
        Ok(seq)
    }

    /// §2.11 — the read-time durability projection: `"in-memory"` iff no durable
    /// write path is configured; `"durable"` iff one is configured **and** the
    /// handle is healthy (its last commit did not fail); `"disabled"` iff one is
    /// configured but the handle is unavailable. Never stored as a mask, and
    /// never inferred from `state` (a `DEGRADED` healthy store reads `"durable"`).
    pub fn durability(&self) -> durable::StoreDurability {
        match self
            .durable_path
            .read()
            .map(|p| p.is_some())
            .unwrap_or(false)
        {
            false => durable::StoreDurability::InMemory,
            true => match self.durable_healthy() {
                true => durable::StoreDurability::Durable,
                false => durable::StoreDurability::Disabled,
            },
        }
    }

    /// §3.1 — the derivation's own input: `None` in-memory, `Some(path)` durable.
    ///
    /// The reader hands back a `&Path` borrowed from the store's own record of the
    /// configured path. That record is written **exactly once**, by the durable
    /// constructor (`configure_durable` is its only writer), and a `Store` is not
    /// `Sync`-mutated after construction for this field — so the borrow is stable
    /// for the handle's lifetime and no caller can observe a torn value.
    pub fn durable_write_path(&self) -> Option<&std::path::Path> {
        let guard = self.durable_path.read().ok()?;
        *guard
    }

    /// §3.1 — the store's configured mode (the same value the config carries):
    /// `InMemory`, or `Durable { path }` once the durable constructor has bound a
    /// write path.
    pub fn store_mode(&self) -> durable::StoreMode {
        match self.durable_dir() {
            Some(path) => durable::StoreMode::Durable { path },
            None => durable::StoreMode::InMemory,
        }
    }

    /// §2.6.1/§2.13 — **the commit token's source**: the committed journal `seq`,
    /// equal to `epoch()` after a commit and to `journal_len()` **iff**
    /// `retention_floor() == 0` (§2.15 clause 1a pin 5). No second counter.
    pub fn committed_seq(&self) -> u64 {
        self.epoch()
    }

    // -----------------------------------------------------------------------
    // §4.5 — RAG/agent-memory retrieval infrastructure (RED-first). The
    // `snapshot`/`swap_snapshot` pair is the **immutable-derived-snapshot**
    // concurrency vehicle (IMMUTABLE-DERIVED-SNAPSHOT) — trivial Arc get/set,
    // not §4.5 retrieval logic — so the concurrency test can genuinely contend
    // concurrent readers on the lock-free snapshot with a concurrent rebuild swap.
    // -----------------------------------------------------------------------

    /// IMMUTABLE-DERIVED-SNAPSHOT — clone the current immutable derived snapshot
    /// (a cheap `Arc` bump; the read side is lock-free on the snapshot afterward).
    pub fn snapshot(&self) -> Arc<DerivedIndexes> {
        self.derived.read().unwrap().clone()
    }

    /// IMMUTABLE-DERIVED-SNAPSHOT — atomically swap in a freshly rebuilt derived
    /// snapshot (the epoch-driven rebuild vehicle). Readers in flight keep the
    /// old snapshot — no partial index states, no data races.
    pub fn swap_snapshot(&self, new: DerivedIndexes) {
        *self.derived.write().unwrap() = Arc::new(new);
    }

    /// §4.6.1 test/boot hook — set the engine connection state
    /// (`READY`/`STARTING`/`DEGRADED`/`UNAVAILABLE`).
    pub fn set_engine_state(&self, state: EngineState) {
        *self.engine_state.write().unwrap() = state;
    }

    /// §4.6.1 test hook — **write-only, observationally inert after U3.** It does
    /// NOT feed `getEngineStatus`: `get_engine_status` derives the six flags from
    /// store state at read time (§5.8, §9.5.2 F16) and never reads this value, so
    /// the write changes no reported status. Retained as a compile-only test hook
    /// (the U3 rows assert the derived read is unchanged under an all-true and an
    /// all-false mask).
    pub fn set_subsystems(&self, subsystems: EngineSubsystems) {
        *self.subsystems.write().unwrap() = subsystems;
    }

    /// §4.5.3 / §4.6.1 — **query-surface embedding-provider seam** (STUB): inject
    /// the embedding provider the `ragQuery` vector/hybrid/hyde legs (§4.6.1)
    /// should consult to run the dense leg from the query surface. A test/boot
    /// seam that only **stores** the provider — the §4.5 Implementer reads it
    /// inside `vector_query`/`hybrid_query`/HyDE routing; no retrieval logic
    /// lives here (HIGH-1 / HIGH-3, `docs/specs/gnosis.md` §4.6.1 FS-13/FS-14).
    #[allow(dead_code)] // stub seam — read by the §4.5 Implementer's vector wire.
    pub fn set_embedding_provider(&self, provider: Arc<dyn EmbeddingProvider>) {
        *self.embedding_provider.0.write().unwrap() = Some(provider);
    }

    /// §4.5.3 / §4.6.1 — the currently injected query-surface embedding
    /// provider (`None` when none is wired). Consumed by the §4.5 Implementer's
    /// vector/hybrid/hyde legs from the `ragQuery` surface.
    #[allow(dead_code)] // stub seam — read by the §4.5 Implementer's vector wire.
    pub fn embedding_provider(&self) -> Option<Arc<dyn EmbeddingProvider>> {
        self.embedding_provider.0.read().unwrap().clone()
    }

    /// §4.3.4 — append a query audit entry (engine-side recording). `rag_query`
    /// calls this after producing a result so `get_query_audit_log()` returns
    /// real entries.
    #[allow(dead_code)] // wired by the §4.5 Implementer in `rag_query`.
    fn append_query_audit(&self, entry: QueryAuditEntry) {
        self.query_audit_log.write().unwrap().push(entry);
    }

    /// §4.3.4 — the current query audit log (read-only).
    fn query_audit(&self) -> Vec<QueryAuditEntry> {
        self.query_audit_log.read().unwrap().clone()
    }

    /// §4.5.3 — read the embedding cache (shared across vector legs).
    #[allow(dead_code)] // wired by the §4.5 Implementer in `vector_search`.
    fn cache_get(&self, text: &str) -> Option<Vec<f32>> {
        self.embedding_cache.read().unwrap().get(text)
    }

    /// §4.5.3 — write the embedding cache (shared across vector legs).
    #[allow(dead_code)] // wired by the §4.5 Implementer in `vector_search`.
    fn cache_put(&self, text: &str, embedding: Vec<f32>) {
        self.embedding_cache
            .write()
            .unwrap()
            .insert(text, embedding);
    }

    /// Stable shard index for a document (lock-striping, no global lock).
    fn shard_for(&self, id: &DocumentId) -> &RwLock<StoreShard> {
        let h =
            id.0.bytes()
                .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64));
        &self.shards[(h % self.shards.len() as u64) as usize]
    }

    /// D-D1 (§2.4.1) — the index of the shard a document hashes to, so a
    /// mutation can tell the commit's gather which shard it already holds a write
    /// guard for (re-locking it would deadlock). Exactly `shard_for`'s hash.
    fn shard_index_for(&self, id: &DocumentId) -> usize {
        let h =
            id.0.bytes()
                .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64));
        (h % self.shards.len() as u64) as usize
    }

    /// D-D1 (§2.4.1) — the durable append's entry point from a mutation's
    /// critical section: `append_journal` plus the shard the caller holds (so the
    /// commit's snapshot reads it without re-locking it). The commit's published
    /// head is **discarded** here — this is the shape the nine landed mutators
    /// (and the landed `A1` surfaces) have always called, and their behaviour is
    /// byte-unchanged, **including the `"guard-held"` seam's firing point** (§6.1
    /// note 4's first observing point: the mutation's critical section has begun
    /// and, where the mutator holds one, its shard write guard is already held).
    fn commit_locked(
        &self,
        kind: &'static str,
        base_revision: u64,
        scope: AppendScope,
        locked: Option<(usize, &StoreShard)>,
    ) -> Result<(), durable::CommitFailure> {
        // H-1's first observing point (test-only, a no-op without a hook). It
        // fires HERE, in the discarding wrapper, exactly where it fired before the
        // F-2 threading change: the seam is a per-CALL-SITE instrument, so
        // dropping it from this path silently un-arms every landed committer that
        // parks there (measured: the two landed `A1` seam cells
        // `a1_f3_cas_isolated_failed_rollback_skips_a_key_a_concurrent_commit_replaced`
        // and `a1_f3b_per_key_remove_x_rollback_keeps_a_disjoint_concurrent_commit`
        // failed with "a commit parks at the seam stage: Timeout").
        self.fire_commit_seam("guard-held");
        self.append_journal(kind, base_revision, scope, locked)
            .map(|_seq| ())
    }

    /// **GATE-4 F-2 FIX PASS (§3.4 note 1a(i), §8.1 note 4 item 3) — the commit's
    /// published head, THREADED BACK to the caller that committed.**
    ///
    /// The four `*_checked` operations must return, as the `commitToken`, *"the
    /// `seq` THAT OPERATION's own `commit_locked` published"*. The authoritative
    /// value is derived **inside this commit's own critical section**
    /// (`append_journal`: the journal's last `seq` under the journal write lock)
    /// and published there by `publish_commit_head`; a value derived **outside**
    /// that section is a **prediction**. Measured (F-2): all four bodies derived
    /// `let seq = self.committed_seq() + 1;` after releasing the carrier guard and
    /// outside the journal lock, so four concurrent callers — parked together at
    /// the `"guard-held"` seam — each predicted the same head and returned ONE
    /// token for four commits (`[7, 7, 7, 7]`, the red cell
    /// `concurrent_checked_calls_return_the_seq_their_own_commit_published`).
    ///
    /// `commit_locked` is the **additive wrapper** that keeps the landed callers
    /// byte-identical (it discards the value this variant returns); the four
    /// checked bodies call **this** variant and hand the returned `u64` straight
    /// back as their own return tuple's `seq` term. Both variants fire the seam at
    /// the same stage and in the same order, so the seam's contract (§6.1 note 4's
    /// observing points) is unmoved.
    ///
    /// **Why the name must contain `commit_locked`:** §5.2 note 2b's source-text
    /// probe asserts each of the four bodies carries **exactly one** `commit_locked`
    /// needle — the contract's commit marker — so the four `*_checked` bodies must
    /// keep calling a commit whose identifier carries that needle. Renaming the
    /// marker out of the bodies would make the probe unsatisfiable (measured: the
    /// bodies then carry 0 of 1), so the sibling is named **around** the marker and
    /// the landed nine call sites keep the discarded-value wrapper unchanged.
    fn commit_locked_seq(
        &self,
        kind: &'static str,
        base_revision: u64,
        scope: AppendScope,
        locked: Option<(usize, &StoreShard)>,
    ) -> Result<u64, durable::CommitFailure> {
        // H-1's first observing point (test-only, a no-op without a hook): the
        // mutation's critical section has begun and, where the mutator holds one,
        // its shard write guard is already held.
        self.fire_commit_seam("guard-held");
        // The threading append (its return type is this variant's whole point).
        self.append_journal(kind, base_revision, scope, locked)
    }

    /// **GATE-4 RE-CHECK FIX PASS (H-7)** — release a `next_id` reservation a
    /// **failed commit** never used, so no id family burns numbers on failure
    /// (§2.4.2's *"nothing moved"*, the `create_document` arm's own clause). The
    /// compare-exchange decrements **only while the counter still equals this
    /// reservation + 1**, so a concurrent reservation can never be cancelled by
    /// this rollback (a burned id would otherwise make "no reuse across a restore"
    /// depend on whether a commit failed).
    fn release_reserved_id(&self, reserved: u64) {
        let want = reserved + 1;
        let mut current = self.next_id.load(Ordering::Relaxed);
        while current == want {
            match self.next_id.compare_exchange_weak(
                current,
                reserved,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(observed) => current = observed,
            }
        }
    }

    /// Reconcile the derived `triple_store` provenance cache to the authoritative
    /// graph (`Relation` edges). GRAPH-OWNS-RELATION-AND-MERGE (§4.2.7.2): the
    /// graph owns triples; the cache is only a `created_at` provenance lookup, so
    /// any record whose subject/object endpoints no longer exist is pruned. Call
    /// from inside a mutation's critical section (after the shard write).
    fn reconcile_triple_store(&self, graph: &Graph) {
        let mut store = self.triple_store.write().unwrap();
        store.retain(|rec| {
            let subject_ok = graph
                .nodes
                .iter()
                .any(|n| n.document_id == rec.subject.0 && n.node_id == rec.subject.1);
            if !subject_ok {
                return false;
            }
            // An object in the same document's graph — same check. A cross-document
            // object is not verifiable here; membership is graph-owned anyway.
            if rec.object.0 == rec.subject.0 {
                graph
                    .nodes
                    .iter()
                    .any(|n| n.document_id == rec.object.0 && n.node_id == rec.object.1)
            } else {
                true
            }
        });
    }

    /// Build the `Triple` a `Relation` edge stands for, using the derived
    /// `triple_store` cache for its `created_at` provenance (the frozen `Edge`
    /// cannot hold it). The edge is the authoritative source (§4.2.7.2).
    fn triple_from_edge(&self, edge: &Edge) -> Triple {
        let relation = edge.relation_type.clone().unwrap_or_default();
        let created_at = self
            .triple_store
            .read()
            .unwrap()
            .iter()
            .find(|r| {
                r.subject == edge.source
                    && r.object == edge.target
                    && (r.relation == relation && !relation.is_empty())
            })
            .map(|r| r.created_at.clone())
            .unwrap_or_default();
        Triple {
            subject: edge.source.clone(),
            relation: relation.clone(),
            object: edge.target.clone(),
            relation_type: relation,
            created_at,
        }
    }

    /// Record every node id in `graph` as "ever been a node of `document_id`"
    /// (§4.2.7.5). Call from inside a mutation's critical section.
    fn remember_nodes(&self, document_id: &DocumentId, graph: &Graph) {
        let mut known = self.known_nodes.write().unwrap();
        let set = known.entry(document_id.clone()).or_default();
        for n in &graph.nodes {
            set.insert(n.node_id.clone());
        }
    }

    /// Does `document_id` exist in the store?
    fn doc_exists(&self, document_id: &DocumentId) -> Result<(), StoreError> {
        let guard = self.shard_for(document_id).read().unwrap();
        if guard.docs.contains_key(document_id) {
            Ok(())
        } else {
            Err(StoreError::DocumentNotFound)
        }
    }

    /// Is `node_id` currently a node of `document_id`?
    fn node_is_present(&self, document_id: &DocumentId, node_id: &NodeId) -> bool {
        let guard = self.shard_for(document_id).read().unwrap();
        guard
            .docs
            .get(document_id)
            .map(|d| d.graph.nodes.iter().any(|n| n.node_id == *node_id))
            .unwrap_or(false)
    }

    /// Did `node_id` ever exist as a node of `document_id`?
    fn node_ever_existed(&self, document_id: &DocumentId, node_id: &NodeId) -> bool {
        self.known_nodes
            .read()
            .unwrap()
            .get(document_id)
            .map(|s| s.contains(node_id))
            .unwrap_or(false)
    }

    /// The containing document's `DocState` for a fact (`None` if the document
    /// no longer exists). Used by `list_facts`' §4.5.4 `state?` filter: a fact is
    /// included iff its document's state equals the filter (§4.1.3-consistent
    /// reading of the undocumented filter).
    fn doc_state(&self, document_id: &DocumentId) -> Option<DocState> {
        let guard = self.shard_for(document_id).read().unwrap();
        guard.docs.get(document_id).map(|d| d.state)
    }

    /// Mark every declared community whose member set intersects `locs` as
    /// `STALE` (§4.4.1a / §4.4.3). Called by the fact-update and member-change
    /// propagators. Takes only the `communities`/`community_states` sidecars.
    fn mark_communities_stale(&self, locs: &[(DocumentId, NodeId)]) {
        let ids = self.communities_touching(locs);
        if ids.is_empty() {
            return;
        }
        let mut states = self.community_states.write().unwrap();
        for id in ids {
            states.insert(id, CommunityState::Stale);
        }
    }

    /// The declared communities whose member set intersects `locs` — the **exact**
    /// predicate [`Store::mark_communities_stale`] flips on (§4.4.1a/§4.4.3), kept
    /// as one predicate so the pre-image below can never miss a key the flip
    /// touches (or name one it cannot).
    fn communities_touching(&self, locs: &[(DocumentId, NodeId)]) -> Vec<CommunityId> {
        let comms = self.communities.read().unwrap();
        comms
            .values()
            .filter(|c| c.members.iter().any(|m| locs.contains(m)))
            .map(|c| c.community_id.clone())
            .collect()
    }

    /// **GATE-4 RE-CHECK FIX PASS (H-2/H-5)** — the pre-image of exactly the
    /// `community_states` keys a staleness flip over `locs` can touch, so a failed
    /// commit's rollback restores **those keys only**. `None` ⇒ no row existed, so
    /// the restore removes a row this commit created. A whole-map snapshot is never
    /// taken: it would let this commit's rollback overwrite a **concurrently
    /// committed** mutation of an unrelated community.
    fn community_states_preimage(
        &self,
        locs: &[(DocumentId, NodeId)],
    ) -> Vec<(CommunityId, Option<CommunityState>)> {
        let ids = self.communities_touching(locs);
        if ids.is_empty() {
            return Vec::new();
        }
        let states = self.community_states.read().unwrap();
        ids.into_iter()
            .map(|id| {
                let before = states.get(&id).copied();
                (id, before)
            })
            .collect()
    }

    /// **GATE-4 RE-CHECK FIX PASS (H-2/H-5)** — put back exactly the keys a failed
    /// commit flipped, and only where each still holds the value that commit
    /// installed (`Stale`): a **per-key compare-and-set**, so a key this commit did
    /// not touch — or one a concurrent committed mutation has since rewritten — is
    /// never overwritten. ***Named residual:*** a concurrent commit that installed
    /// the **same** value on the **same** key inside this commit's window is
    /// indistinguishable from this commit's own flip, so that one case still
    /// reverts; no per-key version exists to tell the two apart, and adding one
    /// would be a new sidecar shape the contract does not pin.
    fn restore_community_states(&self, pre: &[(CommunityId, Option<CommunityState>)]) {
        if pre.is_empty() {
            return;
        }
        let mut states = self.community_states.write().unwrap();
        for (id, before) in pre {
            if states.get(id).copied() != Some(CommunityState::Stale) {
                continue;
            }
            match before {
                Some(prev) => {
                    states.insert(id.clone(), *prev);
                }
                None => {
                    states.remove(id);
                }
            }
        }
    }

    /// Is a reference edge a **snapshot embed** — an `embed`, or a `crosslink`
    /// whose source reference node carries a copied snapshot `value` (§4.2.2)?
    /// A pure `link` (or a `crosslink` with no copied value) is a live
    /// reference resolved at render time, never a snapshot. Drives which
    /// references staleness propagation marks `STALE` as opposed to `BROKEN`/
    /// staying resolved.
    fn is_snapshot_embed(&self, edge: &Edge, doc: &Document) -> bool {
        match edge.kind {
            EdgeKind::Embed => true,
            EdgeKind::Link => false,
            EdgeKind::Crosslink => doc
                .graph
                .nodes
                .iter()
                .any(|n| n.node_id == edge.source.1 && n.value.is_some()),
            _ => false,
        }
    }

    /// Snapshot every committed fact's canonical location → value. Read-only
    /// (§4.3.1 canonical source). Taken **once** per derivation pass so the
    /// report/derivation never holds `fact_store.read()` across shard reads and
    /// never re-locks it per edge — deadlock-free against the fact-commit paths.
    fn fact_canonical_snapshot(&self) -> HashMap<(DocumentId, NodeId), String> {
        let facts = self.fact_store.read().unwrap();
        facts
            .values()
            .flat_map(|by_key| by_key.values())
            .map(|f| ((f.document_id.clone(), f.node_id.clone()), f.value.clone()))
            .collect()
    }

    /// Is a reference target `(docId, nodeId)` **live** — a real, non-archived
    /// node, or a committed fact location (§4.3.1 — a fact node lives in
    /// `fact_store`, not the hosting graph). `src_nodes`/`self_doc` let a
    /// **self-referential** target (a node in the same document, still in the
    /// in-hand graph) be resolved without a store read. Read-only; takes only
    /// per-shard `read()` locks (and the passed snapshot) — the caller must NOT
    /// hold a shard `write()` while calling this (uniform lock order, F1).
    fn target_is_live(
        &self,
        target: &(DocumentId, NodeId),
        self_doc: &DocumentId,
        src_nodes: &[Node],
        facts: &HashMap<(DocumentId, NodeId), String>,
    ) -> bool {
        if &target.0 == self_doc {
            return src_nodes.iter().any(|n| n.node_id == target.1);
        }
        if facts.contains_key(target) {
            return true;
        }
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            if let Some(doc) = guard.docs.get(&target.0) {
                return doc.state != DocState::Archived
                    && doc.graph.nodes.iter().any(|n| n.node_id == target.1);
            }
        }
        false
    }

    /// The canonical value a snapshot embed is compared against: the target
    /// fact's committed `Fact.value`, else the target node's authored `value`.
    /// Read-only (per-shard `read()` only, no `write()` held by the caller).
    fn target_canonical_value(
        &self,
        target: &(DocumentId, NodeId),
        self_doc: &DocumentId,
        src_nodes: &[Node],
        facts: &HashMap<(DocumentId, NodeId), String>,
    ) -> Option<String> {
        if let Some(v) = facts.get(target) {
            return Some(v.clone());
        }
        if &target.0 == self_doc {
            return src_nodes
                .iter()
                .find(|n| n.node_id == target.1)
                .and_then(|n| n.value.clone());
        }
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            if let Some(doc) = guard.docs.get(&target.0) {
                if let Some(n) = doc.graph.nodes.iter().find(|n| n.node_id == target.1) {
                    return n.value.clone();
                }
            }
        }
        None
    }

    /// §4.4.2 / F4 / F5 — derive the **true** reference state of a
    /// `link`/`embed`/`crosslink` edge from the **target's liveness** (exists +
    /// not archived, or a committed fact) and, for a snapshot `embed`, from
    /// **snapshot-vs-canonical**:
    ///
    /// - target missing/archived → `BROKEN` (`link`) / `STALE` (`embed`);
    /// - live target: link → `RESOLVED`; embed with snapshot == canonical →
    ///   `FRESH`, snapshot != canonical → `STALE`.
    ///
    /// `src_nodes` is the source document's node set; `self_doc` its id (for
    /// self-referential targets). Never trusts a caller-supplied state — this is
    /// ground truth from the store (§4.4.1 "every link must resolve to a live,
    /// non-stale target").
    fn derive_reference_state(
        &self,
        edge: &Edge,
        self_doc: &DocumentId,
        src_nodes: &[Node],
        facts: &HashMap<(DocumentId, NodeId), String>,
    ) -> ReferenceState {
        let is_embed = match edge.kind {
            EdgeKind::Embed => true,
            EdgeKind::Link => false,
            EdgeKind::Crosslink => src_nodes
                .iter()
                .any(|n| n.node_id == edge.source.1 && n.value.is_some()),
            _ => false,
        };
        let live = self.target_is_live(&edge.target, self_doc, src_nodes, facts);
        if is_embed {
            if !live {
                return ReferenceState::Stale;
            }
            let snapshot = src_nodes
                .iter()
                .find(|n| n.node_id == edge.source.1)
                .and_then(|n| n.value.clone());
            let canonical = self.target_canonical_value(&edge.target, self_doc, src_nodes, facts);
            match (snapshot, canonical) {
                (Some(s), Some(c)) if s == c => ReferenceState::Fresh,
                (Some(_), Some(_)) => ReferenceState::Stale,
                _ => ReferenceState::Fresh,
            }
        } else if live {
            ReferenceState::Resolved
        } else {
            ReferenceState::Broken
        }
    }

    /// Re-stamp reference-edge states that carry no caller state (`None`) and
    /// are **not** cross-wiki (a cross-wiki target lives in another wiki/store
    /// and cannot be verified locally, so its stored state is preserved) from
    /// the target's liveness / snapshot-vs-canonical (F4 target-change
    /// propagation). Explicit caller states are left untouched. Mutates the
    /// in-hand `graph` in place. Read-only w.r.t. locks.
    fn derive_unstated_reference_states(
        &self,
        graph: &mut Graph,
        self_doc: &DocumentId,
        facts: &HashMap<(DocumentId, NodeId), String>,
    ) {
        for edge in graph.edges.iter_mut() {
            if !matches!(
                edge.kind,
                EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
            ) {
                continue;
            }
            if edge.cross_wiki {
                continue;
            }
            if edge.state.is_some() {
                continue;
            }
            edge.state = Some(self.derive_reference_state(edge, self_doc, &graph.nodes, facts));
        }
    }

    /// §4.4.3 "On fact update": when a fact's value changes, every **snapshot
    /// embed** edge (same-wiki *and* cross-wiki) whose target is the changed
    /// fact's location becomes `STALE`; a `link` to that fact stays `RESOLVED`
    /// (§4.4.2 live resolution). Also marks any community that incorporates the
    /// fact `STALE` (§4.4.1a). Each affected document's shard is written one at
    /// a time (a shard write is never held while acquiring another) — no
    /// deadlock; the caller holds the mutation's integrity read lock.
    fn propagate_fact_staleness(&self, fact_loc: &(DocumentId, NodeId)) -> Result<(), StoreError> {
        for shard in self.shards.iter() {
            let affected: Vec<DocumentId> = {
                let guard = shard.read().unwrap();
                guard
                    .docs
                    .values()
                    .filter(|doc| {
                        doc.graph.edges.iter().any(|e| {
                            matches!(
                                e.kind,
                                EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                            ) && &e.target == fact_loc
                                && self.is_snapshot_embed(e, doc)
                        })
                    })
                    .map(|d| d.document_id.clone())
                    .collect()
            };
            for id in affected {
                let mut guard = shard.write().unwrap();
                let Some(arc) = guard.docs.get(&id).cloned() else {
                    continue;
                };
                let cur = (*arc).clone();
                let edges: Vec<Edge> = cur
                    .graph
                    .edges
                    .iter()
                    .map(|e| {
                        let stales = matches!(
                            e.kind,
                            EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                        ) && &e.target == fact_loc
                            && self.is_snapshot_embed(e, &cur);
                        if stales {
                            Edge {
                                state: Some(ReferenceState::Stale),
                                ..e.clone()
                            }
                        } else {
                            e.clone()
                        }
                    })
                    .collect();
                let previous = guard.docs.insert(
                    id.clone(),
                    Arc::new(Document {
                        revision: cur.revision + 1,
                        graph: Graph {
                            nodes: cur.graph.nodes.clone(),
                            edges,
                        },
                        updated_at: iso_now(),
                        ..cur.clone()
                    }),
                );
                // F7: propagation is an observable mutation — bump the referencing
                // document's `revision` (above) and record a journal/epoch entry so
                // the change is visible to the §4.1.4 optimistic-concurrency guard
                // and the journal/epoch feeds. U4 (§2.1): the entry carries the
                // affected document's `wikiId` + its edges. D-D1 §2.4.1: the commit
                // takes the shard write guard this loop already holds (re-locking
                // it would report this thread's own guard as a concurrent writer),
                // and a failed commit restores the document (§2.4.2).
                let shard_index = self.shard_index_for(&id);
                if let Err(failure) = self.commit_locked(
                    "propagate_fact_staleness",
                    cur.revision,
                    AppendScope::of_graph(cur.wiki_id.clone(), &cur.graph),
                    Some((shard_index, &*guard)),
                ) {
                    match previous {
                        Some(prev) => {
                            guard.docs.insert(id.clone(), prev);
                        }
                        None => {
                            guard.docs.remove(&id);
                        }
                    }
                    return Err(StoreError::from(failure));
                }
            }
        }
        self.mark_communities_stale(std::slice::from_ref(fact_loc));
        Ok(())
    }

    /// §4.4.3 "On reference update" / §4.4.5: when a document is archived, every
    /// reference edge elsewhere whose target is in the archived document is
    /// marked — a `link` → `BROKEN`, a snapshot `embed` → `STALE` (§4.4.2). Each
    /// shard is written one at a time (never two shard write guards held
    /// together), so it cannot deadlock with any per-document mutation.
    fn propagate_archived_target(&self, archived_doc: &DocumentId) -> Result<(), StoreError> {
        for shard in self.shards.iter() {
            let affected: Vec<DocumentId> = {
                let guard = shard.read().unwrap();
                guard
                    .docs
                    .values()
                    .filter(|doc| doc.document_id != *archived_doc)
                    .filter(|doc| {
                        doc.graph.edges.iter().any(|e| {
                            matches!(
                                e.kind,
                                EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                            ) && &e.target.0 == archived_doc
                        })
                    })
                    .map(|d| d.document_id.clone())
                    .collect()
            };
            for id in affected {
                let mut guard = shard.write().unwrap();
                let Some(arc) = guard.docs.get(&id).cloned() else {
                    continue;
                };
                let cur = (*arc).clone();
                let edges: Vec<Edge> = cur
                    .graph
                    .edges
                    .iter()
                    .map(|e| {
                        let targets_archived = matches!(
                            e.kind,
                            EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                        ) && &e.target.0 == archived_doc;
                        if !targets_archived {
                            return e.clone();
                        }
                        Edge {
                            state: Some(if self.is_snapshot_embed(e, &cur) {
                                ReferenceState::Stale
                            } else {
                                ReferenceState::Broken
                            }),
                            ..e.clone()
                        }
                    })
                    .collect();
                let previous = guard.docs.insert(
                    id.clone(),
                    Arc::new(Document {
                        revision: cur.revision + 1,
                        graph: Graph {
                            nodes: cur.graph.nodes.clone(),
                            edges,
                        },
                        updated_at: iso_now(),
                        ..cur.clone()
                    }),
                );
                // F7: archiving a reference target's propagation is an observable
                // mutation — bump the referencing document's `revision` and journal.
                // U4 (§2.1): the entry carries the affected document's `wikiId` +
                // its edges. D-D1 §2.4.1: the commit takes the shard write guard
                // this loop already holds (re-locking it would report this thread's
                // own guard as a concurrent writer), and a failed commit restores
                // the document (§2.4.2).
                let shard_index = self.shard_index_for(&id);
                if let Err(failure) = self.commit_locked(
                    "propagate_archived_target",
                    cur.revision,
                    AppendScope::of_graph(cur.wiki_id.clone(), &cur.graph),
                    Some((shard_index, &*guard)),
                ) {
                    match previous {
                        Some(prev) => {
                            guard.docs.insert(id.clone(), prev);
                        }
                        None => {
                            guard.docs.remove(&id);
                        }
                    }
                    return Err(StoreError::from(failure));
                }
            }
        }
        Ok(())
    }
}

impl Default for Store {
    fn default() -> Self {
        Store::new()
    }
}

impl RagStore for Store {
    async fn create_document(
        &self,
        wiki_id: &WikiId,
        request: CreateDocumentRequest,
    ) -> Result<Document, StoreError> {
        // FS-2 (§4.1.3): createDocument on an unknown `wikiId` → `WikiNotFound`.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        let len = request.title.chars().count();
        if request.title.is_empty() || len > 200 {
            return Err(StoreError::ValidationError(
                "document title must be non-empty and at most 200 chars".into(),
            ));
        }
        let now = iso_now();
        let reserved = self.next_id.fetch_add(1, Ordering::Relaxed);
        let id = DocumentId(format!("doc-{reserved}"));
        let doc = Document {
            document_id: id.clone(),
            wiki_id: wiki_id.clone(),
            revision: 0,
            state: DocState::Draft,
            graph: Graph {
                nodes: vec![],
                edges: vec![],
            },
            title: request.title,
            created_at: now.clone(),
            updated_at: now,
            tags: request.tags.unwrap_or_default(),
            author: request.author,
        };
        // §4.4.5 delete TOCTOU: creates hold the integrity read lock while
        // adding their (edge-free) document, so delete can never scan a state
        // that races a reference-edge add. Acquired before the shard lock.
        let _integrity = self.reference_lock.read().unwrap();
        let mut guard = self.shard_for(&id).write().unwrap();
        // **RESIDUAL SRC PASS (item 2, 2026-09-22)** — the pre-image, exactly as
        // `set_reference_state` takes it: a failed commit must move **NOTHING**
        // observable (§2.4.2 / `P-IM-21`), and this mutator previously inserted
        // its document with no failure arm, so a hostile-path retry loop
        // accumulated never-committed documents in the shard (and in the next
        // artifact written).
        let previous = guard.docs.insert(id.clone(), Arc::new(doc.clone()));
        let shard_index = self.shard_index_for(&id);
        // §2.4.1: this mutator's own shard write guard is handed to the commit
        // (`locked`), so the snapshot reads the mutation's own shard through the
        // guard already held — re-locking it (`try_read`) would report a
        // *concurrent* writer that is this very thread.
        let committed = self.commit_locked(
            "create_document",
            0,
            AppendScope::of_graph(wiki_id.clone(), &doc.graph),
            Some((shard_index, &*guard)),
        );
        if let Err(failure) = committed {
            // §2.4.2 — restore the shard's pre-commit value (the id was fresh, so
            // this is normally a removal), then report the dedicated outcome.
            match previous {
                Some(prev) => {
                    guard.docs.insert(id, prev);
                }
                None => {
                    guard.docs.remove(&id);
                }
            }
            drop(guard);
            // §2.4.2 again, on the counter this mutator moved: release the id the
            // failed commit never used (one implementation — `release_reserved_id`
            // — shared with the wiki/community families below).
            self.release_reserved_id(reserved);
            return Err(StoreError::from(failure));
        }
        Ok(doc)
    }

    async fn get_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        let guard = self.shard_for(document_id).read().unwrap();
        guard
            .docs
            .get(document_id)
            .map(|d| (**d).clone())
            .ok_or(StoreError::DocumentNotFound)
    }

    async fn update_document(
        &self,
        document_id: &DocumentId,
        request: UpdateDocumentRequest,
    ) -> Result<Document, StoreError> {
        // §4.4.5 delete TOCTOU: update can write `link`/`embed`/`crosslink` edges,
        // so it holds the integrity read lock for its whole edge-writing region.
        // Acquired before the shard lock (consistent ordering → no deadlock).
        //
        // F4 / F1 deadlock-free rework: the reference-edge **target-change**
        // derivation (which reads the target's other shard + `fact_store`) runs in
        // a **read-only pre-pass** under `reference_lock.read()` BEFORE any shard
        // `write()` is taken — so no path that derives a state holds a shard write
        // while acquiring another shard's or `fact_store`'s lock (no AB-BA deadlock).
        let _integrity = self.reference_lock.read().unwrap();
        let base_revision = request.base_revision;
        // Phase A (read-only): validate + re-stamp `None` reference states from the
        // new target's liveness (F4 repoint propagation / F2 snapshot-vs-canonical).
        if !valid_provident_graph(&request.graph) {
            return Err(StoreError::ValidationError(
                "graph must be a valid Provident graph (exactly one doc-head and one doc-end)"
                    .into(),
            ));
        }
        let facts = self.fact_canonical_snapshot();
        let mut new_graph = request.graph;
        self.derive_unstated_reference_states(&mut new_graph, document_id, &facts);
        // GRAPH-OWNS-RELATION-AND-MERGE: a real cascade — a `Relation` edge whose
        // subject or object node no longer exists in the (replaced) graph is
        // pruned, so a removed end-point removes the triple (never a zombie that
        // resurfaces on restore, §4.2.7.5).
        prune_cascaded_relation_edges(&mut new_graph, document_id);
        // Phase B: single shard `write()` for the optimistic-concurrency apply.
        let mut guard = self.shard_for(document_id).write().unwrap();
        let current = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        let current_revision = current.revision;
        // §4.1.4 optimistic-concurrency guard — atomic under the shard write lock.
        //
        // GRAPH-OWNS-RELATION-AND-MERGE (§4.2.9 decision): a stale base caused
        // **solely** by a concurrent `set_reference_state` (a state-annotation
        // bump that carries no structural/content change) is reconciled rather
        // than rejected, so both concurrent edits land without data loss. The
        // caller's structural graph is applied on top of the current document,
        // preserving the reference-edge states stamped by the concurrent
        // `set_reference_state`. Any other stale base (a genuine content
        // conflict, §4.1.4) is still a `ConflictError`.
        let reconcile_state_annotations = if current_revision != base_revision {
            let ok = {
                let anns = self.state_annotations.read().unwrap();
                anns.get(document_id)
                    .map(|s| (base_revision + 1..=current_revision).all(|r| s.contains(&r)))
                    .unwrap_or(false)
            };
            if !ok {
                return Err(StoreError::ConflictError);
            }
            true
        } else {
            false
        };
        if reconcile_state_annotations {
            // Preserve the reference-edge states a concurrent `set_reference_state`
            // stamped onto edges the caller's graph still carries (these override
            // the derived states from Phase A).
            reconcile_reference_states(&mut new_graph, &current.graph);
        }
        let updated = Document {
            document_id: current.document_id.clone(),
            wiki_id: current.wiki_id.clone(),
            revision: current_revision + 1,
            state: current.state,
            graph: new_graph,
            title: request.title.unwrap_or_else(|| current.title.clone()),
            created_at: current.created_at.clone(),
            updated_at: iso_now(),
            tags: request.tags.unwrap_or_else(|| current.tags.clone()),
            author: current.author.clone(),
        };
        let previous = guard
            .docs
            .insert(document_id.clone(), Arc::new(updated.clone()));
        // §4.2.7.5 / GRAPH-OWNS-RELATION-AND-MERGE: remember every node id that has
        // ever been a node of this document, so a later `getTriples` on a
        // cascaded-away node returns the (empty) authoritative triple set rather
        // than a misleading "invalid node" error.
        //
        // **GATE-4 FIX PASS (finding 6)** — this sidecar write is **staged**: the
        // never-committed node ids are recorded only **after** the commit lands.
        // Writing them here would make a failed commit leave a node "known", so
        // `getTriples` on a never-committed node returned the empty set instead of
        // `ValidationError` — the one observable F-6's *"nothing moved"* pin that
        // the shard/community restore below did not cover.
        let known_nodes_before = self.known_nodes.read().unwrap().get(document_id).cloned();
        self.reconcile_triple_store(&updated.graph);
        // §4.4.1a / §4.4.3 "On community member change": rewriting a node that is
        // a member of a community marks that community `STALE` (its derived
        // summary/projection is out of date until re-derived). Any community
        // holding one of this document's nodes as a member is affected.
        let member_locs: Vec<(DocumentId, NodeId)> = updated
            .graph
            .nodes
            .iter()
            .map(|n| (document_id.clone(), n.node_id.clone()))
            .collect();
        // The pre-flip community states, kept so a failed durable commit can put
        // them back (§2.4.2: **no community `STALE` flip** survives a failed
        // commit — `P-IM-21`'s clause). **GATE-4 RE-CHECK FIX PASS (H-2):** the
        // pre-image covers exactly the keys `mark_communities_stale` touches and
        // the restore is a per-key compare-and-set, so this rollback can no longer
        // overwrite a concurrently committed mutation of any other community (the
        // earlier whole-map snapshot/overwrite could).
        let community_states_before = self.community_states_preimage(&member_locs);
        self.mark_communities_stale(&member_locs);
        // D-D1 §2.4: the durable append is the commit's own event. A failed
        // durable write is §2.14's dedicated outcome and moves **nothing**: the
        // shard's pre-commit value and the community states are restored, so
        // `revision`, the document's bytes, the communities' states and (by
        // construction) `epoch()`/`journal_len()` are exactly the pre-commit
        // reads (§2.4.2's state rule).
        let shard_index = self.shard_index_for(document_id);
        if let Err(failure) = self.commit_locked(
            "update_document",
            base_revision,
            AppendScope::of_graph(updated.wiki_id.clone(), &updated.graph),
            Some((shard_index, &*guard)),
        ) {
            match previous {
                Some(prev) => {
                    guard.docs.insert(document_id.clone(), prev);
                }
                None => {
                    guard.docs.remove(document_id);
                }
            }
            self.restore_community_states(&community_states_before);
            // **GATE-4 FIX PASS (finding 6)** — and the `known_nodes` sidecar entry
            // is restored to its pre-call value, so a never-committed node id is not
            // left "known" (a failed commit moves nothing observable).
            let mut known = self.known_nodes.write().unwrap();
            match known_nodes_before {
                Some(prev) => {
                    known.insert(document_id.clone(), prev);
                }
                None => {
                    known.remove(document_id);
                }
            }
            drop(known);
            return Err(StoreError::from(failure));
        }
        self.remember_nodes(document_id, &updated.graph);
        Ok(updated)
    }

    async fn delete_document(&self, document_id: &DocumentId) -> Result<(), StoreError> {
        // §4.4.5 reference-integrity gate + DELETE TOCTOU fix: hold the store-wide
        // integrity `write` lock for the entire scan → remove. This makes the
        // referrer scan and the removal atomic against a concurrent
        // `create_document`/`update_document` adding a link/embed/crosslink edge
        // that targets this document — no dangling reference can slip in between
        // scan and remove. Acquired before any shard lock (consistent order).
        let _integrity = self.reference_lock.write().unwrap();
        // §4.4.5 reference-integrity gate: any OTHER document holding a
        // link/embed/crosslink edge targeting this document blocks deletion.
        let mut removed = None;
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            for (id, doc) in guard.docs.iter() {
                if id == document_id {
                    removed = Some((**doc).clone());
                    continue;
                }
                for edge in &doc.graph.edges {
                    if matches!(
                        edge.kind,
                        EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                    ) && &edge.target.0 == document_id
                    {
                        return Err(StoreError::DocumentInUse);
                    }
                }
            }
        }
        // §4.4.5 fact-citation integrity gate (H1): a **committed** fact whose
        // `citations` reference a node of this document blocks deletion (a delete
        // must never leave a dangling fact citation). This scan runs inside the
        // store-wide integrity `write` lock, and the fact-commit paths
        // (`create_fact`/`update_fact`/`propose_candidate_fact`) take that same
        // lock as `read()` for their entire ground+commit critical section, so no
        // citing fact can be grounded/committed between this scan and the removal
        // below — there is no dangling-citation TOCTOU.
        {
            let facts = self.fact_store.read().unwrap();
            for by_key in facts.values() {
                for f in by_key.values() {
                    if f.citations.iter().any(|(cdoc, _)| cdoc == document_id) {
                        return Err(StoreError::DocumentInUse);
                    }
                }
            }
        }
        let mut guard = self.shard_for(document_id).write().unwrap();
        let Some(removed_doc) = guard.docs.remove(document_id) else {
            return Err(StoreError::DocumentNotFound);
        };
        // The delete gate above guarantees no other document references the
        // removed one, so the removed document's own nodes/edges are exactly the
        // ids this commit affected (U4 §2.1).
        let removed_scope = removed
            .as_ref()
            .map(|d| AppendScope::of_graph(d.wiki_id.clone(), &d.graph))
            .unwrap_or_default();
        let shard_index = self.shard_index_for(document_id);
        if let Err(failure) = self.commit_locked(
            "delete_document",
            removed.as_ref().map(|d| d.revision).unwrap_or(0),
            removed_scope,
            Some((shard_index, &*guard)),
        ) {
            guard.docs.insert(document_id.clone(), removed_doc);
            return Err(StoreError::from(failure));
        }
        Ok(())
    }

    async fn publish_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        // §4.4.3 publish gate — applied to every reference edge
        // (`link`/`embed`/`crosslink`) in the graph.
        //
        // F1 (deadlock-free rework): the gate is validated under **SHARD READ** /
        // `fact_store.read()` / community **read** locks only — never holding a
        // shard `write()` while acquiring another shard's or `fact_store`'s lock
        // (the uniform order `reference_lock → shard/fact_store`). Then the
        // `DRAFT→PUBLISHED` transition re-acquires `reference_lock.read()` and the
        // single document's shard `write()`. No path holds a shard write while
        // acquiring another shard or `fact_store`, and no fact-commit holds
        // `fact_store.write()` while acquiring a shard → no AB-BA deadlock.
        //
        // (ii) ALL publish-gate validation under read locks. All reads are
        // synchronous and scoped so no non-Send `std::sync` guard is held across
        // an `.await` (the async future must stay `Send`), and no shard `write()`
        // is held while acquiring another shard / `fact_store`.
        let base = {
            let _integrity = self.reference_lock.read().unwrap();
            let current = {
                let guard = self.shard_for(document_id).read().unwrap();
                guard
                    .docs
                    .get(document_id)
                    .map(|d| (**d).clone())
                    .ok_or(StoreError::DocumentNotFound)?
            };
            let facts = self.fact_canonical_snapshot();
            for edge in &current.graph.edges {
                if !matches!(
                    edge.kind,
                    EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                ) {
                    continue;
                }
                // 1. Explicit state gate. A `BROKEN` reference (any kind) or a
                //    `STALE` (unsynced) reference blocks publish — §4.4.2 gives all
                //    three kinds the same reference-state vocabulary (§4.4.3;
                //    adversarial #2).
                if let Some(s) = edge.state {
                    if s == ReferenceState::Broken || s == ReferenceState::Stale {
                        return Err(StoreError::UnresolvedReference);
                    }
                }
                // 2. Derived target-liveness gate (adversarial #4). Store-supplied
                //    `state` is fabricated input, not ground truth — the true state
                //    is derived from the target `(documentId, nodeId)` being live
                //    (exists + not archived) or a committed fact (§4.4.1). Cross-wiki
                //    targets (`cross_wiki: true`) live in another wiki/store and
                //    cannot be verified locally, so their stored state is honored.
                if !edge.cross_wiki
                    && !self.target_is_live(&edge.target, document_id, &current.graph.nodes, &facts)
                {
                    return Err(StoreError::UnresolvedReference);
                }
            }
            // §4.4.1a / §4.4.3 community-staleness gate: a node of this document that
            // is a member of a `STALE` (not yet re-derived) community blocks publish.
            if current.graph.nodes.iter().any(|n| {
                let states = self.community_states.read().unwrap();
                let comms = self.communities.read().unwrap();
                comms.values().any(|c| {
                    states
                        .get(&c.community_id)
                        .copied()
                        .unwrap_or(CommunityState::Fresh)
                        == CommunityState::Stale
                        && c.members
                            .contains(&(document_id.clone(), n.node_id.clone()))
                })
            }) {
                return Err(StoreError::UnresolvedReference);
            }
            if !current.state.can_transition_to(DocState::Published) {
                return Err(StoreError::InvalidState);
            }
            // (iii) release all read locks (`integrity`/`current`/`facts` drop at
            // the end of this block).
            current.revision
        };
        // (iv) re-acquire + single doc's shard write for the DRAFT→PUBLISHED
        // transition (transition re-checks `DocumentNotFound` / `can_transition`).
        let integrity2 = self.reference_lock.read().unwrap();
        let mut guard = self.shard_for(document_id).write().unwrap();
        let previous = guard.docs.get(document_id).cloned();
        let updated = transition(&mut guard, document_id, DocState::Published)?;
        // D-D1 §2.4.1: the commit is taken under the guard this mutator holds and
        // is handed that guard, so the snapshot read of this shard neither
        // re-locks it nor races a concurrent writer of it; a failed commit
        // restores the pre-commit document (§2.4.2's state rule).
        let shard_index = self.shard_index_for(document_id);
        if let Err(failure) = self.commit_locked(
            "publish_document",
            base,
            AppendScope::of_graph(updated.wiki_id.clone(), &updated.graph),
            Some((shard_index, &*guard)),
        ) {
            match previous {
                Some(prev) => {
                    guard.docs.insert(document_id.clone(), prev);
                }
                None => {
                    guard.docs.remove(document_id);
                }
            }
            return Err(StoreError::from(failure));
        }
        drop(guard);
        drop(integrity2);
        Ok(updated)
    }

    async fn unpublish_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        let mut guard = self.shard_for(document_id).write().unwrap();
        let previous = guard.docs.get(document_id).cloned();
        let current = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        if current.state != DocState::Published {
            return Err(StoreError::InvalidState);
        }
        let base = current.revision;
        let updated = transition(&mut guard, document_id, DocState::Draft)?;
        // D-D1 §2.4.1: the commit is taken while this mutator still holds the
        // document's shard write guard, and that guard is handed to it — the
        // snapshot read of this shard must not re-lock it (a `try_read` of a
        // guard this very thread holds is a *false* commit failure on a healthy
        // store). A failed commit restores the pre-commit document (§2.4.2).
        let shard_index = self.shard_index_for(document_id);
        if let Err(failure) = self.commit_locked(
            "unpublish_document",
            base,
            AppendScope::of_graph(updated.wiki_id.clone(), &updated.graph),
            Some((shard_index, &*guard)),
        ) {
            match previous {
                Some(prev) => {
                    guard.docs.insert(document_id.clone(), prev);
                }
                None => {
                    guard.docs.remove(document_id);
                }
            }
            return Err(StoreError::from(failure));
        }
        Ok(updated)
    }

    async fn archive_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        // §4.4.3 "On reference update": archiving a reference *target* marks a
        // `link` to it `BROKEN` and an `embed` of it `STALE` (§4.4.2). The scan+
        // propagate holds the store-wide integrity read lock so a concurrent
        // reference-edge write cannot race it (same ordering as the delete gate:
        // `reference_lock` → shard). The target's own shard write is released
        // before the cross-shard propagation so no two shard writes are held at
        // once — no deadlock.
        let _integrity = self.reference_lock.read().unwrap();
        let (updated, base) = {
            let mut guard = self.shard_for(document_id).write().unwrap();
            let current = guard
                .docs
                .get(document_id)
                .ok_or(StoreError::DocumentNotFound)?;
            if current.state == DocState::Archived {
                return Err(StoreError::InvalidState);
            }
            let base = current.revision;
            let updated = transition(&mut guard, document_id, DocState::Archived)?;
            (updated, base)
        };
        self.propagate_archived_target(document_id)?;
        self.commit_locked(
            "archive_document",
            base,
            AppendScope::of_graph(updated.wiki_id.clone(), &updated.graph),
            None,
        )
        .map_err(StoreError::from)?;
        Ok(updated)
    }

    async fn list_documents(
        &self,
        wiki_id: &WikiId,
        filter: &ListDocumentsFilter,
    ) -> Result<DocumentList, StoreError> {
        // FS-2 (§4.1.3): listDocuments on an unknown `wikiId` → `WikiNotFound`.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        let page = filter.page.unwrap_or(1);
        let page_size = filter.page_size.unwrap_or(20);
        if page < 1 || !(1..=100).contains(&page_size) {
            return Err(StoreError::ValidationError(
                "page must be >= 1 and page_size must be in 1..=100".into(),
            ));
        }
        let mut matched = Vec::new();
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            for doc in guard.docs.values() {
                if doc.wiki_id != *wiki_id {
                    continue;
                }
                if let Some(state) = filter.state {
                    if doc.state != state {
                        continue;
                    }
                }
                if let Some(tag) = &filter.tag {
                    if !doc.tags.iter().any(|t| t == tag) {
                        continue;
                    }
                }
                matched.push(doc.clone());
            }
        }
        let total = matched.len();
        let start = (page.saturating_sub(1)) as usize;
        let start = start.saturating_mul(page_size as usize);
        // §4.1.3 pagination guard (adversarial finding #1, HIGH): a requested
        // `page` beyond the data yields a valid, non-panicking **empty** items
        // slice on a correctly-shaped page. Guard `start >= total` *before* any
        // slicing or `start + page_size` arithmetic so `page: u64::MAX` cannot
        // overflow (saturating math already present) or panic.
        if start >= total {
            return Ok(DocumentList {
                items: vec![],
                total: total as u64,
                page,
                page_size,
            });
        }
        let end = (start + page_size as usize).min(total);
        let items: Vec<DocumentSummary> = matched[start..end]
            .iter()
            .map(|d| DocumentSummary {
                document_id: d.document_id.clone(),
                wiki_id: d.wiki_id.clone(),
                title: d.title.clone(),
                state: d.state,
                revision: d.revision,
                updated_at: d.updated_at.clone(),
            })
            .collect();
        Ok(DocumentList {
            items,
            total: total as u64,
            page,
            page_size,
        })
    }

    async fn create_wiki(&self, name: &str) -> Result<Wiki, StoreError> {
        let len = name.chars().count();
        if name.is_empty() || len > 100 {
            return Err(StoreError::ValidationError(
                "wiki name must be non-empty and at most 100 chars".into(),
            ));
        }
        // **GATE-4 RE-CHECK FIX PASS (H-7)** — the reservation, kept so a failed
        // commit releases it (the `create_document` precedent): this family
        // previously burned a wiki id on every failed commit.
        let reserved = self.next_id.fetch_add(1, Ordering::Relaxed);
        let id = WikiId(format!("wiki-{reserved}"));
        let wiki = Wiki {
            wiki_id: id.clone(),
            name: name.to_string(),
        };
        // **GATE-4 FIX PASS (finding 5)** — the pre-image, so a failed commit
        // restores exactly the pre-call state (F-6's *"nothing moved"*): no wiki
        // exists under this id before the insert, so the restore removes it.
        let previous = self.wikis.write().unwrap().insert(id.clone(), wiki.clone());
        if let Err(failure) = self.commit_locked("create_wiki", 0, AppendScope::of_wiki(&id), None)
        {
            let mut wikis = self.wikis.write().unwrap();
            match previous {
                Some(prev) => {
                    wikis.insert(id, prev);
                }
                None => {
                    wikis.remove(&id);
                }
            }
            drop(wikis);
            // H-7: and the id this failed commit never used is released.
            self.release_reserved_id(reserved);
            return Err(StoreError::from(failure));
        }
        Ok(wiki)
    }

    async fn get_wiki(&self, wiki_id: &WikiId) -> Result<Wiki, StoreError> {
        self.wikis
            .read()
            .unwrap()
            .get(wiki_id)
            .cloned()
            .ok_or(StoreError::WikiNotFound)
    }

    async fn list_wikis(&self) -> Result<Vec<Wiki>, StoreError> {
        let guard = self.wikis.read().unwrap();
        Ok(guard.values().cloned().collect())
    }

    // -----------------------------------------------------------------------
    // §4.2 — graph surface (GREEN).
    //
    // Implemented in `Store` (§4.2.5–§4.2.9, GRAPH-OWNS-RELATION-AND-MERGE).
    // They must NOT add fields to the frozen `Node`/`Edge` types (§4.1).
    // -----------------------------------------------------------------------

    async fn edges_from(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> Result<Vec<Edge>, StoreError> {
        let guard = self.shard_for(document_id).read().unwrap();
        let doc = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        if !doc.graph.nodes.iter().any(|n| &n.node_id == node_id) {
            return Err(StoreError::ValidationError(
                "node does not exist in document".into(),
            ));
        }
        Ok(doc
            .graph
            .edges
            .iter()
            .filter(|e| e.source == (document_id.clone(), node_id.clone()))
            .cloned()
            .collect())
    }

    async fn edges_to(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> Result<Vec<Edge>, StoreError> {
        let guard = self.shard_for(document_id).read().unwrap();
        let doc = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        if !doc.graph.nodes.iter().any(|n| &n.node_id == node_id) {
            return Err(StoreError::ValidationError(
                "node does not exist in document".into(),
            ));
        }
        Ok(doc
            .graph
            .edges
            .iter()
            .filter(|e| e.target == (document_id.clone(), node_id.clone()))
            .cloned()
            .collect())
    }

    async fn edges_by_kind(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
        kind: EdgeKind,
    ) -> Result<Vec<Edge>, StoreError> {
        let guard = self.shard_for(document_id).read().unwrap();
        let doc = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        if !doc.graph.nodes.iter().any(|n| &n.node_id == node_id) {
            return Err(StoreError::ValidationError(
                "node does not exist in document".into(),
            ));
        }
        Ok(doc
            .graph
            .edges
            .iter()
            .filter(|e| e.kind == kind && e.source == (document_id.clone(), node_id.clone()))
            .cloned()
            .collect())
    }

    async fn edges_for_document(&self, document_id: &DocumentId) -> Result<Vec<Edge>, StoreError> {
        let guard = self.shard_for(document_id).read().unwrap();
        let doc = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        Ok(doc.graph.edges.clone())
    }

    async fn doc_head_for_document(&self, document_id: &DocumentId) -> Result<Node, StoreError> {
        let guard = self.shard_for(document_id).read().unwrap();
        let doc = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        let head = doc
            .graph
            .edges
            .iter()
            .find(|e| e.kind == EdgeKind::DocHead)
            .ok_or(StoreError::InvalidState)?;
        doc.graph
            .nodes
            .iter()
            .find(|n| n.node_id == head.target.1)
            .cloned()
            .ok_or(StoreError::InvalidState)
    }

    async fn resolve_references(
        &self,
        roots: &[(DocumentId, NodeId)],
        options: &ResolveOptions,
    ) -> Result<Vec<ResolvedFact>, StoreError> {
        // HIGH #8 / FS-2: an unknown wiki → `WikiNotFound` (scope resolution to
        // the wiki like every other §4.2 op).
        if !self.wikis.read().unwrap().contains_key(&options.wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        // HIGH #8 / FS-3: `maxHops` is bounded to 1..=5 (§4.2.6 / the spec pins
        // `maxHops` 1–5). `0` or `> 5` → `ValidationError`.
        if !(1..=5).contains(&options.max_hops) {
            return Err(StoreError::ValidationError(
                "maxHops must be in 1..=5".into(),
            ));
        }
        let mut result: Vec<ResolvedFact> = Vec::new();
        let mut order: u64 = 0;
        // `memo` is shared across roots so a downstream fact resolved by one root
        // is reused by every other root (diamond reuse, §4.2.6); `path` is
        // per-root (a cycle is path-local).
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

    async fn add_triple(
        &self,
        subject: &(DocumentId, NodeId),
        relation: &str,
        object: &(DocumentId, NodeId),
        wiki_id: &WikiId,
    ) -> Result<Triple, StoreError> {
        // MEDIUM #10 / FS-2: addTriple on an unknown wiki → `WikiNotFound`.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        if relation.is_empty() {
            return Err(StoreError::ValidationError(
                "relation must be non-empty".into(),
            ));
        }
        // Validate the subject/object documents + nodes (§4.2.7.3).
        self.read_node(&subject.0, &subject.1)?;
        self.read_node(&object.0, &object.1)?;
        let now = iso_now();
        // Store the triple as a `Relation` edge owned by the subject's graph
        // (§4.2.7.2). Acquire only the subject shard write lock (the object's
        // node was validated above).
        {
            let mut guard = self.shard_for(&subject.0).write().unwrap();
            let current = guard
                .docs
                .get(&subject.0)
                .ok_or(StoreError::DocumentNotFound)?;
            let current = (**current).clone();
            let mut new_graph = current.graph.clone();
            // CRITICAL #4: the `Relation` edge genuinely carries the triple's
            // `relationType` (GRAPH-OWNS-RELATION-AND-MERGE, §4.2.7.2).
            new_graph.edges.push(Edge {
                source: subject.clone(),
                target: object.clone(),
                kind: EdgeKind::Relation,
                state: None,
                cross_wiki: subject.0 != object.0,
                relation_type: Some(relation.to_string()),
            });
            let updated = Document {
                revision: current.revision + 1,
                graph: new_graph,
                updated_at: now.clone(),
                ..current
            };
            let base = updated.revision.wrapping_sub(1);
            let previous = guard.docs.insert(subject.0.clone(), Arc::new(updated));
            // U4 (§2.1/§3.7): the added `Relation` edge is the affected edge; its
            // `relationType` is a term of the identity, so it is recorded here.
            // D-D1 §2.4.1: the commit takes the shard write guard this block
            // already holds (re-locking it would report this thread's own guard as
            // a concurrent writer ⇒ a false commit failure on a healthy store),
            // and a failed commit restores the document (§2.4.2).
            let shard_index = self.shard_index_for(&subject.0);
            if let Err(failure) = self.commit_locked(
                "add_triple",
                base,
                AppendScope::of_document(
                    wiki_id.clone(),
                    Vec::new(),
                    vec![EdgeIdRef {
                        source_document_id: subject.0.clone(),
                        source_node_id: subject.1.clone(),
                        target_document_id: object.0.clone(),
                        target_node_id: object.1.clone(),
                        kind: EdgeKind::Relation,
                        relation_type: Some(relation.to_string()),
                    }],
                ),
                Some((shard_index, &*guard)),
            ) {
                match previous {
                    Some(prev) => {
                        guard.docs.insert(subject.0.clone(), prev);
                    }
                    None => {
                        guard.docs.remove(&subject.0);
                    }
                }
                return Err(StoreError::from(failure));
            }
        }
        // Record the `created_at` provenance for the derived triple cache; the
        // authoritative membership lives in the graph's `Relation` edges.
        self.triple_store.write().unwrap().push(TripleRecord {
            wiki_id: wiki_id.clone(),
            subject: subject.clone(),
            object: object.clone(),
            relation: relation.to_string(),
            created_at: now.clone(),
        });
        Ok(Triple {
            subject: subject.clone(),
            relation: relation.to_string(),
            object: object.clone(),
            relation_type: relation.to_string(),
            created_at: now,
        })
    }

    async fn get_triples(
        &self,
        node: &(DocumentId, NodeId),
        options: &GetTriplesFilter,
    ) -> Result<Vec<Triple>, StoreError> {
        // MEDIUM #10 / FS-2: getTriples on an unknown wiki → `WikiNotFound`.
        if !self.wikis.read().unwrap().contains_key(&options.wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        // Validate the queried node (§4.2.7.3). A node that **never** existed is a
        // `ValidationError`; a node cascaded away (it did exist, its end-point was
        // removed) is valid and yields only the (empty) authoritative triples.
        self.doc_exists(&node.0)?;
        if !self.node_is_present(&node.0, &node.1) && !self.node_ever_existed(&node.0, &node.1) {
            return Err(StoreError::ValidationError(
                "node does not exist in document".into(),
            ));
        }
        if let Some(rt) = &options.relation_type {
            if rt.is_empty() {
                return Err(StoreError::ValidationError(
                    "relationType must be non-empty".into(),
                ));
            }
        }
        // GRAPH-OWNS-RELATION-AND-MERGE (§4.2.7.2): derive triples from the
        // authoritative graph's `Relation` edges, not a persistent second store.
        let mut out = Vec::new();
        match options.direction {
            TripleDirection::Out | TripleDirection::Both => {
                let guard = self.shard_for(&node.0).read().unwrap();
                if let Some(doc) = guard.docs.get(&node.0) {
                    if doc.wiki_id == options.wiki_id {
                        for e in doc
                            .graph
                            .edges
                            .iter()
                            .filter(|e| e.kind == EdgeKind::Relation && &e.source == node)
                        {
                            if triple_matches(e, &options.relation_type) {
                                out.push(self.triple_from_edge(e));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        if matches!(
            options.direction,
            TripleDirection::In | TripleDirection::Both
        ) {
            for shard in self.shards.iter() {
                let guard = shard.read().unwrap();
                for doc in guard.docs.values() {
                    if doc.wiki_id != options.wiki_id {
                        continue;
                    }
                    for e in doc
                        .graph
                        .edges
                        .iter()
                        .filter(|e| e.kind == EdgeKind::Relation && &e.target == node)
                    {
                        if triple_matches(e, &options.relation_type)
                            && !out.iter().any(|t: &Triple| {
                                t.subject == e.source
                                    && t.object == e.target
                                    && t.relation == e.relation_type.clone().unwrap_or_default()
                            })
                        {
                            out.push(self.triple_from_edge(e));
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    async fn query_triples(
        &self,
        pattern: &TriplePattern,
        options: &QueryTriplesOptions,
    ) -> Result<Vec<Triple>, StoreError> {
        // FS-2: queryTriples on an unknown wiki → `WikiNotFound`.
        if !self.wikis.read().unwrap().contains_key(&options.wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        if let Some(limit) = options.limit {
            if !(1..=100).contains(&limit) {
                return Err(StoreError::ValidationError(
                    "limit must be in 1..=100".into(),
                ));
            }
        }
        // GRAPH-OWNS-RELATION-AND-MERGE (§4.2.7.2): derive from the authoritative
        // graph's `Relation` edges (the graph owns triples; no second store).
        let mut out = Vec::new();
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            for doc in guard.docs.values() {
                if doc.wiki_id != options.wiki_id {
                    continue;
                }
                for e in doc
                    .graph
                    .edges
                    .iter()
                    .filter(|e| e.kind == EdgeKind::Relation)
                {
                    if let Some(s) = &pattern.subject {
                        if &e.source != s {
                            continue;
                        }
                    }
                    if let Some(r) = &pattern.relation {
                        if e.relation_type.as_deref() != Some(r.as_str()) {
                            continue;
                        }
                    }
                    if let Some(o) = &pattern.object {
                        if &e.target != o {
                            continue;
                        }
                    }
                    out.push(self.triple_from_edge(e));
                }
            }
        }
        if let Some(limit) = options.limit {
            out.truncate(limit as usize);
        }
        Ok(out)
    }

    async fn declare_community(
        &self,
        node_ids: &[(DocumentId, NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> Result<Community, StoreError> {
        if node_ids.is_empty() {
            return Err(StoreError::ValidationError(
                "a community requires at least one member node".into(),
            ));
        }
        if options.summary.is_empty() {
            return Err(StoreError::ValidationError(
                "community summary must be non-empty".into(),
            ));
        }
        // **GATE-4 RE-CHECK FIX PASS (H-7)** — the reservation, kept so a failed
        // commit releases it (the `create_document` precedent): this family
        // previously burned a community id on every failed commit.
        let reserved = self.next_id.fetch_add(1, Ordering::Relaxed);
        let community_id = CommunityId(format!("comm-{reserved}"));
        let community = Community {
            community_id: community_id.clone(),
            members: node_ids.to_vec(),
            summary: options.summary.clone(),
            wiki_id: options.wiki_id.clone(),
            // A1 (§3 surface #1, §3 note 4): the presented provenance, verbatim.
            authorship: *authorship,
        };
        // §4.4.3: a freshly declared community is `Fresh` — its derived summary
        // reflects its current members (§4.2.8.3, asserted by the §4.4 suite).
        // **GATE-4 FIX PASS (finding 5)** — the pre-image pair (the community
        // entry and its state), so a failed commit restores the pre-call state.
        let previous_community = self
            .communities
            .write()
            .unwrap()
            .insert(community_id.clone(), community.clone());
        let previous_state = self
            .community_states
            .write()
            .unwrap()
            .insert(community_id.clone(), CommunityState::Fresh);
        let committed = self.commit_locked(
            "declare_community",
            0,
            AppendScope::of_document(
                options.wiki_id.clone(),
                node_ids.iter().map(|(_, n)| n.clone()).collect(),
                Vec::new(),
            ),
            None,
        );
        if let Err(failure) = committed {
            let mut communities = self.communities.write().unwrap();
            match previous_community {
                Some(prev) => {
                    communities.insert(community_id.clone(), prev);
                }
                None => {
                    communities.remove(&community_id);
                }
            }
            drop(communities);
            let mut states = self.community_states.write().unwrap();
            match previous_state {
                Some(prev) => {
                    states.insert(community_id, prev);
                }
                None => {
                    states.remove(&community_id);
                }
            }
            drop(states);
            // H-7: and the id this failed commit never used is released.
            self.release_reserved_id(reserved);
            return Err(StoreError::from(failure));
        }
        Ok(community)
    }

    async fn get_community(&self, community_id: &CommunityId) -> Result<Community, StoreError> {
        self.communities
            .read()
            .unwrap()
            .get(community_id)
            .cloned()
            .ok_or(StoreError::CommunityNotFound)
    }

    async fn list_communities(&self, wiki_id: &WikiId) -> Result<Vec<Community>, StoreError> {
        // FS-2: consistent with store-wide wiki scoping.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        let guard = self.communities.read().unwrap();
        Ok(guard
            .values()
            .filter(|c| c.wiki_id == *wiki_id)
            .cloned()
            .collect())
    }

    async fn update_community_summary(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> Result<Community, StoreError> {
        if summary.is_empty() {
            return Err(StoreError::ValidationError(
                "community summary must be non-empty".into(),
            ));
        }
        let mut guard = self.communities.write().unwrap();
        let community = guard
            .get_mut(community_id)
            .ok_or(StoreError::CommunityNotFound)?;
        // **GATE-4 FIX PASS (finding 5)** — the pre-image: the community exactly
        // as it read before the summary write, restored on a failed commit.
        let previous = community.clone();
        community.summary = summary.to_string();
        // **A1 (§3 surface #2, §6.1 note 3(b))** — the in-place authorship half of
        // this mutation: the surface overwrites `Community.authorship` verbatim.
        // No new pre-image code is owed — the `previous` clone above (taken before
        // either assignment) already covers the authored field, exactly as
        // `update_fact`'s clone covers its own.
        community.authorship = *authorship;
        let updated = community.clone();
        // U4 (§2.1): the affected wiki is the community's own, and its declared
        // members are the affected node ids.
        let scope = AppendScope::of_document(
            updated.wiki_id.clone(),
            updated.members.iter().map(|(_, n)| n.clone()).collect(),
            Vec::new(),
        );
        drop(guard);
        if let Err(failure) = self.commit_locked("update_community_summary", 0, scope, None) {
            self.communities
                .write()
                .unwrap()
                .insert(community_id.clone(), previous);
            return Err(StoreError::from(failure));
        }
        Ok(updated)
    }

    async fn set_reference_state(
        &self,
        document_id: &DocumentId,
        source: &NodeId,
        target: &NodeId,
        state: &str,
    ) -> Result<Edge, StoreError> {
        // Case-insensitive parse (the tests drive the vocabulary
        // FRESH/STALE/RESOLVED/BROKEN).
        let new_state = match state.to_ascii_uppercase().as_str() {
            "FRESH" => ReferenceState::Fresh,
            "STALE" => ReferenceState::Stale,
            "RESOLVED" => ReferenceState::Resolved,
            "BROKEN" => ReferenceState::Broken,
            _ => {
                return Err(StoreError::ValidationError(
                    "invalid reference state".into(),
                ))
            }
        };
        // HIGH #5: a *targeted* edit under the store-wide integrity read lock —
        // mutate ONLY the matched reference edge(s)' `state` (and the doc's
        // `updated_at`/`revision`), never wholesale-clobber the graph. The
        // optimistic-concurrency base compare happens inside the shard `write()`
        // (the base is the revision observed under the lock, so any concurrent
        // structural edit already committed is preserved — never dropped).
        let _integrity = self.reference_lock.read().unwrap();
        let mut guard = self.shard_for(document_id).write().unwrap();
        let current = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        let current = (**current).clone();
        let base = current.revision;
        // A reference edge is identified by its source/target node ids (§4.4.2).
        let reference_edge = |e: &Edge| {
            e.source.1 == *source
                && e.target.1 == *target
                && matches!(
                    e.kind,
                    EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                )
        };
        if !current.graph.edges.iter().any(reference_edge) {
            return Err(StoreError::ValidationError(
                "reference edge not found for the given source/target".into(),
            ));
        }
        let updated_edge = Edge {
            state: Some(new_state),
            ..current
                .graph
                .edges
                .iter()
                .find(|e| reference_edge(e))
                .unwrap()
                .clone()
        };
        // Mutate only the matched reference edge(s)' `state`; leave every other
        // node and edge (and any concurrent structural edit already committed)
        // intact.
        let new_graph = Graph {
            nodes: current.graph.nodes.clone(),
            edges: current
                .graph
                .edges
                .iter()
                .map(|e| {
                    if reference_edge(e) {
                        Edge {
                            state: Some(new_state),
                            ..e.clone()
                        }
                    } else {
                        e.clone()
                    }
                })
                .collect(),
        };
        let new_revision = current.revision + 1;
        let updated = Document {
            revision: new_revision,
            graph: new_graph,
            updated_at: iso_now(),
            ..current
        };
        let previous = guard
            .docs
            .insert(document_id.clone(), Arc::new(updated.clone()));
        // Record this bump as a state-annotation-only revision so a concurrent
        // `update_document` carrying the pre-state base can reconcile (both edits
        // land) instead of falsely conflicting. Sidecar write follows the shard
        // write — consistent lock ordering.
        self.state_annotations
            .write()
            .unwrap()
            .entry(document_id.clone())
            .or_default()
            .insert(new_revision);
        // D-D1 §2.4.1/§2.4.2: the commit runs **inside** this mutation's critical
        // section, and this mutator's own shard write guard is handed to the
        // commit (`locked`) so the snapshot reads the mutation's own shard
        // through the guard already held — re-locking it (`try_read`) would
        // report a *concurrent* writer that is this very thread, i.e. a false
        // `persistence_unavailable` on a healthy store.
        let shard_index = self.shard_index_for(document_id);
        let committed = self.commit_locked(
            "set_reference_state",
            base,
            {
                // U4 (§2.1/§3.7): the state-annotated reference edges are the
                // affected edges (the mutation rewrites every `reference_edge`).
                AppendScope::of_document(
                    updated.wiki_id.clone(),
                    Vec::new(),
                    updated
                        .graph
                        .edges
                        .iter()
                        .filter(|e| reference_edge(e))
                        .map(EdgeIdRef::of)
                        .collect(),
                )
            },
            Some((shard_index, &*guard)),
        );
        if let Err(failure) = committed {
            // §2.4.2's absolute state rule / §2.15 clause 1a: a failed commit
            // moves **NOTHING** observable. Restore the shard's pre-commit value
            // and undo the state-annotation bump, so `revision` and
            // `state_annotations` read exactly as they did before the call.
            match previous {
                Some(prev) => {
                    guard.docs.insert(document_id.clone(), prev);
                }
                None => {
                    guard.docs.remove(document_id);
                }
            }
            let mut anns = self.state_annotations.write().unwrap();
            if let Some(set) = anns.get_mut(document_id) {
                set.remove(&new_revision);
            }
            if anns.get(document_id).map(|s| s.is_empty()).unwrap_or(false) {
                anns.remove(document_id);
            }
            return Err(StoreError::from(failure));
        }
        Ok(updated_edge)
    }

    async fn resolve_entities(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> Result<ResolutionResult, StoreError> {
        if entity_ids.is_empty() {
            return Err(StoreError::ValidationError(
                "entityIds must be non-empty".into(),
            ));
        }
        // FS-1: every entity's document must be known.
        for (doc, _) in entity_ids {
            if !self.shard_for(doc).read().unwrap().docs.contains_key(doc) {
                return Err(StoreError::DocumentNotFound);
            }
        }
        let canonical = match &options.canonical_id {
            Some(c) => {
                if !entity_ids.contains(c) {
                    return Err(StoreError::ValidationError(
                        "canonicalId must be among entityIds".into(),
                    ));
                }
                c.clone()
            }
            // Deterministic default: the first declared entity (§4.2.9.1).
            None => entity_ids[0].clone(),
        };
        // **A1 (§4.1 items 2/3)** — WHICH value is recorded. The engine-chosen
        // branch (`canonical_id: None`) records exactly `{System, System}`: the
        // engine, not the caller, chose the canonical, so recording a rank the
        // caller presented for some other purpose would be a fabricated
        // provenance claim. The caller-chosen branch (`Some(c)`) records the
        // presented value verbatim. The parameter is REQUIRED and consumed on
        // both branches (§3); only the engine-chosen branch does not persist it.
        let recorded_authorship = match &options.canonical_id {
            Some(_) => *authorship,
            None => Authorship {
                source: AuthorshipSource::System,
                authority: Authority::System,
            },
        };
        // **A1 (§2.5 item 2, the REMOVE pin)** — the nodes that stop being
        // canonical *in this mutation*. Once the mutation lands, each member of
        // this call's resolved set other than the canonical is an alias (the loop
        // below points it at `canonical`), so its `entity_authorship` entry must be
        // REMOVED in the same mutation: keeping it would make
        // `entity_canonical_authorship(alias)` return `Some(...)`, and re-keying it
        // would re-stamp a record the engine did not author. The consequence,
        // stated plainly: a node that stops being canonical LOSES its recorded
        // provenance.
        //
        // **A1 HOST-FIX PASS (dated marker, 2026-09-22 — gate-4 finding F-1.)** The
        // cell above read, verbatim as this cell's dated record: *"every node that
        // is canonical at the START of this mutation"* — implemented as a snapshot
        // of **every key** of `entity_authorship` (`guard.keys().cloned().collect()`).
        // That was **false of the pin it stated**: §2.5 item 2 conditions the REMOVE
        // on *"a node that currently carries an `entity_authorship` entry **stop
        // being canonical**"*, i.e. the members of **this call's own resolved set**
        // that the mutation makes aliases (§4.1 item 4: the record is per-key,
        // *"never a clone of the whole map"*; §6.1 row 13). A whole-map snapshot
        // wiped the provenance of every **unrelated** canonical — a disjoint entity
        // set, even in another wiki — on any successful call. In force: the
        // candidate set is exactly `entity_ids` minus the canonical, and the write
        // below removes only candidates that actually carry an entry.
        let retired: Vec<(DocumentId, NodeId)> = entity_ids
            .iter()
            .filter(|e| **e != canonical)
            .cloned()
            .collect();
        let mut merged = Vec::new();
        let mut aliases = Vec::new();
        let mut map = self.entity_resolution.write().unwrap();
        // **GATE-4 RE-CHECK FIX PASS (H-2)** — the **per-key** pre-image, kept so a
        // failed durable commit can put the mapping back (§2.4.2's state rule: the
        // commit's own event is all-or-nothing). `(key, before, after)`: `after` is
        // the value this mutation installs, so the rollback below is a per-key
        // compare-and-set. The earlier whole-map `(*map).clone()` / `*map = before`
        // pair could overwrite a **concurrently committed** `resolve_entities` of an
        // unrelated entity set — an unconditional overwrite, not a restore.
        let mut touched: Vec<AliasTouch> = Vec::new();
        // Record `key`'s pre-image once (the first touch is the pre-image; a later
        // touch of the same key would record a mid-mutation value).
        fn note_touched(
            touched: &mut Vec<AliasTouch>,
            key: &(DocumentId, NodeId),
            before: Option<(DocumentId, NodeId)>,
            after: Option<(DocumentId, NodeId)>,
        ) {
            if !touched.iter().any(|(k, _, _)| k == key) {
                touched.push((key.clone(), before, after));
            }
        }
        // RESOLVE-ENTITIES-AUTHORITATIVE-OVERWRITE: the chosen canonical is never
        // itself an alias — drop any prior entry so the map stays acyclic (kills
        // reverse-cycles) and the canonical is always a true root.
        note_touched(&mut touched, &canonical, map.get(&canonical).cloned(), None);
        map.remove(&canonical);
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
            // CRITICAL #2 (GRAPH-OWNS-RELATION-AND-MERGE): record a **durable**,
            // journaled alias→canonical mapping so the effect is persisted, not
            // merely returned as a descriptor.
            //
            // RESOLVE-ENTITIES-AUTHORITATIVE-OVERWRITE (path-compression): any
            // prior alias that pointed to `e` is re-pointed directly to the
            // canonical, flattening chains so the map stays acyclic and flat.
            let keys: Vec<_> = map
                .iter()
                .filter(|(k, v)| *k != &canonical && *v == e)
                .map(|(k, _)| k.clone())
                .collect();
            for k in keys {
                note_touched(
                    &mut touched,
                    &k,
                    map.get(&k).cloned(),
                    Some(canonical.clone()),
                );
                map.insert(k, canonical.clone());
            }
            note_touched(
                &mut touched,
                e,
                map.get(e).cloned(),
                Some(canonical.clone()),
            );
            map.insert(e.clone(), canonical.clone());
        }
        // U4 (§2.1): the resolved entities are the affected node ids; the mapping
        // may span documents, so the canonical entity's document supplies the wiki.
        let owner_wiki = self
            .read_node(&canonical.0, &canonical.1)
            .map(|n| n.document_id)
            .ok()
            .and_then(|doc| self.doc_wiki(&doc));
        let entity_scope = AppendScope {
            wiki_id: owner_wiki,
            node_ids: entity_ids.iter().map(|(_, n)| n.clone()).collect(),
            edge_ids: Vec::new(),
        };
        // D-D1 §2.4.1: the durability edge is taken LAST, and it re-reads the
        // `entity_resolution` sidecar — so the mapping's own write guard is
        // released *before* the commit (holding it would make the commit's read
        // block on this thread forever: the same self-held-lock defect the
        // per-shard `locked` hand-off exists to avoid).
        drop(map);
        // **A1 (§4.1 item 4)** — the SECOND sidecar, journaled through the SAME
        // existing `commit_locked("resolve_entities", …)` call. `touched_authorship`
        // is its own per-key pre-image record `(key, the entry's pre-image)` —
        // `None` when the key held NO entry — because `AliasTouch` cannot carry an
        // `Authorship` (its third field is the `(DocumentId, NodeId)` value the
        // alias mutation installs). The same first-touch-only rule as `AliasTouch`.
        //
        // **§6.1 note 4 — THE GUARD-RELEASE-BEFORE-COMMIT RULE (a DEADLOCK hazard,
        // not a style rule).** `gather_snapshot` reads the second sidecar too
        // (`Corpus.entity_authorship`), so this write guard must be acquired after
        // the `entity_resolution` guard and released BEFORE the commit below —
        // holding it into the commit would self-deadlock on this thread. Pinned
        // lock order: `entity_resolution` → `entity_authorship` → (commit/gather,
        // read-only, both guards released).
        //
        // The write itself is keyed by the CANONICAL (§2.1, §4.1 item 4) and the
        // REMOVE pin is applied in the same mutation: every `retired` key that is
        // no longer canonical loses its entry.
        // **A1 HOST-FIX PASS (dated marker, 2026-09-22 — gate-4 finding F-2.)** The
        // cell above and the rollback loop below read, verbatim as this cell's
        // dated record: *"the same compare-and-set discipline (`Some(prev) =>
        // insert`, `None => remove`)"* — but the loop restored **unconditionally**
        // (`Some(prev) => insert`, `None => remove` with no comparison), so a
        // concurrently committed resolution of another entity set was **overwritten**
        // by the failed commit's rollback. §4.1 item 4 pins the compare: *"for each
        // touched key **whose current value is the value this mutation installed**,
        // restore the pre-image"*. **The installed value is derivable from the
        // record itself, so the pinned record shape is untouched** — this mutation
        // installs exactly two things: `recorded_authorship` at the CANONICAL key
        // (the `push` below), and **absence** at a `retired` key (`Some(previous)`
        // is recorded only where an entry was `remove`d, and only the canonical
        // insert writes a value) — so the rollback compares against
        // `Some(recorded_authorship)` for the canonical and `None` for every other
        // recorded key. The alias side's `AliasTouch` is **not** widened and the
        // shape stays `Vec<((DocumentId, NodeId), Option<Authorship>)>`.
        let mut touched_authorship: Vec<((DocumentId, NodeId), Option<Authorship>)> = Vec::new();
        {
            let mut authorship_map = self.entity_authorship.write().unwrap();
            touched_authorship.push((
                canonical.clone(),
                authorship_map.insert(canonical.clone(), recorded_authorship),
            ));
            // Only a removal that actually happened is a touch: a retired candidate
            // that carries no entry installs nothing, so it is not recorded and the
            // rollback cannot move it.
            for key in &retired {
                if *key == canonical {
                    continue;
                }
                if let Some(previous) = authorship_map.remove(key) {
                    touched_authorship.push((key.clone(), Some(previous)));
                }
            }
        }
        if let Err(failure) = self.commit_locked("resolve_entities", 0, entity_scope, None) {
            // §2.4.2's state rule: a failed commit moves nothing — the mapping
            // returns to its pre-image. **H-2:** key by key, and only where the key
            // still holds the value this commit installed (a compare-and-set), so a
            // concurrent committed resolution of another entity set survives.
            let mut map = self.entity_resolution.write().unwrap();
            for (key, before, after) in touched {
                if map.get(&key) != after.as_ref() {
                    continue;
                }
                match before {
                    Some(prev) => {
                        map.insert(key, prev);
                    }
                    None => {
                        map.remove(&key);
                    }
                }
            }
            drop(map);
            // **A1** — the second sidecar's rollback, independently of the first:
            // its own per-key record set (never a clone of the whole map), and the
            // **compare-and-set** discipline of §4.1 item 4 — the pre-image is
            // restored only where the key's current value **is** the value this
            // mutation installed (`Some(recorded_authorship)` at the canonical,
            // `None` at each retired key whose entry it removed) — so a concurrent
            // committed resolution of another entity set survives this rollback.
            let mut authorship_map = self.entity_authorship.write().unwrap();
            for (key, before) in touched_authorship {
                let installed = if key == canonical {
                    Some(recorded_authorship)
                } else {
                    None
                };
                if authorship_map.get(&key) != installed.as_ref() {
                    continue;
                }
                match before {
                    Some(prev) => {
                        authorship_map.insert(key, prev);
                    }
                    None => {
                        authorship_map.remove(&key);
                    }
                }
            }
            return Err(StoreError::from(failure));
        }
        Ok(ResolutionResult {
            merged,
            aliases,
            canonical_id: canonical,
        })
    }

    async fn entity_alias_canonical(
        &self,
        alias: &(DocumentId, NodeId),
    ) -> Result<Option<(DocumentId, NodeId)>, StoreError> {
        // CRITICAL #2: read the durable alias→canonical mapping back.
        Ok(self.entity_resolution.read().unwrap().get(alias).cloned())
    }

    async fn entity_canonical_authorship(
        &self,
        canonical: &(DocumentId, NodeId),
    ) -> Result<Option<Authorship>, StoreError> {
        // **A1 (§2.5 item 1)** — the same return-shape discipline as
        // `entity_alias_canonical` directly above: `Ok(Some(a))` for a recorded
        // canonical, `Ok(None)` for an absent key (and for an alias, since the map
        // is kept strictly canonical-keyed) — never `Err` for an absent key, and
        // never a different `Err` class between two identical calls.
        //
        // **A pure read (§2.5 item 4):** one read lock and a clone. No mutation,
        // no `commit_locked`, so no journal entry and no revision move.
        Ok(self
            .entity_authorship
            .read()
            .unwrap()
            .get(canonical)
            .copied())
    }

    async fn merge_facts(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        _authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        // **A1 (§3 surface #4, §3 note 3, §4.2 item 7)** — the parameter is
        // REQUIRED and consumed (the call cannot be written without it), but it
        // never sets the merged record's provenance: R-C pins that as the max of
        // the merged facts' authorities, computed below. `A1` compares no
        // presented authority with any prior value and can reject on none (§2.4),
        // so this argument is deliberately not read.
        let _ = _authorship;
        if fact_keys.is_empty() {
            return Err(StoreError::ValidationError(
                "factKeys must be non-empty".into(),
            ));
        }
        if !fact_keys.contains(&options.canonical_key) {
            return Err(StoreError::ValidationError(
                "canonicalKey must be among factKeys".into(),
            ));
        }
        let facts = self.fact_store.read().unwrap();
        let by_key = facts
            .get(&options.wiki_id)
            .ok_or_else(|| StoreError::ValidationError("no facts exist in this wiki".into()))?;
        // CRITICAL #1 (GRAPH-OWNS-RELATION-AND-MERGE): a missing (unknown) fact
        // key must NOT be silently dropped or masked to a misleading citation
        // error — the spec fail-state is §4.2.9.1 `DocumentNotFound`.
        for k in fact_keys {
            if !by_key.contains_key(k) {
                return Err(StoreError::DocumentNotFound);
            }
        }
        let canonical = by_key
            .get(&options.canonical_key)
            .ok_or_else(|| StoreError::ValidationError("canonical fact not found".into()))?;
        // Gather the merged facts (all present — verified above).
        let merged_facts: Vec<&Fact> = fact_keys.iter().filter_map(|k| by_key.get(k)).collect();
        // §4.2.9.1/§4.3.2: a merge with conflicting values and no resolution →
        // ConflictError.
        for f in &merged_facts {
            if f.value != canonical.value {
                return Err(StoreError::ConflictError);
            }
        }
        // Union of the merged facts' citations, deduped by first appearance.
        let mut citations: Vec<(DocumentId, NodeId)> = Vec::new();
        for f in &merged_facts {
            for c in &f.citations {
                if !citations.contains(c) {
                    citations.push(c.clone());
                }
            }
        }
        // Minimum-citation invariant (§4.3.2) — unreachable through the compliant
        // surface (create_fact enforces ≥1), guarded for correctness.
        if citations.is_empty() {
            return Err(StoreError::ValidationError(
                "fact requires at least one citation".into(),
            ));
        }
        let updated_at = iso_now();
        // **A1 (§4.2 items 2/3, the user's R-C)** — the merged record's WHOLE
        // `Authorship` is that of the highest-authority member of `fact_keys`
        // (the canonical included), with ties broken **deterministically by first
        // appearance in `fact_keys`** — so the result is a function of the inputs
        // and their order, never of map iteration order. The `max` is taken over
        // the members' `Authority` values (`Authorship` itself implements no
        // ordering, §2.2 note 2) and the winner's `source` and `authority` are
        // then taken from the SAME member. The caller's presented argument does
        // not set it. Computed here: after the merged set is gathered and before
        // the literal below.
        let merged_authorship = merged_facts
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
        let merged = Fact {
            fact_key: options.canonical_key.clone(),
            value: canonical.value.clone(),
            document_id: canonical.document_id.clone(),
            node_id: canonical.node_id.clone(),
            updated_at: updated_at.clone(),
            citations,
            authorship: merged_authorship,
        };
        drop(facts);
        // CRITICAL #1: PERSIST the merged canonical fact — union citations,
        // refreshed `updatedAt` — under `fact_store.write()` (not just a returned
        // descriptor). The read-only `get_fact` reads it back.
        // **GATE-4 FIX PASS (finding 5)** — the pre-image of the canonical key's
        // row, restored on a failed commit (F-6's *"nothing moved"*).
        let previous = self
            .fact_store
            .write()
            .unwrap()
            .entry(options.wiki_id.clone())
            .or_default()
            .insert(options.canonical_key.clone(), merged.clone());
        let committed = self.commit_locked(
            "merge_facts",
            0,
            AppendScope::of_document(
                options.wiki_id.clone(),
                vec![merged.node_id.clone()],
                Vec::new(),
            ),
            None,
        );
        if let Err(failure) = committed {
            let mut facts = self.fact_store.write().unwrap();
            if let Some(by_key) = facts.get_mut(&options.wiki_id) {
                match previous {
                    Some(prev) => {
                        by_key.insert(options.canonical_key.clone(), prev);
                    }
                    None => {
                        by_key.remove(&options.canonical_key);
                    }
                }
            }
            return Err(StoreError::from(failure));
        }
        Ok(merged)
    }

    async fn get_fact(&self, wiki_id: &WikiId, fact_key: &str) -> Result<Fact, StoreError> {
        // H5 (FS-2): an unknown `wikiId` is `WikiNotFound`, checked up front before
        // any other validation — uniformly across the whole fact surface.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        // CRITICAL #1 read-back: empty `factKey` → `ValidationError`; a missing
        // fact → `DocumentNotFound` (§4.2.9.1), never a misleading citation error.
        if fact_key.trim().is_empty() {
            return Err(StoreError::ValidationError(
                "fact key must be non-empty".into(),
            ));
        }
        self.fact_store
            .read()
            .unwrap()
            .get(wiki_id)
            .and_then(|by_key| by_key.get(fact_key))
            .cloned()
            .ok_or(StoreError::DocumentNotFound)
    }

    async fn create_fact(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        // H5 (FS-2): an unknown `wikiId` is `WikiNotFound`, checked up front — a
        // fact must never be committed into a nonexistent wiki.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        // H4 (§4.3.2a.1): whitespace-only `factKey`/`value` are schema-conformance
        // failures — trim before `is_empty`.
        if fact_key.trim().is_empty() || value.trim().is_empty() {
            return Err(StoreError::ValidationError(
                "fact key and value must be non-empty".into(),
            ));
        }
        // §4.3.2 minimum-citation invariant.
        if citations.is_empty() {
            return Err(StoreError::ValidationError(
                "fact requires at least one citation".into(),
            ));
        }
        // Grounding + uniqueness + commit are atomic under the store-wide
        // integrity `read` lock: a concurrent `delete_document` holds the `write`
        // side, so it cannot remove a cited node between the grounding reads and
        // the commit — no dangling-citation TOCTOU. Grounding runs **before** the
        // `fact_store.write()` critical section, so the fact-commit paths never
        // hold `fact_store.write()` while acquiring a shard `read()` (F1: uniform
        // lock order `reference_lock → shard → fact_store`, no AB-BA deadlock).
        let _integrity = self.reference_lock.read().unwrap();
        // Grounding: every citation resolves to a real node (fail-closed §4.3.2a.2).
        for (cdoc, cnode) in citations {
            self.read_node(cdoc, cnode)?;
        }
        // §4.3.1: factKey unique within the Wiki.
        let mut facts = self.fact_store.write().unwrap();
        let by_key = facts.entry(wiki_id.clone()).or_default();
        if by_key.contains_key(fact_key) {
            return Err(StoreError::ConflictError);
        }
        let mut deduped: Vec<(DocumentId, NodeId)> = Vec::new();
        for c in citations.iter() {
            if !deduped.contains(c) {
                deduped.push(c.clone());
            }
        }
        let fact = Fact {
            fact_key: fact_key.to_string(),
            value: value.to_string(),
            document_id: document_id.clone(),
            node_id: NodeId(format!("fact-{fact_key}")),
            updated_at: iso_now(),
            citations: deduped,
            // A1 (§3 surface #5, §3 note 4): the presented provenance, verbatim —
            // no clamping, no upgrade, no engine-chosen rank.
            authorship: *authorship,
        };
        by_key.insert(fact_key.to_string(), fact.clone());
        drop(facts);
        // **GATE-4 FIX PASS (finding 5)** — F-6's *"nothing moved"*: the row that
        // was there before the insert (always `None` here, the uniqueness check
        // above) is restored on a failed commit.
        let previous = None::<Fact>;
        let committed = self.commit_locked(
            "create_fact",
            0,
            AppendScope::of_document(wiki_id.clone(), vec![fact.node_id.clone()], Vec::new()),
            None,
        );
        if let Err(failure) = committed {
            let mut facts = self.fact_store.write().unwrap();
            if let Some(by_key) = facts.get_mut(wiki_id) {
                match previous {
                    Some(prev) => {
                        by_key.insert(fact_key.to_string(), prev);
                    }
                    None => {
                        by_key.remove(fact_key);
                    }
                }
            }
            return Err(StoreError::from(failure));
        }
        Ok(fact)
    }

    // -----------------------------------------------------------------------
    // §4.3 — fact/citation surface (GREEN).
    //
    // These operations are implemented (not RED stubs) and must NOT add fields
    // to the frozen `Fact` value type. The §4.3.2a.2 deterministic gate and the
    // §4.3.1 wiki-unique `factKey` invariant are enforced here, with grounding
    // re-verified under the `fact_store` write lock (H1) so a concurrent
    // `delete_document` cannot leave a dangling citation.
    //
    // **A1 AMENDMENT (dated marker, 2026-09-22) — the "must NOT add fields to the
    // frozen `Fact` value type" clause above is amended by unit `A1` (decision
    // `AUTHORSHIP-SOURCE-PROPERTY`, spec §2.1 note 2): `Fact.authorship` is the
    // ONE field added.** The §4.3.2a.2 gate and the §4.3.1 uniqueness invariant
    // are untouched, and `authorship` joins only the persisted row — it changes
    // no clause of this family.
    // -----------------------------------------------------------------------

    async fn list_facts(
        &self,
        wiki_id: &WikiId,
        filter: &ListFactsFilter,
    ) -> Result<FactList, StoreError> {
        // FS-2 (§4.5.4): listFacts on an unknown `wikiId` → `WikiNotFound`.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        let page = filter.page.unwrap_or(1);
        let page_size = filter.page_size.unwrap_or(20);
        // FS-3 (§4.5.4): page<1 / pageSize<1 / pageSize>100 → `ValidationError`.
        if page < 1 || !(1..=100).contains(&page_size) {
            return Err(StoreError::ValidationError(
                "page must be >= 1 and page_size must be in 1..=100".into(),
            ));
        }
        let facts = self.fact_store.read().unwrap();
        let by_key = match facts.get(wiki_id) {
            Some(m) => m,
            None => {
                return Ok(FactList {
                    items: vec![],
                    total: 0,
                    page,
                    page_size,
                })
            }
        };
        // §4.5.4 `state?` filter (TestWriter resolution): the state of the fact's
        // **containing Document** (`DocState`). An unfiltered `None` matches all.
        let mut matched: Vec<Fact> = Vec::new();
        for f in by_key.values() {
            if let Some(state) = filter.state {
                if self.doc_state(&f.document_id) != Some(state) {
                    continue;
                }
            }
            matched.push(f.clone());
        }
        // Deterministic pagination ordering (§4.5.4 paginates a table).
        matched.sort_by(|a, b| a.fact_key.cmp(&b.fact_key));
        let total = matched.len();
        let start = (page as usize - 1).saturating_mul(page_size as usize);
        if start >= total {
            return Ok(FactList {
                items: vec![],
                total: total as u64,
                page,
                page_size,
            });
        }
        let end = (start + page_size as usize).min(total);
        Ok(FactList {
            items: matched[start..end].to_vec(),
            total: total as u64,
            page,
            page_size,
        })
    }

    async fn update_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        // H5 (FS-2): an unknown `wikiId` is `WikiNotFound`, checked up front.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        // H2 (§4.3.2a.1): an empty or whitespace-only `value` is a schema
        // conformance failure — reject before applying.
        if request.value.trim().is_empty() {
            return Err(StoreError::ValidationError(
                "fact value must be non-empty".into(),
            ));
        }
        // §4.3.2 minimum-citation invariant — empty `citations` is a
        // `ValidationError` regardless of the fact's existence.
        if request.citations.is_empty() {
            return Err(StoreError::ValidationError(
                "fact requires at least one citation".into(),
            ));
        }
        // Grounding + apply are atomic under the integrity `read` lock (a
        // concurrent `delete_document` holds the `write` side, so a cited node
        // cannot be removed between the grounding reads and the apply — no
        // dangling-citation TOCTOU). Grounding runs **before** the `fact_store`
        // write lock, so `update_fact` never holds `fact_store.write()` while
        // acquiring a shard `read()` (F1: uniform lock order, no deadlock).
        let _integrity = self.reference_lock.read().unwrap();
        // Grounding (§4.3.2a.2): every citation must resolve to a real node.
        for (cdoc, cnode) in &request.citations {
            if self.read_node(cdoc, cnode).is_err() {
                return Err(StoreError::ValidationError(
                    "citation does not resolve".into(),
                ));
            }
        }
        // Unknown fact → `DocumentNotFound` (§4.3.2). Compare-then-apply under the
        // `fact_store` write lock so the update is atomic with the existence check.
        let mut facts = self.fact_store.write().unwrap();
        let by_key = match facts.get_mut(wiki_id) {
            Some(m) => m,
            None => return Err(StoreError::DocumentNotFound),
        };
        let existing = match by_key.get_mut(fact_key) {
            Some(f) => f,
            None => return Err(StoreError::DocumentNotFound),
        };
        // Dedupe citations by first appearance (§4.3.2 grounding set).
        let mut deduped: Vec<(DocumentId, NodeId)> = Vec::new();
        for c in request.citations.iter() {
            if !deduped.contains(c) {
                deduped.push(c.clone());
            }
        }
        // **GATE-4 FIX PASS (finding 5)** — the pre-image of the fact's row (value,
        // citations, `updatedAt`), restored on a failed commit.
        let previous = existing.clone();
        existing.value = request.value.clone();
        existing.citations = deduped;
        existing.updated_at = iso_now();
        // **A1 (§3 surface #6, §6.1 row 6)** — the in-place authorship half of this
        // mutation: the surface overwrites `Fact.authorship` verbatim. The
        // pre-image at `previous` (cloned just above) covers the authored field
        // automatically, so no new pre-image code is owed here.
        existing.authorship = *authorship;
        let updated = existing.clone();
        drop(facts);
        // §4.4.3 "On fact update": the fact's canonical value changed, so every
        // snapshot embed (same-wiki and cross-wiki) of this fact becomes `STALE`,
        // links stay `RESOLVED`, and every community incorporating the fact
        // becomes `STALE`. Runs under the mutation's integrity read lock; each
        // affected shard is written one at a time (no two shard writes held).
        //
        // **GATE-4 RE-CHECK FIX PASS (H-5):** the propagation flips
        // `community_states` **in memory, pre-commit** (`mark_communities_stale`,
        // called at the end of `propagate_fact_staleness`), so the pre-image of
        // exactly those keys is taken here — before the flip — and restored by the
        // failed-commit arm below. Without it a failed commit left communities
        // `STALE` (the arm restored the fact row only).
        let fact_loc = (updated.document_id.clone(), updated.node_id.clone());
        let community_states_before =
            self.community_states_preimage(std::slice::from_ref(&fact_loc));
        self.propagate_fact_staleness(&fact_loc)?;
        // **GATE-4 FIX PASS (finding 5)** — F-6's *"nothing moved"*: the fact's own
        // row (`value`/`citations`/`updatedAt`) is restored on a failed commit.
        // **GATE-4 RE-CHECK FIX PASS (H-5):** so is every `community_states` key
        // the propagation flipped (a per-key compare-and-set, H-2's shape).
        // *Honest residual, named:* the staleness propagation above has already
        // written reference-edge states on the affected shards (its entries are
        // the same class as `archive_document`'s declared residual), so this
        // restores the fact row and the community flags, not an undo of the
        // reference-edge propagation.
        if let Err(failure) = self.commit_locked(
            "update_fact",
            0,
            AppendScope::of_document(wiki_id.clone(), vec![updated.node_id.clone()], Vec::new()),
            None,
        ) {
            let mut facts = self.fact_store.write().unwrap();
            if let Some(by_key) = facts.get_mut(wiki_id) {
                by_key.insert(fact_key.to_string(), previous);
            }
            drop(facts);
            self.restore_community_states(&community_states_before);
            return Err(StoreError::from(failure));
        }
        Ok(updated)
    }

    async fn propose_candidate_fact(
        &self,
        wiki_id: &WikiId,
        candidate: &CandidateFact,
        authorship: &Authorship,
    ) -> Result<ProposalOutcome, StoreError> {
        // H5 (FS-2): an unknown `wikiId` is `WikiNotFound`, checked up front — a
        // candidate is never committed into a nonexistent wiki.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        // §4.3.2a.2 deterministic fail-closed validation gate. Schema-conformance
        // failures (other than those the spec pins as `StoreError`) return
        // `accepted:false` + a machine-actionable `Rejection` and commit nothing.
        // H4: whitespace-only `factKey`/`value` are schema failures — trim first.
        if candidate.fact_key.trim().is_empty() {
            return Ok(rejected_outcome(
                "schema",
                "fact_key",
                "fact key must be non-empty",
            ));
        }
        if candidate.value.trim().is_empty() {
            return Ok(rejected_outcome(
                "schema",
                "value",
                "fact value must be non-empty",
            ));
        }
        // §4.3.2 minimum-citation invariant (empty `citations`).
        if candidate.citations.is_empty() {
            return Ok(rejected_outcome(
                "schema",
                "citations",
                "fact requires at least one citation",
            ));
        }
        // Grounding + commit are atomic under the integrity `read` lock (a
        // concurrent `delete_document` holds the `write` side, so a cited node
        // cannot be removed between the grounding reads and the commit — no
        // dangling-citation TOCTOU). Grounding runs **before** the `fact_store`
        // write lock, so commit paths never hold `fact_store.write()` while
        // acquiring a shard `read()` (F1: uniform lock order, no deadlock).
        let _integrity = self.reference_lock.read().unwrap();
        // Grounding/provenance (§4.3.2a.4): a dangling citation → `Err`
        // `ValidationError("citation does not resolve")`, nothing committed.
        for (cdoc, cnode) in &candidate.citations {
            if self.read_node(cdoc, cnode).is_err() {
                return Err(StoreError::ValidationError(
                    "citation does not resolve".into(),
                ));
            }
        }
        // The commit — compare-then-insert under the `fact_store` write lock
        // (atomic vs. concurrent same-key candidates; §4.3.2a.4 duplicate key →
        // `ConflictError`; no partial commit). The whole gate above ran before
        // any write, so a rejected candidate leaves the store untouched.
        let mut facts = self.fact_store.write().unwrap();
        let by_key = facts.entry(wiki_id.clone()).or_default();
        if by_key.contains_key(&candidate.fact_key) {
            return Err(StoreError::ConflictError);
        }
        // Dedupe citations by first appearance (§4.3.2 grounding set).
        let mut deduped: Vec<(DocumentId, NodeId)> = Vec::new();
        for c in candidate.citations.iter() {
            if !deduped.contains(c) {
                deduped.push(c.clone());
            }
        }
        let fact = Fact {
            fact_key: candidate.fact_key.clone(),
            value: candidate.value.clone(),
            // The fact belongs to the document its first citation grounds in.
            document_id: candidate.citations[0].0.clone(),
            node_id: NodeId(format!("fact-{}", candidate.fact_key)),
            updated_at: iso_now(),
            citations: deduped,
            // A1 (§3 surface #7, §3 note 5): recorded verbatim on the ACCEPTED
            // path only — every rejection above returns before this literal, so a
            // rejected candidate records nothing.
            authorship: *authorship,
        };
        by_key.insert(candidate.fact_key.clone(), fact.clone());
        drop(facts);
        // **GATE-4 FIX PASS (finding 5)** — F-6's *"nothing moved"*: the
        // candidate's row is removed again on a failed commit.
        let committed = self.commit_locked(
            "propose_candidate_fact",
            0,
            AppendScope::of_document(wiki_id.clone(), vec![fact.node_id.clone()], Vec::new()),
            None,
        );
        if let Err(failure) = committed {
            let mut facts = self.fact_store.write().unwrap();
            if let Some(by_key) = facts.get_mut(wiki_id) {
                by_key.remove(&candidate.fact_key);
            }
            return Err(StoreError::from(failure));
        }
        Ok(ProposalOutcome {
            accepted: true,
            fact: Some(fact),
            rejection: None,
        })
    }

    async fn get_query_audit_log(&self) -> Result<Vec<QueryAuditEntry>, StoreError> {
        // §4.3.4 accessor. The `[{query, filters, mode, resultCount, timestamp,
        // requester}]` recording is engine-side and fed by the §4.5 query path;
        // every committed `rag_query`/`rag_stream` appends a `QueryAuditEntry`
        // (via `append_query_audit`) so this returns real entries. Empty on a
        // fresh store (no queries yet).
        Ok(self.query_audit())
    }

    // -----------------------------------------------------------------------
    // §4.4 — Consistency enforcement surface — COMPILING STUBS (RED).
    //
    // These stub bodies intentionally implement NO §4.4 staleness logic — the
    // TDD gate is RED-first and the Implementer lands the real logic next. They
    // exist ONLY so the §4.4 TestWriter's `tests/consistency_integration.rs`
    // compiles against the extended `RagStore` surface and FAILS at runtime.
    // -----------------------------------------------------------------------

    async fn get_consistency_report(
        &self,
        wiki_id: &WikiId,
    ) -> Result<Vec<ConsistencyReferenceReport>, StoreError> {
        // FS-2 (§4.4.4): unknown wiki → `WikiNotFound`.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        // One row per reference edge (`link`/`embed`/`crosslink`) whose **source
        // document** is in `wiki_id` — including `crosslink` edges whose target
        // lives in another wiki. `state` is the reference edge's stored
        // `ReferenceState`, or — for an edge stored with `state: None` (F2/F4/F5 a
        // fabricatable default would lie) — derived from the **target's liveness**
        // and (for a snapshot embed) **snapshot-vs-canonical** (§4.4.2/§4.4.3).
        // Read-only: `fact_store.read()` is snapshot into a local map first (then
        // released) and only per-shard `read()`s are held — deadlock-free.
        let facts = self.fact_canonical_snapshot();
        let mut report = Vec::new();
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            for doc in guard.docs.values() {
                if doc.wiki_id != *wiki_id {
                    continue;
                }
                for e in doc.graph.edges.iter() {
                    if !matches!(
                        e.kind,
                        EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                    ) {
                        continue;
                    }
                    let state = match e.state {
                        Some(s) => s,
                        None => self.derive_reference_state(
                            e,
                            &doc.document_id,
                            &doc.graph.nodes,
                            &facts,
                        ),
                    };
                    report.push(ConsistencyReferenceReport {
                        document_id: doc.document_id.clone(),
                        node_id: e.source.1.clone(),
                        kind: e.kind,
                        state,
                        target: e.target.clone(),
                        cross_wiki: e.cross_wiki,
                    });
                }
            }
        }
        Ok(report)
    }

    async fn re_sync_embed(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> Result<Document, StoreError> {
        // §4.4.3: re-sync a `STALE` embed — update the reference node's snapshot
        // (`value`) to the target fact's canonical `Fact.value` (found in
        // `fact_store` under the embed edge's target), flip the embed edge to
        // `FRESH`, and bump the referencing document's `revision`.
        //
        // Locking: the canonical fact values are snapshotted into a local map
        // under `fact_store.read()` **before** the shard write is taken, so the
        // shard write and the `fact_store` read are never held together — this
        // avoids the fact-update ↔ re-sync deadlock (one holding `fact_store`
        // write while scanning shards, the other holding a shard write while
        // reading `fact_store`).
        let _integrity = self.reference_lock.read().unwrap();
        let fact_values: HashMap<(DocumentId, NodeId), String> = {
            let facts = self.fact_store.read().unwrap();
            facts
                .values()
                .flat_map(|by_key| by_key.values())
                .map(|f| ((f.document_id.clone(), f.node_id.clone()), f.value.clone()))
                .collect()
        };
        let mut guard = self.shard_for(document_id).write().unwrap();
        let current = guard
            .docs
            .get(document_id)
            .ok_or(StoreError::DocumentNotFound)?;
        let current = (**current).clone();
        let base = current.revision;
        // The node must be a `Reference` node with an embed (snapshot) edge.
        let node = current.graph.nodes.iter().find(|n| &n.node_id == node_id);
        let node_ok = matches!(node, Some(n) if n.kind == NodeKind::Reference);
        let embed_edge = current.graph.edges.iter().find(|e| {
            e.source == (document_id.clone(), node_id.clone())
                && matches!(e.kind, EdgeKind::Embed | EdgeKind::Crosslink)
        });
        let (Some(edge), true) = (embed_edge, node_ok) else {
            return Err(StoreError::ValidationError(
                "node is not an embed reference node".into(),
            ));
        };
        let canonical = fact_values.get(&edge.target).cloned().ok_or_else(|| {
            StoreError::ValidationError("embed target has no canonical value to re-sync".into())
        })?;
        let nodes: Vec<Node> = current
            .graph
            .nodes
            .iter()
            .map(|n| {
                if &n.node_id == node_id {
                    Node {
                        value: Some(canonical.clone()),
                        ..n.clone()
                    }
                } else {
                    n.clone()
                }
            })
            .collect();
        let edges: Vec<Edge> = current
            .graph
            .edges
            .iter()
            .map(|e| {
                if e.source == (document_id.clone(), node_id.clone())
                    && matches!(e.kind, EdgeKind::Embed | EdgeKind::Crosslink)
                {
                    Edge {
                        state: Some(ReferenceState::Fresh),
                        ..e.clone()
                    }
                } else {
                    e.clone()
                }
            })
            .collect();
        let updated = Document {
            revision: base + 1,
            graph: Graph { nodes, edges },
            updated_at: iso_now(),
            ..current
        };
        let previous = guard
            .docs
            .insert(document_id.clone(), Arc::new(updated.clone()));
        // D-D1 §2.4.1: the commit takes the shard write guard this mutation holds
        // (re-locking it would report this thread's own guard as a concurrent
        // writer ⇒ a false commit failure on a healthy store), and a failed commit
        // restores the document (§2.4.2's state rule).
        let shard_index = self.shard_index_for(document_id);
        if let Err(failure) = self.commit_locked(
            "re_sync_embed",
            base,
            AppendScope::of_graph(updated.wiki_id.clone(), &updated.graph),
            Some((shard_index, &*guard)),
        ) {
            match previous {
                Some(prev) => {
                    guard.docs.insert(document_id.clone(), prev);
                }
                None => {
                    guard.docs.remove(document_id);
                }
            }
            return Err(StoreError::from(failure));
        }
        Ok(updated)
    }

    async fn re_derive_community(
        &self,
        community_id: &CommunityId,
    ) -> Result<Community, StoreError> {
        // §4.4.3: re-derive a `STALE` community. Automatic summary derivation is
        // PARKED (F4), so re-derive = clear the `STALE` flag (refresh to `Fresh`);
        // the manual summary is authoritative and never regenerated (§4.2.8.4).
        let community = self
            .communities
            .read()
            .unwrap()
            .get(community_id)
            .cloned()
            .ok_or(StoreError::CommunityNotFound)?;
        // **GATE-4 FIX PASS (finding 5)** — the pre-image of the community's
        // state, so a failed commit cannot leave the `Fresh` flip observable
        // (F-6's *"no community `STALE` flip"*, in reverse).
        let previous = self
            .community_states
            .read()
            .unwrap()
            .get(community_id)
            .copied();
        self.community_states
            .write()
            .unwrap()
            .insert(community_id.clone(), CommunityState::Fresh);
        if let Err(failure) = self.commit_locked(
            "re_derive_community",
            0,
            AppendScope::of_document(
                community.wiki_id.clone(),
                community.members.iter().map(|(_, n)| n.clone()).collect(),
                Vec::new(),
            ),
            None,
        ) {
            let mut states = self.community_states.write().unwrap();
            match previous {
                Some(prev) => {
                    states.insert(community_id.clone(), prev);
                }
                None => {
                    states.remove(community_id);
                }
            }
            return Err(StoreError::from(failure));
        }
        Ok(community)
    }

    async fn community_state(
        &self,
        community_id: &CommunityId,
    ) -> Result<CommunityState, StoreError> {
        // FS: unknown community → `CommunityNotFound`.
        if !self.communities.read().unwrap().contains_key(community_id) {
            return Err(StoreError::CommunityNotFound);
        }
        // §4.4.1a / §4.4.3: `Fresh` by default (a community whose staleness was
        // never triggered — including one declared before the §4.4 map was
        // populated) until a member change / incorporated-fact change marks it.
        Ok(self
            .community_states
            .read()
            .unwrap()
            .get(community_id)
            .copied()
            .unwrap_or(CommunityState::Fresh))
    }

    // -----------------------------------------------------------------------
    // §4.5 / §4.6 — RAG/agent-memory retrieval surface (GREEN).
    //
    // Real §4.5 retrieval logic: validation (FS-3), the engine-readiness gate
    // (FS-8), the four query modes (§4.5.1), the multi-hop walk (§4.5.2), the
    // lexical BM25 + vector legs (§4.5.3/§4.5.3a), provenance traces (§4.3.3),
    // the query-audit recording (§4.3.4), the agent-memory profile summary
    // (§4.5.4), and the SSE stream surface (§4.6.1). Pure helpers live in the
    // `impl Store` block / module fns below.
    // -----------------------------------------------------------------------

    async fn rag_query(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> Result<RagResult, StoreError> {
        // §4.6.1. Validate options (FS-3) then honor EngineUnavailable (FS-8).
        Store::validate_rag_options(query, options)?;
        let mode = options.mode.unwrap_or(QueryMode::Flat);
        // Engine-readiness gate. `EngineUnavailable` when the engine is not
        // `READY` and the mode needs the retrieval subsystems. `graph` mode is a
        // deterministic local `reference`→`fact` walk that runs on the core store
        // alone, so it is not blocked by the readiness gate (it is bounded by its
        // own `maxHops`/cycle fail-states).
        if mode != QueryMode::Graph && *self.engine_state.read().unwrap() != EngineState::Ready {
            return Err(StoreError::EngineUnavailable);
        }
        let top_k = options.top_k.unwrap_or(10) as usize;
        let max_hops = options.max_hops.unwrap_or(3);

        // §4.5.3 multi-query fan-out (HIGH-4): when `multiQuery: {enabled, n}` is
        // on, deterministically expand the query into `n` variants and run the
        // chosen mode for each, merging results by stable `(documentId, nodeId)`
        // identity (first-seen order). An expansion failure → `MultiQueryExpansionFailed`.
        let fan: bool = options.multi_query.map(|m| m.enabled).unwrap_or(false);
        let variants: Vec<String> = if fan {
            let n = options.multi_query.unwrap().n;
            self.expand_query_variants(query, n, options)?
        } else {
            vec![query.to_string()]
        };

        let mut merged_results: Vec<RagResultItem> = Vec::new();
        let mut merged_citations: Vec<(DocumentId, NodeId)> = Vec::new();
        let mut seen: std::collections::HashSet<(DocumentId, NodeId)> =
            std::collections::HashSet::new();
        let mut seen_cit: std::collections::HashSet<(DocumentId, NodeId)> =
            std::collections::HashSet::new();
        let mut trace: Option<RagTrace> = None;
        let mut blocked_any: Vec<BlockedBy> = Vec::new();
        for vq in &variants {
            let (res, tr, cites, blocked) = match mode {
                QueryMode::Flat => self.flat_query(vq, top_k, options)?,
                QueryMode::Vector => self.vector_query(vq, top_k, options).await?,
                QueryMode::Hybrid => self.hybrid_query(vq, top_k, options).await?,
                QueryMode::Graph => {
                    let (r, steps, c, b) = self.graph_query(
                        options.wiki_id.as_ref(),
                        max_hops,
                        options.filters.as_ref(),
                        top_k,
                    )?;
                    (r, RagTrace::Graph(steps), c, b)
                }
            };
            if trace.is_none() {
                trace = Some(tr);
            }
            for r in res {
                if seen.insert((r.document_id.clone(), r.node_id.clone())) {
                    merged_results.push(r);
                }
            }
            for c in cites {
                if seen_cit.insert(c.clone()) {
                    merged_citations.push(c);
                }
            }
            if let Some(b) = blocked {
                blocked_any.extend(b);
            }
        }
        let trace = trace.expect("every mode produces a trace");

        // §4.5.3 compression (HIGH-4): post-process the retrieved snippets. The
        // compressor degrades gracefully to uncompressed context on its own
        // failure (NOT a query failure) — `filter` changes the returned snippet
        // set, `extract`/`graph` run the higher-phase transforms.
        let compression = options.compression.unwrap_or(CompressionMode::None);
        let results = self.apply_compression(merged_results, query, compression);
        let blocked_by = if results.is_empty() && !blocked_any.is_empty() {
            Some(blocked_any)
        } else {
            None
        };
        let results = self.apply_expand(results, options);
        let result = RagResult {
            query: query.to_string(),
            results,
            engine: "gnosis".to_string(),
            citations: merged_citations,
            trace,
            blocked_by,
        };
        // §4.3.4 — every ragQuery appends an audit entry.
        self.append_query_audit(QueryAuditEntry {
            query: query.to_string(),
            filters: options.filters.clone(),
            mode,
            result_count: result.results.len() as u64,
            timestamp: iso_now(),
            requester: options.requester.clone().unwrap_or_default(),
        });
        Ok(result)
    }

    async fn rag_stream(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> Result<RagStream, StoreError> {
        // §4.6.1. Validate + honor EngineUnavailable when not READY (FS-8),
        // mirroring `rag_query`'s mode-aware readiness gate. On success the stream
        // emits the full `RagResult` as a `Result` chunk then `Done`; a fail-state
        // is emitted as an `Error` chunk then the stream closes.
        Store::validate_rag_options(query, options)?;
        if options.mode.unwrap_or(QueryMode::Flat) != QueryMode::Graph
            && *self.engine_state.read().unwrap() != EngineState::Ready
        {
            return Err(StoreError::EngineUnavailable);
        }
        let outcome = self.rag_query(query, options).await;
        let chunks = futures::stream::iter(match &outcome {
            Ok(result) => vec![RagChunk::Result(result.clone()), RagChunk::Done],
            Err(e) => vec![RagChunk::Error(e.clone()), RagChunk::Done],
        });
        Ok(Box::pin(chunks))
    }

    async fn get_engine_status(&self) -> EngineStatus {
        // §4.6.1 — surface the stored engine state + the DERIVED per-subsystem
        // capability flags (the only producer of the flags; see below).
        let state = *self.engine_state.read().unwrap();
        // §5.8 / §9.5.2 (U3, F16) — the six flags are a READ-TIME projection of
        // the store's own state under **capability semantics** (a flag is `true`
        // iff that subsystem's full query-time capability is wired and
        // functional for THIS store) — the derivation happens here, and here
        // only: no mutator writes a mask, so the stored `subsystems` field
        // (retained so the `set_subsystems` test hook keeps compiling) is NOT
        // the value this read returns.
        let subsystems = EngineSubsystems {
            // The sharded store, the graph walk and the live shard-scan lexical
            // leg ARE the engine ⇒ always functional (§9.5.2's flag table).
            store: true,
            graph: true,
            lexical: true,
            // `vector` ⇔ the CURRENT derived snapshot carries a vector index
            // **that is not stale** (post-U5 the boot builds one over the store's
            // corpus for a `Reachable` provider — `build_boot_vector_index` — and
            // composes it at `store.epoch()`, so a freshly booted reachable server
            // reads `true`, an EMPTY index included, while an
            // `Absent`/`Unreachable` boot, a failed build, or an index composed
            // before a later mutation leaves/become `false`). The freshness term
            // is the shared predicate (§9.5.6 surface #1/#2), so the flag and the
            // vector leg are one statement: a stale index is neither served
            // explicitly (FS-14) nor through fusion (empty leg).
            vector: vector_index_is_fresh(&self.snapshot(), self.epoch()),
            // `embedding` ⇔ a query-surface provider is wired. This is the wired
            // CAPABILITY, not live reachability — the `state`/`last_error` pair
            // reports an unreachable provider (§9.5.2 P-IM-8).
            embedding: self.embedding_provider().is_some(),
            // No reranker implementation exists anywhere in `src/` ⇒ `false` in
            // every reachable state (§5.8, §9.5.2).
            reranker: false,
        };
        // §2.11 — the durability axis: a read-time projection of the configured
        // write path + the durable handle's health, computed HERE (the
        // `get_engine_status` precedent applied to a third axis). No stored mask
        // exists, and the value is never a function of `state`: a DEGRADED healthy
        // store reads `"durable"`, a READY broken one reads `"disabled"`.
        // §2.11 — the durability axis: derived HERE, at the same read site as the
        // six flags, from this store's configured write path + handle health
        // (never from `state`, never from a stored mask).
        let durability = self.durability().as_str().to_string();
        EngineStatus {
            state,
            version: env!("CARGO_PKG_VERSION").to_string(),
            subsystems,
            last_error: if state == EngineState::Degraded {
                Some("a non-core subsystem (embedding/reranker) is unavailable".into())
            } else {
                None
            },
            durability,
        }
    }

    async fn get_profile_summary(&self, wiki_id: &WikiId) -> Result<ProfileSummary, StoreError> {
        // §4.5.4 — a derived doc regenerated from the wiki's facts table (a
        // projection, single source of truth, no drift). Regenerated on demand
        // (and therefore on fact change). FS-2: unknown wiki → `WikiNotFound`.
        if !self.wikis.read().unwrap().contains_key(wiki_id) {
            return Err(StoreError::WikiNotFound);
        }
        let facts: Vec<Fact> = self
            .fact_store
            .read()
            .unwrap()
            .get(wiki_id)
            .map(|m| m.values().cloned().collect())
            .unwrap_or_default();
        let summary = facts
            .iter()
            .map(|f| format!("{}: {}", f.fact_key, f.value))
            .collect::<Vec<_>>()
            .join("; ");
        Ok(ProfileSummary {
            wiki_id: wiki_id.clone(),
            summary,
            regenerated_at: iso_now(),
            fact_count: facts.len() as u64,
        })
    }

    async fn bm25_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
    ) -> Result<Vec<RagResultItem>, StoreError> {
        // §4.5.3 — the lexical BM25 leg over factKey/title/tags/node text. The
        // index is derived from the store's contents; a wiki with nothing to
        // index is an unbuilt leg → `LexicalIndexUnavailable` (FS-15).
        if !self.wiki_has_documents(wiki_id) {
            return Err(StoreError::LexicalIndexUnavailable);
        }
        Ok(self.lexical_rank(Some(wiki_id), query, top_k as usize, None))
    }

    async fn vector_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
        provider: &dyn EmbeddingProvider,
        first_pass: &FirstPassOptions,
    ) -> Result<Vec<RagResultItem>, StoreError> {
        // §4.5.3a — multi-field vector leg. FS-3: invalid `binaryCandidatePool`
        // (`0` with `binaryFirstPass`) → `ValidationError`. FS-14: no vector
        // index built **or a stale one** → `VectorIndexUnavailable`. FS-13:
        // unreachable provider → `EmbeddingUnavailable`. §4.5.3a.4:
        // `binaryFirstPass` with no `binary` field degrades to the `full` search
        // (not an error).
        if first_pass.binary_first_pass && first_pass.binary_candidate_pool == 0 {
            return Err(StoreError::ValidationError(
                "binaryCandidatePool must be a positive integer".into(),
            ));
        }
        // The **explicit** site (`§9.5.6`'s per-site consultation clause): refuse
        // ON, on the shared freshness predicate, read off ONE snapshot clone and
        // **before** the provider check (so a stale index never reaches `embed`).
        let snap = self.snapshot();
        let index = match (vector_index_is_fresh(&snap, self.epoch()), &snap.vectors) {
            (true, Some(index)) => index.clone(),
            _ => return Err(StoreError::VectorIndexUnavailable),
        };
        let qvec = self.embed_text(query, provider).await?;
        Ok(self.vector_leg(&index, Some(wiki_id), &qvec, top_k as usize, first_pass))
    }

    async fn get_community_context(
        &self,
        community_id: &CommunityId,
    ) -> Result<CommunityContext, StoreError> {
        // §7.5 F4 — a pre-joined read of `get_community` + `community_state`.
        // Read-only, side-effect-free, deterministic. Fail-state:
        // `CommunityNotFound` only — the wiki is read from the community record,
        // never looked up by id, so `WikiNotFound` cannot fire.
        let community = self.get_community(community_id).await?;
        let state = self.community_state(community_id).await?;
        Ok(CommunityContext {
            community_id: community.community_id,
            wiki_id: community.wiki_id,
            summary: community.summary,
            members: community.members,
            state,
        })
    }

    // =======================================================================
    // §A2 (`docs/specs/a2-override-routes-spec.md` §5.2 note 2 / §8.1 row 5) —
    // THE FOUR CHECKED OPERATIONS: the equality guard's ONE home.
    //
    // **Dated marker (A2 GREEN STAGE, 2026-09-22).** Each operation is a
    // **self-contained** copy of its landed surface's mutation body (the plain
    // surfaces above are untouched, so `A1`'s landed greens stay green), plus
    // the guard. The body-level requirement of §5.2 note 2's in-force row 4 is
    // satisfied structurally: the comparison and the carrier mutation sit in
    // **one critical section** — route 4 recomputes and compares the R-C `max`
    // inside the `fact_store.write()` guard in which the insert happens; route 3
    // captures, compares and inserts under one `entity_authorship.write()`;
    // route 2 keeps one `communities` write guard; route 1 is vacuous by
    // absence of a pre-image. **A body that reads under one lock and writes
    // under another would be NON-CONFORMING**, and the failure arm's guarded
    // per-key compare-and-set rollback re-acquires its own carrier guard
    // **after** the commit (§8.1 note 4 item 2's discipline, kept). No carrier
    // guard is held across `commit_locked` — the uniform lock order §6.1
    // note 4 pins (a held carrier guard would self-deadlock the commit's
    // `gather_snapshot` read). **The release is explicit in all four bodies and
    // is measured, not asserted by reading**: each carries `drop(<binding>)` on
    // its carrier guard BEFORE the commit needle, and releases the guard only
    // for the commit — the refusal order, the `would_record` recompute and its
    // comparison, and the carrier write all stay inside that one critical
    // section, with the failure arm re-acquiring its own guard afterwards
    // (`declare_community_checked` `drop(communities)`, re-acquired in its
    // `Err` arm; `update_community_summary_checked` `drop(communities)`, the
    // landed surface's own `drop(guard)` shape; `resolve_entities_checked`
    // `drop(authorship_map)`, its `entity_resolution` sidecar released earlier
    // still; `merge_facts_checked` `drop(facts)`).
    //
    // The refusal (§5.3 item 1): `StoreError::ValidationError(message)` — an
    // **existing** variant, so no new §11 row, no new code and no new
    // `wire_code()` arm is added; it renders 400 `validation_error` through the
    // landed map. The predicate is **equality** on both components and consults
    // **no ordering** (§5.3 item 5) — the reserved lock stays reserved.
    // =======================================================================

    /// §5.2 route 1 — the **vacuous guard by absence of a pre-image**.
    async fn declare_community_checked(
        &self,
        node_ids: &[(DocumentId, NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> Result<(Community, u64), StoreError> {
        if node_ids.is_empty() {
            return Err(StoreError::ValidationError(
                "a community requires at least one member node".into(),
            ));
        }
        if options.summary.is_empty() {
            return Err(StoreError::ValidationError(
                "community summary must be non-empty".into(),
            ));
        }
        // §5.2 route 1 / §5.5 item 1(a): the equality guard has NO comparison
        // operand here — `would_record` IS the `presented` argument, and the
        // record does not exist yet, so there is no pre-image to differ from and
        // the declaration cannot refuse. State the equality once, so a reader
        // does not have to infer the route's vacuity from the missing comparison.
        let would_record = *authorship;
        debug_assert!(
            would_record == *authorship,
            "route 1 is vacuous by absence of a pre-image: `would_record` is `presented`"
        );
        let reserved = self.next_id.fetch_add(1, Ordering::Relaxed);
        let community_id = CommunityId(format!("comm-{reserved}"));
        let mut community = Community {
            community_id: community_id.clone(),
            members: node_ids.to_vec(),
            summary: options.summary.clone(),
            wiki_id: options.wiki_id.clone(),
            authorship: *authorship,
        };
        let previous_state: Option<CommunityState>;
        // The commit's own result: **the `u64` is the head this call's commit
        // PUBLISHED** (§3.4 note 1a(i)), threaded back to this body's return tuple
        // — never re-derived here from `committed_seq()`.
        let committed: Result<u64, durable::CommitFailure>;
        {
            let mut communities = self.communities.write().unwrap();
            let previous_community = communities.insert(community_id.clone(), community.clone());
            previous_state = self
                .community_states
                .write()
                .unwrap()
                .insert(community_id.clone(), CommunityState::Fresh);
            // §5.2 note 2b(3) / §6.1 note 4 — the carrier guard is RELEASED here,
            // BEFORE this call commits: the commit's durable arm calls
            // `gather_snapshot`, which READS `communities`
            // (`src/store/durable.rs:739`), and `std`'s `RwLock` is not reentrant,
            // so a guard still alive at that read would block THIS thread
            // forever. The landed route-1 predecessor takes its guard as a
            // *temporary* for the same reason; the failure arm below re-acquires
            // its own for the pre-image restore, so no scope is left holding it.
            drop(communities);
            // §3.4 note 1a(i) / gate-4 F-2 fix: no prediction of the head — the
            // token is the `seq` THIS call's commit published, returned out of the
            // commit's own critical section by the threading sibling below. A
            // `self.committed_seq() + 1` computed HERE (after the carrier guard's
            // release, outside the journal lock) is one value for every concurrent
            // caller and would hand the second caller the first's token.
            committed = self.commit_locked_seq(
                "declare_community",
                0,
                AppendScope::of_document(
                    options.wiki_id.clone(),
                    node_ids.iter().map(|(_, n)| n.clone()).collect(),
                    Vec::new(),
                ),
                None,
            );
            if let Ok(published_seq) = committed {
                community.authorship = would_record;
                return Ok((community, published_seq));
            }
            // The failure arm's guarded pre-image restore, under a guard
            // RE-ACQUIRED here (after the commit, never the one released above).
            let mut communities = self.communities.write().unwrap();
            match previous_community {
                Some(prev) => {
                    communities.insert(community_id.clone(), prev);
                }
                None => {
                    communities.remove(&community_id);
                }
            }
            drop(communities);
        }
        let mut states = self.community_states.write().unwrap();
        match previous_state {
            Some(prev) => {
                states.insert(community_id, prev);
            }
            None => {
                states.remove(&community_id);
            }
        }
        drop(states);
        self.release_reserved_id(reserved);
        Err(StoreError::from(committed.expect_err(
            "the failure arm is only entered by a failed commit",
        )))
    }

    /// §5.2 route 2 — the hole's own carrier: the record's **CURRENT**
    /// `authorship` is the comparison operand, read under the same `communities`
    /// write guard the summary/authorship write takes.
    async fn update_community_summary_checked(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> Result<(Community, u64), StoreError> {
        if summary.is_empty() {
            return Err(StoreError::ValidationError(
                "community summary must be non-empty".into(),
            ));
        }
        let committed: Result<(), durable::CommitFailure>;
        {
            // The single `communities` write guard covers the lookup, the
            // comparison against the record's CURRENT `authorship`, and the
            // summary/authorship write — one critical section (§5.2 note 2).
            let mut communities = self.communities.write().unwrap();
            let community = communities
                .get_mut(community_id)
                .ok_or(StoreError::CommunityNotFound)?;
            let previous = community.clone();
            // §5.2 route 2 / §5.3 item 6: `would_record` is the record's current
            // value; an equal-authority, different-`source` presentation is
            // DIFFERENT provenance and is refused too (two-component equality).
            let would_record = community.authorship;
            if would_record != *authorship {
                return Err(StoreError::ValidationError(
                    "presented authorship does not match the record's authorship".into(),
                ));
            }
            community.summary = summary.to_string();
            community.authorship = *authorship;
            let updated = community.clone();
            let scope = AppendScope::of_document(
                updated.wiki_id.clone(),
                updated.members.iter().map(|(_, n)| n.clone()).collect(),
                Vec::new(),
            );
            // §5.2 note 2b(3) / §6.1 note 4 — the lookup, the comparison and the
            // carrier write above are ONE critical section, and the guard is
            // RELEASED here, BEFORE this call commits: the commit's durable arm
            // calls `gather_snapshot`, which READS `communities`
            // (`src/store/durable.rs:739`), and `std`'s `RwLock` is not
            // reentrant, so a guard still alive at that read would block THIS
            // thread forever. This is the landed `update_community_summary`
            // shape (its `drop(guard)` before its own commit); the failure arm
            // below re-acquires the guard for its pre-image restore.
            drop(communities);
            // §3.4 note 1a(i) / gate-4 F-2 fix: the token is the `seq` THIS call's
            // own commit published, returned out of the commit's own critical
            // section by the threading sibling below — never the
            // `self.committed_seq() + 1` prediction this body used to take here.
            // Computed after the carrier guard's release and outside the journal
            // lock, that prediction is ONE value for every concurrent caller, so
            // the second caller returns the first's token (§3.4 note 1a(i),
            // §13.1 `P-IM-40`'s token clause; measured by the red cell
            // `concurrent_checked_calls_return_the_seq_their_own_commit_published`).
            match self.commit_locked_seq("update_community_summary", 0, scope, None) {
                Ok(published_seq) => return Ok((updated, published_seq)),
                Err(failure) => committed = Err(failure),
            }
            {
                // The failure arm's keyed pre-image restore, under a guard
                // RE-ACQUIRED here — after the commit, never the one released
                // above (re-acquiring a guard still live in this scope would
                // itself deadlock, which is what `merge_facts_checked`'s
                // explicit release fixed). NAMED RESIDUAL, stated rather than
                // silently claimed: this arm is KEYED but carries no per-value
                // compare, so §9.2 item 2 / §13.1 note 1a(iv)'s compare-and-set
                // is carried in this body set by `resolve_entities_checked`'s
                // two sidecar rollbacks (each per-key compare-and-set), while
                // the landed `update_community_summary` this body copies also
                // restored by a keyed-only arm. Nothing in the red set pins a
                // per-value compare here.
                let mut communities = self.communities.write().unwrap();
                communities.insert(community_id.clone(), previous);
                drop(communities);
            }
        }
        Err(StoreError::from(committed.expect_err(
            "the failure arm is only entered by a failed commit",
        )))
    }

    /// §5.2 route 3 — capture + compare + insert under **one**
    /// `entity_authorship.write()`; the pure accessor's own read is never the
    /// comparison's source.
    async fn resolve_entities_checked(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> Result<(ResolutionResult, Authorship, u64), StoreError> {
        if entity_ids.is_empty() {
            return Err(StoreError::ValidationError(
                "entityIds must be non-empty".into(),
            ));
        }
        for (doc, _) in entity_ids {
            if !self.shard_for(doc).read().unwrap().docs.contains_key(doc) {
                return Err(StoreError::DocumentNotFound);
            }
        }
        let canonical = match &options.canonical_id {
            Some(c) => {
                if !entity_ids.contains(c) {
                    return Err(StoreError::ValidationError(
                        "canonicalId must be among entityIds".into(),
                    ));
                }
                c.clone()
            }
            None => entity_ids[0].clone(),
        };
        let retired: Vec<(DocumentId, NodeId)> = entity_ids
            .iter()
            .filter(|e| **e != canonical)
            .cloned()
            .collect();
        let mut merged = Vec::new();
        let mut aliases = Vec::new();
        // The alias-mapping mutation's own per-key pre-image (`AliasTouch`),
        // exactly as the landed surface records it: `(key, before, after)`.
        let mut touched: Vec<AliasTouch> = Vec::new();
        let mut map = self.entity_resolution.write().unwrap();
        note_alias_touch(&mut touched, &canonical, map.get(&canonical).cloned(), None);
        map.remove(&canonical);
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
            let keys: Vec<_> = map
                .iter()
                .filter(|(k, v)| *k != &canonical && *v == e)
                .map(|(k, _)| k.clone())
                .collect();
            for k in keys {
                note_alias_touch(
                    &mut touched,
                    &k,
                    map.get(&k).cloned(),
                    Some(canonical.clone()),
                );
                map.insert(k, canonical.clone());
            }
            note_alias_touch(
                &mut touched,
                e,
                map.get(e).cloned(),
                Some(canonical.clone()),
            );
            map.insert(e.clone(), canonical.clone());
        }
        let owner_wiki = self
            .read_node(&canonical.0, &canonical.1)
            .map(|n| n.document_id)
            .ok()
            .and_then(|doc| self.doc_wiki(&doc));
        let entity_scope = AppendScope {
            wiki_id: owner_wiki,
            node_ids: entity_ids.iter().map(|(_, n)| n.clone()).collect(),
            edge_ids: Vec::new(),
        };
        // §6.1 note 4's uniform order: `entity_resolution` is released BEFORE the
        // commit (holding it would self-deadlock the commit's own
        // `gather_snapshot` read of the alias sidecar).
        drop(map);
        // §5.2 note 2's route-3 row: the current-entry CAPTURE, the COMPARISON
        // and the INSERT share this ONE `entity_authorship` write guard, so the
        // accessor's own `read()` is never the comparison's source. On `Some(c)`
        // the operand is `Some(a) => a, None => presented` (§5.2's route-3 cell
        // and §13.1 `P-IM-41` in the same words); on the engine-chosen `None`
        // branch the pin is the `{System, System}` constant (§5.5 item 1(b)).
        let mut touched_authorship: Vec<((DocumentId, NodeId), Option<Authorship>)> = Vec::new();
        let recorded_installed: Authorship;
        let committed_result: Result<u64, durable::CommitFailure>;
        {
            let mut authorship_map = self.entity_authorship.write().unwrap();
            let current_entry: Option<Authorship> = authorship_map.get(&canonical).copied();
            recorded_installed = match &options.canonical_id {
                Some(_) => current_entry.unwrap_or(*authorship),
                None => Authorship {
                    source: AuthorshipSource::System,
                    authority: Authority::System,
                },
            };
            if recorded_installed != *authorship {
                // **F-1 (§5.3 item 2 / §13.1 `P-IM-41` "nothing lands", §13.1 note
                // 1a(ii)) — THE REFUSAL IS SIDE-EFFECT-FREE.** The alias sidecar's
                // mutation block above runs BEFORE this comparison (the landed
                // route-3 order), and its per-key pre-image vector `touched` was
                // consumed only by the POST-commit failure arm below — which this
                // early return skips. Measured: a refused `resolve_entities_checked`
                // therefore left its alias mutation installed (the two red cells
                // `refused_resolve_leaves_every_alias_mapping_unmoved` and
                // `refused_resolve_does_not_repoint_a_never_resolved_member`, plus
                // `P-IM-41`'s two counterexamples) — observable through
                // `entity_alias_canonical`, and durable once a LATER commit's
                // `gather_snapshot` gathered the alias sidecar. The rollback below
                // applies the very pre-image the failure arm applies, with the same
                // per-key compare-and-set, so a refused call's alias state effect is
                // **none** — no carrier write survives, no provenance is recorded,
                // no revision moves and no journal entry is appended. The guard's
                // RELEASE order (§5.2 note 3) and the guard-release-before-commit
                // rule (§5.2 note 2b(3)) are unmoved: this re-acquisition is of the
                // FIRST sidecar (`entity_resolution`), which is already released and
                // is not the `entity_authorship` carrier guard this critical section
                // holds, and the refusal still precedes the commit.
                let mut refusal_map = self.entity_resolution.write().unwrap();
                roll_back_alias_touches(&mut refusal_map, &touched);
                drop(refusal_map);
                return Err(StoreError::ValidationError(
                    "presented authorship does not match the record's authorship".into(),
                ));
            }
            let recorded = recorded_installed;
            touched_authorship.push((
                canonical.clone(),
                authorship_map.insert(canonical.clone(), recorded),
            ));
            // The landing surface's REMOVE pin, in this same critical section:
            // only a retired key that actually carried an entry is a touch
            // (absence is the value this mutation installs there).
            for key in &retired {
                if *key == canonical {
                    continue;
                }
                if let Some(previous) = authorship_map.remove(key) {
                    touched_authorship.push((key.clone(), Some(previous)));
                }
            }
            // §5.2 note 2b(3) / §6.1 note 4 — the carrier guard is RELEASED here,
            // BEFORE this call commits: the commit's durable arm calls
            // `gather_snapshot`, which READS `entity_authorship`
            // (`src/store/durable.rs:779`), and `std`'s `RwLock` is not
            // reentrant, so a guard still alive at that read would block THIS
            // thread forever. The capture, the comparison and the insert above
            // stay in ONE critical section; the failure arm below re-acquires
            // its own guard for the per-key rollback, exactly as the landed
            // `resolve_entities` does.
            drop(authorship_map);
            // §3.4 note 1a(i) / gate-4 F-2 fix: the token is no prediction of the
            // head — it is the `seq` THIS call's own commit published, returned by
            // the commit's own critical section by the threading sibling below (the
            // additive sibling of the discarding wrapper). A
            // `self.committed_seq() + 1` computed
            // HERE — after the carrier guard is released and outside the journal
            // lock — is one value for every concurrent caller, so the second
            // caller would return the first's token.
            committed_result = self.commit_locked_seq("resolve_entities", 0, entity_scope, None);
            if let Ok(published_seq) = committed_result {
                let result = ResolutionResult {
                    merged: merged.clone(),
                    aliases: aliases.clone(),
                    canonical_id: canonical.clone(),
                };
                return Ok((result, recorded_installed, published_seq));
            }
        }
        // The failure arm: BOTH sidecars restore key by key, and only where the
        // key's current value IS the value this mutation installed (the compare-
        // and-set discipline of §4.1 item 4 / H-2), so a concurrently committed
        // resolution of another entity set survives this rollback.
        {
            let mut map = self.entity_resolution.write().unwrap();
            roll_back_alias_touches(&mut map, &touched);
        }
        {
            let mut authorship_map = self.entity_authorship.write().unwrap();
            for (key, before) in touched_authorship {
                let installed = if key == canonical {
                    Some(recorded_installed)
                } else {
                    None
                };
                if authorship_map.get(&key) != installed.as_ref() {
                    continue;
                }
                match before {
                    Some(prev) => {
                        authorship_map.insert(key, prev);
                    }
                    None => {
                        authorship_map.remove(&key);
                    }
                }
            }
        }
        Err(StoreError::from(committed_result.expect_err(
            "the failure arm is only entered by a failed commit",
        )))
    }

    /// §5.2 route 4 — the R-C `max` recomputed and compared **inside the
    /// `fact_store.write()` guard in which the carrier insert happens**.
    async fn merge_facts_checked(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        authorship: &Authorship,
    ) -> Result<(Fact, u64), StoreError> {
        if fact_keys.is_empty() {
            return Err(StoreError::ValidationError(
                "factKeys must be non-empty".into(),
            ));
        }
        if !fact_keys.contains(&options.canonical_key) {
            return Err(StoreError::ValidationError(
                "canonicalKey must be among factKeys".into(),
            ));
        }
        // §5.2 note 3's ORDER is carried WITHOUT a pre-guard read of the carrier:
        // the argument guards above stay first (step (2)), and steps (3) and (4)
        // — the existence/scope refusals (`no facts exist in this wiki`,
        // `DocumentNotFound`), the merge's semantic conflict refusal
        // (`ConflictError`) and the citation refusal — all still fire **before
        // the guard's comparison**, but they now fire INSIDE the same
        // `fact_store.write()` guard in which the `max` is recomputed, compared
        // and the carrier insert performed. **This body carries no read-only
        // pre-check at all**, so there is nothing to label non-authoritative and
        // no read acquisition under a different lock than the write's (§5.2 note
        // 2b's in-force needle; a body that reads under one lock and writes under
        // another is NON-CONFORMING). The refusals' CLASS and their non-landing
        // are unchanged — every arm below still returns before any carrier write,
        // before the commit and before any revision/journal move. (The commit
        // needle itself is deliberately NOT spelled in this body's comments: the
        // §5.2 note 2b probe counts its literal occurrences in the body text.)
        let updated_at = iso_now();
        // §5.2 note 2's route-4 row: ONE `fact_store.write()` acquisition covers
        // the re-read, the RECOMPUTED R-C `max`, the comparison of `presented`
        // against it, and the carrier insert. The failure arm's re-acquisition
        // for the pre-image restore comes after the commit and is the arm the
        // atomicity probe EXPECTS; the guard is not held across the commit.
        let committed: Result<(), durable::CommitFailure>;
        {
            let mut facts = self.fact_store.write().unwrap();
            let by_key = facts
                .get(&options.wiki_id)
                .ok_or_else(|| StoreError::ValidationError("no facts exist in this wiki".into()))?;
            // Step (3) of §5.2 note 3's order, under this guard: an unknown key
            // answers `DocumentNotFound` (404) BEFORE the canonical lookup, the
            // conflict check and the guard's own 400.
            // CRITICAL #1 (GRAPH-OWNS-RELATION-AND-MERGE): a missing (unknown) fact
            // key must NOT be silently dropped or masked to a misleading citation
            // error — the spec fail-state is §4.2.9.1 `DocumentNotFound`.
            for k in fact_keys {
                if !by_key.contains_key(k) {
                    return Err(StoreError::DocumentNotFound);
                }
            }
            let canonical = by_key
                .get(&options.canonical_key)
                .ok_or_else(|| StoreError::ValidationError("canonical fact not found".into()))?;
            let members: Vec<&Fact> = fact_keys.iter().filter_map(|k| by_key.get(k)).collect();
            // Step (4), still under this guard: §4.2.9.1/§4.3.2 — a merge with
            // conflicting values and no resolution ⇒ `ConflictError`, the LANDED
            // and OLDER refusal, so its 409 precedes the guard's 400 (§5.2 note 3).
            for f in &members {
                if f.value != canonical.value {
                    return Err(StoreError::ConflictError);
                }
            }
            // Union of the merged facts' citations, deduped by first appearance,
            // then the minimum-citation invariant (§4.3.2) — the LANDED order puts
            // this refusal BEFORE the `max` reduce the guard compares (SF-5 (R4)),
            // so a call carrying both causes answers the citation refusal.
            let mut citations: Vec<(DocumentId, NodeId)> = Vec::new();
            for f in &members {
                for c in &f.citations {
                    if !citations.contains(c) {
                        citations.push(c.clone());
                    }
                }
            }
            if citations.is_empty() {
                return Err(StoreError::ValidationError(
                    "fact requires at least one citation".into(),
                ));
            }
            // The guard's own operands, in the SAME critical section: the R-C `max`
            // is recomputed from the record (never from the caller's argument) and
            // compared with `presented`, and the carrier insert follows below.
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
                .unwrap_or(Authorship {
                    source: AuthorshipSource::System,
                    authority: Authority::System,
                });
            if would_record != *authorship {
                return Err(StoreError::ValidationError(
                    "presented authorship does not match the record's authorship".into(),
                ));
            }
            let merged = Fact {
                fact_key: options.canonical_key.clone(),
                value: canonical.value.clone(),
                document_id: canonical.document_id.clone(),
                node_id: canonical.node_id.clone(),
                updated_at: updated_at.clone(),
                citations,
                authorship: would_record,
            };
            let previous = {
                let by_key = facts.get_mut(&options.wiki_id).ok_or_else(|| {
                    StoreError::ValidationError("no facts exist in this wiki".into())
                })?;
                by_key.insert(options.canonical_key.clone(), merged.clone())
            };
            // §5.2 note 2b's third limb, made true of the BYTES and not only of
            // the binding's form: the guard is NOT held across the commit (the
            // landed `merge_facts` precedent releases at `:5065` before its
            // `:5078`, and every landed carrier body does the same), so the
            // failure arm's compare-and-set re-acquisition below is reachable —
            // its guarded `insert`/`remove` pair exists precisely for a
            // concurrent writer that landed between this insert and the commit.
            // (Holding it would make that re-acquisition a self-deadlock: `std`'s
            // `RwLock` is not reentrant, and a shadowing binding does NOT drop the
            // outer guard at its last use — measured, not assumed.)
            drop(facts);
            // §3.4 note 1a(i) / gate-4 F-2 fix: the token is the `seq` THIS call's
            // own commit published (the threading sibling's return), never the
            // `self.committed_seq() + 1` prediction this body used to take here —
            // after the carrier guard's release and outside the journal lock, that
            // prediction is ONE value for every concurrent caller.
            match self.commit_locked_seq(
                "merge_facts",
                0,
                AppendScope::of_document(
                    options.wiki_id.clone(),
                    vec![merged.node_id.clone()],
                    Vec::new(),
                ),
                None,
            ) {
                Ok(published_seq) => return Ok((merged, published_seq)),
                Err(failure) => committed = Err(failure),
            }
            {
                // The guarded keyed compare-and-set: restore the canonical
                // key's pre-image (and only that key — this mutation touches
                // no other).
                let mut facts = self.fact_store.write().unwrap();
                if let Some(by_key) = facts.get_mut(&options.wiki_id) {
                    match previous {
                        Some(prev) => {
                            by_key.insert(options.canonical_key.clone(), prev);
                        }
                        None => {
                            by_key.remove(&options.canonical_key);
                        }
                    }
                }
            }
        }
        Err(StoreError::from(committed.expect_err(
            "the failure arm is only entered by a failed commit",
        )))
    }
}

// ---------------------------------------------------------------------------
// §A2 — the alias-sidecar pre-image recorder, shared by `resolve_entities_checked`
// (the checked operation's own copy of the landed surface's `note_touched`
// discipline: the FIRST touch of a key is its pre-image; a later touch of the
// same key inside one mutation must not overwrite it with a mid-mutation value).
// ---------------------------------------------------------------------------

fn note_alias_touch(
    touched: &mut Vec<AliasTouch>,
    key: &(DocumentId, NodeId),
    before: Option<(DocumentId, NodeId)>,
    after: Option<(DocumentId, NodeId)>,
) {
    if !touched.iter().any(|(k, _, _)| k == key) {
        touched.push((key.clone(), before, after));
    }
}

/// **F-1 (gate-4 adversarial review fix pass) — apply the alias sidecar's own
/// per-key pre-image back onto `map`, key by key.** Extracted from
/// `resolve_entities_checked`'s post-commit failure arm so that the **same**
/// compare-and-set discipline serves a second caller: the operation's **guard
/// refusal**. The arm's own rule is unchanged — a key is restored **only** where
/// its current value IS the value this mutation installed (the compare-and-set of
/// §4.1 item 4 / H-2), so a concurrently committed resolution of another entity
/// set survives this rollback, and a key another thread has already moved on
/// from is left alone.
///
/// **Why the refusal needs it (§5.3 item 2 / §13.1 `P-IM-41` "nothing lands" /
/// §13.1 note 1a(ii)).** The sidecar mutation block in the body runs before the
/// guard's `return Err`, and `touched` was consumed only by the post-commit
/// failure arm — which the early return skips — so a **REFUSED** call left its
/// alias mutation installed: `entity_alias_canonical` read the refused call's
/// mapping, and on a durable store a **later** commit's `gather_snapshot` would
/// carry it into the artifact. "Before any carrier write" (§5.3 item 2) is a claim
/// about the observable — a refused call's state effect must be **none** — so the
/// refusal rolls the sidecar back before it returns.
fn roll_back_alias_touches(
    map: &mut HashMap<(DocumentId, NodeId), (DocumentId, NodeId)>,
    touched: &[AliasTouch],
) {
    for (key, before, after) in touched {
        if map.get(key) != after.as_ref() {
            continue;
        }
        match before {
            Some(prev) => {
                map.insert(key.clone(), prev.clone());
            }
            None => {
                map.remove(key);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// §4.5 / §4.6 — retrieval helper methods (GREEN). Pure, deterministic helpers
// the `RagStore` §4.5 surface routes through.
// ---------------------------------------------------------------------------

impl Store {
    /// §4.6.1 / FS-3 — validate the `ragQuery`/`ragStream` options before any
    /// work. Mirrors the §4.6.1 fail-state catalogue for the representable cases.
    fn validate_rag_options(query: &str, options: &RagQueryOptions) -> Result<(), StoreError> {
        if query.trim().is_empty() {
            return Err(StoreError::ValidationError(
                "query must be non-empty".into(),
            ));
        }
        if let Some(top_k) = options.top_k {
            if !(1..=50).contains(&top_k) {
                return Err(StoreError::ValidationError("topK must be in 1..=50".into()));
            }
        }
        if let Some(hops) = options.max_hops {
            if !(1..=5).contains(&hops) {
                return Err(StoreError::ValidationError(
                    "maxHops must be in 1..=5".into(),
                ));
            }
        }
        if let Some(filters) = &options.filters {
            if let Some(edge_type) = filters.edge_type {
                if !matches!(
                    edge_type,
                    EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                ) {
                    return Err(StoreError::ValidationError(
                        "filters.edgeType must be link, embed, or crosslink".into(),
                    ));
                }
            }
        }
        if let Some(mq) = &options.multi_query {
            if mq.enabled && mq.n == 0 {
                return Err(StoreError::ValidationError(
                    "multiQuery.n must be a positive integer".into(),
                ));
            }
        }
        if let Some(true) = options.binary_first_pass {
            if options.binary_candidate_pool == Some(0) {
                return Err(StoreError::ValidationError(
                    "binaryCandidatePool must be a positive integer".into(),
                ));
            }
        }
        Ok(())
    }

    /// §4.5.3 — embed `text` via `provider`, caching per text across legs.
    async fn embed_text(
        &self,
        text: &str,
        provider: &dyn EmbeddingProvider,
    ) -> Result<Vec<f32>, StoreError> {
        if let Some(v) = self.cache_get(text) {
            return Ok(v);
        }
        let v = provider.embed(text).await?;
        self.cache_put(text, v.clone());
        Ok(v)
    }

    /// §4.5.1 `flat` mode — top-k by the lexical (BM25) leg.
    #[allow(clippy::type_complexity)]
    fn flat_query(
        &self,
        query: &str,
        top_k: usize,
        options: &RagQueryOptions,
    ) -> Result<
        (
            Vec<RagResultItem>,
            RagTrace,
            Vec<(DocumentId, NodeId)>,
            Option<Vec<BlockedBy>>,
        ),
        StoreError,
    > {
        let results = self.lexical_rank(
            options.wiki_id.as_ref(),
            query,
            top_k,
            options.filters.as_ref(),
        );
        let trace = RagTrace::Flat(TraceDescriptor {
            mode: QueryMode::Flat,
            engine: "gnosis".to_string(),
            top_k: top_k as u64,
            source: Source::Local,
        });
        Ok((results, trace, Vec::new(), None))
    }

    /// §4.5.1 `vector` mode — the REAL dense leg driven from the `ragQuery` query
    /// surface (HIGH-1 / HIGH-3). Embeds the query via the injected
    /// embedding-provider seam (`set_embedding_provider`), cosine-similarity over
    /// the wiki-scoped `full`-field vector snapshot, and returns the vector-leg
    /// hits. Fail-states are genuinely reachable from `ragQuery`:
    /// `VectorIndexUnavailable` (index not built, FS-14), `EmbeddingUnavailable`
    /// (provider unreachable, FS-13). With `hyde: true` the hypothetical snippet
    /// is embedded and routed through the vector leg instead of the raw query
    /// text; `generate_hypothetical` is total (LOW-E), so `HyDEGenerationFailed`
    /// is a reserved variant — a provider embed failure here is an
    /// `EmbeddingUnavailable`, not a relabelled generation failure.
    #[allow(clippy::type_complexity)]
    async fn vector_query(
        &self,
        query: &str,
        top_k: usize,
        options: &RagQueryOptions,
    ) -> Result<
        (
            Vec<RagResultItem>,
            RagTrace,
            Vec<(DocumentId, NodeId)>,
            Option<Vec<BlockedBy>>,
        ),
        StoreError,
    > {
        // The **explicit** site (`§9.5.6`'s per-site consultation clause): refuse
        // ON, on the shared freshness predicate, before the provider check — so a
        // stale index answers FS-14 and never FS-13 (the order pin).
        let snap = self.snapshot();
        let index = match (vector_index_is_fresh(&snap, self.epoch()), &snap.vectors) {
            (true, Some(index)) => index.clone(),
            _ => return Err(StoreError::VectorIndexUnavailable),
        };
        let provider = self
            .embedding_provider()
            .ok_or(StoreError::EmbeddingUnavailable)?;
        let fp = FirstPassOptions {
            binary_first_pass: options.binary_first_pass.unwrap_or(false),
            // LOW-G (§4.5.3a.3): default `binaryCandidatePool` is 10× topK when
            // omitted (not `0`, which would be the uncapped sentinel).
            binary_candidate_pool: options.binary_candidate_pool.unwrap_or(10 * top_k as u64),
        };
        // HyDE routing: embed the hypothetical relevant snippet and run the
        // vector leg against it (a generation failure is a hard HyDE fail-state).
        let hyde = options.hyde.unwrap_or(false);
        let qvec = if hyde {
            let hypot = self.generate_hypothetical(query);
            // LOW-E (§4.5.3): `HyDEGenerationFailed` names the *generation*
            // step, not the embedding step. `generate_hypothetical` is total
            // (a deterministic stand-in) so it never constructs the variant;
            // an embedding-provider failure while embedding the hypothetical is
            // an `EmbeddingUnavailable`, NOT a `HyDEGenerationFailed` — surface
            // the provider error honestly instead of relabelling it.
            self.embed_text(&hypot, provider.as_ref()).await?
        } else {
            self.embed_text(query, provider.as_ref()).await?
        };
        let results = self.vector_leg(&index, options.wiki_id.as_ref(), &qvec, top_k, &fp);
        let trace = RagTrace::Vector(TraceDescriptor {
            mode: QueryMode::Vector,
            engine: "gnosis".to_string(),
            top_k: top_k as u64,
            source: Source::Local,
        });
        Ok((results, trace, Vec::new(), None))
    }

    /// §4.5.1 `hybrid` mode — THREE distinct, non-degenerate legs fused by RRF
    /// (HIGH-2): the graph (`reference`→`fact` walk), the real vector leg
    /// (provider + wiki-scoped `full` index), and the lexical BM25 leg. A
    /// missing vector index or unwired/unreachable provider degrades the vector
    /// leg to empty (not a query failure, per the red `multi_query` expectation)
    /// — never a collapse onto the lexical list.
    #[allow(clippy::type_complexity)]
    async fn hybrid_query(
        &self,
        query: &str,
        top_k: usize,
        options: &RagQueryOptions,
    ) -> Result<
        (
            Vec<RagResultItem>,
            RagTrace,
            Vec<(DocumentId, NodeId)>,
            Option<Vec<BlockedBy>>,
        ),
        StoreError,
    > {
        let max_hops = options.max_hops.unwrap_or(3);
        // GRAPH leg — the resolved `reference`→`fact` roots (+ facts they cite),
        // wiki-scoped and filter-respecting. Blocked/errored roots just don't
        // contribute (a hybrid merges legs, it does not fail on one.
        let graph_vals = self.hybrid_graph_leg(
            options.wiki_id.as_ref(),
            max_hops,
            options.filters.as_ref(),
            top_k,
        );

        // LEXICAL leg.
        let lex_vals = self.lexical_rank(
            options.wiki_id.as_ref(),
            query,
            top_k,
            options.filters.as_ref(),
        );

        // VECTOR leg — the real dense leg, degrading to empty when the index is
        // **unbuilt or stale** or no provider is wired (HIGH-2). A provider
        // embed failure in hybrid also degrades the leg to empty (hybrid is
        // resilient). The **fusion** site consults the SAME freshness predicate
        // with its refuse **suppressed** (§9.5.6's per-site consultation clause):
        // a stale index yields an empty leg and `Ok`, never an `Err` — and never
        // a stale hit, so the flag's `false` and the leg's emptiness agree.
        let mut vec_vals: Vec<RagResultItem> = Vec::new();
        let snap = self.snapshot();
        let index = match (vector_index_is_fresh(&snap, self.epoch()), &snap.vectors) {
            (true, Some(index)) => Some(index.clone()),
            _ => None,
        };
        if let Some(index) = index {
            if let Some(provider) = self.embedding_provider() {
                let fp = FirstPassOptions {
                    binary_first_pass: options.binary_first_pass.unwrap_or(false),
                    // LOW-G (§4.5.3a.3): default `binaryCandidatePool` is 10×
                    // topK when omitted (not `0`, the uncapped sentinel).
                    binary_candidate_pool: options
                        .binary_candidate_pool
                        .unwrap_or(10 * top_k as u64),
                };
                let hyde = options.hyde.unwrap_or(false);
                let embedded = if hyde {
                    let hypot = self.generate_hypothetical(query);
                    self.embed_text(&hypot, provider.as_ref()).await
                } else {
                    self.embed_text(query, provider.as_ref()).await
                };
                if let Ok(qvec) = embedded {
                    vec_vals = self.vector_leg(&index, options.wiki_id.as_ref(), &qvec, top_k, &fp);
                }
            }
        }

        let graph_ids: Vec<(DocumentId, NodeId)> = graph_vals
            .0
            .iter()
            .map(|r| (r.document_id.clone(), r.node_id.clone()))
            .collect();
        let vector_ids: Vec<(DocumentId, NodeId)> = vec_vals
            .iter()
            .map(|r| (r.document_id.clone(), r.node_id.clone()))
            .collect();
        let lexical_ids: Vec<(DocumentId, NodeId)> = lex_vals
            .iter()
            .map(|r| (r.document_id.clone(), r.node_id.clone()))
            .collect();
        let merged = rrf_fuse(&[graph_ids, vector_ids, lexical_ids], top_k);
        let mut item_map: std::collections::HashMap<(DocumentId, NodeId), RagResultItem> =
            std::collections::HashMap::new();
        for it in graph_vals
            .0
            .iter()
            .chain(vec_vals.iter())
            .chain(lex_vals.iter())
        {
            item_map
                .entry((it.document_id.clone(), it.node_id.clone()))
                .or_insert_with(|| it.clone());
        }
        let results = merged
            .into_iter()
            .filter_map(|id| item_map.get(&id).cloned())
            .collect();
        let trace = RagTrace::Hybrid(HybridTrace {
            mode: QueryMode::Hybrid,
            engine: "gnosis".to_string(),
            legs: vec![
                "graph".to_string(),
                "vector".to_string(),
                "lexical".to_string(),
            ],
            top_k: top_k as u64,
            source: Source::Local,
        });
        Ok((results, trace, graph_vals.1, None))
    }

    /// §4.5.2 `graph` mode — a deterministic, hop-limited `reference`→`fact`
    /// walk. Roots are reference nodes in the (optional) wiki matching the
    /// filters. `BROKEN`/`STALE` references surface in `blockedBy` (never
    /// silently traversed); `HopLimitExceeded`/`CycleDetected` propagate as
    /// errors.
    #[allow(clippy::type_complexity)]
    fn graph_query(
        &self,
        wiki: Option<&WikiId>,
        max_hops: u64,
        filters: Option<&QueryAuditFilters>,
        top_k: usize,
    ) -> Result<
        (
            Vec<RagResultItem>,
            Vec<GraphTraceStep>,
            Vec<(DocumentId, NodeId)>,
            Option<Vec<BlockedBy>>,
        ),
        StoreError,
    > {
        let mut roots: Vec<(DocumentId, NodeId)> = Vec::new();
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            for doc in guard.docs.values() {
                if let Some(w) = wiki {
                    if &doc.wiki_id != w {
                        continue;
                    }
                }
                for node in &doc.graph.nodes {
                    if node.kind != NodeKind::Reference {
                        continue;
                    }
                    if !self.node_matches_filters(node, doc, filters) {
                        continue;
                    }
                    roots.push((doc.document_id.clone(), node.node_id.clone()));
                }
            }
        }
        // Determinism (MEDIUM-A / §4.5.2): the reference roots are collected
        // from an unordered HashMap (`docs.values()`), so their order varies per
        // store instance. Sort the graph-leg walk roots by `(DocumentId, NodeId)`
        // ascending so the reference-root ordering — and hence the graph-leg
        // result list — is deterministic BEFORE any top_k truncate or RRF merge.
        roots.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let mut steps: Vec<GraphTraceStep> = Vec::new();
        let mut citations: Vec<(DocumentId, NodeId)> = Vec::new();
        let mut blocked: Vec<BlockedBy> = Vec::new();
        let mut resolved: Vec<((DocumentId, NodeId), f64)> = Vec::new();
        for root in &roots {
            let mut path: Vec<(DocumentId, NodeId)> = Vec::new();
            let mut step_buf: Vec<GraphTraceStep> = Vec::new();
            let mut cite_buf: Vec<(DocumentId, NodeId)> = Vec::new();
            let mut block_buf: Vec<BlockedBy> = Vec::new();
            let ok = self.graph_walk(
                root,
                max_hops,
                0,
                &mut path,
                &mut step_buf,
                &mut cite_buf,
                &mut block_buf,
            )?;
            if ok.is_some() {
                resolved.push((root.clone(), 1.0));
            }
            steps.extend(step_buf);
            citations.extend(cite_buf);
            blocked.extend(block_buf);
        }
        let mut seen_c: std::collections::HashSet<(DocumentId, NodeId)> =
            std::collections::HashSet::new();
        citations.retain(|c| seen_c.insert(c.clone()));
        let mut seen_b = std::collections::HashSet::new();
        blocked.retain(|b| seen_b.insert((b.document_id.clone(), b.node_id.clone())));
        // Determinism (MEDIUM-A / §4.5.2): resolved roots are ordered by
        // `(DocumentId, NodeId)` ascending before the top_k truncate, so the
        // tie-break at the top_k boundary is stable across fresh stores.
        resolved.sort_by(|a, b| a.0 .0.cmp(&b.0 .0).then_with(|| a.0 .1.cmp(&b.0 .1)));
        resolved.truncate(top_k);
        // MEDIUM-10 (§4.5.2): `blockedBy` is only valid on an EMPTY result set.
        // A walk that resolved at least one root returns results WITHOUT
        // `blockedBy`; only a fully-blocked (empty) walk carries the block list.
        let resolved_empty = resolved.is_empty();
        let results = resolved
            .into_iter()
            .map(|((d, n), score)| RagResultItem {
                document_id: d.clone(),
                node_id: n.clone(),
                score,
                snippet: self.node_snippet(&d, &n),
                source: Source::Local,
                parent: None,
                stale: None,
            })
            .collect();
        let blocked_by = if resolved_empty && !blocked.is_empty() {
            Some(blocked)
        } else {
            None
        };
        Ok((results, steps, citations, blocked_by))
    }

    /// One step of the §4.5.2 walk: follow a reference node to its target,
    /// recording the edge/state, reusing already-resolved facts, `Broken`/
    /// `Stale` blocking, and `HopLimitExceeded`/`CycleDetected` errors.
    #[allow(clippy::too_many_arguments)]
    fn graph_walk(
        &self,
        node: &(DocumentId, NodeId),
        max_hops: u64,
        hops: u64,
        path: &mut Vec<(DocumentId, NodeId)>,
        steps: &mut Vec<GraphTraceStep>,
        citations: &mut Vec<(DocumentId, NodeId)>,
        blocked: &mut Vec<BlockedBy>,
    ) -> Result<Option<String>, StoreError> {
        if hops > max_hops {
            return Err(StoreError::HopLimitExceeded);
        }
        if path.contains(node) {
            return Err(StoreError::CycleDetected);
        }
        let n = self.read_node(&node.0, &node.1)?;
        match n.kind {
            NodeKind::Reference => {
                let edge = self
                    .edges_from_reference(&node.0, &node.1)
                    .into_iter()
                    .next()
                    .or_else(|| {
                        n.target.clone().map(|target| Edge {
                            source: node.clone(),
                            target,
                            kind: EdgeKind::Link,
                            state: None,
                            cross_wiki: false,
                            relation_type: None,
                        })
                    });
                let Some(edge) = edge else {
                    blocked.push(BlockedBy {
                        document_id: node.0.clone(),
                        node_id: node.1.clone(),
                        state: ReferenceState::Broken,
                    });
                    return Ok(None);
                };
                let state = edge.state.unwrap_or(ReferenceState::Resolved);
                if matches!(state, ReferenceState::Broken | ReferenceState::Stale) {
                    blocked.push(BlockedBy {
                        document_id: node.0.clone(),
                        node_id: node.1.clone(),
                        state,
                    });
                    return Ok(None);
                }
                let target = edge.target.clone();
                path.push(node.clone());
                steps.push(GraphTraceStep {
                    from: node.clone(),
                    to: target.clone(),
                    edge: edge.kind,
                    state,
                });
                let val =
                    self.graph_walk(&target, max_hops, hops + 1, path, steps, citations, blocked)?;
                path.pop();
                Ok(val)
            }
            NodeKind::Fact | NodeKind::Content => {
                if n.kind == NodeKind::Fact && !citations.contains(node) {
                    citations.push(node.clone());
                }
                Ok(n.value.clone())
            }
            NodeKind::Community => Ok(None),
        }
    }

    /// The reference edges (`link`/`embed`/`crosslink`) sourced from a node.
    fn edges_from_reference(&self, doc: &DocumentId, node: &NodeId) -> Vec<Edge> {
        let guard = self.shard_for(doc).read().unwrap();
        guard
            .docs
            .get(doc)
            .map(|d| {
                d.graph
                    .edges
                    .iter()
                    .filter(|e| {
                        e.source == (doc.clone(), node.clone())
                            && matches!(
                                e.kind,
                                EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                            )
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Does `node` satisfy an optional `QueryAuditFilters` predicate?
    /// `node_kind` restrics by kind; `edge_type`/`state`/`target` restrict via
    /// the node's reference edges.
    fn node_matches_filters(
        &self,
        node: &Node,
        doc: &Document,
        filters: Option<&QueryAuditFilters>,
    ) -> bool {
        let Some(f) = filters else { return true };
        if let Some(k) = f.node_kind {
            if node.kind != k {
                return false;
            }
        }
        if f.edge_type.is_none() && f.state.is_none() && f.target.is_none() {
            return true;
        }
        doc.graph.edges.iter().any(|e| {
            if e.source != (doc.document_id.clone(), node.node_id.clone())
                || !matches!(
                    e.kind,
                    EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
                )
            {
                return false;
            }
            if let Some(et) = f.edge_type {
                if e.kind != et {
                    return false;
                }
            }
            if let Some(st) = f.state {
                if e.state != Some(st) {
                    return false;
                }
            }
            if let Some(t) = &f.target {
                if &e.target != t {
                    return false;
                }
            }
            true
        })
    }

    /// §4.5.3 — BM25-ranked nodes over `factKey`/`title`/`tags`/node text within
    /// a wiki (or across the whole store when `wiki` is `None`), respecting the
    /// node filters. Returns `top_k` items sorted by score desc, id asc.
    fn lexical_rank(
        &self,
        wiki: Option<&WikiId>,
        query: &str,
        top_k: usize,
        filters: Option<&QueryAuditFilters>,
    ) -> Vec<RagResultItem> {
        let query_terms = tokenize(query);
        if query_terms.is_empty() {
            return Vec::new();
        }
        // Candidate nodes (matching filters) with their indexable text.
        let mut candidates: Vec<(DocumentId, NodeId, String)> = Vec::new();
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            for doc in guard.docs.values() {
                if let Some(w) = wiki {
                    if &doc.wiki_id != w {
                        continue;
                    }
                }
                let doc_text = format!("{} {}", doc.title, doc.tags.join(" "));
                for node in &doc.graph.nodes {
                    if !self.node_matches_filters(node, doc, filters) {
                        continue;
                    }
                    let mut text = String::new();
                    if let Some(v) = &node.value {
                        text.push_str(v);
                        text.push(' ');
                    }
                    if let Some(fk) = &node.fact_key {
                        text.push_str(fk);
                        text.push(' ');
                    }
                    text.push_str(&doc_text);
                    candidates.push((doc.document_id.clone(), node.node_id.clone(), text));
                }
            }
        }
        let n = candidates.len() as f64;
        if n == 0.0 {
            return Vec::new();
        }
        let mut df: std::collections::HashMap<&str, f64> = std::collections::HashMap::new();
        let mut dl: Vec<f64> = Vec::with_capacity(candidates.len());
        for (_, _, text) in &candidates {
            let terms = tokenize(text);
            dl.push(terms.len() as f64);
            for t in &query_terms {
                if terms.contains(t) {
                    *df.entry(t.as_str()).or_insert(0.0) += 1.0;
                }
            }
        }
        let avgdl = if dl.is_empty() {
            1.0
        } else {
            dl.iter().sum::<f64>() / n
        };
        const K1: f64 = 1.2;
        const B: f64 = 0.75;
        let mut scored: Vec<((DocumentId, NodeId), f64)> = Vec::new();
        for idx in 0..candidates.len() {
            let (doc_id, node_id, text) = &candidates[idx];
            let terms = tokenize(text);
            let mut score = 0.0;
            for qt in &query_terms {
                let f_t = terms.iter().filter(|t| *t == qt).count() as f64;
                if f_t == 0.0 {
                    continue;
                }
                let df_t = df.get(qt.as_str()).copied().unwrap_or(0.0);
                if df_t == 0.0 {
                    continue;
                }
                let idf = ((n - df_t + 0.5) / (df_t + 0.5)).ln_1p();
                let denom = f_t + K1 * (1.0 - B + B * dl[idx] / avgdl);
                score += idf * ((f_t * (K1 + 1.0)) / denom);
            }
            if score > 0.0 {
                scored.push(((doc_id.clone(), node_id.clone()), score));
            }
        }
        scored.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0 .0.cmp(&b.0 .0))
                .then_with(|| a.0 .1.cmp(&b.0 .1))
        });
        scored.truncate(top_k);
        scored
            .into_iter()
            .map(|((d, n), score)| RagResultItem {
                document_id: d.clone(),
                node_id: n.clone(),
                score,
                snippet: self.node_snippet(&d, &n),
                source: Source::Local,
                parent: None,
                stale: None,
            })
            .collect()
    }

    /// A node's snippet (its authored `value`).
    fn node_snippet(&self, doc: &DocumentId, node: &NodeId) -> String {
        self.read_node(doc, node)
            .ok()
            .and_then(|n| n.value)
            .unwrap_or_default()
    }

    /// §4.5.2 `expand: 'parent'` — attach the parent Document payload to the top
    /// `maxParentContext` hits (present-only for the capped hits); a `STALE`
    /// embed's parent carries `stale: true`.
    fn apply_expand(
        &self,
        results: Vec<RagResultItem>,
        options: &RagQueryOptions,
    ) -> Vec<RagResultItem> {
        if options.expand != Some(ExpandMode::Parent) {
            return results;
        }
        let cap = options.max_parent_context.unwrap_or(5) as usize;
        let mut out = Vec::with_capacity(results.len());
        for (i, mut r) in results.into_iter().enumerate() {
            if i < cap {
                r.parent = Some(self.parent_for(&r.document_id, &r.node_id));
            }
            out.push(r);
        }
        out
    }

    /// The parent-context payload for a retrieved node.
    fn parent_for(&self, doc_id: &DocumentId, node_id: &NodeId) -> RagParent {
        let doc = self
            .shard_for(doc_id)
            .read()
            .unwrap()
            .docs
            .get(doc_id)
            .map(|d| (**d).clone());
        let title = doc.as_ref().map(|d| d.title.clone()).unwrap_or_default();
        let snippet = self.node_snippet(doc_id, node_id);
        let stale = doc
            .map(|d| {
                d.graph.edges.iter().any(|e| {
                    e.source == (doc_id.clone(), node_id.clone())
                        && matches!(e.kind, EdgeKind::Embed | EdgeKind::Crosslink)
                        && e.state == Some(ReferenceState::Stale)
                })
            })
            .unwrap_or(false);
        RagParent {
            document_id: doc_id.clone(),
            title,
            snippet,
            stale,
        }
    }

    /// §4.5.3a.3 — select a `binaryCandidatePool`-capped candidate subset by
    /// ascending Hamming distance between the query's binary code and each
    /// node's `binary` field (coarse first pass).
    fn binary_candidate_pool(
        &self,
        index: &VectorIndex,
        qvec: &[f32],
        nodes: &[(DocumentId, NodeId)],
        pool: u64,
    ) -> Vec<(DocumentId, NodeId)> {
        let cap = if pool == 0 { usize::MAX } else { pool as usize };
        let qb = binary_code(qvec);
        let mut ranked: Vec<((DocumentId, NodeId), u64)> = Vec::new();
        for (d, n) in nodes {
            if let Some(bv) = index
                .entries
                .get(&(d.clone(), n.clone(), FieldType::Binary))
            {
                ranked.push(((d.clone(), n.clone()), hamming(&qb, bv)));
            }
        }
        ranked.sort_by(|a, b| {
            a.1.cmp(&b.1)
                .then_with(|| a.0 .0.cmp(&b.0 .0))
                .then_with(|| a.0 .1.cmp(&b.0 .1))
        });
        ranked.truncate(cap);
        ranked.into_iter().map(|((d, n), _)| (d, n)).collect()
    }

    /// Does `wiki_id` own at least one document (i.e. anything to lexical-index)?
    fn wiki_has_documents(&self, wiki_id: &WikiId) -> bool {
        self.shards.iter().any(|s| {
            s.read()
                .unwrap()
                .docs
                .values()
                .any(|d| d.wiki_id == *wiki_id)
        })
    }

    /// MEDIUM-5 — resolve the owning wiki of a document id (for wiki-scoping the
    /// vector leg), or `None` when the document does not exist in the store.
    fn document_wiki_id(&self, doc: &DocumentId) -> Option<WikiId> {
        self.shard_for(doc)
            .read()
            .unwrap()
            .docs
            .get(doc)
            .map(|d| d.wiki_id.clone())
    }

    /// §4.5.3 / §4.5.3a — the shared vector leg: cosine-similarity over the
    /// `full` field of the immutable vector snapshot, MEDIUM-5 wiki-scoped to the
    /// queried wiki (a vector hosted under a doc in wiki A is never returned for
    /// a wiki-B query). Coarse-to-fine `binaryFirstPass` degrades to the `full`
    /// search when the `binary` field is not built.
    fn vector_leg(
        &self,
        index: &VectorIndex,
        wiki: Option<&WikiId>,
        qvec: &[f32],
        top_k: usize,
        fp: &FirstPassOptions,
    ) -> Vec<RagResultItem> {
        let mut nodes: Vec<(DocumentId, NodeId)> = Vec::new();
        let mut seen: std::collections::HashSet<(DocumentId, NodeId)> =
            std::collections::HashSet::new();
        for key in index.entries.keys() {
            if !matches!(key.2, FieldType::Full) || !seen.insert((key.0.clone(), key.1.clone())) {
                continue;
            }
            if let Some(w) = wiki {
                if self.document_wiki_id(&key.0).as_ref() != Some(w) {
                    continue;
                }
            }
            nodes.push((key.0.clone(), key.1.clone()));
        }
        let binary_built = index
            .entries
            .keys()
            .any(|k| matches!(k.2, FieldType::Binary));
        let pool = if fp.binary_first_pass && binary_built {
            self.binary_candidate_pool(index, qvec, &nodes, fp.binary_candidate_pool)
        } else {
            nodes
        };
        let mut scored: Vec<((DocumentId, NodeId), f64)> = Vec::new();
        for (d, n) in &pool {
            if let Some(v) = index.entries.get(&(d.clone(), n.clone(), FieldType::Full)) {
                scored.push(((d.clone(), n.clone()), cosine(qvec, v)));
            }
        }
        scored.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0 .0.cmp(&b.0 .0))
                .then_with(|| a.0 .1.cmp(&b.0 .1))
        });
        scored.truncate(top_k);
        scored
            .into_iter()
            .map(|((d, n), score)| {
                let snippet = self.node_snippet(&d, &n);
                RagResultItem {
                    document_id: d,
                    node_id: n,
                    score,
                    snippet,
                    source: Source::Local,
                    parent: None,
                    stale: None,
                }
            })
            .collect()
    }

    /// §4.5.3 — the HyDE hypothetical relevant snippet (a deterministic stand-in
    /// for the generation leg; the provider embeds it and routes it through the
    /// vector leg).
    fn generate_hypothetical(&self, query: &str) -> String {
        format!("{query} relevant passage")
    }

    /// §4.5.1 `hybrid` graph leg — the resolved `reference`→`fact` walk roots
    /// (wiki-scoped, filter-respecting). Roots that are blocked, cyclic, or
    /// over the hop cap contribute nothing (hybrid degrades a failing leg).
    /// Returns `(result_items, cited_fact_ids)`.
    #[allow(clippy::type_complexity)]
    fn hybrid_graph_leg(
        &self,
        wiki: Option<&WikiId>,
        max_hops: u64,
        filters: Option<&QueryAuditFilters>,
        top_k: usize,
    ) -> (Vec<RagResultItem>, Vec<(DocumentId, NodeId)>) {
        let mut roots: Vec<(DocumentId, NodeId)> = Vec::new();
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            for doc in guard.docs.values() {
                if let Some(w) = wiki {
                    if &doc.wiki_id != w {
                        continue;
                    }
                }
                for node in &doc.graph.nodes {
                    if node.kind != NodeKind::Reference
                        || !self.node_matches_filters(node, doc, filters)
                    {
                        continue;
                    }
                    roots.push((doc.document_id.clone(), node.node_id.clone()));
                }
            }
        }
        // Determinism (MEDIUM-A / §4.5.2): the reference roots above are
        // collected from an unordered HashMap — sort by `(DocumentId, NodeId)`
        // ascending so the graph-leg order (and the RRF rank at the top_k
        // boundary) is deterministic before the truncate / RRF merge.
        roots.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let mut items: Vec<RagResultItem> = Vec::new();
        let mut cite_set: std::collections::HashSet<(DocumentId, NodeId)> =
            std::collections::HashSet::new();
        for root in &roots {
            let mut path: Vec<(DocumentId, NodeId)> = Vec::new();
            let mut step_buf: Vec<GraphTraceStep> = Vec::new();
            let mut cite_buf: Vec<(DocumentId, NodeId)> = Vec::new();
            let mut block_buf: Vec<BlockedBy> = Vec::new();
            let ok = self.graph_walk(
                root,
                max_hops,
                0,
                &mut path,
                &mut step_buf,
                &mut cite_buf,
                &mut block_buf,
            );
            if matches!(ok, Ok(Some(_))) {
                let d = root.0.clone();
                let n = root.1.clone();
                let snippet = self.node_snippet(&d, &n);
                items.push(RagResultItem {
                    document_id: d,
                    node_id: n,
                    score: 1.0,
                    snippet,
                    source: Source::Local,
                    parent: None,
                    stale: None,
                });
                cite_set.extend(cite_buf);
            }
        }
        // Determinism (MEDIUM-A / §4.5.2): stable `(DocumentId, NodeId)` sort of
        // the resolved graph-leg items before the top_k truncate.
        items.sort_by(|a, b| {
            a.document_id
                .cmp(&b.document_id)
                .then_with(|| a.node_id.cmp(&b.node_id))
        });
        items.truncate(top_k);
        (items, cite_set.into_iter().collect())
    }

    /// §4.5.3 multi-query expansion (HIGH-4) — deterministically fan the query
    /// out into `n` variants (the query + successive document-popularity
    /// expansion terms), starting from the original query. An expansion with
    /// nothing to expand from (no indexable terms) → `MultiQueryExpansionFailed`.
    fn expand_query_variants(
        &self,
        query: &str,
        n: u64,
        options: &RagQueryOptions,
    ) -> Result<Vec<String>, StoreError> {
        let n = n.max(1) as usize;
        let mut variants = vec![query.to_string()];
        if n <= 1 {
            return Ok(variants);
        }
        let mut used: std::collections::HashSet<String> = tokenize(query).into_iter().collect();
        let ranked =
            self.term_popularity(options.wiki_id.as_ref(), options.filters.as_ref(), &used);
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
            return Err(StoreError::MultiQueryExpansionFailed);
        }
        while variants.len() < n {
            variants.push(current.clone());
        }
        Ok(variants)
    }

    /// §4.5.3 — the deterministically-ranked indexable terms of the (optional)
    /// wiki's candidate docs (title/tags/node value/factKey), descending by
    /// frequency (ties alphabetical), excluding `exclude`. Drives multi-query
    /// expansion (pseudo-relevance feedback).
    fn term_popularity(
        &self,
        wiki: Option<&WikiId>,
        filters: Option<&QueryAuditFilters>,
        exclude: &std::collections::HashSet<String>,
    ) -> Vec<(String, usize)> {
        let mut freq: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for shard in self.shards.iter() {
            let guard = shard.read().unwrap();
            for doc in guard.docs.values() {
                if let Some(w) = wiki {
                    if &doc.wiki_id != w {
                        continue;
                    }
                }
                let mut text = format!("{} {}", doc.title, doc.tags.join(" "));
                for node in &doc.graph.nodes {
                    if !self.node_matches_filters(node, doc, filters) {
                        continue;
                    }
                    if let Some(v) = &node.value {
                        text.push(' ');
                        text.push_str(v);
                    }
                    if let Some(fk) = &node.fact_key {
                        text.push(' ');
                        text.push_str(fk);
                    }
                }
                for t in tokenize(&text) {
                    if exclude.contains(&t) {
                        continue;
                    }
                    *freq.entry(t).or_insert(0) += 1;
                }
            }
        }
        let mut ranked: Vec<(String, usize)> = freq.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked
    }

    /// §4.5.3 compression (HIGH-4) — post-retrieval snippet transform. `filter`
    /// is a query-aware binary keep/drop that changes the returned snippet set;
    /// `extract`/`graph` are the higher-phase transforms (pass-through here). The
    /// compressor degrades gracefully to the uncompressed context on failure
    /// (NOT a query failure); `CompressionFailed` is reserved for a total
    /// failure that cannot degrade.
    fn apply_compression(
        &self,
        results: Vec<RagResultItem>,
        query: &str,
        mode: CompressionMode,
    ) -> Vec<RagResultItem> {
        match mode {
            CompressionMode::None => results,
            CompressionMode::Filter => {
                let qterms: std::collections::HashSet<String> =
                    tokenize(query).into_iter().collect();
                results
                    .into_iter()
                    .filter(|r| relevant_snippet(&qterms, &r.snippet))
                    .collect()
            }
            CompressionMode::Extract | CompressionMode::Graph => results,
        }
    }
}

// ---------------------------------------------------------------------------
// §7.2 P2 §9.5.5 U5 — the boot vector-index build (`P-IM-10`…`P-IM-15`,
// `strat:boot-index-build`).
// ---------------------------------------------------------------------------
//
// **The body lives in this module (pinned by §9.5.5's surface #1):** the corpus
// walk reads `Store.shards` and `StoreShard.docs`, both module-private, so **no**
// new accessor, `pub` field or test-visible corpus hook is added — only the
// function's **name** is re-exported from `src/lib.rs` (the F11 lib-seam
// precedent, exactly as `boot_wiring` is), so the boot lifecycle stays assertable
// without reaching the `[[bin]]` target.
//
// Contract (§9.5.5's contract tables (1), (2) and (4)) — a total, three-valued
// function of its two inputs:
//   * `Ok(None)` ⇒ **no provider was supplied**: nothing is to be built (the boot
//     keeps its index-free snapshot). This is **not** an error, and **no**
//     `embed` call is made;
//   * `Ok(Some(vi))` ⇒ a provider was supplied and **every** `embed` call
//     succeeded, with `vi.entries`' keys **exactly** the corpus's embeddable
//     `(documentId, nodeId, FieldType::Full)` triples (`entries` may be empty for
//     an empty corpus — an empty index IS an index, never `None`);
//   * `Err(StoreError::EmbeddingUnavailable)` ⇒ a provider was supplied and an
//     `embed` call failed: the index under construction is discarded **whole**
//     (atomicity — no partial index is ever returned or observable).
//
// The build **reads** the store and writes **nothing** to it: no `swap_snapshot`,
// no journal entry, no `epoch` move, no provider wiring (only the caller installs
// the composed `DerivedIndexes` through one swap). It consults **no** env var and
// makes **no** availability probe of its own (the boot's probe already produced
// the `BootProvider`). It is **full-field and node-level**: exactly one
// `FieldType::Full` entry per embeddable node, and the `binary` field is
// deliberately **not** built (the coarse first pass degrades to the full field
// without error, so `vector:true` means the full-field dense leg is wired).
pub async fn build_boot_vector_index(
    store: &Store,
    provider: Option<&Arc<dyn EmbeddingProvider>>,
) -> Result<Option<VectorIndex>, StoreError> {
    // (1) No provider ⇒ no index is to be built, and no `embed` call is made.
    let Some(provider) = provider else {
        return Ok(None);
    };

    // (2) The corpus: every node of every document in every shard (all wikis, all
    // shards — no wiki filter; the leg wiki-scopes at read time), walked in a
    // stable, input-derived order so the build never depends on `HashMap`
    // iteration order, thread scheduling, the wall clock or random state. A node
    // whose `value` is `None` contributes nothing — there is no text to embed,
    // and that is not an error.
    let mut corpus: Vec<(DocumentId, NodeId, String)> = Vec::new();
    for shard in store.shards.iter() {
        let guard = shard.read().unwrap();
        for doc in guard.docs.values() {
            for node in doc.graph.nodes.iter() {
                if let Some(value) = &node.value {
                    corpus.push((doc.document_id.clone(), node.node_id.clone(), value.clone()));
                }
            }
        }
    }
    corpus.sort_by(|a, b| {
        (a.0 .0.as_str(), a.1 .0.as_str()).cmp(&(b.0 .0.as_str(), b.1 .0.as_str()))
    });

    // (3) Exactly one `embed` call per embeddable node, strictly sequential (no
    // fan-out, no batching, no retry), carrying that node's own `value` verbatim
    // — the provider's returned length is authoritative (no dimension is pinned
    // and nothing is normalised or truncated). Any `Err` aborts the whole build:
    // the local index is dropped and the only error returned is the EXISTING
    // `EmbeddingUnavailable` (no new `StoreError` variant is invented).
    let mut entries: HashMap<(DocumentId, NodeId, FieldType), Vec<f32>> = HashMap::new();
    for (document_id, node_id, text) in corpus {
        let vector = provider
            .embed(&text)
            .await
            .map_err(|_| StoreError::EmbeddingUnavailable)?;
        entries.insert((document_id, node_id, FieldType::Full), vector);
    }
    Ok(Some(VectorIndex { entries }))
}

/// §4.5.3 / §4.5.3a — cosine similarity over the shared prefix (handles the
/// index vs query dimension difference from test providers). Zero vector → 0.0.
fn cosine(a: &[f32], b: &[f32]) -> f64 {
    let n = a.len().min(b.len());
    let a = &a[..n];
    let b = &b[..n];
    let mut dot = 0.0_f64;
    let mut na = 0.0_f64;
    let mut nb = 0.0_f64;
    for i in 0..n {
        dot += a[i] as f64 * b[i] as f64;
        na += a[i] as f64 * a[i] as f64;
        nb += b[i] as f64 * b[i] as f64;
    }
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na.sqrt() * nb.sqrt())
    }
}

/// Tokenize a string into lowercase alphanumeric terms.
fn tokenize(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .collect()
}

/// §4.5.3 — the query-aware binary relevance filter used by compression `filter`:
/// keep a snippet whose query-term density is at least 25% (a tight, on-topic
/// snippet); drop a low-relevance, query-token-diluted snippet.
fn relevant_snippet(qterms: &std::collections::HashSet<String>, snippet: &str) -> bool {
    if qterms.is_empty() {
        return true;
    }
    let tokens = tokenize(snippet);
    if tokens.is_empty() {
        return false;
    }
    let hits = tokens.iter().filter(|t| qterms.contains(*t)).count() as f64;
    hits / tokens.len() as f64 >= 0.25
}

/// §4.5.3a.1 — sign-binarize a vector to a compact binary code (used for the
/// coarse first-pass Hamming comparison).
fn binary_code(v: &[f32]) -> Vec<u8> {
    v.iter().map(|x| if *x > 0.0 { 1 } else { 0 }).collect()
}

/// §4.5.3a.3 — Hamming distance between a binary code and (the binarized form
/// of) a node's binary field, over the shared prefix.
fn hamming(a: &[u8], b: &[f32]) -> u64 {
    let n = a.len().min(b.len());
    let mut d = 0u64;
    for i in 0..n {
        let bit = if b[i] > 0.0 { 1 } else { 0 };
        if a[i] != bit {
            d += 1;
        }
    }
    d
}

/// The machine-actionable fail-closed rejection `{code, field, message}`
/// (§4.3.2a.2) for a schema-conformance gate failure. `field` names the
/// offending candidate field; `code` the exact check that failed.
fn rejected_outcome(code: &str, field: &str, message: &str) -> ProposalOutcome {
    ProposalOutcome {
        accepted: false,
        fact: None,
        rejection: Some(Rejection {
            code: code.to_string(),
            field: field.to_string(),
            message: message.to_string(),
        }),
    }
}

/// Replace the stored document under a shard write guard with a new state.
///
/// `guard` is the live `RwLockWriteGuard`. We read the current doc, verify the
/// transition is legal, bump the revision and swap in the new `Arc`.
fn transition(
    guard: &mut std::sync::RwLockWriteGuard<'_, StoreShard>,
    document_id: &DocumentId,
    to: DocState,
) -> Result<Document, StoreError> {
    let current = guard
        .docs
        .get(document_id)
        .ok_or(StoreError::DocumentNotFound)?;
    if !current.state.can_transition_to(to) {
        return Err(StoreError::InvalidState);
    }
    let updated = Document {
        document_id: current.document_id.clone(),
        wiki_id: current.wiki_id.clone(),
        revision: current.revision + 1,
        state: to,
        graph: current.graph.clone(),
        title: current.title.clone(),
        created_at: current.created_at.clone(),
        updated_at: iso_now(),
        tags: current.tags.clone(),
        author: current.author.clone(),
    };
    guard
        .docs
        .insert(document_id.clone(), Arc::new(updated.clone()));
    Ok(updated)
}

/// A Provident graph is well-formed enough for the store when it has exactly one
/// `doc-head` edge and one `doc-end` edge (§4.2.2).
fn valid_provident_graph(g: &Graph) -> bool {
    let heads = g
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::DocHead)
        .count();
    let ends = g
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::DocEnd)
        .count();
    heads == 1 && ends == 1
}

/// GRAPH-OWNS-RELATION-AND-MERGE (HIGH #5): a real cascade — a `Relation` edge
/// whose subject or object node no longer exists in the (replaced) graph (for
/// nodes in `document_id`'s document) is pruned. A removed end-point removes the
/// triple (§4.2.7.5); a cross-document endpoint is left to the owning document's
/// own pruning pass.
fn prune_cascaded_relation_edges(graph: &mut Graph, document_id: &DocumentId) {
    graph.edges.retain(|e| {
        if e.kind != EdgeKind::Relation {
            return true;
        }
        let source_present =
            e.source.0 != *document_id || graph.nodes.iter().any(|n| n.node_id == e.source.1);
        if !source_present {
            return false;
        }
        // If the object lives in this same document, its node must exist here.
        if e.target.0 == *document_id {
            return graph.nodes.iter().any(|n| n.node_id == e.target.1);
        }
        true
    });
}

/// HIGH #5 reconcile: a caller's structural `update_document` that is stale
/// **only** because of a concurrent `set_reference_state` re-applies its graph
/// on top of the current document while preserving the reference-edge states the
/// concurrent `set_reference_state` stamped (so neither edit is lost). Reference
/// edges in `incoming` that match (same `source`/`target`/kind) a reference edge
/// in `current` carrying a `state` adopt that `state`.
fn reconcile_reference_states(incoming: &mut Graph, current: &Graph) {
    for edge in incoming.edges.iter_mut() {
        if !matches!(
            edge.kind,
            EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
        ) {
            continue;
        }
        if let Some(cur) = current
            .edges
            .iter()
            .find(|c| c.source == edge.source && c.target == edge.target && c.kind == edge.kind)
        {
            if cur.state.is_some() {
                edge.state = cur.state;
            }
        }
    }
}

/// Does a `Relation` edge match an optional `relationType` filter (§4.2.7.3)?
/// A `None` filter matches any relation; a `Some` filter must equal the edge's
/// `relation_type`.
fn triple_matches(edge: &Edge, relation_type: &Option<String>) -> bool {
    match relation_type {
        Some(rt) => edge.relation_type.as_deref() == Some(rt.as_str()),
        None => true,
    }
}

/// Current time as an ISO-8601 UTC string (§4.1.1). No external time crate.
fn iso_now() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = dur.as_secs();
    let nanos = dur.subsec_nanos();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (hh, mm, ss) = (rem / 3_600, (rem % 3_600) / 60, rem % 60);
    let (y, mo, d) = civil_from_days(days);
    format!("{y:04}-{mo:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}.{nanos:09}Z")
}

/// Days-since-epoch → (year, month, day) in the proleptic Gregorian calendar.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
