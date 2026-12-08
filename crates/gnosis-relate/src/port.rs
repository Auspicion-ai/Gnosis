//! Phase 4 pilot: a landed-signature facade used to run the landed suite's
//! document-store target against the adapter. It is deliberately **test-facing**
//! (the same async method names/arguments as the `RagStore` CRUD subset) so a
//! landed test body compiles with only its `Store` import swapped.

use gnosis::{
    CreateDocumentRequest, Document, DocumentId, DocumentList, ListDocumentsFilter, StoreError,
    UpdateDocumentRequest, Wiki, WikiId,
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
}

fn store_error(e: SpikeError) -> StoreError {
    match e {
        SpikeError::Store(s) => s,
        _ => StoreError::EngineError,
    }
}
