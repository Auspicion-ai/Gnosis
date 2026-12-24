//! Phase 4 pilot: a landed-signature facade used to run the landed suite's
//! document-store target against the adapter. It is deliberately **test-facing**
//! (the same async method names/arguments as the `RagStore` CRUD subset) so a
//! landed test body compiles with only its `Store` import swapped.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::{
    Authorship, CandidateFact, Community, CommunityContext, CommunityId, CommunityState,
    ConsistencyReferenceReport, CreateDocumentRequest, DeclareCommunityOptions, Document,
    DocumentId, DocumentList, Edge, EdgeKind, EmbeddingProvider, EngineState, EngineStatus,
    EngineSubsystems, Fact, FactList, FirstPassOptions, GetTriplesFilter, ListDocumentsFilter,
    ListFactsFilter, MergeFactsOptions, Node, NodeId, ProfileSummary, ProposalOutcome,
    QueryAuditEntry, QueryTriplesOptions, RagQueryOptions, RagResult, RagResultItem, RagStore,
    RagStream, ResolutionResult, ResolveEntitiesOptions, ResolveOptions, ResolvedFact, StoreError,
    Triple, TriplePattern, UpdateDocumentRequest, UpdateFactRequest, Wiki, WikiId,
};

use crate::relate::{ChangeRow, RelateStore, SpikeError, SpikeResult};

/// A `Store`-shaped facade over [`RelateStore`] for the ported suite.
pub struct PortStore {
    inner: RelateStore,
    provider: Mutex<Option<Arc<dyn EmbeddingProvider>>>,
    state: Mutex<EngineState>,
}

impl Default for PortStore {
    fn default() -> Self {
        Self::new()
    }
}

impl PortStore {
    /// The ported-suite fixture: an in-memory store at the phase-4 width. This
    /// is the ported tests' constructor, **not** the production boot path — the
    /// production constructors take the dimension explicitly (Q-5), so no
    /// silent default can poison the ANN.
    pub fn new() -> Self {
        Self::from_inner(RelateStore::open_memory(2).expect("adapter open"))
    }

    /// An in-memory adapter at the caller's dimension (the production shape).
    pub fn open_memory(dim: usize) -> SpikeResult<Self> {
        Ok(Self::from_inner(RelateStore::open_memory(dim)?))
    }

    /// A durable adapter at the caller's dimension.
    pub fn open_path(path: &str, dim: usize) -> SpikeResult<Self> {
        Ok(Self::from_inner(RelateStore::open_path(path, dim)?))
    }

    /// **Q-5, fail closed:** a fresh store's dimension comes from the provider
    /// at boot; with no provider there is no width, so opening fails rather
    /// than defaulting one (a wrong width poisons the ANN).
    pub fn open_memory_from_provider(dim: Option<usize>) -> Result<Self, StoreError> {
        let dim = dim.ok_or(StoreError::EmbeddingUnavailable)?;
        Ok(Self::from_inner(
            RelateStore::open_memory(dim).map_err(store_error)?,
        ))
    }

    fn from_inner(inner: RelateStore) -> Self {
        Self {
            inner,
            provider: Mutex::new(None),
            state: Mutex::new(EngineState::Unavailable),
        }
    }

    pub async fn create_wiki(&self, name: &str) -> Result<Wiki, StoreError> {
        self.inner.create_wiki(name).map_err(store_error)
    }

    /// **Test fixture only** — the sync form of [`Self::create_wiki`], so a
    /// synchronous lib test can create its wiki before a pre-OW-8 declaration.
    #[doc(hidden)]
    pub fn create_wiki_sync_for_test(&self, name: &str) -> Result<Wiki, StoreError> {
        self.inner.create_wiki(name).map_err(store_error)
    }

    /// **Test fixture only** — the sync form of the wiki list.
    #[doc(hidden)]
    pub fn list_wikis_sync_for_test(&self) -> Result<Vec<Wiki>, StoreError> {
        self.inner.list_wikis().map_err(store_error)
    }

    pub async fn create_document(
        &self,
        wiki_id: &WikiId,
        request: CreateDocumentRequest,
    ) -> Result<Document, StoreError> {
        self.inner
            .create_document(
                wiki_id,
                &request.title,
                request.tags.as_deref().unwrap_or(&[]),
                request.author.as_deref(),
            )
            .map_err(store_error)
    }

    pub async fn get_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.inner
            .get_document(document_id)
            .map_err(store_error)?
            .ok_or(StoreError::DocumentNotFound)
    }

    pub async fn update_document(
        &self,
        document_id: &DocumentId,
        request: UpdateDocumentRequest,
    ) -> Result<Document, StoreError> {
        self.inner
            .update_document_meta(
                document_id,
                &request.graph,
                &[],
                request.base_revision,
                request.title.as_deref(),
                request.tags.as_deref(),
            )
            .map_err(store_error)
    }

    pub async fn delete_document(&self, document_id: &DocumentId) -> Result<(), StoreError> {
        self.inner.delete_document(document_id).map_err(store_error)
    }

    pub async fn publish_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.inner
            .publish_document(document_id)
            .map_err(store_error)
    }

    pub async fn unpublish_document(
        &self,
        document_id: &DocumentId,
    ) -> Result<Document, StoreError> {
        self.inner
            .unpublish_document(document_id)
            .map_err(store_error)
    }

    pub async fn archive_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.inner
            .archive_document(document_id)
            .map_err(store_error)
    }

    pub async fn list_documents(
        &self,
        wiki_id: &WikiId,
        filter: &ListDocumentsFilter,
    ) -> Result<DocumentList, StoreError> {
        self.inner
            .list_documents(wiki_id, filter)
            .map_err(store_error)
    }

    pub async fn get_wiki(&self, wiki_id: &WikiId) -> Result<Wiki, StoreError> {
        self.inner.get_wiki(wiki_id).map_err(store_error)
    }

    pub async fn list_wikis(&self) -> Result<Vec<Wiki>, StoreError> {
        self.inner.list_wikis().map_err(store_error)
    }

    /// **ER-02 W2 (C1)** — `node_id` is the optional home node (it must resolve
    /// inside `document_id`; `None` keeps `fact-<fact_key>`).
    #[allow(clippy::too_many_arguments)]
    pub async fn create_fact(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&crate::NodeId>,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, crate::NodeId)],
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        self.inner
            .create_fact(
                wiki_id,
                document_id,
                node_id,
                fact_key,
                value,
                citations,
                authorship,
            )
            .map_err(store_error)
    }

    /// **ER-01W W1 (C-3)** — the served `createFact`: the fact and its own
    /// `:Change` row commit in one transaction, and the returned `u64` is that
    /// row's sequence (the route's `commitToken`, equal to the feed cursor).
    /// **ER-02 W2** — the optional home node is the row's `nodeIds` entry.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_fact_changed(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&crate::NodeId>,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, crate::NodeId)],
        authorship: &Authorship,
    ) -> Result<(Fact, u64), StoreError> {
        self.inner
            .create_fact_changed(
                wiki_id,
                document_id,
                node_id,
                fact_key,
                value,
                citations,
                authorship,
            )
            .map_err(store_error)
    }

    pub async fn get_fact(&self, wiki_id: &WikiId, fact_key: &str) -> Result<Fact, StoreError> {
        self.inner.get_fact(wiki_id, fact_key).map_err(store_error)
    }

    pub async fn list_facts(
        &self,
        wiki_id: &WikiId,
        filter: &ListFactsFilter,
    ) -> Result<FactList, StoreError> {
        self.inner.list_facts(wiki_id, filter).map_err(store_error)
    }

    /// **ER-01 E2** — the batched citation wiki resolution: one lookup for the
    /// page's distinct cited documents. A missing document is absent from the
    /// map (the caller projects `wiki_id: null`).
    pub async fn wiki_ids_for_documents(
        &self,
        document_ids: &[DocumentId],
    ) -> Result<HashMap<DocumentId, WikiId>, StoreError> {
        self.inner
            .wiki_ids_for_documents(document_ids)
            .map_err(store_error)
    }

    /// **C4** — the batched attestation lookup behind the fact read's additive
    /// block (§12 decision 2): one query pair for the page's candidate
    /// coordinates. A coordinate that is not an attestation is simply absent.
    pub async fn attestations_at(
        &self,
        coordinates: &[(DocumentId, NodeId)],
    ) -> Result<HashMap<(DocumentId, NodeId), crate::Attestation>, StoreError> {
        self.inner.attestations_at(coordinates).map_err(store_error)
    }

    pub async fn update_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        self.inner
            .update_fact(wiki_id, fact_key, request, authorship)
            .map_err(store_error)
    }

    /// **ER-02 W3 (C2/C4/C5)** — the served `updateFact`: the register's rules,
    /// the stored `last_seq` write and the `update_fact` `:Change` row in one
    /// transaction; the returned `u64` is the route's `commitToken`.
    pub async fn update_fact_changed(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
        precondition: Option<u64>,
    ) -> Result<(Fact, u64), StoreError> {
        self.inner
            .update_fact_changed(wiki_id, fact_key, request, authorship, precondition)
            .map_err(store_error)
    }

    /// **ER-02 W4 (C3/C5/C6)** — the served `deleteFact`: the retired fact row
    /// and the `delete_fact` `:Change` row in one transaction. The `Fact` is the
    /// retired projection; the `u64` is the route's `commitToken`.
    pub async fn delete_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        precondition: Option<u64>,
    ) -> Result<(Fact, u64), StoreError> {
        self.inner
            .delete_fact(wiki_id, fact_key, precondition)
            .map_err(store_error)
    }

    pub async fn propose_candidate_fact(
        &self,
        wiki_id: &WikiId,
        candidate: &CandidateFact,
        authorship: &Authorship,
    ) -> Result<ProposalOutcome, StoreError> {
        self.inner
            .propose_candidate_fact(wiki_id, candidate, authorship)
            .map_err(store_error)
    }

    pub async fn declare_community(
        &self,
        node_ids: &[(DocumentId, crate::NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> Result<Community, StoreError> {
        self.inner
            .declare_community(node_ids, options, authorship)
            .map_err(store_error)
    }

    pub async fn community_state(
        &self,
        community_id: &CommunityId,
    ) -> Result<CommunityState, StoreError> {
        self.inner
            .community_state(community_id)
            .map_err(store_error)
    }

    pub async fn re_derive_community(
        &self,
        community_id: &CommunityId,
    ) -> Result<Community, StoreError> {
        self.inner
            .re_derive_community(community_id)
            .map_err(store_error)
    }

    pub async fn re_sync_embed(
        &self,
        document_id: &DocumentId,
        node_id: &crate::NodeId,
    ) -> Result<Document, StoreError> {
        self.inner
            .re_sync_embed(document_id, node_id)
            .map_err(store_error)
    }

    pub async fn get_consistency_report(
        &self,
        wiki_id: &WikiId,
    ) -> Result<Vec<ConsistencyReferenceReport>, StoreError> {
        self.inner
            .get_consistency_report(wiki_id)
            .map_err(store_error)
    }

    pub async fn get_profile_summary(
        &self,
        wiki_id: &WikiId,
    ) -> Result<ProfileSummary, StoreError> {
        self.inner.get_profile_summary(wiki_id).map_err(store_error)
    }

    pub async fn edges_for_document(
        &self,
        document_id: &DocumentId,
    ) -> Result<Vec<Edge>, StoreError> {
        self.inner
            .edges_for_document(document_id)
            .map_err(store_error)
    }

    pub async fn edges_from(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> Result<Vec<Edge>, StoreError> {
        self.inner
            .edges_from(document_id, node_id)
            .map_err(store_error)
    }

    pub async fn edges_to(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> Result<Vec<Edge>, StoreError> {
        self.inner
            .edges_to(document_id, node_id)
            .map_err(store_error)
    }

    pub async fn edges_by_kind(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
        kind: EdgeKind,
    ) -> Result<Vec<Edge>, StoreError> {
        self.inner
            .edges_by_kind(document_id, node_id, kind)
            .map_err(store_error)
    }

    pub async fn doc_head_for_document(
        &self,
        document_id: &DocumentId,
    ) -> Result<Node, StoreError> {
        self.inner
            .doc_head_for_document(document_id)
            .map_err(store_error)
    }

    pub async fn set_reference_state(
        &self,
        document_id: &DocumentId,
        source: &NodeId,
        target: &NodeId,
        state: &str,
    ) -> Result<Edge, StoreError> {
        self.inner
            .set_reference_state(document_id, source, target, state)
            .map_err(store_error)
    }

    pub async fn add_triple(
        &self,
        subject: &(DocumentId, NodeId),
        relation: &str,
        object: &(DocumentId, NodeId),
        wiki_id: &WikiId,
    ) -> Result<Triple, StoreError> {
        self.inner
            .add_triple(subject, relation, object, wiki_id)
            .map_err(store_error)
    }

    pub async fn get_triples(
        &self,
        node: &(DocumentId, NodeId),
        options: &GetTriplesFilter,
    ) -> Result<Vec<Triple>, StoreError> {
        self.inner.get_triples(node, options).map_err(store_error)
    }

    pub async fn query_triples(
        &self,
        pattern: &TriplePattern,
        options: &QueryTriplesOptions,
    ) -> Result<Vec<Triple>, StoreError> {
        self.inner
            .query_triples(pattern, options)
            .map_err(store_error)
    }

    pub async fn resolve_entities(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> Result<ResolutionResult, StoreError> {
        self.inner
            .resolve_entities(entity_ids, options, authorship)
            .map_err(store_error)
    }

    pub async fn entity_alias_canonical(
        &self,
        entity: &(DocumentId, NodeId),
    ) -> Result<Option<(DocumentId, NodeId)>, StoreError> {
        self.inner
            .entity_alias_canonical(entity)
            .map_err(store_error)
    }

    pub async fn resolve_references(
        &self,
        roots: &[(DocumentId, NodeId)],
        options: &ResolveOptions,
    ) -> Result<Vec<ResolvedFact>, StoreError> {
        self.inner
            .resolve_references(roots, options)
            .map_err(store_error)
    }

    pub async fn get_community(&self, community_id: &CommunityId) -> Result<Community, StoreError> {
        self.inner.get_community(community_id).map_err(store_error)
    }

    pub async fn list_communities(&self, wiki_id: &WikiId) -> Result<Vec<Community>, StoreError> {
        self.inner.list_communities(wiki_id).map_err(store_error)
    }

    pub async fn update_community_summary(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> Result<Community, StoreError> {
        self.inner
            .update_community_summary(community_id, summary, authorship)
            .map_err(store_error)
    }

    pub fn set_engine_state(&self, state: EngineState) {
        *self.state.lock().unwrap() = state;
    }

    pub fn set_embedding_provider(&self, provider: Arc<dyn EmbeddingProvider>) {
        *self.provider.lock().unwrap() = Some(provider);
    }

    pub fn epoch(&self) -> u64 {
        self.inner.last_token().unwrap_or(0)
    }

    /// **ER-01 E1 — the engine's RAW commit sequence.** Every committed write
    /// (document, graph, fact, ontology) advances it; reads leave it untouched.
    /// This is **not** [`Self::epoch`]/`last_token()` (the adapter's *change*
    /// sequence, which does not move on a plain fact write — facts are not
    /// change rows today). The fact read surface uses this as its page
    /// `watermark`, so a fact write is visible to a pager even though it writes
    /// no `:Change` row. The accepted cost is `ER-01-WATERMARK-CHURN`: an
    /// unrelated committed write also restarts the pager.
    pub fn commit_epoch(&self) -> u64 {
        self.inner.engine().last_token().unwrap_or(0)
    }

    // -----------------------------------------------------------------------
    // U1c — the minimal inherent wrappers the served `gnosis-server` needs.
    // These are non-`RagStore` calls (the trait does not carry the cursor/feed,
    // the paged reads, the maintenance effect or the boot's status seam), so the
    // server reaches them here rather than through the trait. No wire byte moves.
    // -----------------------------------------------------------------------

    /// The committed **change sequence** (the wire `commitToken` / feed cursor),
    /// restored across a durable reopen by the adapter's own persisted head.
    pub fn committed_seq(&self) -> u64 {
        self.inner.last_token().unwrap_or(0)
    }

    /// The retained-window floor (the highest discarded change `seq`; `0` when
    /// nothing has been trimmed).
    pub fn retention_floor(&self) -> u64 {
        self.inner.retention_floor()
    }

    /// The current feed cursor: the latest recorded change sequence.
    pub fn change_cursor(&self) -> Result<u64, StoreError> {
        self.inner.change_cursor().map_err(store_error)
    }

    // -----------------------------------------------------------------------
    // C3 — the batch executor's two modes, reached by the served `POST /batch`
    // handler. Neither is on the `RagStore` trait (the trait is the shell's
    // single-write surface); the batch is an adapter call, so the handler
    // reaches the store's own executor here.
    // -----------------------------------------------------------------------

    /// **C1/C2** — commit the ordered batch atomically (the store's executor).
    pub fn apply_batch(
        &self,
        operations: &[crate::relate::BatchOp],
    ) -> Result<Vec<crate::relate::BatchOutcome>, crate::relate::BatchError> {
        self.inner.apply_batch(operations)
    }

    /// **C3** — the `dryRun` mode: run the batch and the post-state pass, then
    /// roll back (nothing persists).
    pub fn validate_batch(
        &self,
        operations: &[crate::relate::BatchOp],
    ) -> Result<Vec<crate::relate::BatchOutcome>, crate::relate::BatchError> {
        self.inner.validate_batch(operations)
    }

    /// The change head (used by the live feed's idle check): one atomic load.
    pub fn change_epoch(&self) -> u64 {
        self.inner.change_epoch()
    }

    /// The retained change rows after `since` (exclusive), in sequence order.
    pub fn changes_since(&self, since: u64) -> Result<Vec<ChangeRow>, StoreError> {
        self.inner.changes_since(since).map_err(store_error)
    }

    /// Set the retained-change bound (`0` = unbounded); the boot pins `256`.
    pub fn set_change_retention(&self, n: u64) {
        self.inner.set_change_retention(n);
    }

    /// O1/O2 — the ontology read surface (`GET /ontology`). The registry's
    /// version, validity, reserved built-ins and accepted declarations were
    /// loaded at open and refreshed by the declaration write path; this accessor
    /// scans no graph.
    pub fn ontology_registry(&self) -> crate::ontology::OntologyBody {
        self.inner.ontology_registry()
    }

    /// **`ONTOLOGY-WIKI-SCOPED` OW-7** — one wiki's registry body
    /// (`GET /wikis/:id/ontology`). An unknown wiki is `wiki_not_found`.
    pub fn wiki_ontology(&self, wiki: &str) -> Result<crate::ontology::OntologyBody, StoreError> {
        self.inner.wiki_ontology(wiki).map_err(store_error)
    }

    /// **OW-8** — declare a type into one wiki.
    pub fn declare_ontology_type_in(
        &self,
        wiki: &str,
        entity: crate::ontology::OntologyEntity,
        name: &str,
    ) -> Result<crate::relate::OntologyDeclareOutcome, StoreError> {
        self.inner
            .declare_ontology_type_in(wiki, entity, name)
            .map_err(store_error)
    }

    /// **OW-8** — declare a property into one wiki.
    #[allow(clippy::too_many_arguments)]
    pub fn declare_ontology_property_in(
        &self,
        wiki: &str,
        entity: crate::ontology::OntologyEntity,
        type_name: &str,
        name: &str,
        value_type: crate::ontology::OntologyValueType,
        required: bool,
        default: Option<serde_json::Value>,
    ) -> Result<crate::relate::OntologyPropertyDeclareOutcome, StoreError> {
        self.inner
            .declare_ontology_property_in(
                wiki, entity, type_name, name, value_type, required, default,
            )
            .map_err(store_error)
    }

    /// **OW-8** — declare a constraint into one wiki.
    pub fn declare_ontology_constraint_in(
        &self,
        wiki: &str,
        entity: crate::ontology::OntologyEntity,
        type_name: &str,
        property: &str,
        kind: crate::ontology::OntologyConstraintKind,
    ) -> Result<crate::relate::OntologyConstraintDeclareOutcome, StoreError> {
        self.inner
            .declare_ontology_constraint_in(wiki, entity, type_name, property, kind)
            .map_err(store_error)
    }

    /// **OW-6/OW-9** — the wire's instance write; the wiki is derived from the
    /// document.
    pub fn assign_ontology_instance_scoped(
        &self,
        entity: crate::ontology::OntologyEntity,
        type_name: &str,
        identity: &crate::ontology::OntologyIdentity,
        properties: &std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Result<crate::relate::OntologyInstanceWriteOutcome, StoreError> {
        self.inner
            .assign_ontology_instance_scoped(entity, type_name, identity, properties)
            .map_err(store_error)
    }

    /// **OW-9/C-2** — the per-wiki instance read.
    #[allow(clippy::too_many_arguments)]
    pub fn list_ontology_instances_scoped(
        &self,
        wiki: &str,
        type_name: &str,
        page: u64,
        page_size: u64,
        document_id: Option<&str>,
        node_id: Option<&str>,
    ) -> Result<(Vec<crate::ontology::OntologyInstance>, u64), StoreError> {
        self.inner
            .list_ontology_instances_scoped(wiki, type_name, page, page_size, document_id, node_id)
            .map_err(store_error)
    }

    /// **Hidden single-wiki test shim** — the documented boundary is
    /// [`Self::declare_ontology_type_in`]. This resolves the store's one wiki
    /// and writes its per-wiki record; it never writes a store-level
    /// declaration.
    #[doc(hidden)]
    pub fn declare_ontology_type(
        &self,
        entity: crate::ontology::OntologyEntity,
        name: &str,
    ) -> Result<crate::relate::OntologyDeclareOutcome, StoreError> {
        self.inner
            .declare_ontology_type(entity, name)
            .map_err(store_error)
    }

    /// **Hidden single-wiki test shim** — the documented boundary is
    /// [`Self::declare_ontology_property_in`].
    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn declare_ontology_property(
        &self,
        entity: crate::ontology::OntologyEntity,
        type_name: &str,
        name: &str,
        value_type: crate::ontology::OntologyValueType,
        required: bool,
        default: Option<serde_json::Value>,
    ) -> Result<crate::relate::OntologyPropertyDeclareOutcome, StoreError> {
        self.inner
            .declare_ontology_property(entity, type_name, name, value_type, required, default)
            .map_err(store_error)
    }

    /// **Hidden single-wiki test shim** — the documented boundary is
    /// [`Self::declare_ontology_constraint_in`].
    #[doc(hidden)]
    pub fn declare_ontology_constraint(
        &self,
        entity: crate::ontology::OntologyEntity,
        type_name: &str,
        property: &str,
        kind: crate::ontology::OntologyConstraintKind,
    ) -> Result<crate::relate::OntologyConstraintDeclareOutcome, StoreError> {
        self.inner
            .declare_ontology_constraint(entity, type_name, property, kind)
            .map_err(store_error)
    }

    /// **Hidden single-wiki test shim** — the documented boundary is
    /// [`Self::assign_ontology_instance_scoped`]; this derives the wiki from the
    /// document, exactly as the wire does.
    #[doc(hidden)]
    pub fn assign_ontology_instance(
        &self,
        entity: crate::ontology::OntologyEntity,
        type_name: &str,
        identity: &crate::ontology::OntologyIdentity,
        properties: &std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Result<crate::relate::OntologyInstanceWriteOutcome, StoreError> {
        self.inner
            .assign_ontology_instance(entity, type_name, identity, properties)
            .map_err(store_error)
    }

    /// **Hidden single-wiki test shim** — the documented boundary is
    /// [`Self::list_ontology_instances_scoped`].
    #[allow(clippy::too_many_arguments)]
    #[doc(hidden)]
    pub fn list_ontology_instances(
        &self,
        type_name: &str,
        page: u64,
        page_size: u64,
        document_id: Option<&str>,
        node_id: Option<&str>,
    ) -> Result<(Vec<crate::ontology::OntologyInstance>, u64), StoreError> {
        self.inner
            .list_ontology_instances(type_name, page, page_size, document_id, node_id)
            .map_err(store_error)
    }

    /// O3 — the §6.4 integrity read (orphans reported, never an error).
    pub fn ontology_integrity(
        &self,
    ) -> Result<crate::ontology::OntologyIntegrityReport, StoreError> {
        self.inner.ontology_integrity().map_err(store_error)
    }

    // -----------------------------------------------------------------------
    // `ONTOLOGY-SHOULD-HAVE` unit 1 — the six record operations (§4.1/§4.6)
    // -----------------------------------------------------------------------

    /// SH-1/SH-34 — declare a rule (`POST /wikis/:id/rules`).
    pub fn declare_should_rule(
        &self,
        wiki_id: &WikiId,
        new: &crate::relate::NewRule,
    ) -> Result<crate::relate::ShouldWriteOutcome<crate::relate::RuleView>, StoreError> {
        self.inner
            .declare_should_rule(wiki_id, new)
            .map_err(store_error)
    }

    /// SH-35 — retire a rule (`POST /wikis/:id/rules/:rule_key/retire`).
    pub fn retire_should_rule(
        &self,
        wiki_id: &WikiId,
        rule_key: &str,
        caller: &str,
        authorship: &crate::Authorship,
    ) -> Result<crate::relate::ShouldWriteOutcome<crate::relate::RuleView>, StoreError> {
        self.inner
            .retire_should_rule(wiki_id, rule_key, caller, authorship)
            .map_err(store_error)
    }

    /// §5.3 — the paged rule list (`GET /wikis/:id/rules`).
    pub fn list_should_rules(
        &self,
        wiki_id: &WikiId,
        include_retired: bool,
        limit: u64,
        offset: u64,
    ) -> Result<crate::relate::RulePage, StoreError> {
        self.inner
            .list_should_rules(wiki_id, include_retired, limit, offset)
            .map_err(store_error)
    }

    /// SH-42/SH-43 — declare a waiver (`POST /wikis/:id/waivers`).
    pub fn declare_should_waiver(
        &self,
        wiki_id: &WikiId,
        new: &crate::relate::NewWaiver,
    ) -> Result<crate::relate::ShouldWriteOutcome<crate::relate::WaiverView>, StoreError> {
        self.inner
            .declare_should_waiver(wiki_id, new)
            .map_err(store_error)
    }

    /// SH-43 — retire a waiver (`POST /wikis/:id/waivers/retire`).
    pub fn retire_should_waiver(
        &self,
        wiki_id: &WikiId,
        rule_key: &str,
        subject: &crate::relate::RuleSubject,
        caller: &str,
        authorship: &crate::Authorship,
    ) -> Result<crate::relate::ShouldWriteOutcome<crate::relate::WaiverView>, StoreError> {
        self.inner
            .retire_should_waiver(wiki_id, rule_key, subject, caller, authorship)
            .map_err(store_error)
    }

    /// §5.6 — the paged waiver list (`GET /wikis/:id/waivers`).
    pub fn list_should_waivers(
        &self,
        wiki_id: &WikiId,
        rule_key: Option<&str>,
        include_retired: bool,
        limit: u64,
        offset: u64,
    ) -> Result<crate::relate::WaiverPage, StoreError> {
        self.inner
            .list_should_waivers(wiki_id, rule_key, include_retired, limit, offset)
            .map_err(store_error)
    }

    /// §5.5/SH-17…SH-46 — the derived incomplete view
    /// (`GET /wikis/:id/incomplete`, route row 41).
    pub fn incomplete_view(
        &self,
        wiki_id: &WikiId,
        query: &crate::relate::IncompleteQuery,
    ) -> Result<crate::relate::IncompletePage, StoreError> {
        self.inner
            .incomplete_view(wiki_id, query)
            .map_err(store_error)
    }

    // -----------------------------------------------------------------------
    // `WIKI-COMPILATION-SETTINGS` — the three record operations (§4/§5)
    // -----------------------------------------------------------------------

    /// `W-2` — declare a wiki setting (`POST /wikis/:id/settings`).
    pub fn declare_wiki_setting(
        &self,
        wiki_id: &WikiId,
        new: &crate::relate::NewSetting,
    ) -> Result<crate::relate::SettingsWriteOutcome<crate::relate::WikiSettingView>, StoreError>
    {
        self.inner
            .declare_wiki_setting(wiki_id, new)
            .map_err(store_error)
    }

    /// `W-8` — retire a wiki setting
    /// (`POST /wikis/:id/settings/:setting_key/retire`).
    pub fn retire_wiki_setting(
        &self,
        wiki_id: &WikiId,
        setting_key: &str,
        caller: &str,
        authorship: &crate::Authorship,
    ) -> Result<crate::relate::SettingsWriteOutcome<crate::relate::WikiSettingView>, StoreError>
    {
        self.inner
            .retire_wiki_setting(wiki_id, setting_key, caller, authorship)
            .map_err(store_error)
    }

    /// `W-5` — the paged wiki settings list (`GET /wikis/:id/settings`).
    pub fn list_wiki_settings(
        &self,
        wiki_id: &WikiId,
        include_retired: bool,
        limit: u64,
        offset: u64,
    ) -> Result<crate::relate::SettingsPage, StoreError> {
        self.inner
            .list_wiki_settings(wiki_id, include_retired, limit, offset)
            .map_err(store_error)
    }

    /// O3 test seam — set an undeclared column on an existing annotation,
    /// standing in for a hand-edited store (the read must ignore it).
    #[doc(hidden)]
    pub fn seed_ontology_annotation_column_for_test(
        &self,
        identity: &crate::ontology::OntologyIdentity,
        type_name: &str,
        column: &str,
        value: serde_json::Value,
    ) -> Result<(), StoreError> {
        self.inner
            .seed_ontology_annotation_column_for_test(identity, type_name, column, value)
            .map_err(store_error)
    }

    /// O3 test seam — seed one property declaration with an explicit content
    /// hash (the `409` branch).
    #[doc(hidden)]
    pub fn seed_ontology_property_for_test(
        &self,
        entity: crate::ontology::OntologyEntity,
        type_name: &str,
        name: &str,
        content_hash: &str,
    ) -> Result<(), StoreError> {
        self.inner
            .seed_ontology_property_for_test(entity, type_name, name, content_hash)
            .map_err(store_error)
    }

    /// O2 test seam — seed one declaration with an explicit content hash so the
    /// `409` branch is reachable without a wire definition term. No production
    /// caller (`#[doc(hidden)]`).
    #[doc(hidden)]
    pub fn seed_ontology_type_for_test(
        &self,
        entity: crate::ontology::OntologyEntity,
        name: &str,
        content_hash: &str,
    ) -> Result<(), StoreError> {
        self.inner
            .seed_ontology_type_for_test(entity, name, content_hash)
            .map_err(store_error)
    }

    /// The paged wiki-scoped node read (U4's route surface). The adapter bounds
    /// `page >= 1` and `page_size ∈ 1..=100` and returns `(items, total)`.
    pub fn list_wiki_nodes(
        &self,
        wiki_id: &WikiId,
        page: u64,
        page_size: u64,
    ) -> Result<(Vec<Node>, u64), StoreError> {
        self.inner
            .list_wiki_nodes(wiki_id, page, page_size)
            .map_err(store_error)
    }

    /// The paged wiki-scoped edge read (U4's route surface).
    pub fn list_wiki_edges(
        &self,
        wiki_id: &WikiId,
        page: u64,
        page_size: u64,
    ) -> Result<(Vec<Edge>, u64), StoreError> {
        self.inner
            .list_wiki_edges(wiki_id, page, page_size)
            .map_err(store_error)
    }

    /// **`WIKI-EXPORT`** — one page of the per-wiki graph export
    /// (`GET /wikis/:id/export`, row 45). A read: nothing moves, no lock is held
    /// past the call, and the page's token is WX-3's committed change head read
    /// on the page's own connection (`src/relate/store.rs::export_wiki_page`).
    pub fn export_wiki_page(
        &self,
        wiki_id: &WikiId,
        query: &crate::relate::ExportQuery,
    ) -> Result<crate::relate::ExportPage, StoreError> {
        self.inner
            .export_wiki_page(wiki_id, query)
            .map_err(store_error)
    }

    /// **`WIKI-IMPORT`** — the per-wiki graph import (restore)
    /// (`POST /wikis/:id/import`, row 46). One transaction on the batch's plumbing:
    /// the whole wiki, its records, its rows, its counter move and one retention trim
    /// commit together, or nothing does (WI-4/INV-WI-1). A `dryRun` request runs the
    /// whole executor and rolls back (WI-13).
    pub fn import_wiki(
        &self,
        request: &crate::relate::ImportRequest,
    ) -> Result<crate::relate::ImportReport, crate::relate::ImportRefusal> {
        self.inner.import_wiki(request)
    }

    /// `POST /engine/maintenance`'s whole effect: rebuild the tantivy lexical
    /// sidecar from the graph. Nothing else moves (D-3).
    pub fn rebuild_lexical_index(&self) -> Result<(), StoreError> {
        self.inner.engine().rebuild_lexical().map_err(store_error)
    }

    /// The boot's `Degraded` seam for a configured-but-unreachable provider. The
    /// status read below derives from this façade's state, so the latch is set on
    /// both the adapter handle and the façade's `EngineState`.
    pub fn set_status_degraded(&self, degraded: bool) {
        self.inner.set_status_degraded(degraded);
        if degraded {
            *self.state.lock().unwrap() = EngineState::Degraded;
        }
    }

    /// U13b / R-3 — the additive `Degraded` cause (`Unusable`): the wired
    /// provider answered but cannot produce usable embeddings. It sets the same
    /// `EngineState::Degraded` the `Unreachable` cause does; the adapter's own
    /// latch carries the cause, which the status read projects into the fixed
    /// sentence (`V-8.3`).
    pub fn set_status_unusable(&self, unusable: bool) {
        self.inner.set_status_unusable(unusable);
        if unusable {
            *self.state.lock().unwrap() = EngineState::Degraded;
        }
    }

    /// **D-41 — the fourth, additive `Degraded` cause** (`Incompatible`: the
    /// store's persisted vector width differs from the provider's). It is
    /// forwarded to the adapter's latch and — deliberately — does **not** set the
    /// façade's boot `EngineState`: the readiness gate stays as booted so a
    /// vector/hybrid request reaches the embedding boundary and refuses with the
    /// **named** 503 `embedding_dimension_mismatch` (both widths), not the
    /// generic `engine_unavailable` that a `Degraded` façade state would return
    /// first. The status projection still reads `Degraded` + the fourth sentence
    /// through `status_last_error` (U14's derivation).
    pub fn set_status_incompatible(&self, incompatible: bool) {
        self.inner.set_status_incompatible(incompatible);
    }

    /// **D-41 — the store's vector width** (the persisted index's width on a
    /// durable store), for the boot's comparison with the provider's measured
    /// width.
    pub fn vector_dim(&self) -> usize {
        self.inner.vector_dim()
    }

    /// The adapter's **real** embedding write (§4.5.3a): set one node's full-field
    /// embedding on the graph. The relate ANN index is transactional, so the
    /// vector leg sees the write immediately — there is no derived snapshot to
    /// install, swap or validate (D-3, `relate-cutover-spec.md` §4.2). U3 removed
    /// the phase-4 facade's `snapshot`/`swap_snapshot`/`vectors_indexed` shim; this
    /// forwards to the engine's own write so a ported fixture can seed vectors the
    /// way the boot's build does.
    pub fn set_node_embedding(
        &self,
        document_id: &DocumentId,
        node_id: &crate::NodeId,
        vector: &[f32],
    ) -> Result<(), StoreError> {
        self.inner
            .set_node_embedding(document_id, node_id, vector)
            .map_err(store_error)
    }

    pub async fn bm25_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
    ) -> Result<Vec<RagResultItem>, StoreError> {
        // FS-15: a wiki with nothing to index is an unbuilt lexical leg. The
        // adapter's tantivy sidecar exists from open, so the empty-corpus case is
        // the one honest "nothing is indexed" state; every other read delegates to
        // the sidecar's real BM25 leg.
        let docs = self
            .inner
            .list_documents(wiki_id, &ListDocumentsFilter::default())
            .map_err(store_error)?;
        if docs.total == 0 {
            return Err(StoreError::LexicalIndexUnavailable);
        }
        self.inner
            .bm25(wiki_id, query, top_k as usize)
            .map_err(store_error)
    }

    /// The **real** dense leg: validate the coarse-to-fine options, embed the
    /// query through the provider seam, and delegate to relate's transactional ANN
    /// (cosine, wiki-prefiltered). With `binaryFirstPass` the leg takes the
    /// §4.5.3a.3 coarse-to-fine path (U12): Hamming over the node's packed
    /// `binary_sig` narrows the candidate pool, then the full cosine re-ranks it.
    /// Without it the full-field ANN is unchanged. An empty corpus is an empty
    /// `Ok` (C-6/FS-14 reserved); a node without a signature is excluded from the
    /// coarse pass, never a panic.
    pub async fn vector_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
        provider: &dyn EmbeddingProvider,
        first_pass: &FirstPassOptions,
    ) -> Result<Vec<RagResultItem>, StoreError> {
        if first_pass.binary_first_pass && first_pass.binary_candidate_pool == 0 {
            return Err(StoreError::ValidationError(
                "binaryCandidatePool must be a positive integer".into(),
            ));
        }
        let q = self
            .inner
            .embed_with_latch(provider, query)
            .await
            .map_err(store_error)?;
        // U13b / R-1 + R-2: the façade's own embed site (it does not route
        // through `embed_query`) is a provider→ANN crossing too, so the same
        // width/usability law runs here before either pass. The binary first
        // pass therefore never sees a provider width mismatch and cannot answer
        // the silent empty `Ok`; the corrupt-signature skip inside it stays.
        self.inner
            .ensure_usable_embedding(&q)
            .map_err(store_error)?;
        if first_pass.binary_first_pass {
            let pool = if first_pass.binary_candidate_pool == 0 {
                (top_k as usize).saturating_mul(10)
            } else {
                usize::try_from(first_pass.binary_candidate_pool).unwrap_or(usize::MAX)
            };
            self.inner
                .vector_binary_first_pass(Some(wiki_id), &q, top_k as usize, pool)
                .map_err(store_error)
        } else {
            self.inner
                .vector(wiki_id, &q, top_k as usize)
                .map_err(store_error)
        }
    }

    pub async fn rag_query(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> Result<RagResult, StoreError> {
        // Parity with the landed engine: option validation (400) precedes the
        // READY gate (503), so a malformed query on a not-ready engine is a
        // validation error, not an availability error.
        self.inner.validate_query(query, options)?;
        let state = *self.state.lock().unwrap();
        if options.mode.unwrap_or(crate::QueryMode::Flat) != crate::QueryMode::Graph
            && state != EngineState::Ready
        {
            return Err(StoreError::EngineUnavailable);
        }
        let provider = self.provider.lock().unwrap().clone();
        let out = self
            .inner
            .rag_query(query, options, provider.as_deref())
            .await
            .map_err(store_error);

        out
    }

    pub async fn rag_stream(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> Result<RagStream, StoreError> {
        // Parity with the landed engine: option validation (400) precedes the
        // READY gate (503).
        self.inner.validate_query(query, options)?;
        let state = *self.state.lock().unwrap();
        if options.mode.unwrap_or(crate::QueryMode::Flat) != crate::QueryMode::Graph
            && state != EngineState::Ready
        {
            return Err(StoreError::EngineUnavailable);
        }
        let provider = self.provider.lock().unwrap().clone();
        self.inner
            .rag_stream(query, options, provider.as_deref())
            .await
            .map_err(store_error)
    }

    pub async fn get_engine_status(&self) -> EngineStatus {
        // U14: the adapter's runtime reachability latch is a status **cause**,
        // and unlike the boot latches it can be set and cleared by request
        // traffic (a failed embed, then a later success). Derive the projected
        // state from `status_last_error` so a mid-session failure reads
        // `Degraded` (with the existing unreachable sentence) and a recovery
        // reads `Ready` again; a directly-set `EngineState::Degraded` (a
        // test-only construction with no cause) keeps its state.
        let boot_state = *self.state.lock().unwrap();
        let state =
            if boot_state == EngineState::Degraded || self.inner.status_last_error().is_some() {
                EngineState::Degraded
            } else {
                boot_state
            };
        let embedding = self.provider.lock().unwrap().is_some();
        // O5 §6.5: an invalid registry never reads `Ready`; the producer (not
        // `health`) downgrades and names the fixed sentence.
        let ontology_invalid = !self.inner.ontology_status().valid;
        let effective_state = if ontology_invalid {
            EngineState::Degraded
        } else {
            state
        };
        EngineStatus {
            state: effective_state,
            version: env!("CARGO_PKG_VERSION").to_string(),
            subsystems: EngineSubsystems {
                store: true,
                graph: true,
                lexical: true,
                // The relate capability: the transactional ANN always exists, so
                // the vector leg can serve **iff** a provider is wired to embed
                // the query **and** the engine is not `Degraded`. U13b / C-2:
                // the `Degraded` latch is subtracted here so the `Unusable`
                // cause (the one `Degraded` + `embedding:true` instance) never
                // reports `vector:true` — the two emitters agree with the
                // adapter's own read (`RelateStore::get_engine_status_with`).
                // FS-14 (`VectorIndexUnavailable`) is reserved/unreachable on a
                // ready store (C-6); no derived index is required.
                vector: embedding && effective_state != EngineState::Degraded,
                embedding,
                reranker: false,
            },
            // U11 (2026-12-09) + U13b (R-3): the same truthful cause as the
            // adapter's read. The adapter's latch is the one authority for the
            // fixed sentence (`Unreachable` vs `Unusable` vs O5's invalid
            // registry); a `Degraded` state set directly through
            // `set_engine_state` carries no latch and therefore no sentence.
            last_error: if effective_state == EngineState::Degraded {
                self.inner.status_last_error()
            } else {
                None
            },
            // The three-valued axis comes from the relate handle exactly as
            // `RelateStore::get_engine_status_with` derives it (D-2/§2.11):
            // a fenced handle reads `disabled`, never a silent `durable`.
            durability: self.inner.durability_axis().to_string(),
        }
    }

    /// O5 §6.5 — the status projection of the registry (the additive `ontology`
    /// key's value), read from the adapter's own registry caches.
    pub fn ontology_status(&self) -> crate::ontology::OntologyStatus {
        self.inner.ontology_status()
    }

    pub async fn get_query_audit_log(&self) -> Result<Vec<QueryAuditEntry>, StoreError> {
        self.inner.get_query_audit_log().map_err(store_error)
    }

    pub async fn merge_facts(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        self.inner
            .merge_facts(fact_keys, options, authorship)
            .map_err(store_error)
    }
}

// ---------------------------------------------------------------------------
// U1b — the production `RagStore` seam (ADDITIVE; no name flip, no D-3 claim)
//
// The adapter is the **production** store's shape (`docs/specs/relate-cutover-spec.md`
// §5 U1/U1b): it implements the landed `RagStore` trait so U1c can re-export it
// as the crate-root `Store`. This impl is additive — the legacy `Store` and this
// facade are both reachable, and nothing in the served path changes here.
//
// Every read body delegates to the inherent method of the same name (an
// inherent method outranks a trait method in resolution, so
// `self.create_document(…)` inside the trait impl is the inherent one). The
// mutating bodies delegate to the adapter's **change-aware** counterparts
// (`*_changed`), so a `RagStore` mutation also commits its `:Change` row and
// returns that commit's token — the same surface the wire layer uses. The four
// **checked** operations are new, and each delegates to its atomic counterpart
// on `RelateStore` (`src/relate/store.rs`), where the equality guard and its
// carrier write share ONE relate transaction.
// ---------------------------------------------------------------------------
impl RagStore for PortStore {
    async fn create_document(
        &self,
        wiki_id: &WikiId,
        request: CreateDocumentRequest,
    ) -> Result<Document, StoreError> {
        self.inner
            .create_document_changed(
                wiki_id,
                &request.title,
                request.tags.as_deref().unwrap_or(&[]),
                request.author.as_deref(),
            )
            .map(|(doc, _)| doc)
            .map_err(store_error)
    }

    async fn get_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.get_document(document_id).await
    }

    async fn update_document(
        &self,
        document_id: &DocumentId,
        request: UpdateDocumentRequest,
    ) -> Result<Document, StoreError> {
        self.inner
            .update_document_meta_changed(
                document_id,
                &request.graph,
                &[],
                request.base_revision,
                request.title.as_deref(),
                request.tags.as_deref(),
            )
            .map(|(doc, _)| doc)
            .map_err(store_error)
    }

    async fn delete_document(&self, document_id: &DocumentId) -> Result<(), StoreError> {
        self.inner
            .delete_document_changed(document_id)
            .map(|_| ())
            .map_err(store_error)
    }

    async fn publish_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.inner
            .publish_document_changed(document_id)
            .map(|(doc, _)| doc)
            .map_err(store_error)
    }

    async fn unpublish_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.inner
            .unpublish_document_changed(document_id)
            .map(|(doc, _)| doc)
            .map_err(store_error)
    }

    async fn archive_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.inner
            .archive_document_changed(document_id)
            .map(|(doc, _)| doc)
            .map_err(store_error)
    }

    async fn list_documents(
        &self,
        wiki_id: &WikiId,
        filter: &ListDocumentsFilter,
    ) -> Result<DocumentList, StoreError> {
        self.list_documents(wiki_id, filter).await
    }

    async fn create_wiki(&self, name: &str) -> Result<Wiki, StoreError> {
        self.inner
            .create_wiki_changed(name)
            .map(|(wiki, _)| wiki)
            .map_err(store_error)
    }

    async fn get_wiki(&self, wiki_id: &WikiId) -> Result<Wiki, StoreError> {
        self.get_wiki(wiki_id).await
    }

    async fn list_wikis(&self) -> Result<Vec<Wiki>, StoreError> {
        self.list_wikis().await
    }

    async fn edges_from(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> Result<Vec<Edge>, StoreError> {
        self.edges_from(document_id, node_id).await
    }

    async fn edges_to(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> Result<Vec<Edge>, StoreError> {
        self.edges_to(document_id, node_id).await
    }

    async fn edges_by_kind(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
        kind: EdgeKind,
    ) -> Result<Vec<Edge>, StoreError> {
        self.edges_by_kind(document_id, node_id, kind).await
    }

    async fn edges_for_document(&self, document_id: &DocumentId) -> Result<Vec<Edge>, StoreError> {
        self.edges_for_document(document_id).await
    }

    async fn doc_head_for_document(&self, document_id: &DocumentId) -> Result<Node, StoreError> {
        self.doc_head_for_document(document_id).await
    }

    async fn resolve_references(
        &self,
        roots: &[(DocumentId, NodeId)],
        options: &ResolveOptions,
    ) -> Result<Vec<ResolvedFact>, StoreError> {
        self.resolve_references(roots, options).await
    }

    async fn add_triple(
        &self,
        subject: &(DocumentId, NodeId),
        relation: &str,
        object: &(DocumentId, NodeId),
        wiki_id: &WikiId,
    ) -> Result<Triple, StoreError> {
        self.add_triple(subject, relation, object, wiki_id).await
    }

    async fn get_triples(
        &self,
        node: &(DocumentId, NodeId),
        options: &GetTriplesFilter,
    ) -> Result<Vec<Triple>, StoreError> {
        self.get_triples(node, options).await
    }

    async fn query_triples(
        &self,
        pattern: &TriplePattern,
        options: &QueryTriplesOptions,
    ) -> Result<Vec<Triple>, StoreError> {
        self.query_triples(pattern, options).await
    }

    async fn declare_community(
        &self,
        node_ids: &[(DocumentId, NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> Result<Community, StoreError> {
        self.declare_community(node_ids, options, authorship).await
    }

    async fn get_community(&self, community_id: &CommunityId) -> Result<Community, StoreError> {
        self.get_community(community_id).await
    }

    async fn list_communities(&self, wiki_id: &WikiId) -> Result<Vec<Community>, StoreError> {
        self.list_communities(wiki_id).await
    }

    async fn update_community_summary(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> Result<Community, StoreError> {
        self.update_community_summary(community_id, summary, authorship)
            .await
    }

    async fn set_reference_state(
        &self,
        document_id: &DocumentId,
        source: &NodeId,
        target: &NodeId,
        state: &str,
    ) -> Result<Edge, StoreError> {
        self.set_reference_state(document_id, source, target, state)
            .await
    }

    async fn resolve_entities(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> Result<ResolutionResult, StoreError> {
        self.resolve_entities(entity_ids, options, authorship).await
    }

    async fn entity_alias_canonical(
        &self,
        alias: &(DocumentId, NodeId),
    ) -> Result<Option<(DocumentId, NodeId)>, StoreError> {
        self.entity_alias_canonical(alias).await
    }

    async fn entity_canonical_authorship(
        &self,
        canonical: &(DocumentId, NodeId),
    ) -> Result<Option<Authorship>, StoreError> {
        self.inner
            .entity_canonical_authorship(canonical)
            .map_err(store_error)
    }

    async fn merge_facts(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        self.merge_facts(fact_keys, options, authorship).await
    }

    async fn get_fact(&self, wiki_id: &WikiId, fact_key: &str) -> Result<Fact, StoreError> {
        self.get_fact(wiki_id, fact_key).await
    }

    async fn create_fact(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        node_id: Option<&NodeId>,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        self.create_fact(
            wiki_id,
            document_id,
            node_id,
            fact_key,
            value,
            citations,
            authorship,
        )
        .await
    }

    async fn list_facts(
        &self,
        wiki_id: &WikiId,
        filter: &ListFactsFilter,
    ) -> Result<FactList, StoreError> {
        self.list_facts(wiki_id, filter).await
    }

    async fn update_fact(
        &self,
        wiki_id: &WikiId,
        fact_key: &str,
        request: &UpdateFactRequest,
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        self.update_fact(wiki_id, fact_key, request, authorship)
            .await
    }

    async fn propose_candidate_fact(
        &self,
        wiki_id: &WikiId,
        candidate: &CandidateFact,
        authorship: &Authorship,
    ) -> Result<ProposalOutcome, StoreError> {
        self.propose_candidate_fact(wiki_id, candidate, authorship)
            .await
    }

    async fn get_query_audit_log(&self) -> Result<Vec<QueryAuditEntry>, StoreError> {
        self.get_query_audit_log().await
    }

    async fn get_consistency_report(
        &self,
        wiki_id: &WikiId,
    ) -> Result<Vec<ConsistencyReferenceReport>, StoreError> {
        self.get_consistency_report(wiki_id).await
    }

    async fn re_sync_embed(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
    ) -> Result<Document, StoreError> {
        self.re_sync_embed(document_id, node_id).await
    }

    async fn re_derive_community(
        &self,
        community_id: &CommunityId,
    ) -> Result<Community, StoreError> {
        self.re_derive_community(community_id).await
    }

    async fn community_state(
        &self,
        community_id: &CommunityId,
    ) -> Result<CommunityState, StoreError> {
        self.community_state(community_id).await
    }

    async fn rag_query(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> Result<RagResult, StoreError> {
        self.rag_query(query, options).await
    }

    async fn rag_stream(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> Result<RagStream, StoreError> {
        self.rag_stream(query, options).await
    }

    async fn get_engine_status(&self) -> EngineStatus {
        self.get_engine_status().await
    }

    async fn get_profile_summary(&self, wiki_id: &WikiId) -> Result<ProfileSummary, StoreError> {
        self.get_profile_summary(wiki_id).await
    }

    async fn bm25_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
    ) -> Result<Vec<RagResultItem>, StoreError> {
        self.bm25_search(wiki_id, query, top_k).await
    }

    async fn vector_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
        provider: &dyn EmbeddingProvider,
        first_pass: &FirstPassOptions,
    ) -> Result<Vec<RagResultItem>, StoreError> {
        self.vector_search(wiki_id, query, top_k, provider, first_pass)
            .await
    }

    async fn get_community_context(
        &self,
        community_id: &CommunityId,
    ) -> Result<CommunityContext, StoreError> {
        self.inner
            .get_community_context(community_id)
            .map_err(store_error)
    }

    // -----------------------------------------------------------------------
    // The four checked operations (§5.2) — each delegates to the adapter's
    // atomic counterpart: the comparison and the carrier write share ONE relate
    // transaction, so a differing presentation is `ValidationError` with
    // nothing written.
    // -----------------------------------------------------------------------

    async fn declare_community_checked(
        &self,
        node_ids: &[(DocumentId, NodeId)],
        options: &DeclareCommunityOptions,
        authorship: &Authorship,
    ) -> Result<(Community, u64), StoreError> {
        self.inner
            .declare_community_checked(node_ids, options, authorship)
            .map_err(store_error)
    }

    async fn update_community_summary_checked(
        &self,
        community_id: &CommunityId,
        summary: &str,
        authorship: &Authorship,
    ) -> Result<(Community, u64), StoreError> {
        self.inner
            .update_community_summary_checked(community_id, summary, authorship)
            .map_err(store_error)
    }

    async fn resolve_entities_checked(
        &self,
        entity_ids: &[(DocumentId, NodeId)],
        options: &ResolveEntitiesOptions,
        authorship: &Authorship,
    ) -> Result<(ResolutionResult, Authorship, u64), StoreError> {
        self.inner
            .resolve_entities_checked(entity_ids, options, authorship)
            .map_err(store_error)
    }

    async fn merge_facts_checked(
        &self,
        fact_keys: &[String],
        options: &MergeFactsOptions,
        authorship: &Authorship,
    ) -> Result<(Fact, u64), StoreError> {
        self.inner
            .merge_facts_checked(fact_keys, options, authorship)
            .map_err(store_error)
    }
}

fn store_error(e: SpikeError) -> StoreError {
    // C-4: the mapping's one home is the `SpikeError` → `StoreError` impl (a
    // relate fence is 503 `persistence_unavailable`, a commit conflict 409,
    // never the 502 engine-error over-approximation).
    e.into()
}
