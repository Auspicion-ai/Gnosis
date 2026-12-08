//! Phase 4 pilot: a landed-signature facade used to run the landed suite's
//! document-store target against the adapter. It is deliberately **test-facing**
//! (the same async method names/arguments as the `RagStore` CRUD subset) so a
//! landed test body compiles with only its `Store` import swapped.

use gnosis::{
    Authorship, CandidateFact, Community, CommunityId, CommunityState, ConsistencyReferenceReport,
    CreateDocumentRequest, DeclareCommunityOptions, Document, DocumentId, DocumentList, Fact,
    FactList, ListDocumentsFilter, ListFactsFilter, MergeFactsOptions, ProfileSummary,
    ProposalOutcome, QueryAuditEntry, StoreError, UpdateDocumentRequest, UpdateFactRequest, Wiki,
    WikiId,
};

use crate::{RelateStore, SpikeError};

/// A `Store`-shaped facade over [`RelateStore`] for the ported suite.
pub struct PortStore {
    inner: RelateStore,
}

impl Default for PortStore {
    fn default() -> Self {
        Self::new()
    }
}

impl PortStore {
    pub fn new() -> Self {
        Self {
            inner: RelateStore::open_memory(4).expect("adapter open"),
        }
    }

    pub async fn create_wiki(&self, name: &str) -> Result<Wiki, StoreError> {
        self.inner.create_wiki(name).map_err(store_error)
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

    pub async fn create_fact(
        &self,
        wiki_id: &WikiId,
        document_id: &DocumentId,
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, gnosis::NodeId)],
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        self.inner
            .create_fact(wiki_id, document_id, fact_key, value, citations, authorship)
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
        node_ids: &[(DocumentId, gnosis::NodeId)],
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
        node_id: &gnosis::NodeId,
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

fn store_error(e: SpikeError) -> StoreError {
    match e {
        SpikeError::Store(s) => s,
        _ => StoreError::EngineError,
    }
}
