//! §4.3 — the **fact read surface** (ER-01 E1).
//!
//! The canonical `getFact`/`listFacts` reads (§4.5.4) and the **served** wire
//! family (`GET /wikis/:id/facts`, `GET /wikis/:id/facts/:fact_key`) share one
//! projection here: the item is `{fact_key, document_id, node_id, value,
//! citations:[{document_id, node_id, wiki_id, cross_wiki}], updated_at,
//! authorship:{source, authority}}`, and the page is
//! `{items, total, page, page_size, cursor, watermark}`.
//!
//! **The watermark is the engine's raw commit sequence** ([`PortStore::
//! commit_epoch`]), not the change sequence: a plain fact write commits but
//! does not append a `:Change` row, so the change cursor would not move. The
//! cursor is the **snapshot token** `"<commit>:<page>"`; a presented cursor
//! whose commit differs from the current one restarts at page 1. There is no
//! `resync_required` for facts (they are not trimmed), and no change-floor
//! check. The accepted over-invalidation is `ER-01-WATERMARK-CHURN`.
//!
//! **The reverse lookup is the flat-list containment scan** over the wiki's
//! facts (the §4.3 register's O(facts) class today). The derived `Cites` edge
//! is E3; the measured ceiling is recorded in the ER-01 review §12.
//!
//! **Authorship** is the A1 `{source, authority}` record, read-only. **No fact
//! writer** is added by this module.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde::Serialize;

use crate::relate::PortStore;
use crate::{
    Attestation, AttestationCoordinate, Authorship, DocState, DocumentId, Fact, ListFactsFilter,
    NodeId, StoreError, WikiId,
};

/// The fact page's `page_size` upper bound (the paged-read precedent's
/// `1..=100`).
pub const FACT_PAGE_MAX: u64 = 100;

/// The served fact read's **filters**, additive over [`ListFactsFilter`]: the
/// home `document_id`, the reverse pair `cited_document_id`/`cited_node_id`,
/// the home document's `state`, and the page/cursor controls.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FactReadQuery {
    pub document_id: Option<String>,
    pub cited_document_id: Option<String>,
    pub cited_node_id: Option<String>,
    pub state: Option<DocState>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
    pub cursor: Option<String>,
}

/// One citation in the served projection. `wiki_id` is the **cited document's**
/// wiki (resolved per citation; `None` for a citation whose document is missing
/// from the store — the corrupt-store shape, never silently dropped).
/// `cross_wiki` is `wiki_id != the scoped wiki`; a missing document reads
/// `false` (there is no other wiki to cross into).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FactCitationView {
    pub document_id: String,
    pub node_id: String,
    pub wiki_id: Option<String>,
    pub cross_wiki: bool,
}

/// One fact in the served projection (the same shape both routes return).
///
/// **C4** — `attestation` is the **additive** block a fiat approval exposes
/// (`docs/specs/commit-batched-writes-review.md` §12 decision 2): it is present
/// iff the fact's current home — else one of its citations — is an attestation
/// coordinate, and it names that coordinate, the operator's reason, the
/// recorded authorship and the attestation's timestamp. Its presence *is* the
/// "operator assertion" marker: a fact cleared by fiat is never reported as a
/// silently ordinary fact. `None` (the overwhelming case) serializes no key at
/// all, so the landed E1 bytes are unmoved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FactView {
    pub fact_key: String,
    pub document_id: String,
    pub node_id: String,
    pub value: String,
    pub citations: Vec<FactCitationView>,
    pub updated_at: String,
    pub authorship: Authorship,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attestation: Option<AttestationView>,
}

/// **C4** — the fact read's attestation block (§12 decision 2): the coordinate
/// the approval materialized (`document_id`/`node_id` — the attestation
/// document's content node), the reason the operator recorded (the node's
/// value), the **stored** approving `authorship`/`caller`, the attestation
/// document's `created_at` (`at`) and the `replaced` coordinate (C4b/M3).
///
/// **C4b (M2)** — `authorship` and `caller` are the values stored on the
/// attestation document at approval time, never the live fact row's later
/// writer. **C4b (M3)** — `replaced` is the old `(document_id, node_id)` pair
/// the approval superseded, so the audit record remains complete after the old
/// document/node is gone.
///
/// The attestation satisfies the **hard** requirement (the coordinate exists and
/// is auditable); it does **not** satisfy a future `should have` requirement
/// (§12.2) — the fact stays conceptually pending the stronger grounding, which
/// this pass does not implement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AttestationView {
    pub document_id: String,
    pub node_id: String,
    pub reason: String,
    pub authorship: Authorship,
    pub caller: String,
    pub at: String,
    pub replaced: Option<AttestationCoordinate>,
}

/// The served fact page. `watermark` is the decimal **string** of the engine's
/// commit sequence, matching the paged-read precedent's `watermark` rendering;
/// `cursor` is the snapshot token `"<commit>:<page>"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FactPageView {
    pub items: Vec<FactView>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
    pub cursor: String,
    pub watermark: String,
}

/// Parse the served query map into a [`FactReadQuery`], refusing a malformed
/// filter as `ValidationError` (never a silent default):
///
/// * an empty `document_id`/`cited_document_id`/`cited_node_id` is malformed;
/// * a non-numeric `page`/`page_size` is malformed;
/// * `state` is the closed `draft|published|archived` set, case-insensitively;
/// * `cited_node_id` without `cited_document_id` is the pinned `validation_error`.
///
/// An **unknown** parameter is ignored (the paged-read rule); page/page_size
/// bounds are enforced by [`list_facts_page`].
pub fn parse_fact_query(params: &HashMap<String, String>) -> Result<FactReadQuery, StoreError> {
    let mut query = FactReadQuery::default();
    for (key, value) in params {
        match key.as_str() {
            "document_id" => query.document_id = Some(non_empty("document_id", value)?),
            "cited_document_id" => {
                query.cited_document_id = Some(non_empty("cited_document_id", value)?)
            }
            "cited_node_id" => query.cited_node_id = Some(non_empty("cited_node_id", value)?),
            "state" => query.state = Some(parse_state(value)?),
            "page" => query.page = Some(parse_u64("page", value)?),
            "page_size" => query.page_size = Some(parse_u64("page_size", value)?),
            "cursor" => query.cursor = Some(value.clone()),
            _ => {}
        }
    }
    if query.cited_node_id.is_some() && query.cited_document_id.is_none() {
        return Err(StoreError::ValidationError(
            "cited_node_id requires cited_document_id".to_string(),
        ));
    }
    Ok(query)
}

fn non_empty(field: &str, value: &str) -> Result<String, StoreError> {
    if value.trim().is_empty() {
        return Err(StoreError::ValidationError(format!(
            "{field} must be non-empty"
        )));
    }
    Ok(value.to_string())
}

fn parse_u64(field: &str, value: &str) -> Result<u64, StoreError> {
    value
        .parse::<u64>()
        .map_err(|_| StoreError::ValidationError(format!("{field} must be a non-negative integer")))
}

fn parse_state(value: &str) -> Result<DocState, StoreError> {
    match value.to_ascii_lowercase().as_str() {
        "draft" => Ok(DocState::Draft),
        "published" => Ok(DocState::Published),
        "archived" => Ok(DocState::Archived),
        _ => Err(StoreError::ValidationError(
            "state must be one of draft|published|archived".to_string(),
        )),
    }
}

/// The snapshot cursor rule: `"<commit>:<page>"` continues at `page` only while
/// the presented commit equals the fresh [`PortStore::commit_epoch`]; any other
/// snapshot restarts at page 1. With no cursor, the requested page stands.
pub fn fact_effective_page(cursor: Option<&str>, requested_page: u64, commit: u64) -> u64 {
    match cursor {
        Some(token) => match token.split_once(':') {
            Some((token_commit, token_page)) => {
                match (token_commit.parse::<u64>(), token_page.parse::<u64>()) {
                    (Ok(commit_at), Ok(page)) if commit_at == commit && page >= 1 => page,
                    _ => 1,
                }
            }
            // A foreign/colon-less token has no placeable snapshot position;
            // the snapshot rule's first page is the defined outcome (there is no
            // `resync_required` for facts).
            None => 1,
        },
        None => requested_page,
    }
}

/// Read one page of the wiki's facts, projected for the wire.
///
/// The watermark is read **once, before** the list and citation projection, so
/// every item on the page belongs to the same committed snapshot.
pub async fn list_facts_page(
    store: &PortStore,
    wiki_id: &WikiId,
    query: FactReadQuery,
) -> Result<FactPageView, StoreError> {
    let requested_page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);
    if requested_page < 1 || !(1..=FACT_PAGE_MAX).contains(&page_size) {
        return Err(StoreError::ValidationError(
            "page must be >= 1 and page_size must be in 1..=100".to_string(),
        ));
    }
    let watermark = store.commit_epoch();
    let page = fact_effective_page(query.cursor.as_deref(), requested_page, watermark);
    let filter = ListFactsFilter {
        state: query.state,
        page: Some(page),
        page_size: Some(page_size),
        document_id: query.document_id.as_ref().map(|d| DocumentId(d.clone())),
        cited_document_id: query
            .cited_document_id
            .as_ref()
            .map(|d| DocumentId(d.clone())),
        cited_node_id: query.cited_node_id.as_ref().map(|n| NodeId(n.clone())),
    };
    let list = store.list_facts(wiki_id, &filter).await?;
    // **ER-01 E2 — one lookup per page.** Collect the unique cited document ids
    // across the page's facts, resolve their wikis in a single batched query,
    // then project every citation from that map. The per-citation N+1 is gone;
    // the projection's semantics are unchanged.
    let cited_wikis = cited_wikis(store, &list.items).await?;
    // **C4** — one more batched lookup for the page's attestation exposures: the
    // candidate coordinates are the facts' homes and citations; a page with no
    // attested coordinate issues no second query and projects no block.
    let attestations = attestations_for(store, &list.items).await?;
    let mut items = Vec::with_capacity(list.items.len());
    for fact in &list.items {
        items.push(project_fact_attested(
            wiki_id,
            &cited_wikis,
            fact,
            attestation_of(wiki_id, fact, &attestations),
        ));
    }
    Ok(FactPageView {
        items,
        total: list.total,
        page: list.page,
        page_size: list.page_size,
        cursor: format!("{watermark}:{}", page.saturating_add(1)),
        watermark: watermark.to_string(),
    })
}

/// Read one fact by its exact key, projected for the wire.
///
/// The in-process [`PortStore::get_fact`] keeps its canonical
/// `DocumentNotFound` record; the served route translates **that one variant**
/// to [`StoreError::FactNotFound`] (the §11 24th row), preserving unknown-wiki
/// and validation outcomes.
pub async fn get_fact_view(
    store: &PortStore,
    wiki_id: &WikiId,
    fact_key: &str,
) -> Result<FactView, StoreError> {
    let fact = match store.get_fact(wiki_id, fact_key).await {
        Ok(fact) => fact,
        Err(StoreError::DocumentNotFound) => return Err(StoreError::FactNotFound),
        Err(other) => return Err(other),
    };
    let cited_wikis = cited_wikis(store, std::slice::from_ref(&fact)).await?;
    let attestations = attestations_for(store, std::slice::from_ref(&fact)).await?;
    Ok(project_fact_attested(
        wiki_id,
        &cited_wikis,
        &fact,
        attestation_of(wiki_id, &fact, &attestations),
    ))
}

/// **C4** — the page's (or one fact's) attestation records in **one** batched
/// lookup over the home+citation coordinates. An empty candidate set issues no
/// query at all.
async fn attestations_for(
    store: &PortStore,
    facts: &[Fact],
) -> Result<HashMap<(DocumentId, NodeId), Attestation>, StoreError> {
    let mut seen: HashSet<(DocumentId, NodeId)> = HashSet::new();
    let mut coordinates: Vec<(DocumentId, NodeId)> = Vec::new();
    for fact in facts {
        for coordinate in attestation_candidates(fact) {
            if seen.insert(coordinate.clone()) {
                coordinates.push(coordinate);
            }
        }
    }
    if coordinates.is_empty() {
        return Ok(HashMap::new());
    }
    store.attestations_at(&coordinates).await
}

/// **ER-01 E2** — resolve the wikis of a page's (or one fact's) cited documents
/// in **one** batched lookup. The set is deduplicated and ordered for a stable
/// query; an empty citation set issues no query at all.
async fn cited_wikis(
    store: &PortStore,
    facts: &[Fact],
) -> Result<HashMap<DocumentId, WikiId>, StoreError> {
    let documents = citation_documents(facts);
    if documents.is_empty() {
        return Ok(HashMap::new());
    }
    store.wiki_ids_for_documents(&documents).await
}

/// The **unique**, ordered cited documents of `facts` (the batched lookup's
/// input). An empty citation set yields an empty list, so the caller issues no
/// query at all.
pub fn citation_documents(facts: &[Fact]) -> Vec<DocumentId> {
    let mut unique: BTreeSet<DocumentId> = BTreeSet::new();
    for fact in facts {
        for (document_id, _) in &fact.citations {
            unique.insert(document_id.clone());
        }
    }
    unique.into_iter().collect()
}

/// The **unique**, ordered documents of a raw citation pair list — the batched
/// write-side projection's input (**M4/L9**, B2). Same ordering and de-dup rule
/// as [`citation_documents`].
pub fn citation_documents_of(citations: &[(DocumentId, NodeId)]) -> Vec<DocumentId> {
    let mut unique: BTreeSet<DocumentId> = BTreeSet::new();
    for (document_id, _) in citations {
        unique.insert(document_id.clone());
    }
    unique.into_iter().collect()
}

/// The pure half of the citation projection: `wiki_id` is the cited document's
/// wiki, read from `cited_wikis` (a missing entry stays `None`, never a dropped
/// citation); `cross_wiki` is `wiki_id != the scoped wiki`, and a missing
/// document reads `false` (there is no other wiki to cross into).
pub fn project_citations(
    wiki_id: &WikiId,
    cited_wikis: &HashMap<DocumentId, WikiId>,
    citations: &[(DocumentId, NodeId)],
) -> Vec<FactCitationView> {
    citations
        .iter()
        .map(|(document_id, node_id)| {
            let cited_wiki = cited_wikis.get(document_id).map(|wiki| wiki.0.clone());
            let cross_wiki = cited_wiki
                .as_deref()
                .map(|cited| cited != wiki_id.0.as_str())
                .unwrap_or(false);
            FactCitationView {
                document_id: document_id.0.clone(),
                node_id: node_id.0.clone(),
                wiki_id: cited_wiki,
                cross_wiki,
            }
        })
        .collect()
}

/// The fact half of the projection: the stored fact's fields around the pure
/// citation projection. **ER-01W W1** reuses this from the `createFact` route,
/// so the write's `result` is byte-identical to the E1 read's item.
pub fn project_fact(
    wiki_id: &WikiId,
    cited_wikis: &HashMap<DocumentId, WikiId>,
    fact: &Fact,
) -> FactView {
    project_fact_attested(wiki_id, cited_wikis, fact, None)
}

/// The same projection with the **C4** attestation block (§12 decision 2): the
/// record the caller resolved for the fact's coordinate, if that coordinate is
/// an attestation. `project_fact` is this with `None`, so the two can never
/// drift.
pub fn project_fact_attested(
    wiki_id: &WikiId,
    cited_wikis: &HashMap<DocumentId, WikiId>,
    fact: &Fact,
    attestation: Option<&Attestation>,
) -> FactView {
    FactView {
        fact_key: fact.fact_key.clone(),
        document_id: fact.document_id.0.clone(),
        node_id: fact.node_id.0.clone(),
        value: fact.value.clone(),
        citations: project_citations(wiki_id, cited_wikis, &fact.citations),
        updated_at: fact.updated_at.clone(),
        authorship: fact.authorship,
        attestation: attestation.map(|record| AttestationView {
            document_id: record.document_id.0.clone(),
            node_id: record.node_id.0.clone(),
            reason: record.reason.clone(),
            // **C4b (M2)** — the approval's stored provenance, not the live
            // fact row's: a later write moves the row, not the record.
            authorship: record.authorship,
            caller: record.caller.clone(),
            at: record.at.clone(),
            // **C4b (M3)** — the coordinate the approval replaced.
            replaced: record.replaced.clone(),
        }),
    }
}

/// **C4** — the coordinates of `fact` that could carry an attestation, in
/// precedence order: the home first, then the citations in stored order. This is
/// the batched lookup's input (deduplicated by the store).
pub fn attestation_candidates(fact: &Fact) -> Vec<(DocumentId, NodeId)> {
    let mut coords = vec![(fact.document_id.clone(), fact.node_id.clone())];
    coords.extend(fact.citations.iter().cloned());
    coords
}

/// **C4** — the fact's attestation record from a resolved lookup: the home wins,
/// else the first attested citation in stored order. `None` is an ordinary fact.
///
/// **C4b (H1) — the binding is the gate.** A record counts only when the
/// document's stored `(attests_wiki, attests_fact)` equals **this fact's**
/// `(wiki_id, fact_key)`. A caller-supplied `attestation` tag, and a coordinate
/// another fact's approval created, therefore never attest this fact — the
/// match is never on the tag alone or the `(doc, node)` pair alone.
pub fn attestation_of<'a>(
    wiki_id: &WikiId,
    fact: &Fact,
    attestations: &'a HashMap<(DocumentId, NodeId), Attestation>,
) -> Option<&'a Attestation> {
    let bound = |record: &'a Attestation| {
        if &record.wiki_id == wiki_id && record.fact_key == fact.fact_key {
            Some(record)
        } else {
            None
        }
    };
    attestations
        .get(&(fact.document_id.clone(), fact.node_id.clone()))
        .and_then(bound)
        .or_else(|| {
            fact.citations
                .iter()
                .find_map(|coordinate| attestations.get(coordinate).and_then(bound))
        })
}
