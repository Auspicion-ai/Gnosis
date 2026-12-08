//! Phase 4 pilot: a landed-signature facade used to run the landed suite's
//! document-store target against the adapter. It is deliberately **test-facing**
//! (the same async method names/arguments as the `RagStore` CRUD subset) so a
//! landed test body compiles with only its `Store` import swapped.

use std::sync::{Arc, Mutex};

use crate::{
    Authorship, CandidateFact, Community, CommunityContext, CommunityId, CommunityState,
    ConsistencyReferenceReport, CreateDocumentRequest, DeclareCommunityOptions, DerivedIndexes,
    Document, DocumentId, DocumentList, Edge, EdgeKind, EmbeddingProvider, EngineState,
    EngineStatus, EngineSubsystems, Fact, FactList, FieldType, FirstPassOptions, GetTriplesFilter,
    ListDocumentsFilter, ListFactsFilter, MergeFactsOptions, Node, NodeId, ProfileSummary,
    ProposalOutcome, QueryAuditEntry, QueryTriplesOptions, RagQueryOptions, RagResult,
    RagResultItem, RagStore, RagStream, ResolutionResult, ResolveEntitiesOptions, ResolveOptions,
    ResolvedFact, Source, StoreError, Triple, TriplePattern, UpdateDocumentRequest,
    UpdateFactRequest, Wiki, WikiId,
};

use crate::relate::{RelateStore, SpikeError};

/// A `Store`-shaped facade over [`RelateStore`] for the ported suite.
pub struct PortStore {
    inner: RelateStore,
    provider: Mutex<Option<Arc<dyn EmbeddingProvider>>>,
    state: Mutex<EngineState>,
    snapshot: Mutex<DerivedIndexes>,
    vectors_indexed: Mutex<bool>,
}

impl Default for PortStore {
    fn default() -> Self {
        Self::new()
    }
}

impl PortStore {
    pub fn new() -> Self {
        Self {
            inner: RelateStore::open_memory(2).expect("adapter open"),
            provider: Mutex::new(None),
            state: Mutex::new(EngineState::Unavailable),
            snapshot: Mutex::new(DerivedIndexes::default()),
            vectors_indexed: Mutex::new(false),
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
        citations: &[(DocumentId, crate::NodeId)],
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

    /// The landed tests seed the in-memory `VectorIndex` directly; the adapter's
    /// index is transactional, so applying the entries as node embeddings is the
    /// faithful translation.
    /// The immutable derived snapshot (the landed tests assert that a swap
    /// publishes a new `Arc` and in-flight readers keep the old one).
    pub fn snapshot(&self) -> Arc<DerivedIndexes> {
        Arc::new(self.snapshot.lock().unwrap().clone())
    }

    pub fn swap_snapshot(&self, snapshot: DerivedIndexes) {
        *self.snapshot.lock().unwrap() = snapshot.clone();
        *self.vectors_indexed.lock().unwrap() = snapshot.vectors.is_some();
        if let Some(index) = snapshot.vectors {
            for ((doc, node, field), vec) in index.entries {
                if field != FieldType::Full {
                    continue;
                }
                let _ = self.inner.set_node_embedding(&doc, &node, &vec);
            }
        }
    }

    pub async fn bm25_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
    ) -> Result<Vec<RagResultItem>, StoreError> {
        // The landed leg is "not built" on a wiki with no documents.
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

    /// The landed's `vector_search` seam reads its in-memory `VectorIndex`; the
    /// shim scores the seeded snapshot directly (the adapter's transactional ANN
    /// serves `rag_query`). Binary first-pass is honoured when binary codes were
    /// seeded.
    pub async fn vector_search(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: u64,
        provider: &dyn EmbeddingProvider,
        first_pass: &FirstPassOptions,
    ) -> Result<Vec<RagResultItem>, StoreError> {
        let snap = self.snapshot();
        let index = snap
            .vectors
            .as_ref()
            .ok_or(StoreError::VectorIndexUnavailable)?;
        if first_pass.binary_first_pass && first_pass.binary_candidate_pool == 0 {
            return Err(StoreError::ValidationError(
                "binaryCandidatePool must be a positive integer".into(),
            ));
        }
        let q = provider.embed(query).await?;
        let mut full: Vec<((DocumentId, NodeId), Vec<f32>)> = index
            .entries
            .iter()
            .filter(|((_, _, f), _)| *f == FieldType::Full)
            .map(|(k, v)| ((k.0.clone(), k.1.clone()), v.clone()))
            .collect();
        // Wiki scope: keep only nodes whose document belongs to the wiki.
        let mut doc_wiki: std::collections::HashMap<DocumentId, bool> = Default::default();
        full.retain(|((d, _), _)| {
            *doc_wiki.entry(d.clone()).or_insert_with(|| {
                self.inner
                    .get_document(d)
                    .map(|doc| doc.map(|x| x.wiki_id == *wiki_id).unwrap_or(false))
                    .unwrap_or(false)
            })
        });
        if first_pass.binary_first_pass {
            let binary: Vec<((DocumentId, NodeId), Vec<f32>)> = index
                .entries
                .iter()
                .filter(|((_, _, f), _)| *f == FieldType::Binary)
                .map(|(k, v)| ((k.0.clone(), k.1.clone()), v.clone()))
                .collect();
            if !binary.is_empty() {
                let qb: Vec<bool> = q.iter().map(|x| *x >= 0.0).collect();
                let mut ranked: Vec<((DocumentId, NodeId), usize)> = binary
                    .iter()
                    .map(|((d, n), v)| {
                        let h = v
                            .iter()
                            .zip(&qb)
                            .filter(|(a, b)| (**a > 0.0) != **b)
                            .count();
                        ((d.clone(), n.clone()), h)
                    })
                    .collect();
                ranked.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
                ranked.truncate(first_pass.binary_candidate_pool as usize);
                let pool: std::collections::HashSet<(DocumentId, NodeId)> =
                    ranked.into_iter().map(|(k, _)| k).collect();
                full.retain(|(k, _)| pool.contains(k));
            }
        }
        let mut scored: Vec<((DocumentId, NodeId), f64)> = full
            .into_iter()
            .map(|(k, v)| {
                let dot: f32 = q.iter().zip(&v).map(|(a, b)| a * b).sum();
                let na: f32 = q.iter().map(|a| a * a).sum::<f32>().sqrt();
                let nb: f32 = v.iter().map(|b| b * b).sum::<f32>().sqrt();
                let cos = if na == 0.0 || nb == 0.0 {
                    0.0
                } else {
                    (dot / (na * nb)) as f64
                };
                (k, cos)
            })
            .collect();
        scored.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        scored.truncate(top_k as usize);
        Ok(scored
            .into_iter()
            .map(|((d, n), score)| {
                let snippet = self
                    .inner
                    .get_document(&d)
                    .ok()
                    .flatten()
                    .and_then(|doc| {
                        doc.graph
                            .nodes
                            .iter()
                            .find(|x| x.node_id == n)
                            .and_then(|x| x.value.clone())
                    })
                    .unwrap_or_default();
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
            .collect())
    }

    pub async fn rag_query(
        &self,
        query: &str,
        options: &RagQueryOptions,
    ) -> Result<RagResult, StoreError> {
        let state = *self.state.lock().unwrap();
        if options.mode.unwrap_or(crate::QueryMode::Flat) != crate::QueryMode::Graph
            && state != EngineState::Ready
        {
            return Err(StoreError::EngineUnavailable);
        }
        if options.mode == Some(crate::QueryMode::Vector) && self.snapshot().vectors.is_none() {
            return Err(StoreError::VectorIndexUnavailable);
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
        let state = *self.state.lock().unwrap();
        let embedding = self.provider.lock().unwrap().is_some();
        EngineStatus {
            state,
            version: env!("CARGO_PKG_VERSION").to_string(),
            subsystems: EngineSubsystems {
                store: true,
                graph: true,
                lexical: true,
                vector: *self.vectors_indexed.lock().unwrap(),
                embedding,
                reranker: false,
            },
            last_error: if state == EngineState::Ready {
                None
            } else {
                Some("a non-core subsystem is unavailable".into())
            },
            durability: "in-memory".into(),
        }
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
// Every body delegates to the inherent method of the same name (an inherent
// method outranks a trait method in resolution, so `self.create_document(…)`
// inside the trait impl is the inherent one). The four **checked** operations
// are the exception: they are new, and each delegates to its atomic counterpart
// on `RelateStore` (`src/relate/store.rs`), where the equality guard and its
// carrier write share ONE relate transaction.
// ---------------------------------------------------------------------------
impl RagStore for PortStore {
    async fn create_document(
        &self,
        wiki_id: &WikiId,
        request: CreateDocumentRequest,
    ) -> Result<Document, StoreError> {
        self.create_document(wiki_id, request).await
    }

    async fn get_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.get_document(document_id).await
    }

    async fn update_document(
        &self,
        document_id: &DocumentId,
        request: UpdateDocumentRequest,
    ) -> Result<Document, StoreError> {
        self.update_document(document_id, request).await
    }

    async fn delete_document(&self, document_id: &DocumentId) -> Result<(), StoreError> {
        self.delete_document(document_id).await
    }

    async fn publish_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.publish_document(document_id).await
    }

    async fn unpublish_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.unpublish_document(document_id).await
    }

    async fn archive_document(&self, document_id: &DocumentId) -> Result<Document, StoreError> {
        self.archive_document(document_id).await
    }

    async fn list_documents(
        &self,
        wiki_id: &WikiId,
        filter: &ListDocumentsFilter,
    ) -> Result<DocumentList, StoreError> {
        self.list_documents(wiki_id, filter).await
    }

    async fn create_wiki(&self, name: &str) -> Result<Wiki, StoreError> {
        self.create_wiki(name).await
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
        fact_key: &str,
        value: &str,
        citations: &[(DocumentId, NodeId)],
        authorship: &Authorship,
    ) -> Result<Fact, StoreError> {
        self.create_fact(wiki_id, document_id, fact_key, value, citations, authorship)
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
    match e {
        SpikeError::Store(s) => s,
        _ => StoreError::EngineError,
    }
}
