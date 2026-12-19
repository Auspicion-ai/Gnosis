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
//! - **ARC-SHARED-ENGINE** — the store is shared as `Arc<Store>` (the relate
//!   adapter) across tokio tasks. The `RagStore` trait methods below return `Send`
//!   futures so they can be `tokio::spawn`-ed. (U8, `relate-cutover-spec.md` §20:
//!   the legacy engine that first realized this contract is retired.)

use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;

/// D-D1 — the durable store (§2–§2.15): the configuration value, the open
/// taxonomy, the atomic commit, recover-or-refuse `open`, the retention floor's
/// persistence, and the **one** lib-visible seam (`open_store`). **D-3
/// (`relate-cutover-spec.md` §13):** the persisted derived cache and its
/// validation key are retired. Declared here so it reaches the private fields the
/// constructor discipline needs (§2.5).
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
    /// **C4b (H1)** — the fact this document attests, as `(wiki, fact_key)`.
    /// Written **only** by `approveFact`; absent on every ordinary document, so
    /// its serialization is unchanged (`skip_serializing_if`). The read's
    /// attestation projection requires the binding, never the tags alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_wiki: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_fact: Option<String>,
    /// **C4b (M2)** — the approval's own caller and `authorship`, stored at
    /// creation. The read block reports these, never the live fact row's later
    /// writer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_caller: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_authorship_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_authorship_authority: Option<String>,
    /// **C4b (M3)** — the replaced coordinate and the replaced row's own
    /// provenance: the audit record of what the approval superseded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_replaced_document: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_replaced_node: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_prior_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_prior_authority: Option<String>,
    /// **C4b (M3)** — the operator's reason as a durable field (the content node
    /// also carries it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attests_reason: Option<String>,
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
    /// **ER-01 E1 — additive home filter.** When present, a fact is included
    /// only if its **home** document is this `documentId` (the fact's own
    /// `document_id`, never a cited document). `None` means "no home filter".
    pub document_id: Option<DocumentId>,
    /// **ER-01 E1 — additive reverse filter (document).** When present, a fact
    /// is included only if at least one citation names a node of this
    /// `documentId` (the citation's document component equals it). `None` means
    /// "no reverse filter".
    pub cited_document_id: Option<DocumentId>,
    /// **ER-01 E1 — additive reverse filter (exact chunk).** When present (the
    /// cited document must also be present), a fact is included only if its
    /// citation set contains this exact `(cited_document_id, cited_node_id)`
    /// pair. A node without a document is `ValidationError` (the cited pair is
    /// the only meaningful reading). `None` means "any node of the cited
    /// document".
    pub cited_node_id: Option<NodeId>,
}

/// `listFacts` return shape `{items, total, page, pageSize}` (§4.5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactList {
    pub items: Vec<Fact>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

/// **C4 — the attestation record** a fiat approval materializes
/// (`docs/specs/commit-batched-writes-review.md` §12 decision 2, §12.2).
///
/// An approval is **not** a waiver flag: it creates a real document (the
/// attestation) in the fact's wiki and re-points the fact's invalidated home or
/// citation to that document's content node, so the fact has a valid, auditable
/// coordinate ("the operator asserts the fact by fiat"). The record is the
/// document + its content node; this type is the **read projection** of that
/// pair (the reason is the node's value, `at` the document's `created_at`), kept
/// out of [`Fact`] so the fact value type gains no second vocabulary.
///
/// **C4b (H1/M2/M3) — the record is bound, not tagged.** The projection carries
/// the fact's `(wiki_id, fact_key)` (written only by the approval), the
/// approval's stored `caller`/`authorship`, and the `replaced` coordinate. A
/// caller-supplied `attestation` tag and a different fact's attested coordinate
/// are both inert: `attestation_of` matches on the fact's own `(wiki, key)`.
///
/// **A fiat approval does not satisfy a future `should have` requirement**
/// (§12.2): the attestation clears the **hard** requirement (the coordinate
/// exists and is auditable) and leaves the fact flagged as pending the stronger
/// grounding, which this pass does not implement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attestation {
    /// The attestation document (a real `:Doc` in the fact's wiki).
    pub document_id: DocumentId,
    /// The attestation content node inside that document — the fact's new
    /// coordinate (its home, or the replaced citation).
    pub node_id: NodeId,
    /// The operator's stated reason (the content node's value; also in the
    /// document's title and in the record's `attests_reason`).
    pub reason: String,
    /// The attestation document's `created_at` (the approval's timestamp).
    pub at: String,
    /// **C4b (H1)** — the binding: the fact this record attests. Only
    /// `approveFact` writes it; the read matches on the fact's own
    /// `(wiki, key)`, never on a tag or a coordinate alone.
    pub wiki_id: WikiId,
    pub fact_key: String,
    /// **C4b (M2)** — the approval's stored caller and authorship (the
    /// `authorship` is the value at approval time, not the live fact row's).
    pub caller: String,
    pub authorship: Authorship,
    /// **C4b (M3)** — the coordinate the approval replaced. `Some` for every
    /// approval this pass writes; `None` is the legacy/unknown shape.
    pub replaced: Option<AttestationCoordinate>,
}

/// **C4b (M3)** — one replaced fact coordinate, recovered from the attestation
/// document's stored `attests_replaced_*` pair and exposed additively in the
/// read block's `replaced` key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttestationCoordinate {
    pub document_id: DocumentId,
    pub node_id: NodeId,
}

/// `updateFact(factKey, {value, citations})` input (§4.3.2). Updates the value +
/// the (≥1) grounding set. The manual declaration still passes the deterministic
/// gate (§4.3.2a.3) and refreshes `updatedAt`. Empty `citations` →
/// `ValidationError` ("fact requires at least one citation").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateFactRequest {
    pub value: String,
    pub citations: Vec<(DocumentId, NodeId)>,
    /// **A3 (B2, 2026-12-18)** — the optional new **home node**. It must
    /// resolve inside the fact's *existing* home document (the store reads the
    /// fact first; a node of another document — and therefore another wiki — is
    /// the citation-miss `ValidationError`). `None` keeps the stored home.
    /// This is a re-point of the fact's home coordinate only; it never moves
    /// the fact to another document.
    #[serde(default)]
    pub node_id: Option<NodeId>,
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
/// **Wire (D-36):** the **request** keys are camelCase (`topK`, `maxHops`,
/// `maxParentContext`, `multiQuery`, `binaryFirstPass`, `binaryCandidatePool`,
/// `subTaskDag`, `wikiId`), decoded manually in `src/wire/query.rs`; the
/// **result** bodies are snake_case. See `engine-wire-contract.md` §17.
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
/// **Wire (D-36):** result items serialize with **snake_case** keys
/// (`document_id`, `node_id`, `score`, `snippet`, `source`, `parent`, `stale`).
/// The *request* options are camelCase (see `RagQueryOptions`); see
/// `engine-wire-contract.md` §17.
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
/// **Wire:** `{mode, engine, top_k, source}` (the inner `mode`/`source` are
/// PascalCase tokens); carried under the externally tagged `Flat`/`Vector`
/// variant. See `engine-wire-contract.md` §17.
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
/// **Wire (D-38):** externally tagged — `{"Flat":{…}}`, `{"Vector":{…}}`,
/// `{"Hybrid":{…}}`, `{"Graph":[…]}` — with PascalCase variant names and a
/// snake_case `top_k` inside the descriptor variants. See
/// `engine-wire-contract.md` §17. A flattened object is a contract amendment,
/// not a silent change.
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
///
/// **Wire (D-36/D-38):** the body is snake_case (`blocked_by` is present and
/// `null` when nothing blocked); `trace` is the externally tagged enum below,
/// so `payload.trace.mode` is not on the wrapper. See
/// `engine-wire-contract.md` §17.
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

// ---------------------------------------------------------------------------
// Store errors — mirrors the §4.1.3 / §6 fail-states
// ---------------------------------------------------------------------------

/// The store-level fail-states derived from §4.1.3, §4.1.4 and §6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// FS-1 — unknown `documentId`.
    DocumentNotFound,
    /// **ER-01 E1 — the map's 24th row, 404 `fact_not_found`.** An unknown
    /// `factKey` on the **wire** fact read (`GET /wikis/:id/facts/:fact_key`).
    /// The **in-process** `get_fact` keeps its canonical `DocumentNotFound`
    /// record (`src/relate/store.rs`; the canonical `getFact` fail-state); the
    /// wire route translates that one variant so a consumer can tell an unknown
    /// fact from an unknown document (the D-41 diagnosability argument). No
    /// other path produces this variant.
    FactNotFound,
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
    /// `'hybrid'` (or with `hyde: true`) when the embedding provider is
    /// **unreachable** (or refuses), and — R-2's usability law — when it answers
    /// with a non-finite or zero-norm vector. D-41 keeps this variant for the
    /// genuinely-unreachable/unusable provider; a **width** mismatch is the
    /// distinct `EmbeddingDimensionMismatch` below.
    EmbeddingUnavailable,
    /// **D-41 — the persisted store's vector width does not match the provider's
    /// width** (`docs/specs/provider-capability-spec.md` R-1; the third §11
    /// row's growth after `PersistenceUnavailable`). Both widths are carried so
    /// the operator sees *why* the vector leg refuses (e.g. *"stored vector
    /// width 16, provider width 768"*) instead of a blind "provider unreachable".
    /// The store's width is the **persisted** relate vector index's width
    /// (`vector.dimensions`); the provider's is the offending vector's length at
    /// the embedding boundary. HTTP 503 `embedding_dimension_mismatch`.
    EmbeddingDimensionMismatch { stored: usize, provider: usize },
    /// FS-14 (§4.5.3/§4.6.1) — **RESERVED (D-3 / C-6, `relate-cutover-spec.md`
    /// §4.2/§13).** The variant and its §11 row (`503
    /// "vector_index_unavailable"`) stay for wire stability and for the wire
    /// contract's closed 22-row map, but **no path in this tree produces it**:
    /// the legacy store serves an empty ANN when no index is installed, and the
    /// relate adapter's transactional ANN always exists.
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
            FactNotFound => "fact not found",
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
            // D-41: both widths are named, through the one authority below so
            // the wire `from_wire` inverse parses exactly what this emits.
            EmbeddingDimensionMismatch { stored, provider } => {
                return write!(
                    f,
                    "{}",
                    StoreError::dimension_mismatch_message(*stored, *provider)
                )
            }
            VectorIndexUnavailable => "vector index is not built (reserved: no producer)",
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

/// **D-41 — the one authority for the width-mismatch sentence.** `Display`
/// renders it and the wire reverse lookup (`from_wire`) parses it back, so the
/// message the operator sees and the message the decoder understands are the
/// same bytes; the widths travel in the error frame's `message` (the wire has no
/// structured width field, and the §11/§5 body shape stays unchanged).
const DIMENSION_MISMATCH_PREFIX: &str = "embedding dimension mismatch: stored vector width ";
const DIMENSION_MISMATCH_INFIX: &str = ", provider width ";

impl StoreError {
    /// The fixed width-mismatch sentence (`Display`'s text for
    /// [`StoreError::EmbeddingDimensionMismatch`]).
    pub fn dimension_mismatch_message(stored: usize, provider: usize) -> String {
        format!("{DIMENSION_MISMATCH_PREFIX}{stored}{DIMENSION_MISMATCH_INFIX}{provider}")
    }

    /// The strict inverse of [`Self::dimension_mismatch_message`]: the two
    /// widths, or `None` for any other text. Non-empty ASCII digits only (a
    /// leading `+` or whitespace is not the engine's own spelling).
    pub fn parse_dimension_mismatch_message(message: &str) -> Option<(usize, usize)> {
        let rest = message.strip_prefix(DIMENSION_MISMATCH_PREFIX)?;
        let (stored, rest) = rest.split_once(DIMENSION_MISMATCH_INFIX)?;
        let digits = |s: &str| {
            (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
                .then(|| s.parse::<usize>().ok())
                .flatten()
        };
        Some((digits(stored)?, digits(rest)?))
    }
}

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
    // Implemented by the relate adapter. Exact signatures/return shapes/fail-states
    // follow §4.2.5–§4.2.9.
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
    /// descriptor) can read the mapping back. GREEN — implemented by the relate adapter.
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
    /// by the relate adapter.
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
    ///
    /// **ER-02 W2 (dated amendment, 2026-12-17) — the optional home node.** The
    /// signature gains `node_id: Option<&NodeId>` immediately after the home
    /// `document_id` (`docs/specs/er-02-fact-lifecycle-review.md` C1, §9.1):
    /// `Some(n)` makes the fact live in node `n` of `document_id`, which must
    /// resolve there (`ValidationError` — the citation-miss class — otherwise);
    /// `None` keeps the derived `fact-<fact_key>` default byte-for-byte. The
    /// `Fact` value type itself is unchanged (the `last_seq` of C4 is a stored
    /// `:Fact` property, not a struct field).
    #[allow(clippy::too_many_arguments)]
    fn create_fact(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
    ) -> impl Future<Output = Result<Fact, StoreError>> + Send;

    // -----------------------------------------------------------------------
    // §4.3 — Fact/citation tracking surface (added by the §4.3 TestWriter,
    // GREEN now; derived from §4.3.1–§4.3.4 and implemented by the relate adapter).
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
    /// `EmbeddingUnavailable`; `LexicalIndexUnavailable`; `RerankerUnavailable`;
    /// `CompressionFailed`;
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
    /// `EmbeddingUnavailable` (provider unreachable). **D-3:** an absent index
    /// is an empty ANN (`Ok(vec![])`), never FS-14 (reserved). A
    /// `binaryFirstPass` when the `binary` field is not built **degrades to the
    /// `full`-field search`** (not an error).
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
