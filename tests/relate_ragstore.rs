//! U1b — the adapter's **`RagStore`** seam (`docs/specs/relate-cutover-spec.md`
//! §5 U1 / §11 U1b).
//!
//! This target is ADDITIVE: it proves `gnosis::relate::PortStore` implements the
//! landed `gnosis::RagStore` trait (so U1c can re-export it as the crate-root
//! `Store`), and it exercises the seam **through the trait only** — the
//! behavioural helpers below are generic over `S: RagStore`, so no inherent
//! `PortStore` method can be reached from them.
//!
//! The four **checked** operations are the A2 equality guard's home
//! (`docs/specs/a2-override-routes-spec.md` §5.2): the presented `Authorship` is
//! compared with the value the record will carry **inside the same critical
//! section as the carrier write** (one relate transaction), so a differing
//! presentation is `StoreError::ValidationError` with nothing written. These
//! tests assert both halves: the accept path records the presented value, and
//! the refusal path leaves the record — read back through the trait — unchanged.

use std::sync::Arc;

use gnosis::relate::PortStore;
use gnosis::{
    Authority, Authorship, AuthorshipSource, CreateDocumentRequest, DeclareCommunityOptions,
    DocumentId, Edge, EdgeKind, EngineState, Graph, ListFactsFilter, MergeFactsOptions, Node,
    NodeId, NodeKind, QueryMode, RagQueryOptions, RagStore, ResolveEntitiesOptions, StoreError,
    UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// The compile-time proof
// ---------------------------------------------------------------------------

/// Compile-time: `T` is a `RagStore`. Instantiating this with `PortStore` is the
/// proof that the adapter carries the whole ~50-method seam (a missing or
/// mis-typed method fails to compile here).
fn assert_ragstore<T: RagStore>(_: &T) {}

/// Compile-time: the seam is `Send + Sync + 'static`, so the shell's
/// `Arc<Store>` sharing shape (`ARC-SHARED-ENGINE`) holds for the adapter.
/// **Note:** `Arc<dyn RagStore>` is NOT constructible and never was — every
/// trait method is return-position `impl Future`, which makes the trait
/// non-dyn-compatible by construction; the landed engine is likewise shared as
/// `Arc<Store>`, never `Arc<dyn RagStore>`.
fn assert_shareable<T: RagStore + 'static>(_: &Arc<T>) {}

#[test]
fn the_port_store_implements_the_ragstore_trait() {
    let store = PortStore::new();
    assert_ragstore(&store);
    let shared = Arc::new(store);
    assert_shareable(&shared);
    // The concurrency shape the server uses: two clones across tasks.
    let a = Arc::clone(&shared);
    let b = Arc::clone(&shared);
    assert_eq!(Arc::strong_count(&shared), 3);
    drop((a, b));
    assert_eq!(Arc::strong_count(&shared), 1);
}

// ---------------------------------------------------------------------------
// Helpers — every store call below is a TRAIT call (`S: RagStore`)
// ---------------------------------------------------------------------------

fn did(s: &str) -> DocumentId {
    DocumentId(s.to_string())
}

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn authorship(source: AuthorshipSource, authority: Authority) -> Authorship {
    Authorship { source, authority }
}

fn human_senior() -> Authorship {
    authorship(AuthorshipSource::Human, Authority::HumanSenior)
}

fn agent() -> Authorship {
    authorship(AuthorshipSource::Agent, Authority::Agent)
}

fn system() -> Authorship {
    authorship(AuthorshipSource::System, Authority::System)
}

fn content_node(doc: &DocumentId, node: &str, value: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: nid(node),
        kind: NodeKind::Content,
        value: Some(value.to_string()),
        fact_key: None,
        target: None,
    }
}

/// A valid Provident graph (§4.1.3): exactly one `doc-head` and one `doc-end`.
fn wellformed_graph(nodes: Vec<Node>) -> Graph {
    let first = nodes[0].node_id.clone();
    let doc = nodes[0].document_id.clone();
    let edge = |kind: EdgeKind, from: NodeId, to: NodeId| Edge {
        source: (doc.clone(), from),
        target: (doc.clone(), to),
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    };
    Graph {
        nodes,
        edges: vec![
            edge(EdgeKind::DocHead, nid("ROOT"), first.clone()),
            edge(EdgeKind::DocEnd, first, nid("END")),
        ],
    }
}

/// Create a wiki + a document whose graph carries `nodes` (`(nodeId, value)`
/// pairs on the new document), all through the trait.
async fn seed_doc<S: RagStore>(
    store: &S,
    wiki: &WikiId,
    title: &str,
    nodes: &[(&str, &str)],
) -> DocumentId {
    let doc = store
        .create_document(
            wiki,
            CreateDocumentRequest {
                title: title.to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document");
    let doc_id = doc.document_id.clone();
    let nodes: Vec<Node> = nodes
        .iter()
        .map(|(id, value)| content_node(&doc_id, id, value))
        .collect();
    let current = store.get_document(&doc_id).await.expect("get_document");
    store
        .update_document(
            &doc_id,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph: wellformed_graph(nodes),
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update_document");
    doc_id
}

// ---------------------------------------------------------------------------
// The behavioural smoke — trait dispatch only
// ---------------------------------------------------------------------------

/// The whole CRUD/graph/fact/retrieval seam, exercised with no inherent call in
/// sight: `S: RagStore` resolves every method through the trait.
async fn smoke<S: RagStore>(store: &S) -> (WikiId, DocumentId) {
    let wiki = store
        .create_wiki("smoke")
        .await
        .expect("create_wiki")
        .wiki_id;
    assert_eq!(store.get_wiki(&wiki).await.expect("get_wiki").wiki_id, wiki);
    assert_eq!(store.list_wikis().await.expect("list_wikis").len(), 1);

    let doc = seed_doc(
        store,
        &wiki,
        "doc",
        &[("n1", "quartz crystal"), ("n2", "granite")],
    )
    .await;
    let read = store.get_document(&doc).await.expect("get_document");
    assert_eq!(read.revision, 1);
    assert_eq!(read.graph.nodes.len(), 2);
    assert_eq!(
        store
            .list_documents(&wiki, &Default::default())
            .await
            .expect("list_documents")
            .total,
        1
    );

    // A fact over the document's own nodes (the citation must resolve).
    let fact = store
        .create_fact(
            &wiki,
            &doc,
            None,
            "color",
            "violet",
            &[(doc.clone(), nid("n1"))],
            &human_senior(),
        )
        .await
        .expect("create_fact");
    assert_eq!(fact.fact_key, "color");
    assert_eq!(fact.authorship, human_senior());
    let read_back = store.get_fact(&wiki, "color").await.expect("get_fact");
    assert_eq!(read_back, fact);
    assert_eq!(
        store
            .list_facts(&wiki, &ListFactsFilter::default())
            .await
            .expect("list_facts")
            .total,
        1
    );

    // A community + its pre-joined read, through the trait.
    let community = store
        .declare_community(
            &[(doc.clone(), nid("n1")), (doc.clone(), nid("n2"))],
            &DeclareCommunityOptions {
                summary: "crystal cluster".into(),
                wiki_id: wiki.clone(),
            },
            &agent(),
        )
        .await
        .expect("declare_community");
    assert_eq!(community.authorship, agent());
    assert_eq!(
        store
            .get_community_context(&community.community_id)
            .await
            .expect("get_community_context")
            .summary,
        "crystal cluster"
    );

    // An unresolved alias is `Ok(None)`, never an error.
    assert_eq!(
        store
            .entity_alias_canonical(&(doc.clone(), nid("n2")))
            .await
            .expect("entity_alias_canonical"),
        None
    );

    // Engine status + a flat RAG query (the audit log records it).
    let status = store.get_engine_status().await;
    assert_eq!(status.state, EngineState::Ready);
    assert_eq!(status.version, env!("CARGO_PKG_VERSION"));
    let result = store
        .rag_query(
            "quartz",
            &RagQueryOptions {
                wiki_id: Some(wiki.clone()),
                top_k: Some(5),
                mode: Some(QueryMode::Flat),
                ..Default::default()
            },
        )
        .await
        .expect("rag_query");
    assert_eq!(result.query, "quartz");
    assert_eq!(result.engine, "gnosis");
    assert!(
        !result.results.is_empty(),
        "the flat lexical leg finds the seeded node"
    );
    assert_eq!(
        store
            .get_query_audit_log()
            .await
            .expect("get_query_audit_log")
            .len(),
        1
    );

    (wiki, doc)
}

#[tokio::test]
async fn the_trait_smoke_passes_on_the_adapter() {
    let store = PortStore::new();
    // Configuration is inherent (the trait exposes no such surface); everything
    // inside `smoke` is a trait call.
    store.set_engine_state(EngineState::Ready);
    let (wiki, doc) = smoke(&store).await;
    // Read the seeded state back once more, still through the trait.
    let (wiki2, doc2): (WikiId, DocumentId) = (wiki, doc);
    assert_eq!(
        store.get_wiki(&wiki2).await.expect("get_wiki").wiki_id,
        wiki2
    );
    assert_eq!(
        store
            .get_document(&doc2)
            .await
            .expect("get_document")
            .document_id,
        doc2
    );
}

// ---------------------------------------------------------------------------
// The four checked operations
// ---------------------------------------------------------------------------

/// Route 1 (`declareCommunityChecked`) is vacuous by **absence of a pre-image**:
/// it records the presented value verbatim and returns this call's own `seq`.
#[tokio::test]
async fn checked_declare_community_records_the_presented_authorship_and_its_seq() {
    let store = PortStore::new();
    let wiki = store.create_wiki("w").await.unwrap().wiki_id;
    let members = [(did("d1"), nid("n1"))];
    let options = DeclareCommunityOptions {
        summary: "s".into(),
        wiki_id: wiki.clone(),
    };

    let (first, seq1) = store
        .declare_community_checked(&members, &options, &human_senior())
        .await
        .expect("route 1 has no pre-image to refuse");
    assert_eq!(first.authorship, human_senior());
    assert!(seq1 > 0, "the tuple's u64 is a committed seq: {seq1}");

    let (second, seq2) = store
        .declare_community_checked(
            &members,
            &DeclareCommunityOptions {
                summary: "s2".into(),
                wiki_id: wiki,
            },
            &agent(),
        )
        .await
        .expect("a declaration is never refused");
    assert_eq!(second.authorship, agent());
    assert!(
        seq2 > seq1,
        "each declaration carries its own commit: {seq1} then {seq2}"
    );
    assert_eq!(
        store
            .get_community(&second.community_id)
            .await
            .expect("get_community")
            .authorship,
        agent()
    );
}

/// Route 2 (`updateCommunitySummaryChecked`) — the hole's own carrier: an equal
/// presentation twice succeeds, a differing one is `ValidationError` and the
/// record (summary + authorship) is unchanged.
#[tokio::test]
async fn checked_update_community_summary_guards_the_recorded_authorship() {
    let store = PortStore::new();
    let wiki = store.create_wiki("w").await.unwrap().wiki_id;
    let (community, _) = store
        .declare_community_checked(
            &[(did("d1"), nid("n1"))],
            &DeclareCommunityOptions {
                summary: "first".into(),
                wiki_id: wiki,
            },
            &human_senior(),
        )
        .await
        .expect("declare_community_checked");
    let id = community.community_id;

    // Same authorship twice: both succeed and both carry a seq.
    let (updated, seq) = store
        .update_community_summary_checked(&id, "second", &human_senior())
        .await
        .expect("a matching presentation is accepted");
    assert_eq!(updated.summary, "second");
    assert_eq!(updated.authorship, human_senior());
    assert!(seq > 0);
    store
        .update_community_summary_checked(&id, "second", &human_senior())
        .await
        .expect("the same presentation is accepted again");

    // A differing presentation is refused BEFORE any write.
    let before = store.get_community(&id).await.expect("get_community");
    let epoch_before = store.epoch();
    let err = store
        .update_community_summary_checked(&id, "overwritten", &agent())
        .await
        .expect_err("a differing presentation is refused");
    assert!(
        matches!(err, StoreError::ValidationError(_)),
        "the refusal reuses the landed ValidationError variant: {err:?}"
    );
    let after = store.get_community(&id).await.expect("get_community");
    assert_eq!(after, before, "a refused call leaves the record untouched");
    assert_eq!(after.summary, "second");
    assert_eq!(after.authorship, human_senior());
    assert_eq!(
        store.epoch(),
        epoch_before,
        "a refused call appends no commit (no token advance)"
    );
}

/// Route 3 (`resolveEntitiesChecked`): `Some(c)` compares against the canonical
/// key's CURRENT entry (`Some(a) ⇒ a`, `None ⇒ presented`); the engine-chosen
/// `None` branch is pinned to `{System, System}`. Both refusals leave every
/// alias mapping and the canonical's provenance unmoved.
#[tokio::test]
async fn checked_resolve_entities_guards_the_canonical_authorship() {
    let store = PortStore::new();
    let wiki = store.create_wiki("w").await.unwrap().wiki_id;
    let doc = seed_doc(
        &store,
        &wiki,
        "entities",
        &[("a1", "a1"), ("a2", "a2"), ("a3", "a3")],
    )
    .await;
    let a1 = (doc.clone(), nid("a1"));
    let a2 = (doc.clone(), nid("a2"));
    let a3 = (doc.clone(), nid("a3"));

    // The engine-chosen branch records `{System, System}` and admits only that
    // exact presentation.
    let (result, recorded, seq) = store
        .resolve_entities_checked(
            std::slice::from_ref(&a3),
            &ResolveEntitiesOptions {
                canonical_id: None,
                wiki_id: wiki.clone(),
            },
            &system(),
        )
        .await
        .expect("the pinned engine-chosen value is admitted");
    assert_eq!(recorded, system());
    assert_eq!(result.canonical_id, a3);
    assert!(seq > 0);
    let err = store
        .resolve_entities_checked(
            std::slice::from_ref(&a3),
            &ResolveEntitiesOptions {
                canonical_id: None,
                wiki_id: wiki.clone(),
            },
            &human_senior(),
        )
        .await
        .expect_err("the engine-chosen branch admits only {System, System}");
    assert!(matches!(err, StoreError::ValidationError(_)));
    assert_eq!(
        store
            .entity_canonical_authorship(&a3)
            .await
            .expect("entity_canonical_authorship"),
        Some(system()),
        "a refused engine-chosen resolve writes nothing"
    );

    // The `Some(c)` branch: first call has no entry (so `would_record` is the
    // presented value), an existing entry is the operand thereafter.
    let options = ResolveEntitiesOptions {
        canonical_id: Some(a1.clone()),
        wiki_id: wiki.clone(),
    };
    let (result, recorded, _) = store
        .resolve_entities_checked(&[a1.clone(), a2.clone()], &options, &agent())
        .await
        .expect("no pre-existing entry admits the presentation");
    assert_eq!(recorded, agent());
    assert_eq!(result.aliases.len(), 1);
    assert_eq!(
        store
            .entity_canonical_authorship(&a1)
            .await
            .expect("entity_canonical_authorship"),
        Some(agent())
    );
    let alias_before = store
        .entity_alias_canonical(&a2)
        .await
        .expect("entity_alias_canonical");
    assert_eq!(alias_before, Some(a1.clone()));

    // Same presentation twice: accepted.
    store
        .resolve_entities_checked(&[a1.clone(), a2.clone()], &options, &agent())
        .await
        .expect("the same presentation is accepted again");

    // Differing presentation: refused with nothing written.
    let err = store
        .resolve_entities_checked(&[a1.clone(), a2.clone()], &options, &human_senior())
        .await
        .expect_err("a differing presentation is refused");
    assert!(matches!(err, StoreError::ValidationError(_)));
    assert_eq!(
        store
            .entity_canonical_authorship(&a1)
            .await
            .expect("entity_canonical_authorship"),
        Some(agent()),
        "a refused resolve writes no provenance"
    );
    assert_eq!(
        store
            .entity_alias_canonical(&a2)
            .await
            .expect("entity_alias_canonical"),
        alias_before,
        "a refused resolve repoints no alias"
    );

    // A different canonical that carries NO entry records the presentation
    // (`None ⇒ presented`) — the accept-side half of the same rule.
    let (_, recorded, _) = store
        .resolve_entities_checked(
            &[a1.clone(), a2.clone()],
            &ResolveEntitiesOptions {
                canonical_id: Some(a2.clone()),
                wiki_id: wiki.clone(),
            },
            &human_senior(),
        )
        .await
        .expect("a canonical with no entry admits the presentation");
    assert_eq!(recorded, human_senior());
    let repointed = store
        .entity_alias_canonical(&a1)
        .await
        .expect("entity_alias_canonical");
    assert_eq!(repointed, Some(a2.clone()));

    // Now `a2` carries an entry: a differing presentation is refused and the
    // alias mapping and the recorded provenance both stay unmoved.
    let err = store
        .resolve_entities_checked(
            &[a1.clone(), a2.clone()],
            &ResolveEntitiesOptions {
                canonical_id: Some(a2.clone()),
                wiki_id: wiki,
            },
            &agent(),
        )
        .await
        .expect_err("a differing presentation is refused");
    assert!(matches!(err, StoreError::ValidationError(_)));
    assert_eq!(
        store
            .entity_alias_canonical(&a1)
            .await
            .expect("entity_alias_canonical"),
        repointed,
        "the alias mapping is unmoved by the refusal"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&a2)
            .await
            .expect("entity_canonical_authorship"),
        Some(human_senior()),
        "the refusal writes no provenance"
    );
}

/// Route 4 (`mergeFactsChecked`): the R-C `max` is the operand, recomputed from
/// the members inside the write's critical section. `{Agent, Agent}` over a
/// `{Human, HumanSenior}` maximum is refused and the canonical fact is
/// untouched (citations, authorship and `updated_at` all unchanged).
#[tokio::test]
async fn checked_merge_facts_guards_the_rc_max() {
    let store = PortStore::new();
    let wiki = store.create_wiki("w").await.unwrap().wiki_id;
    let doc = seed_doc(
        &store,
        &wiki,
        "facts",
        &[("n1", "quartz"), ("n2", "granite")],
    )
    .await;
    let n1 = (doc.clone(), nid("n1"));
    let n2 = (doc.clone(), nid("n2"));
    store
        .create_fact(&wiki, &doc, None, "f1", "same", &[n1], &human_senior())
        .await
        .expect("create_fact f1");
    store
        .create_fact(&wiki, &doc, None, "f2", "same", &[n2], &agent())
        .await
        .expect("create_fact f2");

    let keys = vec!["f1".to_string(), "f2".to_string()];
    let options = MergeFactsOptions {
        canonical_key: "f1".into(),
        wiki_id: wiki.clone(),
    };

    // The R-C `max` of the members is `{Human, HumanSenior}`.
    let (merged, seq) = store
        .merge_facts_checked(&keys, &options, &human_senior())
        .await
        .expect("the max is the admitted presentation");
    assert_eq!(merged.fact_key, "f1");
    assert_eq!(merged.authorship, human_senior());
    assert_eq!(merged.citations.len(), 2, "citations are unioned");
    assert!(seq > 0);

    // The same presentation twice: accepted.
    store
        .merge_facts_checked(&keys, &options, &human_senior())
        .await
        .expect("the same presentation is accepted again");

    // A differing presentation is refused and nothing lands.
    let before = store.get_fact(&wiki, "f1").await.expect("get_fact");
    let err = store
        .merge_facts_checked(&keys, &options, &agent())
        .await
        .expect_err("a presentation below the R-C max is refused");
    assert!(matches!(err, StoreError::ValidationError(_)));
    let after = store.get_fact(&wiki, "f1").await.expect("get_fact");
    assert_eq!(
        after, before,
        "a refused merge moves no citation, no provenance and no updatedAt"
    );

    // Two-component equality: the same authority with a different source is
    // different provenance, so it is refused too.
    let err = store
        .merge_facts_checked(
            &keys,
            &options,
            &authorship(AuthorshipSource::Agent, Authority::HumanSenior),
        )
        .await
        .expect_err("equality is on both Authorship components");
    assert!(matches!(err, StoreError::ValidationError(_)));
    assert_eq!(
        store.get_fact(&wiki, "f1").await.expect("get_fact"),
        before,
        "the second refusal also lands nothing"
    );
}
