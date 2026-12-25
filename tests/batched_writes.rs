//! **C1+C2 — commit-batched writes (internal)**: the ordered batch executor and
//! the post-state validator.
//!
//! Authority: `docs/specs/commit-batched-writes-review.md` §3 (semantics), §5
//! (tokens/feed/preconditions), §6 (one transaction, one lock order, the
//! post-state pass) and §7 (the scenarios). This target proves the internal half
//! only — there is no wire route yet (C3).
//!
//! What is pinned:
//!
//! * the split + re-point (`[updateDocument, updateFact]`) commits atomically and
//!   the fact sees a node the same batch created;
//! * the delete + retire (`[deleteFact, deleteDocument]`) commits;
//! * the annotation move (`[updateDocument, assignOntologyInstance]`) leaves no
//!   orphan;
//! * a dangling citation with no approval rolls the whole batch back and names
//!   the op and invariant; no `:Change` row, document or fact moved;
//! * a stale fact precondition applies nothing;
//! * the single-write gates still refuse;
//! * a structural failure names the op and rolls the batch back.
//!
//! **C3** adds the **wire** half: the same transitions over HTTP against the
//! real `gnosis-server` (`POST /batch`), the `dryRun` mode, the limits, the
//! token-less `401`, the per-op tokens/cursor and the feed frames they name.
//!
//! **C4** adds the **fiat approval** (`approveFact`, §12 decision 2): the
//! attestation document it materializes, the re-pointed home/citation, the
//! additive `attestation` block the fact read exposes, the supersession rule, the
//! recorded authority (and the engine's no-policy stance), the dry run's no-op
//! and the §12.2 should-have doc assertion (the future flag is **not**
//! implemented and a fiat approval must not satisfy it).

use std::collections::BTreeMap;
use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

use gnosis::ontology::{OntologyEntity, OntologyIdentity, OntologyValueType};
use gnosis::relate::{
    AttestationTarget, BatchError, BatchOp, BatchResult, RelateStore, SpikeError,
};
use gnosis::{
    AttestationCoordinate, Authority, Authorship, AuthorshipSource, Document, DocumentId, Graph,
    ListDocumentsFilter, Node, NodeId, NodeKind, ReferenceState, StoreError, UpdateFactRequest,
    WikiId,
};

// ---------------------------------------------------------------------------
// Fixtures (the ER-02 / A2 shapes)
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn content_node(doc: &DocumentId, name: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: nid(name),
        kind: NodeKind::Content,
        value: Some(format!("content of {name}")),
        fact_key: None,
        target: None,
    }
}

fn edge(
    kind: gnosis::EdgeKind,
    source: (DocumentId, NodeId),
    target: (DocumentId, NodeId),
) -> gnosis::Edge {
    gnosis::Edge {
        source,
        target,
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }
}

fn graph_with_nodes(doc: &DocumentId, names: &[&str]) -> Graph {
    let nodes: Vec<Node> = names.iter().map(|n| content_node(doc, n)).collect();
    Graph {
        nodes: nodes.clone(),
        edges: vec![
            edge(
                gnosis::EdgeKind::DocHead,
                (doc.clone(), nid("ROOT")),
                (doc.clone(), nodes[0].node_id.clone()),
            ),
            edge(
                gnosis::EdgeKind::DocEnd,
                (doc.clone(), nodes[0].node_id.clone()),
                (doc.clone(), nid("END")),
            ),
        ],
    }
}

/// A wiki + a home document carrying two content nodes (`n1`, `n2`) at
/// revision 1.
fn seeded_wiki(store: &RelateStore, name: &str) -> (WikiId, DocumentId) {
    let wiki = store.create_wiki(name).expect("create wiki").wiki_id;
    let doc = store
        .create_document(&wiki, "home", &[], None)
        .expect("create document");
    store
        .update_document_meta(
            &doc.document_id,
            &graph_with_nodes(&doc.document_id, &["n1", "n2"]),
            &[],
            0,
            None,
            None,
        )
        .expect("seed nodes");
    (wiki, doc.document_id)
}

fn agent_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    }
}

fn doc_nodes(doc: &Document) -> Vec<String> {
    let mut names: Vec<String> = doc
        .graph
        .nodes
        .iter()
        .map(|n| n.node_id.0.clone())
        .collect();
    names.sort();
    names
}

fn store_error(error: &BatchError) -> &StoreError {
    match &error.error {
        SpikeError::Store(error) => error,
        other => panic!("not a StoreError: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// §7 — chunk split + fact re-point
// ---------------------------------------------------------------------------

/// `[updateDocument, updateFact(re-point)]`: the rewrite removes `n1` (the
/// fact's old home and citation), the update re-points both to `n3` — which the
/// same batch's rewrite creates — and the post-state pass accepts the final
/// graph. The single-write rewrite is refused first, proving the gate still
/// exists and the batch is the additive path.
#[test]
fn chunk_split_and_fact_repoint_commit_in_one_transaction() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");

    let split = graph_with_nodes(&doc, &["n2", "n3"]);
    // The single write still refuses: `n1` is a committed fact's home/citation.
    assert!(matches!(
        store.update_document_meta(&doc, &split, &[], 1, None, None),
        Err(SpikeError::Store(StoreError::DocumentInUse))
    ));

    let before = store.change_cursor().expect("cursor");
    let ops = vec![
        BatchOp::UpdateDocument {
            document_id: doc.clone(),
            graph: split,
            vectors: Vec::new(),
            base_revision: 1,
            title: None,
            tags: None,
        },
        BatchOp::UpdateFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            request: UpdateFactRequest {
                value: "MIT".to_string(),
                citations: vec![(doc.clone(), nid("n3"))],
                node_id: Some(nid("n3")),
            },
            authorship: agent_authorship(),
            precondition: None,
        },
    ];
    let outcomes = store.apply_batch(&ops).expect("the batch commits");

    // One op, one outcome, one row: the tokens are contiguous from the base.
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0].token, before + 1);
    assert_eq!(outcomes[1].token, before + 2);
    match &outcomes[0].result {
        BatchResult::Document(document) => {
            assert_eq!(document.revision, 2);
            assert_eq!(doc_nodes(document), vec!["n2", "n3"]);
        }
        other => panic!("expected the updated document, got {other:?}"),
    }
    match &outcomes[1].result {
        BatchResult::Fact(fact) => {
            assert_eq!(fact.node_id, nid("n3"));
            assert_eq!(fact.citations, vec![(doc.clone(), nid("n3"))]);
        }
        other => panic!("expected the updated fact, got {other:?}"),
    }

    // The committed final state.
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.node_id, nid("n3"));
    assert_eq!(fact.citations, vec![(doc.clone(), nid("n3"))]);
    let document = store.get_document(&doc).expect("read").expect("the doc");
    assert_eq!(document.revision, 2);
    assert_eq!(doc_nodes(&document), vec!["n2", "n3"]);

    // The change feed: two rows, in op order, whose seqs equal the outcomes.
    let rows = store.changes_since(before).expect("feed");
    assert_eq!(
        rows.iter().map(|row| row.kind.as_str()).collect::<Vec<_>>(),
        vec!["update_document", "update_fact"]
    );
    assert_eq!(rows[0].seq, outcomes[0].token);
    assert_eq!(rows[1].seq, outcomes[1].token);
    assert_eq!(store.change_cursor().expect("cursor"), before + 2);
}

// ---------------------------------------------------------------------------
// §7 — delete a document with homed facts
// ---------------------------------------------------------------------------

/// `[deleteFact, deleteDocument]`: the retire lifts the delete's pre-state fact
/// gate, so the final state has no fact homed in the vanished document.
#[test]
fn delete_fact_then_delete_document_commit() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");

    // The single delete still refuses (the fact homes and cites `n1`).
    assert!(matches!(
        store.delete_document(&doc),
        Err(SpikeError::Store(StoreError::DocumentInUse))
    ));

    let before = store.change_cursor().expect("cursor");
    let ops = vec![
        BatchOp::DeleteFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            precondition: None,
        },
        BatchOp::DeleteDocument {
            document_id: doc.clone(),
        },
    ];
    let outcomes = store.apply_batch(&ops).expect("the batch commits");
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0].token, before + 1);
    assert_eq!(outcomes[1].token, before + 2);
    match &outcomes[0].result {
        BatchResult::FactDeleted(retired) => {
            assert_eq!(retired.fact_key, "license");
            assert_eq!(retired.node_id, nid("n1"));
        }
        other => panic!("expected the retired fact, got {other:?}"),
    }
    assert_eq!(
        outcomes[1].result,
        BatchResult::DocumentDeleted(doc.clone())
    );

    assert!(store.get_document(&doc).expect("read").is_none());
    assert!(matches!(
        store.get_fact(&wiki, "license"),
        Err(SpikeError::Store(StoreError::DocumentNotFound))
    ));
    let rows = store.changes_since(before).expect("feed");
    assert_eq!(
        rows.iter().map(|row| row.kind.as_str()).collect::<Vec<_>>(),
        vec!["delete_fact", "delete_document"]
    );
}

// ---------------------------------------------------------------------------
// §7 — move an annotation off a removed node
// ---------------------------------------------------------------------------

/// `[updateDocument, assignOntologyInstance(new)]`: the rewrite prunes the
/// annotation on the removed `n1`, the assign writes a fresh one on `n2`, and
/// the post-state §6.4 scan finds no orphan. The assign sees the batch's own
/// rewritten node set (it would fail against the committed pre-state).
#[test]
fn annotation_moves_off_a_removed_node_without_an_orphan() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (_wiki, doc) = seeded_wiki(&store, "w1");
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("declare type");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("declare property");
    let mut supplied = BTreeMap::new();
    supplied.insert("email".to_string(), serde_json::json!("a@b"));
    store
        .assign_ontology_instance(
            OntologyEntity::Node,
            "Person",
            &OntologyIdentity::Node {
                document_id: doc.0.clone(),
                node_id: "n1".to_string(),
            },
            &supplied,
        )
        .expect("seed the annotation");

    let before = store.change_cursor().expect("cursor");
    let ops = vec![
        BatchOp::UpdateDocument {
            document_id: doc.clone(),
            graph: graph_with_nodes(&doc, &["n2"]),
            vectors: Vec::new(),
            base_revision: 1,
            title: None,
            tags: None,
        },
        BatchOp::AssignOntologyInstance {
            entity: OntologyEntity::Node,
            type_name: "Person".to_string(),
            identity: OntologyIdentity::Node {
                document_id: doc.0.clone(),
                node_id: "n2".to_string(),
            },
            supplied: supplied.clone(),
        },
    ];
    let outcomes = store.apply_batch(&ops).expect("the batch commits");
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0].token, before + 1);
    // The assign records no change row today, so its token stays the sentinel.
    assert_eq!(outcomes[1].token, 0);

    let (instances, total) = store
        .list_ontology_instances("Person", 1, 10, None, None)
        .expect("list instances");
    assert_eq!(total, 1, "exactly one annotation survives the move");
    assert_eq!(
        instances[0].identity,
        OntologyIdentity::Node {
            document_id: doc.0.clone(),
            node_id: "n2".to_string(),
        },
        "the annotation is now on the surviving node"
    );
    let integrity = store.ontology_integrity().expect("integrity");
    assert!(integrity.valid, "no orphan: {:?}", integrity.errors);
    assert!(integrity.orphans.is_empty());
}

// ---------------------------------------------------------------------------
// §7 — dangling citation, no approval → rollback, op named
// ---------------------------------------------------------------------------

/// A rewrite that removes a cited node while the fact's home survives the batch
/// passes the deferred pre-state gate but fails the post-state citation
/// predicate. The whole transaction rolls back: no document revision, no fact
/// change, no `:Change` row; the error names op 0 and the invariant.
#[test]
fn dangling_citation_rolls_back_nothing_and_names_the_op() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    // Home `n2` survives; the citation `n1` is what the rewrite removes.
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let before = store.change_cursor().expect("cursor");

    let ops = vec![BatchOp::UpdateDocument {
        document_id: doc.clone(),
        graph: graph_with_nodes(&doc, &["n2"]),
        vectors: Vec::new(),
        base_revision: 1,
        title: None,
        tags: None,
    }];
    let error = store.apply_batch(&ops).expect_err("the post-state refuses");
    assert_eq!(error.failed_op, 0, "the rewrite is the failing op");
    assert_eq!(error.invariant, Some("citation_resolves"));
    assert!(!error.applied);
    let message = error.error.to_string();
    assert!(
        message.contains("cites") && message.contains("does not resolve"),
        "the invariant is named: {message}"
    );

    // Nothing applied: the same revision, the same node set, the same fact and
    // the same cursor (no row, no lexical/graph mutation).
    let document = store.get_document(&doc).expect("read").expect("the doc");
    assert_eq!(document.revision, 1);
    assert_eq!(doc_nodes(&document), vec!["n1", "n2"]);
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.citations, vec![(doc.clone(), nid("n1"))]);
    assert_eq!(store.change_cursor().expect("cursor"), before);
    assert!(store.changes_since(before).expect("feed").is_empty());
}

// ---------------------------------------------------------------------------
// §7 — stale fact precondition
// ---------------------------------------------------------------------------

/// A stale `precondition` conflicts inside the batch's transaction; the batch
/// rolls back and nothing (not even the untouched earlier ops) is applied.
#[test]
fn stale_fact_precondition_applies_nothing() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let (_, token) = store
        .create_fact_changed(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact with a row");
    let before = store.change_cursor().expect("cursor");
    assert_eq!(token, before);

    let ops = vec![BatchOp::UpdateFact {
        wiki_id: wiki.clone(),
        fact_key: "license".to_string(),
        request: UpdateFactRequest {
            value: "Apache-2.0".to_string(),
            citations: vec![(doc.clone(), nid("n2"))],
            node_id: Some(nid("n2")),
        },
        authorship: agent_authorship(),
        precondition: Some(token + 1),
    }];
    let error = store
        .apply_batch(&ops)
        .expect_err("the stale token refuses");
    assert_eq!(error.failed_op, 0);
    assert!(!error.applied);
    assert!(matches!(store_error(&error), StoreError::ConflictError));

    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.value, "MIT", "the stale update wrote nothing");
    assert_eq!(fact.node_id, nid("n1"));
    assert_eq!(store.change_cursor().expect("cursor"), before);
    assert!(store.changes_since(before).expect("feed").is_empty());
}

// ---------------------------------------------------------------------------
// Single-write behaviour is unchanged
// ---------------------------------------------------------------------------

/// The batch path is additive: both fact gates still refuse a lone rewrite and
/// a lone delete, and neither moved the document.
#[test]
fn single_write_gates_still_refuse() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");

    assert!(matches!(
        store.update_document_meta(&doc, &graph_with_nodes(&doc, &["n2"]), &[], 1, None, None),
        Err(SpikeError::Store(StoreError::DocumentInUse))
    ));
    assert!(matches!(
        store.delete_document(&doc),
        Err(SpikeError::Store(StoreError::DocumentInUse))
    ));

    let document = store.get_document(&doc).expect("read").expect("the doc");
    assert_eq!(document.revision, 1, "the refusals wrote nothing");
    assert_eq!(doc_nodes(&document), vec!["n1", "n2"]);
    assert_eq!(store.change_cursor().expect("cursor"), 0);
}

// ---------------------------------------------------------------------------
// A structural failure names the op index and rolls back
// ---------------------------------------------------------------------------

/// The deferred gates do not defer the per-op structural checks: a later op's
/// invalid title is caught by op 1, and op 0's valid create is rolled back.
#[test]
fn a_structural_failure_names_the_op_and_rolls_everything_back() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, _) = seeded_wiki(&store, "w1");
    let before_docs = store
        .list_documents(&wiki, &ListDocumentsFilter::default())
        .expect("documents")
        .total;
    let before = store.change_cursor().expect("cursor");

    let ops = vec![
        BatchOp::CreateDocument {
            wiki_id: wiki.clone(),
            title: "kept".to_string(),
            tags: Vec::new(),
            author: None,
        },
        BatchOp::CreateDocument {
            wiki_id: wiki.clone(),
            title: String::new(),
            tags: Vec::new(),
            author: None,
        },
    ];
    let error = store
        .apply_batch(&ops)
        .expect_err("the empty title refuses");
    assert_eq!(error.failed_op, 1);
    assert!(error.invariant.is_none());
    assert!(!error.applied);

    assert_eq!(
        store
            .list_documents(&wiki, &ListDocumentsFilter::default())
            .expect("documents")
            .total,
        before_docs,
        "op 0's create rolled back"
    );
    assert_eq!(store.change_cursor().expect("cursor"), before);
}

// ===========================================================================
// C4 — the fiat approval (`approveFact`)
//
// §12 decision 2: an approval is **not** a waiver flag. It materializes a real
// attestation document in the fact's wiki and re-points the invalidated
// coordinate (the home, or one named citation) to its content node, so the fact
// has a valid, auditable coordinate. The attestation document is the record; the
// fact read exposes it additively; a later re-point supersedes it (no revocation
// op); the engine records the caller/authorship and enforces no policy.
// ===========================================================================

/// `[updateDocument` removing the cited node, `approveFact(citation)`]: the
/// rewrite's intermediate dangling citation is repaired by the approval in the
/// same transaction. The attestation document exists with the fact named in its
/// title and the reason on its content node; the fact's citation now names the
/// attestation, the read exposes the block, and the op's token is the **fact
/// row's** seq (the `create_document` row keeps its own).
#[test]
fn approve_fact_repoints_an_removed_citation_to_the_attestation() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let reason = "the operator accepts MIT by fiat";
    let before = store.change_cursor().expect("cursor");

    let ops = vec![
        BatchOp::UpdateDocument {
            document_id: doc.clone(),
            graph: graph_with_nodes(&doc, &["n2"]),
            vectors: Vec::new(),
            base_revision: 1,
            title: None,
            tags: None,
        },
        BatchOp::ApproveFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            reason: reason.to_string(),
            caller: "user:alice".to_string(),
            authorship: agent_authorship(),
            replaces: AttestationTarget::Citation {
                document_id: doc.clone(),
                node_id: nid("n1"),
            },
        },
    ];
    let outcomes = store.apply_batch(&ops).expect("the batch commits");
    assert_eq!(outcomes.len(), 2);
    // update_document = before+1, the attestation's create_document = before+2,
    // the fact's update_fact = before+3 (the op's token).
    assert_eq!(outcomes[0].token, before + 1);
    assert_eq!(outcomes[1].token, before + 3);

    let (attestation_id, attestation_node) = match &outcomes[1].result {
        BatchResult::FactApproved { fact, attestation } => {
            assert_eq!(fact.document_id, doc, "the citation form keeps the home");
            assert_eq!(fact.node_id, nid("n2"));
            assert_eq!(
                fact.citations,
                vec![(attestation.document_id.clone(), attestation.node_id.clone())],
                "the dangling citation was replaced by the attestation"
            );
            assert_eq!(attestation.reason, reason);
            assert_eq!(fact.authorship, agent_authorship());
            (attestation.document_id.clone(), attestation.node_id.clone())
        }
        other => panic!("expected the approved fact, got {other:?}"),
    };

    // The attestation document is a real `:Doc` in the fact's wiki: the fact in
    // its title, the reason on its one content node, the caller as its author.
    let attestation_doc = store
        .get_document(&attestation_id)
        .expect("read")
        .expect("the attestation document exists");
    assert_eq!(attestation_doc.wiki_id, wiki);
    assert!(
        attestation_doc.title.contains("license") && attestation_doc.title.contains(reason),
        "the title names the fact and the reason: {:?}",
        attestation_doc.title
    );
    assert!(attestation_doc.tags.iter().any(|tag| tag == "attestation"));
    assert_eq!(attestation_doc.author.as_deref(), Some("user:alice"));
    assert_eq!(
        attestation_doc.revision, 0,
        "the attestation's own graph is the create, not a revision bump"
    );
    assert_eq!(
        doc_nodes(&attestation_doc),
        vec![attestation_node.0.clone()]
    );
    assert_eq!(
        attestation_doc.graph.nodes[0].value.as_deref(),
        Some(reason),
        "the content node holds the attestation"
    );

    // The fact's own row and the read's additive block.
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(
        fact.citations,
        vec![(attestation_id.clone(), attestation_node.clone())]
    );
    let attestations = store
        .attestations_at(&gnosis::facts::attestation_candidates(&fact))
        .expect("the attestation lookup");
    let view = gnosis::facts::project_fact_attested(
        &wiki,
        &std::collections::HashMap::new(),
        &fact,
        gnosis::facts::attestation_of(&wiki, &fact, &attestations),
    );
    let block = view.attestation.expect("the read exposes the attestation");
    assert_eq!(block.document_id, attestation_id.0);
    assert_eq!(block.node_id, attestation_node.0);
    assert_eq!(block.reason, reason);
    assert_eq!(block.authorship, agent_authorship());

    // The rows: the rewrite, the attestation's create, the fact's re-point — in
    // op order, with the contiguous seqs the tokens name.
    let rows = store.changes_since(before).expect("feed");
    assert_eq!(
        rows.iter().map(|row| row.kind.as_str()).collect::<Vec<_>>(),
        vec!["update_document", "create_document", "update_fact"]
    );
    assert_eq!(
        rows.iter().map(|row| row.seq).collect::<Vec<_>>(),
        vec![before + 1, before + 2, before + 3]
    );
}

/// `[deleteDocument, approveFact(home)]`: the fact's home document is deleted in
/// the same batch; the approval re-points the home **and** the citations that
/// vanished with it to the attestation, so the final state is valid.
#[test]
fn approve_fact_repoints_a_deleted_home_to_the_attestation() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let before = store.change_cursor().expect("cursor");

    let ops = vec![
        BatchOp::DeleteDocument {
            document_id: doc.clone(),
        },
        BatchOp::ApproveFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            reason: "the source was retired; the operator asserts MIT".to_string(),
            caller: "user:alice".to_string(),
            authorship: agent_authorship(),
            replaces: AttestationTarget::Home,
        },
    ];
    let outcomes = store.apply_batch(&ops).expect("the batch commits");
    assert_eq!(outcomes[0].token, before + 1);
    assert_eq!(outcomes[1].token, before + 3);

    let (attestation_id, attestation_node) = match &outcomes[1].result {
        BatchResult::FactApproved { fact, attestation } => {
            assert_eq!(
                (fact.document_id.clone(), fact.node_id.clone()),
                (attestation.document_id.clone(), attestation.node_id.clone()),
                "the home is the attestation coordinate"
            );
            assert_eq!(
                fact.citations,
                vec![(attestation.document_id.clone(), attestation.node_id.clone())],
                "the citation that vanished with the home is re-pointed too"
            );
            assert!(store.get_document(&doc).expect("read").is_none());
            (attestation.document_id.clone(), attestation.node_id.clone())
        }
        other => panic!("expected the approved fact, got {other:?}"),
    };
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.document_id, attestation_id);
    assert_eq!(fact.node_id, attestation_node);
    let attestations = store
        .attestations_at(&gnosis::facts::attestation_candidates(&fact))
        .expect("the attestation lookup");
    assert!(
        gnosis::facts::attestation_of(&wiki, &fact, &attestations).is_some(),
        "the home coordinate reads as an attestation"
    );

    let rows = store.changes_since(before).expect("feed");
    assert_eq!(
        rows.iter().map(|row| row.kind.as_str()).collect::<Vec<_>>(),
        vec!["delete_document", "create_document", "update_fact"]
    );
}

/// **Supersession (no revocation op).** A citation approval is superseded by a
/// later `updateFact` that replaces the citation list with a real node: the
/// fact's coordinate is no longer the attestation, so the read's block is gone,
/// while the attestation document itself stays as the audit record.
#[test]
fn a_later_repoint_supersedes_the_attestation() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");

    // Rewrite to n2 only, then attest the removed citation.
    let approved = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "fiat, first".to_string(),
                caller: "user:alice".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("the approval commits");
    let attestation_id = match &approved[1].result {
        BatchResult::FactApproved { attestation, .. } => attestation.document_id.clone(),
        other => panic!("expected the approved fact, got {other:?}"),
    };

    // The real re-point: add n3 and cite it instead of the attestation.
    store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2", "n3"]),
                vectors: Vec::new(),
                base_revision: 2,
                title: None,
                tags: None,
            },
            BatchOp::UpdateFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                request: UpdateFactRequest {
                    value: "MIT".to_string(),
                    citations: vec![(doc.clone(), nid("n3"))],
                    node_id: None,
                },
                authorship: agent_authorship(),
                precondition: None,
            },
        ])
        .expect("the superseding re-point commits");

    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.citations, vec![(doc.clone(), nid("n3"))]);
    let attestations = store
        .attestations_at(&gnosis::facts::attestation_candidates(&fact))
        .expect("the attestation lookup");
    assert!(
        gnosis::facts::attestation_of(&wiki, &fact, &attestations).is_none(),
        "the superseded coordinate no longer reads as an attestation"
    );
    assert!(
        store.get_document(&attestation_id).expect("read").is_some(),
        "the attestation document stays as the audit record (no revocation op)"
    );
}

/// `validate_batch` (the `dryRun` mode) runs the approval and the post-state pass
/// and then rolls everything back: the rewrite, the attestation document, the
/// fact re-point and every row/cursor move.
#[test]
fn a_dry_run_approves_nothing() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let before = store.change_cursor().expect("cursor");
    let documents_before = store
        .list_documents(&wiki, &ListDocumentsFilter::default())
        .expect("documents")
        .total;

    let preview = store
        .validate_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "preview only".to_string(),
                caller: "user:alice".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("the dry run validates");
    assert!(
        preview.iter().all(|outcome| outcome.token == 0),
        "a dry-run token is a preview: the outcomes carry zero tokens"
    );
    let preview_attestation = match &preview[1].result {
        BatchResult::FactApproved { attestation, .. } => attestation.document_id.clone(),
        other => panic!("expected the previewed approval, got {other:?}"),
    };

    // Nothing persisted: the same revision, the same fact, no attestation
    // document, no row and the same cursor.
    let document = store.get_document(&doc).expect("read").expect("the doc");
    assert_eq!(document.revision, 1);
    assert_eq!(doc_nodes(&document), vec!["n1", "n2"]);
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.citations, vec![(doc.clone(), nid("n1"))]);
    assert!(
        store
            .get_document(&preview_attestation)
            .expect("read")
            .is_none(),
        "the previewed attestation document does not exist"
    );
    assert_eq!(
        store
            .list_documents(&wiki, &ListDocumentsFilter::default())
            .expect("documents")
            .total,
        documents_before
    );
    assert_eq!(store.change_cursor().expect("cursor"), before);
    assert!(store.changes_since(before).expect("feed").is_empty());
}

/// **Authority is recorded, never arbitrated.** The approval's `authorship` is
/// written to the fact row and the `caller` is recorded as the attestation
/// document's author; a still-resolving coordinate and a blank reason are the
/// op's structural refusals (nothing written).
#[test]
fn approve_fact_records_authority_and_refuses_a_live_coordinate() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let before = store.change_cursor().expect("cursor");
    let human = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };

    // The home still resolves: a fiat approval is only for an invalid coordinate.
    let error = store
        .apply_batch(&[BatchOp::ApproveFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            reason: "no reason to approve a live fact".to_string(),
            caller: "user:bob".to_string(),
            authorship: human,
            replaces: AttestationTarget::Home,
        }])
        .expect_err("a live home is refused");
    assert_eq!(error.failed_op, 0);
    assert!(matches!(
        store_error(&error),
        StoreError::ValidationError(_)
    ));
    assert_eq!(store.change_cursor().expect("cursor"), before);

    // The derived `fact-<key>` home is a legal synthetic coordinate (the C2
    // validator's rule), so a fact carrying it is not approvable by fiat either.
    store
        .create_fact(
            &wiki,
            &doc,
            None,
            "derived",
            "MIT",
            &[(doc.clone(), nid("n2"))],
            &agent_authorship(),
        )
        .expect("create fact with the derived home");
    let error = store
        .apply_batch(&[BatchOp::ApproveFact {
            wiki_id: wiki.clone(),
            fact_key: "derived".to_string(),
            reason: "the derived home is legal".to_string(),
            caller: "user:bob".to_string(),
            authorship: human,
            replaces: AttestationTarget::Home,
        }])
        .expect_err("the derived home counts as resolved");
    assert!(matches!(
        store_error(&error),
        StoreError::ValidationError(_)
    ));

    // An empty reason is the same structural class.
    let error = store
        .apply_batch(&[BatchOp::ApproveFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            reason: "   ".to_string(),
            caller: "user:bob".to_string(),
            authorship: human,
            replaces: AttestationTarget::Citation {
                document_id: doc.clone(),
                node_id: nid("n1"),
            },
        }])
        .expect_err("a blank reason is refused");
    assert!(matches!(
        store_error(&error),
        StoreError::ValidationError(_)
    ));

    // A real approval records the caller and the authorship.
    let outcomes = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "the operator accepts MIT".to_string(),
                caller: "user:bob".to_string(),
                authorship: human,
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("the approval commits");
    let (attestation_id, approved) = match &outcomes[1].result {
        BatchResult::FactApproved { fact, attestation } => {
            assert_eq!(
                fact.authorship, human,
                "the approval's authorship is stored"
            );
            (attestation.document_id.clone(), fact.clone())
        }
        other => panic!("expected the approved fact, got {other:?}"),
    };
    let stored = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(stored.authorship, human);
    let attestation_doc = store
        .get_document(&attestation_id)
        .expect("read")
        .expect("the attestation");
    assert_eq!(
        attestation_doc.author.as_deref(),
        Some("user:bob"),
        "the caller is recorded on the record"
    );
    let attestations = store
        .attestations_at(&gnosis::facts::attestation_candidates(&approved))
        .expect("the attestation lookup");
    let view = gnosis::facts::project_fact_attested(
        &wiki,
        &std::collections::HashMap::new(),
        &approved,
        gnosis::facts::attestation_of(&wiki, &approved, &attestations),
    );
    let block = view.attestation.expect("the approved coordinate");
    assert_eq!(block.authorship, human);
    assert!(
        !block.at.is_empty(),
        "the attestation carries its timestamp"
    );
}

// ===========================================================================
// C4b — the binding, the pre-batch precondition and the audit record
//
// The adversarial pass' cells. H1: an attestation is bound to the fact its
// approval re-pointed — a caller-supplied `attestation` tag is inert, and a
// fact citing another fact's attested coordinate is not itself attested. M1:
// a precondition compares against the **pre-batch** `last_seq`. M2: the block
// reports the approval's stored authorship, never the live fact row's. L4: the
// attestation's own graph takes no revision bump/`update_document` row. L6: a
// citation-form approval does not stale the untouched home.
// ===========================================================================

/// **H1 (blocking) — the four-step forgery.** An ordinary `createDocument`
/// carrying the `attestation`/`operator-assertion` tags, an operator-supplied
/// reason node, and a fact that cites that node is **not** an approval: only
/// `approveFact` writes the `(wiki, fact)` binding the read checks. The tags are
/// cosmetic; the read exposes **no** `attestation` key.
#[test]
fn a_forged_attestation_tag_is_not_an_attestation() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");

    // 1. The caller creates a document that *looks* like an attestation.
    let forged = store
        .create_document(
            &wiki,
            "Attestation: license - forged",
            &["attestation".to_string(), "operator-assertion".to_string()],
            Some("user:mallory"),
        )
        .expect("the ordinary create path accepts the tags");
    // 2. The caller writes a reason-looking node into it.
    store
        .update_document_meta(
            &forged.document_id,
            &graph_with_nodes(&forged.document_id, &["attestation"]),
            &[],
            0,
            None,
            None,
        )
        .expect("the forged graph");
    // 3. The caller cites the forged node from a fact.
    store
        .create_fact(
            &wiki,
            &home,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(forged.document_id.clone(), nid("attestation"))],
            &agent_authorship(),
        )
        .expect("the fact cites the forged node");

    // 4. The read must not report a fiat approval that never happened.
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    let attestations = store
        .attestations_at(&gnosis::facts::attestation_candidates(&fact))
        .expect("the attestation lookup");
    assert!(
        gnosis::facts::attestation_of(&wiki, &fact, &attestations).is_none(),
        "a caller-supplied tag is not an approval"
    );
    let view = gnosis::facts::project_fact_attested(
        &wiki,
        &std::collections::HashMap::new(),
        &fact,
        gnosis::facts::attestation_of(&wiki, &fact, &attestations),
    );
    assert!(
        view.attestation.is_none(),
        "the fact read exposes no attestation key: {view:?}"
    );
}

/// **H1 (blocking) — the cross-fact citation.** Fact B cites fact A's attested
/// coordinate. The record is bound to A's `(wiki, fact_key)`, so B's read does
/// not inherit A's reason/timestamp: B is an ordinary fact.
#[test]
fn a_fact_citing_another_facts_attestation_is_not_attested_itself() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license_a",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact A");
    // A's citation is removed and attested by fiat.
    let approved = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license_a".to_string(),
                reason: "A's operator reason".to_string(),
                caller: "user:alice".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("A's approval commits");
    let (att_doc, att_node, att_reason) = match &approved[1].result {
        BatchResult::FactApproved { attestation, .. } => (
            attestation.document_id.clone(),
            attestation.node_id.clone(),
            attestation.reason.clone(),
        ),
        other => panic!("expected A's approval, got {other:?}"),
    };

    // B cites A's attested coordinate (a perfectly resolving citation).
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license_b",
            "MIT",
            &[(att_doc.clone(), att_node.clone())],
            &agent_authorship(),
        )
        .expect("create fact B");

    let fact_b = store.get_fact(&wiki, "license_b").expect("fact B");
    let records = store
        .attestations_at(&gnosis::facts::attestation_candidates(&fact_b))
        .expect("the attestation lookup");
    assert!(
        gnosis::facts::attestation_of(&wiki, &fact_b, &records).is_none(),
        "B cannot inherit A's attestation ({att_reason:?})"
    );
    let view = gnosis::facts::project_fact_attested(
        &wiki,
        &std::collections::HashMap::new(),
        &fact_b,
        gnosis::facts::attestation_of(&wiki, &fact_b, &records),
    );
    assert!(
        view.attestation.is_none(),
        "B's read carries no attestation block"
    );

    // A still does: the legitimate record is intact.
    let fact_a = store.get_fact(&wiki, "license_a").expect("fact A");
    let records = store
        .attestations_at(&gnosis::facts::attestation_candidates(&fact_a))
        .expect("the attestation lookup");
    let block = gnosis::facts::project_fact_attested(
        &wiki,
        &std::collections::HashMap::new(),
        &fact_a,
        gnosis::facts::attestation_of(&wiki, &fact_a, &records),
    )
    .attestation
    .expect("A's legitimate approval still shows its block");
    assert_eq!(block.document_id, att_doc.0);
    assert_eq!(block.node_id, att_node.0);
    assert_eq!(block.reason, att_reason);
}

/// **M1 — the precondition is the pre-batch sequence.** `[updateDocument,
/// approveFact, updateFact(precondition: t0)]` applies: `t0` is the fact's
/// sequence before the batch began, not the live value the approval's own row
/// moved. A wrong pre-batch token still conflicts and rolls the whole batch back.
#[test]
fn a_precondition_is_evaluated_against_the_pre_batch_sequence() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let (_, t0) = store
        .create_fact_changed(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create the fact with a journaled token");

    let ops = |token: u64| {
        vec![
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "fiat, then a real update".to_string(),
                caller: "user:alice".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
            BatchOp::UpdateFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                request: UpdateFactRequest {
                    value: "Apache-2.0".to_string(),
                    citations: vec![(doc.clone(), nid("n2"))],
                    node_id: None,
                },
                authorship: agent_authorship(),
                precondition: Some(token),
            },
        ]
    };

    // A wrong pre-batch token conflicts and applies neither the rewrite nor the
    // approval nor the update. (Run first, so the successful batch below still
    // sees the document at revision 1.)
    let before = store.change_cursor().expect("cursor");
    let error = store
        .apply_batch(&ops(t0.wrapping_add(9_999)))
        .expect_err("a wrong pre-batch token still conflicts");
    assert_eq!(error.failed_op, 2);
    assert!(matches!(store_error(&error), StoreError::ConflictError));
    assert_eq!(store.change_cursor().expect("cursor"), before);
    let document = store.get_document(&doc).expect("read").expect("the doc");
    assert_eq!(
        doc_nodes(&document),
        vec!["n1", "n2"],
        "the rewrite rolled back with the rest"
    );

    // The pre-batch token applies even though the approval moved `last_seq`.
    let outcomes = store
        .apply_batch(&ops(t0))
        .expect("the pre-batch precondition applies");
    assert_eq!(outcomes.len(), 3);
    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.value, "Apache-2.0");
    assert_eq!(fact.citations, vec![(doc.clone(), nid("n2"))]);
}

/// **M1 — a fact created earlier in the same batch has no pre-batch sequence.**
/// A precondition naming it is a conflict: the caller could not have observed a
/// pre-batch token for a row that did not exist.
#[test]
fn a_precondition_on_a_fact_created_in_the_same_batch_is_a_conflict() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    let error = store
        .apply_batch(&[
            BatchOp::CreateFact {
                wiki_id: wiki.clone(),
                document_id: doc.clone(),
                node_id: Some(nid("n2")),
                fact_key: "newfact".to_string(),
                value: "MIT".to_string(),
                citations: vec![(doc.clone(), nid("n1"))],
                authorship: agent_authorship(),
            },
            BatchOp::UpdateFact {
                wiki_id: wiki.clone(),
                fact_key: "newfact".to_string(),
                request: UpdateFactRequest {
                    value: "Apache-2.0".to_string(),
                    citations: vec![(doc.clone(), nid("n2"))],
                    node_id: None,
                },
                authorship: agent_authorship(),
                precondition: Some(1),
            },
        ])
        .expect_err("a created-in-batch fact has no pre-batch token");
    assert_eq!(error.failed_op, 1);
    assert!(matches!(store_error(&error), StoreError::ConflictError));
    assert!(
        store.get_fact(&wiki, "newfact").is_err(),
        "the whole batch rolled back"
    );
}

/// **M2 — the block's authorship is the stored approval provenance.** A later
/// `updateFact` (a different authority) moves the fact row's authorship; the
/// attestation block must still name the authority that approved it.
#[test]
fn the_attestation_authorship_is_the_stored_approval_not_the_live_fact_row() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let approver = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    let approved = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "the operator's own approval".to_string(),
                caller: "user:alice".to_string(),
                authorship: approver,
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("the approval commits");
    let att = match &approved[1].result {
        BatchResult::FactApproved { attestation, .. } => attestation.clone(),
        other => panic!("expected the approval, got {other:?}"),
    };

    // A later write moves the *fact row's* authorship.
    store
        .update_fact(
            &wiki,
            "license",
            &UpdateFactRequest {
                value: "MIT".to_string(),
                citations: vec![(att.document_id.clone(), att.node_id.clone())],
                node_id: None,
            },
            &agent_authorship(),
        )
        .expect("the later update");

    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(
        fact.authorship,
        agent_authorship(),
        "the fact row moved to the later writer"
    );
    let records = store
        .attestations_at(&gnosis::facts::attestation_candidates(&fact))
        .expect("the attestation lookup");
    let block = gnosis::facts::project_fact_attested(
        &wiki,
        &std::collections::HashMap::new(),
        &fact,
        gnosis::facts::attestation_of(&wiki, &fact, &records),
    )
    .attestation
    .expect("the coordinate is still attested");
    assert_eq!(
        block.authorship, approver,
        "the block reports the stored approving authority"
    );
    assert_eq!(
        block.caller, "user:alice",
        "the block reports the stored caller, not a later writer"
    );
}

/// **L4 — the attestation is a fresh creation.** Its own graph is written as
/// part of the create, so the document stays at revision `0` and no
/// `update_document` row exists (the two-row story: `create_document` +
/// `update_fact`).
#[test]
fn the_attestation_document_is_born_without_a_revision_bump() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let before = store.change_cursor().expect("cursor");
    let outcomes = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "a fresh record".to_string(),
                caller: "user:alice".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("the approval commits");
    let attestation_id = match &outcomes[1].result {
        BatchResult::FactApproved { attestation, .. } => attestation.document_id.clone(),
        other => panic!("expected the approval, got {other:?}"),
    };
    let attestation_doc = store
        .get_document(&attestation_id)
        .expect("read")
        .expect("the attestation document");
    assert_eq!(
        attestation_doc.revision, 0,
        "the create's own graph takes no revision bump"
    );
    let rows = store.changes_since(before).expect("feed");
    assert_eq!(
        rows.iter().map(|row| row.kind.as_str()).collect::<Vec<_>>(),
        vec!["update_document", "create_document", "update_fact"],
        "the attestation contributes exactly one create row (the batch's rewrite is the other update_document)"
    );
}

/// **M3 — the replaced pair, the prior provenance and the reason are stored on
/// the attestation document.** The audit record survives the old pair's removal:
/// both the citation form and the home form leave the old `(document_id, node_id)`
/// recoverable, and the read block exposes `replaced` additively.
#[test]
fn the_attestation_document_records_the_replaced_pair_and_prior_provenance() {
    let approver = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };

    // (1) The citation form: the named pair is the replaced coordinate.
    {
        let store = RelateStore::open_memory(2).expect("adapter");
        let (wiki, doc) = seeded_wiki(&store, "w1");
        store
            .create_fact(
                &wiki,
                &doc,
                Some(&nid("n2")),
                "license",
                "MIT",
                &[(doc.clone(), nid("n1"))],
                &agent_authorship(),
            )
            .expect("create fact");
        let reason = "the citation form's reason";
        let outcomes = store
            .apply_batch(&[
                BatchOp::UpdateDocument {
                    document_id: doc.clone(),
                    graph: graph_with_nodes(&doc, &["n2"]),
                    vectors: Vec::new(),
                    base_revision: 1,
                    title: None,
                    tags: None,
                },
                BatchOp::ApproveFact {
                    wiki_id: wiki.clone(),
                    fact_key: "license".to_string(),
                    reason: reason.to_string(),
                    caller: "user:alice".to_string(),
                    authorship: approver,
                    replaces: AttestationTarget::Citation {
                        document_id: doc.clone(),
                        node_id: nid("n1"),
                    },
                },
            ])
            .expect("the citation approval commits");
        let (att, fact) = match &outcomes[1].result {
            BatchResult::FactApproved { fact, attestation } => (attestation.clone(), fact.clone()),
            other => panic!("expected the approval, got {other:?}"),
        };
        let record = store
            .get_document(&att.document_id)
            .expect("read")
            .expect("the attestation document");
        assert_eq!(record.attests_wiki.as_deref(), Some(wiki.0.as_str()));
        assert_eq!(record.attests_fact.as_deref(), Some("license"));
        assert_eq!(record.attests_caller.as_deref(), Some("user:alice"));
        assert_eq!(record.attests_authorship_source.as_deref(), Some("Human"));
        assert_eq!(
            record.attests_authorship_authority.as_deref(),
            Some("HumanSenior")
        );
        assert_eq!(record.attests_prior_source.as_deref(), Some("Agent"));
        assert_eq!(
            record.attests_prior_authority.as_deref(),
            Some("HumanSenior"),
            "the replaced row's provenance is recorded, not the approver's"
        );
        assert_eq!(
            record.attests_replaced_document.as_deref(),
            Some(doc.0.as_str())
        );
        assert_eq!(record.attests_replaced_node.as_deref(), Some("n1"));
        assert_eq!(record.attests_reason.as_deref(), Some(reason));

        let records = store
            .attestations_at(&gnosis::facts::attestation_candidates(&fact))
            .expect("the attestation lookup");
        let block = gnosis::facts::project_fact_attested(
            &wiki,
            &std::collections::HashMap::new(),
            &fact,
            gnosis::facts::attestation_of(&wiki, &fact, &records),
        )
        .attestation
        .expect("the block");
        assert_eq!(block.caller, "user:alice");
        assert_eq!(
            block.replaced,
            Some(AttestationCoordinate {
                document_id: doc.clone(),
                node_id: nid("n1"),
            })
        );
    }

    // (2) The home form: `[deleteDocument(home), approveFact(home)]` still
    // recovers the old home pair after the document is gone.
    {
        let store = RelateStore::open_memory(2).expect("adapter");
        let (wiki, doc) = seeded_wiki(&store, "w1");
        store
            .create_fact(
                &wiki,
                &doc,
                Some(&nid("n1")),
                "license",
                "MIT",
                &[(doc.clone(), nid("n1"))],
                &agent_authorship(),
            )
            .expect("create fact");
        let outcomes = store
            .apply_batch(&[
                BatchOp::DeleteDocument {
                    document_id: doc.clone(),
                },
                BatchOp::ApproveFact {
                    wiki_id: wiki.clone(),
                    fact_key: "license".to_string(),
                    reason: "the home form's reason".to_string(),
                    caller: "user:alice".to_string(),
                    authorship: approver,
                    replaces: AttestationTarget::Home,
                },
            ])
            .expect("the home approval commits");
        let att = match &outcomes[1].result {
            BatchResult::FactApproved { attestation, .. } => attestation.clone(),
            other => panic!("expected the approval, got {other:?}"),
        };
        let record = store
            .get_document(&att.document_id)
            .expect("read")
            .expect("the attestation document");
        assert_eq!(
            record.attests_replaced_document.as_deref(),
            Some(doc.0.as_str()),
            "the deleted home document id is recoverable from the record"
        );
        assert_eq!(record.attests_replaced_node.as_deref(), Some("n1"));
        assert_eq!(record.attests_prior_source.as_deref(), Some("Agent"));
        assert_eq!(
            record.attests_reason.as_deref(),
            Some("the home form's reason")
        );
    }
}

/// **L6 — a citation-form approval does not touch the home.** A reference edge
/// targeting the fact's home node keeps its state; only the replaced citation's
/// location is propagated.
#[test]
fn a_citation_form_approval_does_not_stale_the_untouched_home() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let referencing = store
        .create_document(&wiki, "referencing", &[], None)
        .expect("create referencing doc");
    let rdoc = referencing.document_id.clone();
    let graph = Graph {
        // The crosslink's snapshot equals its target's canonical value (`n2` is
        // the fact's home, so its canonical value is the fact's `MIT`), making
        // the fixture start `Fresh` — a real state the home propagation would
        // move to `Stale`.
        nodes: vec![Node {
            document_id: rdoc.clone(),
            node_id: nid("m1"),
            kind: NodeKind::Content,
            value: Some("MIT".to_string()),
            fact_key: None,
            target: None,
        }],
        edges: vec![
            edge(
                gnosis::EdgeKind::DocHead,
                (rdoc.clone(), nid("ROOT")),
                (rdoc.clone(), nid("m1")),
            ),
            edge(
                gnosis::EdgeKind::DocEnd,
                (rdoc.clone(), nid("m1")),
                (rdoc.clone(), nid("END")),
            ),
            edge(
                gnosis::EdgeKind::Crosslink,
                (rdoc.clone(), nid("m1")),
                (doc.clone(), nid("n2")),
            ),
        ],
    };
    store
        .update_document_meta(&rdoc, &graph, &[], 0, None, None)
        .expect("the referencing graph");
    let before = store.edges_for_document(&rdoc).expect("edges");
    let home_edge = before
        .iter()
        .find(|e| e.kind == gnosis::EdgeKind::Crosslink)
        .expect("the crosslink");
    let home_state = home_edge.state;
    assert_ne!(
        home_state,
        Some(ReferenceState::Stale),
        "the fixture starts resolved"
    );

    store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "the citation only".to_string(),
                caller: "user:alice".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("the citation approval commits");

    let after = store.edges_for_document(&rdoc).expect("edges");
    let home_edge = after
        .iter()
        .find(|e| e.kind == gnosis::EdgeKind::Crosslink)
        .expect("the crosslink");
    assert_eq!(
        home_edge.state, home_state,
        "the untouched home was not propagated/staled"
    );
}

/// **M5(a)/(b) — the named citation must be one of the fact's citations and
/// must not resolve.** Both refusals are `validation_error` and write nothing.
#[test]
fn a_citation_approval_refuses_a_live_or_foreign_pair() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let other = store
        .create_document(&wiki, "other", &[], None)
        .expect("other doc");
    store
        .update_document_meta(
            &other.document_id,
            &graph_with_nodes(&other.document_id, &["x1"]),
            &[],
            0,
            None,
            None,
        )
        .expect("other graph");
    let before = store.change_cursor().expect("cursor");

    // (a) still-resolving citation.
    let error = store
        .apply_batch(&[BatchOp::ApproveFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            reason: "a live citation".to_string(),
            caller: "user:alice".to_string(),
            authorship: agent_authorship(),
            replaces: AttestationTarget::Citation {
                document_id: doc.clone(),
                node_id: nid("n1"),
            },
        }])
        .expect_err("a live citation is refused");
    assert_eq!(error.failed_op, 0);
    assert!(matches!(
        store_error(&error),
        StoreError::ValidationError(_)
    ));

    // (b) a pair that is not one of the fact's citations.
    let error = store
        .apply_batch(&[BatchOp::ApproveFact {
            wiki_id: wiki.clone(),
            fact_key: "license".to_string(),
            reason: "a foreign pair".to_string(),
            caller: "user:alice".to_string(),
            authorship: agent_authorship(),
            replaces: AttestationTarget::Citation {
                document_id: other.document_id.clone(),
                node_id: nid("x1"),
            },
        }])
        .expect_err("a foreign pair is refused");
    assert_eq!(error.failed_op, 0);
    assert!(matches!(
        store_error(&error),
        StoreError::ValidationError(_)
    ));
    assert_eq!(store.change_cursor().expect("cursor"), before);
}

/// **M5(c) — the home form re-points only the citations that no longer resolve.**
/// One citation still resolves and is left untouched; the one that vanished is
/// re-pointed to the attestation.
#[test]
fn the_home_form_keeps_a_live_citation_and_repoints_only_the_vanished_one() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1"); // n1, n2
    let live = store
        .create_document(&wiki, "live", &[], None)
        .expect("live doc");
    store
        .update_document_meta(
            &live.document_id,
            &graph_with_nodes(&live.document_id, &["nL"]),
            &[],
            0,
            None,
            None,
        )
        .expect("live graph");
    let gone = store
        .create_document(&wiki, "gone", &[], None)
        .expect("gone doc");
    store
        .update_document_meta(
            &gone.document_id,
            &graph_with_nodes(&gone.document_id, &["nG", "nKeep"]),
            &[],
            0,
            None,
            None,
        )
        .expect("gone graph");
    store
        .create_fact(
            &wiki,
            &home,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[
                (live.document_id.clone(), nid("nL")),
                (gone.document_id.clone(), nid("nG")),
            ],
            &agent_authorship(),
        )
        .expect("create fact");

    let outcomes = store
        .apply_batch(&[
            // Remove the unresolved citation's node; the home document is deleted.
            BatchOp::UpdateDocument {
                document_id: gone.document_id.clone(),
                graph: graph_with_nodes(&gone.document_id, &["nKeep"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::DeleteDocument {
                document_id: home.clone(),
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "the home and one citation vanished".to_string(),
                caller: "user:alice".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Home,
            },
        ])
        .expect("the home-form approval commits");
    let (att, citations) = match &outcomes[2].result {
        BatchResult::FactApproved { fact, attestation } => {
            (attestation.clone(), fact.citations.clone())
        }
        other => panic!("expected the approval, got {other:?}"),
    };
    assert_eq!(
        citations,
        vec![
            (live.document_id.clone(), nid("nL")),
            (att.document_id.clone(), att.node_id.clone()),
        ],
        "the live citation is untouched; only the vanished one is re-pointed"
    );
}

/// **M5(e) — the 200-char title cap is on a character boundary.** A multi-byte
/// reason neither panics nor splits a code point.
#[test]
fn a_multibyte_attestation_reason_is_capped_at_a_char_boundary() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n2")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let reason: String = "é".repeat(300);
    let outcomes = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: reason.clone(),
                caller: "user:alice".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("the approval commits");
    let attestation_id = match &outcomes[1].result {
        BatchResult::FactApproved { attestation, .. } => attestation.document_id.clone(),
        other => panic!("expected the approval, got {other:?}"),
    };
    let attestation_doc = store
        .get_document(&attestation_id)
        .expect("read")
        .expect("the attestation document");
    assert_eq!(
        attestation_doc.title.chars().count(),
        200,
        "the title fills the cap on characters, not bytes"
    );
    assert!(
        attestation_doc
            .title
            .is_char_boundary(attestation_doc.title.len()),
        "the title never splits a code point"
    );
}

/// **M5(g) — a two-citation fact attests each coordinate independently.** The
/// read exposes one block; the projection rule is: the home first, else the
/// **first attested citation in stored order**. A second approval leaves the
/// first block naming its own (stored) approval.
#[test]
fn a_two_citation_fact_keeps_each_attestation_and_projects_the_first() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, doc) = seeded_wiki(&store, "w1");
    store
        .update_document_meta(
            &doc,
            &graph_with_nodes(&doc, &["n0", "n1", "n2", "n3"]),
            &[],
            1,
            None,
            None,
        )
        .expect("seed four nodes");
    store
        .create_fact(
            &wiki,
            &doc,
            Some(&nid("n0")),
            "license",
            "MIT",
            &[(doc.clone(), nid("n1")), (doc.clone(), nid("n2"))],
            &agent_authorship(),
        )
        .expect("create fact");
    let human = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };

    // First citation: remove n1, approve it by fiat (human authority).
    let first = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n0", "n2", "n3"]),
                vectors: Vec::new(),
                base_revision: 2,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "first citation".to_string(),
                caller: "user:human".to_string(),
                authorship: human,
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n1"),
                },
            },
        ])
        .expect("the first approval commits");
    let first_att = match &first[1].result {
        BatchResult::FactApproved { attestation, .. } => attestation.clone(),
        other => panic!("expected the first approval, got {other:?}"),
    };

    // Second citation: remove n2, approve it by fiat (agent authority).
    let second = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: doc.clone(),
                graph: graph_with_nodes(&doc, &["n0", "n3"]),
                vectors: Vec::new(),
                base_revision: 3,
                title: None,
                tags: None,
            },
            BatchOp::ApproveFact {
                wiki_id: wiki.clone(),
                fact_key: "license".to_string(),
                reason: "second citation".to_string(),
                caller: "user:agent".to_string(),
                authorship: agent_authorship(),
                replaces: AttestationTarget::Citation {
                    document_id: doc.clone(),
                    node_id: nid("n2"),
                },
            },
        ])
        .expect("the second approval commits");
    let second_att = match &second[1].result {
        BatchResult::FactApproved { attestation, .. } => attestation.clone(),
        other => panic!("expected the second approval, got {other:?}"),
    };

    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(
        fact.citations,
        vec![
            (first_att.document_id.clone(), first_att.node_id.clone()),
            (second_att.document_id.clone(), second_att.node_id.clone()),
        ],
        "each citation coordinate is independently attested"
    );
    let records = store
        .attestations_at(&gnosis::facts::attestation_candidates(&fact))
        .expect("the attestation lookup");
    assert!(
        records.contains_key(&(first_att.document_id.clone(), first_att.node_id.clone()))
            && records.contains_key(&(second_att.document_id.clone(), second_att.node_id.clone())),
        "both records exist at their coordinates"
    );
    let block = gnosis::facts::project_fact_attested(
        &wiki,
        &std::collections::HashMap::new(),
        &fact,
        gnosis::facts::attestation_of(&wiki, &fact, &records),
    )
    .attestation
    .expect("the home is live, so the first attested citation wins");
    assert_eq!(block.document_id, first_att.document_id.0);
    assert_eq!(block.reason, "first citation");
    assert_eq!(
        block.authorship, human,
        "the first block names its own stored approval, not the second/live row"
    );
}

/// **M4 — a post-commit failure names the op, never the effect index.** Two
/// document writes each contribute a lexical + a community effect; forcing the
/// second op's lexical effect to fail reports `failedOp == 1` (the old path
/// reported the flattened effect index `2`).
#[test]
fn a_post_commit_effect_failure_names_the_op_not_the_effect_index() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let wiki = store.create_wiki("w1").expect("wiki").wiki_id;
    let mut docs = Vec::new();
    for name in ["a", "b"] {
        let doc = store
            .create_document(&wiki, name, &[], None)
            .expect("create document");
        store
            .update_document_meta(
                &doc.document_id,
                &graph_with_nodes(&doc.document_id, &["x1"]),
                &[],
                0,
                None,
                None,
            )
            .expect("seed node");
        docs.push(doc.document_id);
    }
    store.fail_lexical_effects_for_test(2);

    let error = store
        .apply_batch(&[
            BatchOp::UpdateDocument {
                document_id: docs[0].clone(),
                graph: graph_with_nodes(&docs[0], &["x1", "x2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
            BatchOp::UpdateDocument {
                document_id: docs[1].clone(),
                graph: graph_with_nodes(&docs[1], &["x1", "x2"]),
                vectors: Vec::new(),
                base_revision: 1,
                title: None,
                tags: None,
            },
        ])
        .expect_err("the second lexical effect fails");
    assert!(
        error.applied,
        "the graph transaction already landed before the effect"
    );
    assert_eq!(
        error.failed_op, 1,
        "the failure names the op, never the flattened effect index"
    );
}

// ===========================================================================
// C3 — `POST /batch` over the real transport
//
// The wire half of the unit: the same §7 transitions against the spawned
// `gnosis-server`, the envelope/allowlist/limits, the per-op tokens + cursor,
// the `dryRun` rollback, the token-less `401`, the feed frames and the census.
// ===========================================================================

/// The compiled server binary (Cargo sets this once the `[[bin]]` exists).
const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

/// §AUTH §7.3 — the hand-over frame's fixed prefix.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// Reserve a free loopback port, then release it so the server can bind it.
fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

/// §3.3 — read the child's frame-matching stdout line (the spawn-channel token).
fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child.stdout.take().expect("the child's stdout is piped");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .expect("read the child's stdout");
        assert_ne!(read, 0, "the child closed stdout before its hand-over line");
        if let Some(token) = line.strip_prefix(FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

/// Kill the server child on drop (no zombie, no leftover process).
struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Spawn the real server on a free port and wait for the exempt status route.
async fn spawn_server() -> (ServerGuard, String, reqwest::Client) {
    let port = free_port();
    #[allow(clippy::zombie_processes)]
    let mut child = Command::new(SERVER_BIN)
        .arg("--port")
        .arg(port.to_string())
        // Hermeticity: a machine with the durable knob set would otherwise
        // write the test's reads into a real path.
        .env_remove("GNOSIS_SERVER_STORE_PATH")
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let base = format!("http://127.0.0.1:{port}");
    let token = read_hand_over_line(&mut child);
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .expect("the frame's token is a valid header value"),
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("build the transport client");
    for _ in 0..100 {
        if let Ok(resp) = client
            .get(format!("{base}/engine/status"))
            .timeout(Duration::from_millis(200))
            .send()
            .await
        {
            if resp.status().is_success() {
                return (ServerGuard(child), base, client);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("gnosis-server did not become ready on {base}");
}

/// One mutating route's F2 envelope.
fn envelope(method: &str, args: Value) -> Value {
    json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {"method": method, "args": args},
    })
}

/// A `POST /batch` body: the operations plus `atomic: true` and the optional
/// `dryRun` flag.
fn batch_body(operations: Vec<Value>, dry_run: Option<bool>) -> Value {
    let mut payload = serde_json::Map::new();
    payload.insert("operations".into(), Value::Array(operations));
    payload.insert("atomic".into(), Value::Bool(true));
    if let Some(flag) = dry_run {
        payload.insert("dryRun".into(), Value::Bool(flag));
    }
    json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": payload,
    })
}

fn op(method: &str, args: Value) -> Value {
    json!({"method": method, "args": args})
}

fn authorship() -> Value {
    json!({"source": "Agent", "authority": "HumanSenior"})
}

async fn post_json(client: &reqwest::Client, base: &str, path: &str, body: &Value) -> (u16, Value) {
    let resp = client
        .post(format!("{base}{path}"))
        .json(body)
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let value: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("POST {path} must answer JSON ({e}): {text}"));
    (status, value)
}

async fn post_batch(client: &reqwest::Client, base: &str, body: &Value) -> (u16, Value) {
    post_json(client, base, "/batch", body).await
}

async fn get_json(client: &reqwest::Client, base: &str, path: &str) -> (u16, Value) {
    let resp = client
        .get(format!("{base}{path}"))
        .send()
        .await
        .unwrap_or_else(|e| panic!("GET {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let value: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("GET {path} must answer JSON ({e}): {text}"));
    (status, value)
}

async fn http_wiki(client: &reqwest::Client, base: &str) -> String {
    http_wiki_named(client, base, "Batch Wiki").await
}

async fn http_wiki_named(client: &reqwest::Client, base: &str, name: &str) -> String {
    let body = envelope("createWiki", json!({"caller": "user:alice", "name": name}));
    let (status, response) = post_json(client, base, "/wikis", &body).await;
    assert_eq!(status, 200, "createWiki: {response}");
    response["payload"]["result"]["wiki_id"]
        .as_str()
        .expect("the wiki id")
        .to_string()
}

async fn http_document(client: &reqwest::Client, base: &str, wiki: &str) -> String {
    let body = envelope(
        "createDocument",
        json!({
            "caller": "user:alice",
            "wikiId": wiki,
            "body": {"title": "home", "tags": null, "author": null},
        }),
    );
    let (status, response) = post_json(client, base, "/documents", &body).await;
    assert_eq!(status, 200, "createDocument: {response}");
    response["payload"]["result"]["document_id"]
        .as_str()
        .expect("the document id")
        .to_string()
}

/// The same typed graph the store-side fixtures build, as the wire body.
fn wire_graph(doc: &str, names: &[&str]) -> Value {
    let document = DocumentId(doc.to_string());
    serde_json::to_value(graph_with_nodes(&document, names)).expect("the graph serializes")
}

async fn http_set_graph(
    client: &reqwest::Client,
    base: &str,
    doc: &str,
    names: &[&str],
    base_revision: u64,
) -> (u16, Value) {
    let body = envelope(
        "updateDocument",
        json!({
            "caller": "user:alice",
            "documentId": doc,
            "body": {
                "base_revision": base_revision,
                "graph": wire_graph(doc, names),
                "title": null,
                "tags": null,
            },
        }),
    );
    post_json(client, base, &format!("/documents/{doc}/update"), &body).await
}

async fn http_create_fact(
    client: &reqwest::Client,
    base: &str,
    wiki: &str,
    doc: &str,
    home: &str,
    key: &str,
    cite: &str,
) -> (u16, Value) {
    let body = envelope(
        "createFact",
        json!({
            "caller": "user:alice",
            "authorship": authorship(),
            "wikiId": wiki,
            "documentId": doc,
            "nodeId": home,
            "factKey": key,
            "value": "MIT",
            "citations": [{"documentId": doc, "nodeId": cite}],
        }),
    );
    post_json(client, base, "/graph/facts", &body).await
}

/// The wiki's document count. The bin's CRUD handler is body-only for every
/// method, so a list is a **GET carrying the request envelope** (the e2e
/// precedent), not a query string.
async fn http_document_total(client: &reqwest::Client, base: &str, wiki: &str) -> u64 {
    let body = envelope(
        "listDocuments",
        json!({
            "wikiId": wiki,
            "body": {"state": null, "tag": null, "page": 1, "page_size": 100},
        }),
    );
    let resp = client
        .get(format!("{base}/documents"))
        .json(&body)
        .send()
        .await
        .expect("GET /documents");
    assert_eq!(resp.status().as_u16(), 200, "listDocuments is 200");
    let text = resp.text().await.expect("the list body");
    let value: Value = serde_json::from_str(&text).expect("the list is JSON");
    value["payload"]["result"]["total"]
        .as_u64()
        .unwrap_or_else(|| panic!("the list total: {value}"))
}

/// The document view. The bin's CRUD handler is body-only for every method, so
/// this is a **GET carrying the `getDocument` envelope** (the e2e precedent).
async fn http_document_view(client: &reqwest::Client, base: &str, doc: &str) -> (u16, Value) {
    let body = envelope("getDocument", json!({"documentId": doc}));
    let resp = client
        .get(format!("{base}/documents/{doc}"))
        .json(&body)
        .send()
        .await
        .expect("GET /documents/:id");
    let status = resp.status().as_u16();
    let text = resp.text().await.expect("the response body");
    let response: Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("GET /documents/:id must answer JSON ({e}): {text}"));
    if status == 200 {
        (status, response["payload"]["result"].clone())
    } else {
        (status, response)
    }
}

/// `GET /changes?since=<since>` → `(head, [(cursor, kind), …])` with `cursor >
/// since`. The `cursor` frame is the feed's own head; each `change` frame is one
/// row, in seq order. The live feed is a **subscription that never ends**, so
/// this reads its first chunk (the retained tail is framed eagerly, before the
/// steady state) and drops the stream.
async fn http_feed(client: &reqwest::Client, base: &str, since: u64) -> (u64, Vec<(u64, String)>) {
    use futures::StreamExt;
    let resp = client
        .get(format!("{base}/changes?since={since}"))
        .send()
        .await
        .expect("GET /changes");
    assert_eq!(resp.status().as_u16(), 200, "the feed is 200");
    let mut stream = resp.bytes_stream();
    let mut text = String::new();
    // The eager tail is the first chunk; a split read takes one more.
    for _ in 0..2 {
        let chunk = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("the feed's first chunk")
            .expect("the feed yields a chunk")
            .expect("the chunk is bytes");
        text.push_str(&String::from_utf8_lossy(&chunk));
        if text.ends_with("\n\n") {
            break;
        }
    }
    drop(stream);
    let mut head = 0;
    let mut rows = Vec::new();
    for block in text.split("\n\n") {
        if block.trim().is_empty() {
            continue;
        }
        let mut event = "";
        let mut data = "";
        for line in block.lines() {
            if let Some(e) = line.strip_prefix("event: ") {
                event = e;
            }
            if let Some(d) = line.strip_prefix("data: ") {
                data = d;
            }
        }
        let frame: Value = serde_json::from_str(data).expect("a frame is JSON");
        let cursor: u64 = frame["cursor"]
            .as_str()
            .expect("the cursor is a decimal string")
            .parse()
            .expect("a decimal cursor");
        match event {
            "cursor" => head = cursor,
            "change" => {
                // The live feed serves the retained tail from its floor, so the
                // `since` filter is applied here (the subscription semantics).
                if cursor > since {
                    rows.push((
                        cursor,
                        frame["kind"].as_str().expect("the kind").to_string(),
                    ));
                }
            }
            other => panic!("unknown frame {other:?}"),
        }
    }
    (head, rows)
}

fn decimal(cursor: u64) -> String {
    cursor.to_string()
}

// ---------------------------------------------------------------------------
// §7 row 1 over HTTP — chunk split + fact re-point
// ---------------------------------------------------------------------------

/// `[updateDocument, updateFact]` over the wire: the response carries both ops'
/// bodies, both `:Change` tokens (contiguous) and the batch cursor; the feed
/// then frames exactly those two rows in op order.
#[tokio::test]
async fn http_split_and_repoint_commits_atomically() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200, "the seed update");
    let (status, fact) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200, "createFact: {fact}");
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2", "n3"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "updateFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "value": "MIT",
                    "nodeId": "n3",
                    "citations": [{"documentId": doc, "nodeId": "n3"}],
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the batch commits: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["valid"], json!(true));
    assert_eq!(payload["results"].as_array().expect("results").len(), 2);
    assert_eq!(payload["results"][0]["revision"], json!(2));
    let mut nodes: Vec<&str> = payload["results"][0]["graph"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .map(|node| node["node_id"].as_str().expect("a node id"))
        .collect();
    nodes.sort_unstable();
    assert_eq!(nodes, vec!["n2", "n3"]);
    assert_eq!(payload["results"][1]["node_id"], json!("n3"));
    assert_eq!(
        payload["results"][1]["citations"][0]["node_id"],
        json!("n3")
    );
    assert_eq!(
        payload["commitTokens"],
        json!([decimal(before + 1), decimal(before + 2)])
    );
    assert_eq!(payload["cursor"], json!(decimal(before + 2)));

    // The committed state.
    let (status, document) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(2));
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200, "the fact read: {fact}");
    assert_eq!(fact["node_id"], json!("n3"));

    // The feed frames the two rows in op order, each with its own token.
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(
        rows,
        vec![
            (before + 1, "update_document".to_string()),
            (before + 2, "update_fact".to_string()),
        ]
    );
    assert_eq!(head, before + 2, "the feed head is the batch cursor");
}

// ---------------------------------------------------------------------------
// §7 row 2 over HTTP — delete + retire
// ---------------------------------------------------------------------------

/// `[deleteFact, deleteDocument]`: the retire lifts the delete's pre-state gate
/// in the same transaction; the wire reports the retired fact's view, `null`
/// for the vanished document, two tokens and the cursor.
#[tokio::test]
async fn http_delete_and_retire_commits() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![
            op(
                "deleteFact",
                json!({"caller": "user:alice", "wikiId": wiki, "factKey": "license"}),
            ),
            op(
                "deleteDocument",
                json!({"caller": "user:alice", "documentId": doc}),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the batch commits: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["results"][0]["fact_key"], json!("license"));
    assert_eq!(payload["results"][0]["node_id"], json!("n1"));
    assert_eq!(payload["results"][1], Value::Null);
    assert_eq!(
        payload["commitTokens"],
        json!([decimal(before + 1), decimal(before + 2)])
    );
    assert_eq!(payload["cursor"], json!(decimal(before + 2)));

    let (status, error) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 404, "the document is gone: {error}");
    let (status, error) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 404, "the fact is retired: {error}");
    assert_eq!(error["code"], json!("fact_not_found"));
}

// ---------------------------------------------------------------------------
// §7 row 4 over HTTP — move an annotation off a removed node
// ---------------------------------------------------------------------------

/// `[updateDocument, assignOntologyInstance]`: the rewrite prunes the annotation
/// on the removed node, the assign writes a fresh one on a surviving node and
/// the assign's token is the row-less `0`.
#[tokio::test]
async fn http_annotation_moves_without_an_orphan() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, response) = post_json(
        &client,
        &base,
        "/ontology/types",
        &envelope(
            "declareOntologyType",
            json!({"caller": "user:alice", "wikiId": wiki, "entity": "node", "name": "Person"}),
        ),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyType: {response}");
    let (status, response) = post_json(
        &client,
        &base,
        "/ontology/properties",
        &envelope(
            "declareOntologyProperty",
            json!({
                "caller": "user:alice", "wikiId": wiki, "entity": "node", "type": "Person",
                "name": "email", "valueType": "string", "required": false, "default": null,
            }),
        ),
    )
    .await;
    assert_eq!(status, 200, "declareOntologyProperty: {response}");
    let (status, response) = post_json(
        &client,
        &base,
        "/ontology/instances",
        &envelope(
            "assignOntologyInstance",
            json!({
                "caller": "user:alice", "entity": "node", "type": "Person",
                "documentId": doc, "nodeId": "n1",
                "properties": {"email": "a@b"},
            }),
        ),
    )
    .await;
    assert_eq!(status, 200, "the seed annotation: {response}");
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "assignOntologyInstance",
                json!({
                    "caller": "user:alice", "entity": "node", "type": "Person",
                    "documentId": doc, "nodeId": "n2",
                    "properties": {"email": "a@b"},
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the batch commits: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["results"][1]["identity"]["nodeId"], json!("n2"));
    assert_eq!(
        payload["commitTokens"],
        json!([decimal(before + 1), "0"]),
        "the row-less annotation op carries token 0"
    );
    assert_eq!(
        payload["cursor"],
        json!(decimal(before + 1)),
        "the cursor is the last ROW's seq, not the last op's"
    );

    let (status, instances) = get_json(
        &client,
        &base,
        &format!("/ontology/instances?wikiId={wiki}&type=Person&page=1&pageSize=10"),
    )
    .await;
    assert_eq!(status, 200, "list instances: {instances}");
    assert_eq!(instances["total"], json!(1));
    assert_eq!(instances["items"][0]["identity"]["nodeId"], json!("n2"));
    let (_head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(
        rows,
        vec![(before + 1, "update_document".to_string())],
        "the annotation op writes no feed row"
    );
}

// ---------------------------------------------------------------------------
// §7 row 5 over HTTP — dangling citation → named op + rollback, no token
// ---------------------------------------------------------------------------

/// A batch whose post-state leaves a citation dangling is refused at the op the
/// validator names: the failure body carries the index and the invariant, no
/// token and `applied:false`; the document, the fact and the feed are unmoved.
#[tokio::test]
async fn http_dangling_citation_names_the_op_and_rolls_back() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    // Home `n2` survives; the citation `n1` is what the rewrite removes.
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n2", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![op(
            "updateDocument",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "body": {
                    "base_revision": 1,
                    "graph": wire_graph(&doc, &["n2"]),
                    "title": null,
                    "tags": null,
                },
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 400, "the post-state refuses: {response}");
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["error"]["code"], json!("validation_error"));
    let message = response["error"]["message"].as_str().expect("the message");
    assert!(
        message.contains("cites") && message.contains("does not resolve"),
        "the invariant is named: {message}"
    );
    assert_eq!(response["applied"], json!(false));
    assert!(
        response.get("commitTokens").is_none() && response.get("cursor").is_none(),
        "a refusal carries no token: {response}"
    );

    // Nothing applied.
    let (status, document) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(1));
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200);
    assert_eq!(fact["citations"][0]["node_id"], json!("n1"));
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before, "the cursor did not move");
    assert!(rows.is_empty(), "no row landed: {rows:?}");
}

// ---------------------------------------------------------------------------
// §12 decision 5 — `dryRun`
// ---------------------------------------------------------------------------

/// A valid `dryRun` returns `{valid, results}` with no tokens/cursor and leaves
/// the store byte-identical (revision, fact, feed); an invalid one returns the
/// same failure shape with `applied:false`; a `dryRun` create's preview id does
/// not exist afterwards.
#[tokio::test]
async fn http_dry_run_validates_and_writes_nothing() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;
    let documents_before = http_document_total(&client, &base, &wiki).await;

    let split = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2", "n3"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "updateFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "value": "MIT",
                    "nodeId": "n3",
                    "citations": [{"documentId": doc, "nodeId": "n3"}],
                }),
            ),
        ],
        Some(true),
    );
    let (status, response) = post_batch(&client, &base, &split).await;
    assert_eq!(status, 200, "the dry run validates: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["valid"], json!(true));
    assert_eq!(payload["results"].as_array().expect("results").len(), 2);
    assert!(
        payload.get("commitTokens").is_none() && payload.get("cursor").is_none(),
        "a dry run commits nothing, so it carries no token/cursor: {response}"
    );
    assert_eq!(payload["results"][1]["node_id"], json!("n3"));

    // No state changed: the document, the fact and the feed are identical.
    let (status, document) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(1), "the rewrite rolled back");
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200);
    assert_eq!(fact["node_id"], json!("n1"), "the re-point rolled back");
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before);
    assert!(rows.is_empty(), "no row landed in the dry run: {rows:?}");

    // A dry-run create's preview id is not a document afterwards.
    let create = batch_body(
        vec![op(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "body": {"title": "preview", "tags": null, "author": null},
            }),
        )],
        Some(true),
    );
    let (status, response) = post_batch(&client, &base, &create).await;
    assert_eq!(status, 200, "the dry-run create validates: {response}");
    let preview = response["payload"]["results"][0]["document_id"]
        .as_str()
        .expect("the preview id")
        .to_string();
    let (status, _) = http_document_view(&client, &base, &preview).await;
    assert_eq!(status, 404, "the preview document does not exist");
    assert_eq!(
        http_document_total(&client, &base, &wiki).await,
        documents_before,
        "the dry-run create persisted nothing"
    );

    // An invalid dry run is the failure shape with `applied:false`.
    let dangling = batch_body(
        vec![op(
            "updateDocument",
            json!({
                "caller": "user:alice",
                "documentId": doc,
                "body": {
                    "base_revision": 1,
                    "graph": wire_graph(&doc, &["n2"]),
                    "title": null,
                    "tags": null,
                },
            }),
        )],
        Some(true),
    );
    let (status, response) = post_batch(&client, &base, &dangling).await;
    assert_eq!(status, 400, "the dry run refuses: {response}");
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["applied"], json!(false));
    assert_eq!(response["error"]["code"], json!("validation_error"));
}

// ---------------------------------------------------------------------------
// §12 decision 6 — the limits, the allowlist and the preconditions
// ---------------------------------------------------------------------------

/// The envelope's rules over the wire: >100 ops and >1 MiB are 400
/// `validation_error` naming the limit; `atomic:false` is a validation error;
/// an unknown/disallowed method is a 400 at that op's index; a non-boolean
/// `dryRun` is `invalid_envelope`.
#[tokio::test]
async fn http_limits_and_the_op_allowlist() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;

    // 101 operations: one too many.
    let hundred_and_one: Vec<Value> = (0..101)
        .map(|_| {
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "overflow", "tags": null, "author": null},
                }),
            )
        })
        .collect();
    let body = batch_body(hundred_and_one, None);
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 400, "101 ops is a validation error: {response}");
    assert_eq!(response["code"], json!("validation_error"));
    assert!(
        response["message"]
            .as_str()
            .expect("the message")
            .contains("at most 100 operations"),
        "the limit is named: {response}"
    );

    // A body over 1 MiB is refused before any decode.
    let oversized = json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {
            "operations": [],
            "atomic": true,
            "padding": "x".repeat(gnosis::wire::batch::MAX_BATCH_BODY_BYTES + 1),
        },
    });
    let (status, response) = post_batch(&client, &base, &oversized).await;
    assert_eq!(
        status, 400,
        "an oversize body is a validation error: {response}"
    );
    assert_eq!(response["code"], json!("validation_error"));
    assert!(
        response["message"]
            .as_str()
            .expect("the message")
            .contains("1048576"),
        "the byte limit is named: {response}"
    );

    // `atomic:false` is not a supported mode.
    let mut non_atomic = batch_body(vec![], None);
    non_atomic["payload"]["atomic"] = json!(false);
    let (status, response) = post_batch(&client, &base, &non_atomic).await;
    assert_eq!(
        status, 400,
        "atomic:false is a validation error: {response}"
    );
    assert_eq!(response["code"], json!("validation_error"));

    // An ontology declaration is not a v1 batch op: 400 at its index.
    let body = batch_body(
        vec![
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "before", "tags": null, "author": null},
                }),
            ),
            op(
                "declareOntologyType",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "entity": "node",
                    "typeName": "Person",
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 400, "the allowlist refuses: {response}");
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("invalid_envelope"));
    assert_eq!(response["applied"], json!(false));
    assert!(
        response.get("commitTokens").is_none(),
        "a request-level op failure carries no token"
    );

    // **C4** — `approveFact` IS a member now: its own args decode must pass the
    // allowlist and fail (if at all) at the store, never as an unknown method.
    let body = batch_body(
        vec![op(
            "approveFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki,
                "factKey": "license",
                "reason": "well-formed",
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(
        status, 404,
        "approveFact decodes and reaches the store (an unknown fact is 404): {response}"
    );
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["error"]["code"], json!("not_found"));

    // A non-boolean dryRun is a malformed envelope.
    let mut malformed = batch_body(vec![], None);
    malformed["payload"]["dryRun"] = json!("yes");
    let (status, response) = post_batch(&client, &base, &malformed).await;
    assert_eq!(
        status, 400,
        "a non-boolean dryRun is invalid_envelope: {response}"
    );
    assert_eq!(response["code"], json!("invalid_envelope"));

    // A non-decimal / zero precondition is the op's own validation error.
    let body = batch_body(
        vec![op(
            "deleteFact",
            json!({"caller": "user:alice", "wikiId": wiki, "factKey": "license",
                   "precondition": "0"}),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(
        status, 400,
        "precondition 0 is validation_error: {response}"
    );
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["error"]["code"], json!("validation_error"));
}

/// A stale fact precondition conflicts at its op with nothing applied — the
/// valid earlier op rolls back too (the batch is one transaction).
#[tokio::test]
async fn http_stale_precondition_conflicts_at_its_op() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, fact) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200);
    let token = fact["payload"]["commitToken"]
        .as_str()
        .expect("the fact token")
        .parse::<u64>()
        .expect("a decimal token");
    let before = http_feed(&client, &base, 0).await.0;
    let documents_before = http_document_total(&client, &base, &wiki).await;

    let body = batch_body(
        vec![
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "rolled back", "tags": null, "author": null},
                }),
            ),
            op(
                "updateFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "value": "Apache-2.0",
                    "nodeId": "n2",
                    "citations": [{"documentId": doc, "nodeId": "n2"}],
                    "precondition": decimal(token + 1),
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 409, "the stale token conflicts: {response}");
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("conflict"));
    assert_eq!(response["applied"], json!(false));

    // Neither op applied.
    assert_eq!(
        http_document_total(&client, &base, &wiki).await,
        documents_before,
        "the earlier create rolled back"
    );
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200);
    assert_eq!(
        fact["value"],
        json!("MIT"),
        "the stale update wrote nothing"
    );
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before);
    assert!(rows.is_empty());
}

// ---------------------------------------------------------------------------
// C4 over the wire — the fiat approval
// ---------------------------------------------------------------------------

/// `[updateDocument` removing the cited node, `approveFact(citation)]` over HTTP:
/// the approval commits, the response's approved fact carries the additive
/// `attestation` block (the attestation document id + node id + reason +
/// authorship + at), the attestation document is a real readable `:Doc`, the
/// fact read exposes the block, and the op's token is the fact row's seq.
#[tokio::test]
async fn http_approve_fact_materializes_the_attestation() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    // The home survives (`n2`); the citation (`n1`) is what the rewrite removes.
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n2", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;
    let reason = "the operator accepts MIT by fiat";

    let body = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "reason": reason,
                    "replaces": {"citation": {"documentId": doc, "nodeId": "n1"}},
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the approval commits: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["valid"], json!(true));
    let approved = &payload["results"][1];
    let attestation_doc = approved["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document id")
        .to_string();
    let attestation_node = approved["attestation"]["node_id"]
        .as_str()
        .expect("the attestation node id")
        .to_string();
    assert_eq!(approved["attestation"]["reason"], json!(reason));
    assert_eq!(approved["attestation"]["authorship"], authorship());
    assert!(
        approved["attestation"]["at"]
            .as_str()
            .is_some_and(|at| !at.is_empty()),
        "the block carries the approval's timestamp"
    );
    assert_eq!(
        approved["document_id"],
        json!(doc),
        "the citation form keeps the home"
    );
    assert_eq!(approved["node_id"], json!("n2"));
    assert_eq!(
        approved["citations"][0]["document_id"],
        json!(attestation_doc)
    );
    assert_eq!(approved["citations"][0]["node_id"], json!(attestation_node));
    // update_document = before+1, the attestation's create_document = before+2,
    // the fact's update_fact = before+3 (the op's token).
    assert_eq!(
        payload["commitTokens"],
        json!([decimal(before + 1), decimal(before + 3)])
    );
    assert_eq!(payload["cursor"], json!(decimal(before + 3)));

    // The attestation document is a real, readable document.
    let (status, document) = http_document_view(&client, &base, &attestation_doc).await;
    assert_eq!(status, 200, "the attestation document: {document}");
    assert_eq!(document["wiki_id"], json!(wiki));
    assert!(
        document["title"]
            .as_str()
            .is_some_and(|title| title.contains("license") && title.contains(reason)),
        "the title names the fact and the reason: {document}"
    );
    assert_eq!(document["author"], json!("user:alice"));
    let tags = document["tags"].as_array().expect("the tags");
    assert!(tags.iter().any(|tag| tag == "attestation"));
    let nodes = document["graph"]["nodes"].as_array().expect("the nodes");
    assert_eq!(nodes.len(), 1, "a minimal valid graph: {document}");
    assert_eq!(nodes[0]["node_id"], json!(attestation_node));
    assert_eq!(nodes[0]["value"], json!(reason));

    // The fact read exposes the same attestation additively.
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200, "the fact read: {fact}");
    assert_eq!(fact["attestation"]["document_id"], json!(attestation_doc));
    assert_eq!(fact["attestation"]["node_id"], json!(attestation_node));
    assert_eq!(fact["attestation"]["reason"], json!(reason));
    assert_eq!(fact["attestation"]["authorship"], authorship());
    assert_eq!(fact["citations"][0]["document_id"], json!(attestation_doc));

    // The feed frames all three rows in op order, each with its own cursor.
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(
        rows,
        vec![
            (before + 1, "update_document".to_string()),
            (before + 2, "create_document".to_string()),
            (before + 3, "update_fact".to_string()),
        ]
    );
    assert_eq!(head, before + 3, "the feed head is the batch cursor");
}

/// `[deleteDocument, approveFact(home)]` over HTTP: the fact's home becomes the
/// attestation (both the home and the vanished citation), and the read names
/// that coordinate.
#[tokio::test]
async fn http_approve_fact_repoints_a_deleted_home() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![
            op(
                "deleteDocument",
                json!({"caller": "user:alice", "documentId": doc}),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "reason": "the source was retired; the operator asserts MIT",
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the approval commits: {response}");
    let approved = &response["payload"]["results"][1];
    let attestation_doc = approved["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document id")
        .to_string();
    let attestation_node = approved["attestation"]["node_id"]
        .as_str()
        .expect("the attestation node id")
        .to_string();
    assert_eq!(approved["document_id"], json!(attestation_doc));
    assert_eq!(approved["node_id"], json!(attestation_node));
    assert_eq!(
        approved["citations"][0]["document_id"],
        json!(attestation_doc)
    );

    let (status, error) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 404, "the old home is gone: {error}");
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200, "the fact read: {fact}");
    assert_eq!(fact["document_id"], json!(attestation_doc));
    assert_eq!(fact["node_id"], json!(attestation_node));
    assert_eq!(fact["attestation"]["document_id"], json!(attestation_doc));

    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(
        rows,
        vec![
            (before + 1, "delete_document".to_string()),
            (before + 2, "create_document".to_string()),
            (before + 3, "update_fact".to_string()),
        ]
    );
    assert_eq!(head, before + 3);
}

/// The dry run runs the approval + post-state and rolls back: no attestation
/// document, no re-point, no row. The refusal cases ride the same cell: a
/// missing `authorship` is 400 `invalid_envelope`, a blank reason and a
/// still-resolving coordinate are 400 `validation_error`, and an ill-formed
/// `replaces` is 400 at the op's index.
#[tokio::test]
async fn http_approve_fact_dry_run_and_refusals() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n2", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;
    let documents_before = http_document_total(&client, &base, &wiki).await;

    let pair = |dry_run: Option<bool>| {
        batch_body(
            vec![
                op(
                    "updateDocument",
                    json!({
                        "caller": "user:alice",
                        "documentId": doc,
                        "body": {
                            "base_revision": 1,
                            "graph": wire_graph(&doc, &["n2"]),
                            "title": null,
                            "tags": null,
                        },
                    }),
                ),
                op(
                    "approveFact",
                    json!({
                        "caller": "user:alice",
                        "authorship": authorship(),
                        "wikiId": wiki,
                        "factKey": "license",
                        "reason": "preview only",
                        "replaces": {"citation": {"documentId": doc, "nodeId": "n1"}},
                    }),
                ),
            ],
            dry_run,
        )
    };
    let (status, response) = post_batch(&client, &base, &pair(Some(true))).await;
    assert_eq!(status, 200, "the dry run validates: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["valid"], json!(true));
    assert!(
        payload.get("commitTokens").is_none() && payload.get("cursor").is_none(),
        "a dry run carries no token/cursor: {response}"
    );
    let preview_doc = payload["results"][1]["attestation"]["document_id"]
        .as_str()
        .expect("the preview attestation id")
        .to_string();
    // The preview equals the committed body: the re-pointed citation resolves to
    // the (previewed) attestation document in the fact's own wiki, never
    // `wiki_id:null`.
    assert_eq!(
        payload["results"][1]["citations"][0]["wiki_id"],
        json!(wiki),
        "the dry-run body projects the re-pointed citation's wiki: {response}"
    );

    // Nothing changed: the fact, the document count, the feed and the preview.
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200);
    assert_eq!(fact["citations"][0]["node_id"], json!("n1"));
    assert!(
        fact.get("attestation").is_none(),
        "a dry run approved nothing: {fact}"
    );
    let (status, document) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(1));
    assert_eq!(
        http_document_total(&client, &base, &wiki).await,
        documents_before,
        "no attestation document persisted"
    );
    let (status, _) = http_document_view(&client, &base, &preview_doc).await;
    assert_eq!(status, 404, "the preview attestation does not exist");
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before);
    assert!(rows.is_empty(), "no row landed in the dry run: {rows:?}");

    // A missing authorship is the family's 400 `invalid_envelope`.
    let mut approval = pair(None);
    approval["payload"]["operations"][1]["args"]
        .as_object_mut()
        .expect("the args object")
        .remove("authorship");
    let (status, response) = post_batch(&client, &base, &approval).await;
    assert_eq!(status, 400, "the missing authorship: {response}");
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("invalid_envelope"));

    // A blank reason is the op's `validation_error`.
    let mut blank = pair(None);
    blank["payload"]["operations"][1]["args"]["reason"] = json!("  ");
    let (status, response) = post_batch(&client, &base, &blank).await;
    assert_eq!(status, 400, "the blank reason: {response}");
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("validation_error"));

    // An ill-formed `replaces` is a 400 at the op's index.
    let mut malformed = pair(None);
    malformed["payload"]["operations"][1]["args"]["replaces"] = json!("a citation");
    let (status, response) = post_batch(&client, &base, &malformed).await;
    assert_eq!(status, 400, "the ill-formed replaces: {response}");
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("invalid_envelope"));

    // The home still resolves: a fiat approval of a live coordinate refuses.
    let live = batch_body(
        vec![op(
            "approveFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki,
                "factKey": "license",
                "reason": "the home is still live",
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &live).await;
    assert_eq!(status, 400, "a live home is refused: {response}");
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["error"]["code"], json!("validation_error"));

    // Nothing above wrote anything.
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before);
    assert!(rows.is_empty());
    assert_eq!(
        http_document_total(&client, &base, &wiki).await,
        documents_before
    );
}

/// **M5(d) + L10 — the `replaces` spelling.** `null` and `"home"` both decode to
/// the home form and are accepted; a mixed object (`{"citation": …, "home":
/// true}`) or any extra key (in the outer object or inside `citation`) is a
/// `400 invalid_envelope` at that op's index — never a silent default.
#[tokio::test]
async fn http_approve_fact_replaces_shape_and_home_spellings() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;

    // (d) Both home spellings are accepted and name the attestation coordinate.
    for (index, replaces) in [Value::Null, json!("home")].into_iter().enumerate() {
        let wiki = http_wiki_named(&client, &base, &format!("home-{index}")).await;
        let doc = http_document(&client, &base, &wiki).await;
        let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
        assert_eq!(status, 200);
        let (status, _) =
            http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
        assert_eq!(status, 200);

        let body = batch_body(
            vec![
                op(
                    "deleteDocument",
                    json!({"caller": "user:alice", "documentId": doc}),
                ),
                op(
                    "approveFact",
                    json!({
                        "caller": "user:alice",
                        "authorship": authorship(),
                        "wikiId": wiki,
                        "factKey": "license",
                        "reason": "a home-form approval",
                        "replaces": replaces,
                    }),
                ),
            ],
            None,
        );
        let (status, response) = post_batch(&client, &base, &body).await;
        assert_eq!(status, 200, "replaces = {replaces}: {response}");
        let approved = &response["payload"]["results"][1];
        assert_eq!(
            approved["document_id"], approved["attestation"]["document_id"],
            "the home form re-points the home to the attestation"
        );
    }

    // (L10) Mixed/extra-key shapes are refused at the op's index.
    let shapes = |doc: &str| {
        vec![
            json!({"citation": {"documentId": doc, "nodeId": "n1"}, "home": true}),
            json!({"citation": {"documentId": doc, "nodeId": "n1", "why": "extra"}}),
            json!({"home": true}),
        ]
    };
    for (index, make) in shapes("PLACEHOLDER").into_iter().enumerate() {
        let wiki = http_wiki_named(&client, &base, &format!("shape-{index}")).await;
        let doc = http_document(&client, &base, &wiki).await;
        let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
        assert_eq!(status, 200);
        let (status, _) =
            http_create_fact(&client, &base, &wiki, &doc, "n2", "license", "n1").await;
        assert_eq!(status, 200);
        let replaces = serde_json::to_value(&make)
            .expect("the shape serializes")
            .to_string()
            .replace("PLACEHOLDER", &doc);
        let replaces: Value = serde_json::from_str(&replaces).expect("the shape is JSON");

        let body = batch_body(
            vec![
                op(
                    "updateDocument",
                    json!({
                        "caller": "user:alice",
                        "documentId": doc,
                        "body": {
                            "base_revision": 1,
                            "graph": wire_graph(&doc, &["n2"]),
                            "title": null,
                            "tags": null,
                        },
                    }),
                ),
                op(
                    "approveFact",
                    json!({
                        "caller": "user:alice",
                        "authorship": authorship(),
                        "wikiId": wiki,
                        "factKey": "license",
                        "reason": "an ill-formed replaces",
                        "replaces": replaces,
                    }),
                ),
            ],
            None,
        );
        let (status, response) = post_batch(&client, &base, &body).await;
        assert_eq!(
            status, 400,
            "a mixed/extra-key replaces is refused: {response}"
        );
        assert_eq!(response["failedOp"], json!(1));
        assert_eq!(response["error"]["code"], json!("invalid_envelope"));

        // The refusal rolled the batch back: the citation is still live.
        let (status, document) = http_document_view(&client, &base, &doc).await;
        assert_eq!(status, 200);
        let nodes = document["graph"]["nodes"].as_array().expect("the nodes");
        assert!(
            nodes.iter().any(|node| node["node_id"] == json!("n1")),
            "the rewrite rolled back with the refusal: {document}"
        );
    }
}

/// **The `should have` note (§12.2) is a doc assertion, not an implementation.**
/// The review still carries the user note that a fiat approval must NOT count
/// toward a future `should have` requirement, the attestation block exposes no
/// completeness/should-have field, and no `should have`/revocation surface
/// exists on the batch allowlist.
#[test]
fn the_fiat_approval_never_satisfies_a_should_have_requirement() {
    let review = include_str!("../docs/specs/commit-batched-writes-review.md");
    assert!(
        review.contains("must NOT count toward a `should have`")
            && review.contains("The approval clears the block, not the completeness signal."),
        "the should-have note still stands in the review (§12.2)"
    );

    // The block is exactly the recorded fields — no completeness flag, no
    // `satisfies`/`complete` field, no second vocabulary.
    let block = gnosis::facts::AttestationView {
        document_id: "doc-1".to_string(),
        node_id: "attestation".to_string(),
        reason: "fiat".to_string(),
        authorship: agent_authorship(),
        caller: "user:alice".to_string(),
        at: "2026-12-19T00:00:00Z".to_string(),
        replaced: Some(AttestationCoordinate {
            document_id: DocumentId("doc-0".to_string()),
            node_id: nid("n1"),
        }),
    };
    let value = serde_json::to_value(&block).expect("the block serializes");
    let mut keys: Vec<&str> = value
        .as_object()
        .expect("the block is an object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "at",
            "authorship",
            "caller",
            "document_id",
            "node_id",
            "reason",
            "replaced"
        ],
        "the attestation block carries no should-have/completeness field"
    );
}

// ---------------------------------------------------------------------------
// §AUTH — the route is covered by the transport layer
// ---------------------------------------------------------------------------

/// `POST /batch` is not exempt: a token-less request is the pinned `401`
/// (`code == "unauthenticated"`) and the same request with the token is
/// admitted (not 401).
#[tokio::test]
async fn http_batch_requires_the_transport_token() {
    let (guard, base, _client) = spawn_server().await;
    let _guard = guard;
    let plain = reqwest::Client::new();
    let body = batch_body(vec![], None);
    let resp = plain
        .post(format!("{base}/batch"))
        .json(&body)
        .send()
        .await
        .expect("POST /batch without a token");
    assert_eq!(resp.status().as_u16(), 401, "the layer refuses token-less");
    let refusal: Value = resp.json().await.expect("the refusal body");
    assert_eq!(refusal["code"], json!("unauthenticated"));
}

// ---------------------------------------------------------------------------
// The census — one appended row, nothing else moves
// ---------------------------------------------------------------------------

/// `route_bijection()` carries the **34th** row (`POST /batch` →
/// `batch_handler`), appended after the last; the handler set stays a
/// bijection; `ENGINE_ENDPOINTS` stays 11.
#[test]
fn http_batch_route_census() {
    // The receivers are deliberately not named `rows`/`table`: the A2 census
    // sweep counts `route_bijection().len()`-shaped sites in this file set.
    let routes = gnosis::route_bijection();
    assert_eq!(
        routes.len(),
        47,
        "the batch row is still row 34; later units append after it (SHOULD-HAVE U2's view row is \
         41, the settings family's three rows are 42–44, WIKI-EXPORT's per-wiki export is 45, \
         WIKI-IMPORT's per-wiki import is 46 and ONTOLOGY-WIKI-SCOPED's per-wiki ontology read \
         is 47)"
    );
    assert_eq!(routes[33], ("POST /batch", "batch_handler"));
    assert_eq!(
        routes
            .iter()
            .filter(|(verb_path, _)| verb_path.ends_with("/batch"))
            .count(),
        1,
        "exactly one batch row"
    );
    let handlers: std::collections::BTreeSet<&str> =
        routes.iter().map(|(_, handler)| *handler).collect();
    assert_eq!(handlers.len(), routes.len(), "the handler bijection holds");
    let endpoints = gnosis::wire::crud::ENGINE_ENDPOINTS;
    assert_eq!(endpoints.len(), 11, "ENGINE_ENDPOINTS is unmoved");
}

// ===========================================================================
// C5 — the wire/live battery: concurrency, journal integrity, rollback
// naming, feed order, auth, cross-wiki, shapes, `dryRun` under load and the
// one scripted live scenario.
//
// Authority: `docs/specs/commit-batched-writes-review.md` §3–§6/§12 and
// `docs/specs/engine-wire-contract.md` §14.10. Everything here runs against the
// spawned `gnosis-server` (the same fixtures as C3/C4), so the process-spawning
// harness is shared rather than duplicated into a second integration target.
// ===========================================================================

/// C5's concurrent fan-out. The server is a multi-threaded `gnosis-server`
/// process; these requests are issued concurrently over one pooled client, so
/// N executions are genuinely in flight against the server's runtime (the
/// store's fixed lock order serializes the transactions, which is what the
/// one-winner/one-row properties below assert).
const C5_CONCURRENCY: usize = 8;

/// A C5 load bound. The host is a 7 GiB box with swap nearly full, so the bound
/// is deliberately generous; each cell prints its observed wall time.
const C5_TIME_BOUND: Duration = Duration::from_secs(30);

/// Issue N `POST /batch` requests concurrently and return their `(status,
/// body)` pairs in submission order. Each request is individually bounded.
async fn post_batch_concurrently(
    client: &reqwest::Client,
    base: &str,
    bodies: Vec<Value>,
) -> Vec<(u16, Value)> {
    let requests = bodies.into_iter().map(|body| {
        let client = client.clone();
        let url = format!("{base}/batch");
        async move {
            let response = tokio::time::timeout(C5_TIME_BOUND, client.post(url).json(&body).send())
                .await
                .unwrap_or_else(|_| panic!("a concurrent POST /batch exceeded {C5_TIME_BOUND:?}"))
                .expect("POST /batch");
            let status = response.status().as_u16();
            let text = response.text().await.expect("the response body");
            let value: Value = serde_json::from_str(&text)
                .unwrap_or_else(|e| panic!("POST /batch must answer JSON ({e}): {text}"));
            (status, value)
        }
    });
    futures::future::join_all(requests).await
}

/// Read the feed until at least `expected` rows after `since` are framed. The
/// live feed is a subscription (see `http_feed`), so a fresh subscription may
/// hand the cursor frame and the retained tail in more than one read; this
/// wrapper retries the same `since` until the round's rows are all visible.
async fn http_feed_rows(
    client: &reqwest::Client,
    base: &str,
    since: u64,
    expected: usize,
) -> (u64, Vec<(u64, String)>) {
    let mut last = http_feed(client, base, since).await;
    for _ in 0..40 {
        if last.1.len() >= expected {
            return last;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
        last = http_feed(client, base, since).await;
    }
    last
}

/// **C5 cell 1 — concurrency on one fact.** N concurrent `/batch` calls each
/// present the **same** fact precondition: exactly one commits, the rest get
/// `409 conflict` (never 500), and the final fact state equals the winner's.
/// The serialized success case then re-presents the winner's token and commits.
#[tokio::test]
async fn c5_concurrent_same_fact_precondition_has_one_winner() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, created) =
        http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200, "createFact: {created}");
    let token = created["payload"]["commitToken"]
        .as_str()
        .expect("the fact token")
        .parse::<u64>()
        .expect("a decimal token");
    let before = http_feed(&client, &base, 0).await.0;

    let bodies: Vec<Value> = (0..C5_CONCURRENCY)
        .map(|i| {
            batch_body(
                vec![op(
                    "updateFact",
                    json!({
                        "caller": "user:alice",
                        "authorship": authorship(),
                        "wikiId": wiki.clone(),
                        "factKey": "license",
                        "value": format!("winner-{i}"),
                        "nodeId": "n2",
                        "citations": [{"documentId": doc.clone(), "nodeId": "n2"}],
                        "precondition": decimal(token),
                    }),
                )],
                None,
            )
        })
        .collect();
    let responses = post_batch_concurrently(&client, &base, bodies).await;

    let winners: Vec<&(u16, Value)> = responses.iter().filter(|(s, _)| *s == 200).collect();
    let conflicts = responses.iter().filter(|(s, _)| *s == 409).count();
    assert_eq!(
        winners.len(),
        1,
        "exactly one contender commits: {responses:?}"
    );
    assert_eq!(
        conflicts,
        C5_CONCURRENCY - 1,
        "the rest conflict: {responses:?}"
    );
    assert!(
        responses.iter().all(|(s, _)| *s == 200 || *s == 409),
        "no contender answers 500: {responses:?}"
    );
    for (status, body) in &responses {
        if *status == 409 {
            assert_eq!(body["failedOp"], json!(0));
            assert_eq!(body["error"]["code"], json!("conflict"));
            assert_eq!(body["applied"], json!(false));
            assert!(
                body.get("commitTokens").is_none(),
                "a refusal carries no token: {body}"
            );
        }
    }

    let (_, winner_body) = winners[0];
    let winner_token = winner_body["payload"]["commitTokens"][0]
        .as_str()
        .expect("the winner token")
        .parse::<u64>()
        .expect("a decimal token");
    let winner_value = winner_body["payload"]["results"][0]["value"]
        .as_str()
        .expect("the winner value")
        .to_string();
    assert_eq!(winner_token, before + 1, "the lone row is the winner's");

    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200, "the fact read: {fact}");
    assert_eq!(
        fact["value"],
        json!(winner_value),
        "the final state is the winner's"
    );
    assert_eq!(fact["node_id"], json!("n2"));
    assert_eq!(fact["citations"][0]["node_id"], json!("n2"));
    assert!(fact.get("attestation").is_none());

    let (head, rows) = http_feed_rows(&client, &base, before, 1).await;
    assert_eq!(
        rows,
        vec![(before + 1, "update_fact".to_string())],
        "only the winner wrote a row"
    );
    assert_eq!(head, before + 1);

    // Serialized success: the winner's token is the next write's precondition.
    let body = batch_body(
        vec![op(
            "updateFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki,
                "factKey": "license",
                "value": "serialized",
                "nodeId": "n2",
                "citations": [{"documentId": doc, "nodeId": "n2"}],
                "precondition": decimal(winner_token),
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the chained token commits: {response}");
    assert_eq!(
        response["payload"]["commitTokens"],
        json!([decimal(before + 2)])
    );
    let (_, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(fact["value"], json!("serialized"));
}

/// **C5 cell 2 — journal integrity under concurrency.** A concurrent round of
/// distinct-fact writers (all successful) leaves `GET /changes?since=<before>`
/// strictly increasing and **gap-free**, each row exactly once; every
/// `commitToken` the callers observed is distinct and present in the feed; and
/// each batch's `cursor` equals the last row it wrote (its one row).
#[tokio::test]
async fn c5_journal_is_gap_free_under_concurrent_writers() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let names: Vec<String> = (1..=C5_CONCURRENCY).map(|i| format!("n{i}")).collect();
    let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (status, _) = http_set_graph(&client, &base, &doc, &name_refs, 0).await;
    assert_eq!(status, 200);
    for (i, name) in names.iter().enumerate() {
        let key = format!("fact-{i}");
        let (status, created) =
            http_create_fact(&client, &base, &wiki, &doc, name, &key, name).await;
        assert_eq!(status, 200, "createFact {key}: {created}");
    }
    let before = http_feed(&client, &base, 0).await.0;

    let bodies: Vec<Value> = (0..C5_CONCURRENCY)
        .map(|i| {
            batch_body(
                vec![op(
                    "updateFact",
                    json!({
                        "caller": "user:alice",
                        "authorship": authorship(),
                        "wikiId": wiki.clone(),
                        "factKey": format!("fact-{i}"),
                        "value": format!("value-{i}"),
                        "citations": [{"documentId": doc.clone(), "nodeId": names[i]}],
                    }),
                )],
                None,
            )
        })
        .collect();
    let responses = post_batch_concurrently(&client, &base, bodies).await;
    assert!(
        responses.iter().all(|(s, _)| *s == 200),
        "distinct facts never conflict: {responses:?}"
    );

    let mut tokens = Vec::new();
    for (_, body) in &responses {
        let token = body["payload"]["commitTokens"][0]
            .as_str()
            .expect("the token")
            .parse::<u64>()
            .expect("a decimal token");
        let cursor = body["payload"]["cursor"]
            .as_str()
            .expect("the cursor")
            .parse::<u64>()
            .expect("a decimal cursor");
        assert_eq!(
            cursor, token,
            "a one-op batch's cursor is the last row it wrote"
        );
        tokens.push(token);
    }
    tokens.sort_unstable();
    let expected: Vec<u64> = (before + 1..=before + C5_CONCURRENCY as u64).collect();
    assert_eq!(
        tokens, expected,
        "every concurrent commit received its own contiguous journal seq"
    );

    let (head, rows) = http_feed_rows(&client, &base, before, C5_CONCURRENCY).await;
    assert_eq!(
        rows.len(),
        C5_CONCURRENCY,
        "each concurrent row appears exactly once: {rows:?}"
    );
    assert_eq!(head, before + C5_CONCURRENCY as u64);
    let seqs: Vec<u64> = rows.iter().map(|(seq, _)| *seq).collect();
    assert_eq!(
        seqs, expected,
        "the feed is strictly increasing and gap-free from the pre-round cursor"
    );
    assert_eq!(
        rows.iter()
            .filter(|(_, kind)| kind == "update_fact")
            .count(),
        C5_CONCURRENCY
    );
    assert_eq!(
        seqs, tokens,
        "every commitToken observed by a caller is in the feed, once"
    );
}

/// **C5 cell 3 — no false conflicts across facts.** Two concurrent batches
/// writing two *different* facts of the same wiki both commit: the serialization
/// point is the transaction, never a coarser wiki-wide fact lock.
#[tokio::test]
async fn c5_concurrent_writes_to_different_facts_both_commit() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n1", "alpha", "n1").await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n2", "beta", "n2").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;

    let bodies = vec![
        batch_body(
            vec![op(
                "updateFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki.clone(),
                    "factKey": "alpha",
                    "value": "alpha-2",
                    "citations": [{"documentId": doc.clone(), "nodeId": "n1"}],
                }),
            )],
            None,
        ),
        batch_body(
            vec![op(
                "updateFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki.clone(),
                    "factKey": "beta",
                    "value": "beta-2",
                    "citations": [{"documentId": doc.clone(), "nodeId": "n2"}],
                }),
            )],
            None,
        ),
    ];
    let responses = post_batch_concurrently(&client, &base, bodies).await;
    assert!(
        responses.iter().all(|(s, _)| *s == 200),
        "different facts commit together: {responses:?}"
    );

    let (_, alpha) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/alpha")).await;
    let (_, beta) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/beta")).await;
    assert_eq!(alpha["value"], json!("alpha-2"));
    assert_eq!(beta["value"], json!("beta-2"));

    let (head, rows) = http_feed_rows(&client, &base, before, 2).await;
    assert_eq!(
        rows.iter().map(|(seq, _)| *seq).collect::<Vec<_>>(),
        vec![before + 1, before + 2],
        "both rows landed contiguously: {rows:?}"
    );
    assert_eq!(head, before + 2);
}

/// **C5 cell 4 — rollback naming + journal cleanliness.** A three-op batch
/// whose index 2 fails (a citation to a missing node) names `failedOp: 2`,
/// applies nothing, appends no row, and the next successful batch reuses the
/// same journal seqs — proving the failed transaction consumed none.
#[tokio::test]
async fn c5_failed_batch_names_op_two_and_consumes_no_journal() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;
    let documents_before = http_document_total(&client, &base, &wiki).await;

    let body = batch_body(
        vec![
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "rolled back", "tags": null, "author": null},
                }),
            ),
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n1", "n3"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "createFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "documentId": doc,
                    "nodeId": "n1",
                    "factKey": "broken",
                    "value": "X",
                    "citations": [{"documentId": doc, "nodeId": "missing"}],
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(
        status, 400,
        "the third op's citation is missing: {response}"
    );
    assert_eq!(response["failedOp"], json!(2), "the failing op is named");
    assert_eq!(response["error"]["code"], json!("validation_error"));
    assert!(
        response["error"]["message"]
            .as_str()
            .expect("the message")
            .contains("citation does not resolve"),
        "the genuine failure is named: {response}"
    );
    assert_eq!(response["applied"], json!(false));
    assert!(
        response.get("commitTokens").is_none() && response.get("cursor").is_none(),
        "a refusal carries no token: {response}"
    );

    // Nothing applied: the earlier create and rewrite rolled back too.
    assert_eq!(
        http_document_total(&client, &base, &wiki).await,
        documents_before,
        "op 0's preview document rolled back"
    );
    let (status, document) = http_document_view(&client, &base, &doc).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(1), "op 1's rewrite rolled back");
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before, "the failed batch moved no cursor");
    assert!(rows.is_empty(), "the failed batch wrote no row: {rows:?}");

    // The next successful batch reuses `before + 1`: no seq was consumed.
    let body = batch_body(
        vec![
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "reused", "tags": null, "author": null},
                }),
            ),
            op(
                "createFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "documentId": doc,
                    "nodeId": "n1",
                    "factKey": "ok",
                    "value": "ok",
                    "citations": [{"documentId": doc, "nodeId": "n1"}],
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the follow-up batch commits: {response}");
    assert_eq!(
        response["payload"]["commitTokens"],
        json!([decimal(before + 1), decimal(before + 2)]),
        "the failed batch consumed no journal seq"
    );
    assert_eq!(response["payload"]["cursor"], json!(decimal(before + 2)));
    let (head, rows) = http_feed_rows(&client, &base, before, 2).await;
    assert_eq!(
        rows,
        vec![
            (before + 1, "create_document".to_string()),
            (before + 2, "create_fact".to_string()),
        ]
    );
    assert_eq!(head, before + 2);
}

/// **C5 cell 5 — feed order.** A four-row, three-op batch (createDocument,
/// updateDocument, approveFact) is framed **in op order**, and within the
/// approval op the attestation's `create_document` row precedes the fact's
/// `update_fact` row — §14.10 clause 4's documented rule. The approval's token
/// is the fact row's seq, the second of its two rows.
#[tokio::test]
async fn c5_feed_frames_rows_in_op_order_including_within_op_effects() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    // Home `n2` survives the rewrite; the citation `n1` is removed.
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n2", "license", "n1").await;
    assert_eq!(status, 200);
    let before = http_feed(&client, &base, 0).await.0;

    let body = batch_body(
        vec![
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "second", "tags": null, "author": null},
                }),
            ),
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2", "n3"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "reason": "feed order",
                    "replaces": {"citation": {"documentId": doc, "nodeId": "n1"}},
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the mixed batch commits: {response}");
    let payload = &response["payload"];
    assert_eq!(payload["results"].as_array().expect("results").len(), 3);
    assert_eq!(payload["results"][0]["title"], json!("second"));
    assert_eq!(
        payload["commitTokens"],
        json!([
            decimal(before + 1),
            decimal(before + 2),
            decimal(before + 4)
        ]),
        "the approval's token is its fact row (the second of its two rows)"
    );
    assert_eq!(payload["cursor"], json!(decimal(before + 4)));
    let attestation_doc = payload["results"][2]["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document id")
        .to_string();

    let (head, rows) = http_feed_rows(&client, &base, before, 4).await;
    assert_eq!(
        rows,
        vec![
            (before + 1, "create_document".to_string()),
            (before + 2, "update_document".to_string()),
            (before + 3, "create_document".to_string()),
            (before + 4, "update_fact".to_string()),
        ],
        "op order first; inside approveFact, create_document precedes update_fact \
         (clause 4)"
    );
    assert_eq!(head, before + 4);
    assert_eq!(
        rows[2].0 + 1,
        rows[3].0,
        "the attestation's row is exactly one below the fact row"
    );
    let (status, attestation) = http_document_view(&client, &base, &attestation_doc).await;
    assert_eq!(status, 200, "the attestation document: {attestation}");
    assert_eq!(attestation["wiki_id"], json!(wiki));
}

/// **C5 cell 6 — auth.** A missing token and a wrong token are both the closed
/// `401` `unauthenticated`; neither leaves a row, and the next real write reuses
/// the pre-attempt cursor. The model is a **single bearer token** — a batch op
/// is not per-wiki scoped: the same token writes a second wiki, and a document
/// op naming an unknown wiki is `404 wiki_not_found` (there is no per-wiki auth
/// gate to fail first).
#[tokio::test]
async fn c5_auth_refusals_leave_no_rows_and_batches_are_not_per_wiki_scoped() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let before = http_feed(&client, &base, 0).await.0;
    let documents_before = http_document_total(&client, &base, &wiki).await;
    let body = batch_body(
        vec![op(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "body": {"title": "unauthorized", "tags": null, "author": null},
            }),
        )],
        None,
    );

    // Missing token.
    let plain = reqwest::Client::new();
    let resp = plain
        .post(format!("{base}/batch"))
        .json(&body)
        .send()
        .await
        .expect("POST /batch without a token");
    assert_eq!(resp.status().as_u16(), 401, "a token-less batch is refused");
    let refusal: Value = resp.json().await.expect("the refusal body");
    assert_eq!(refusal["code"], json!("unauthenticated"));
    assert!(
        refusal.get("failedOp").is_none(),
        "the transport boundary is not a per-op refusal: {refusal}"
    );

    // Wrong token.
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_static("Bearer not-the-boot-token"),
    );
    let wrong = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .expect("the wrong-token client");
    let resp = wrong
        .post(format!("{base}/batch"))
        .json(&body)
        .send()
        .await
        .expect("POST /batch with a wrong token");
    assert_eq!(resp.status().as_u16(), 401, "a wrong token is refused");
    let refusal: Value = resp.json().await.expect("the refusal body");
    assert_eq!(refusal["code"], json!("unauthenticated"));

    // Neither attempt wrote a row or consumed a seq.
    assert_eq!(
        http_document_total(&client, &base, &wiki).await,
        documents_before
    );
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before, "the refusals moved no cursor");
    assert!(rows.is_empty(), "the refusals wrote no row: {rows:?}");

    // A single bearer token is not wiki-scoped: the same client writes wiki B.
    let wiki_b = http_wiki_named(&client, &base, "Second Wiki").await;
    let body = batch_body(
        vec![op(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": wiki_b,
                "body": {"title": "cross-wiki write", "tags": null, "author": null},
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(
        status, 200,
        "the same token writes another wiki: {response}"
    );
    assert_eq!(response["payload"]["results"][0]["wiki_id"], json!(wiki_b));

    // The only gate on a batch op's wikiId is existence.
    let body = batch_body(
        vec![op(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": "no-such-wiki",
                "body": {"title": "nowhere", "tags": null, "author": null},
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 404, "an unknown wiki is refused: {response}");
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["error"]["code"], json!("wiki_not_found"));
    assert_eq!(response["applied"], json!(false));
}

/// **C5 cell 7 — cross-wiki citations and the approval's wiki binding.** A fact
/// in wiki A citing a wiki-B node commits (the L9 citation predicate is
/// wiki-agnostic) and the read marks `wiki_id`/`cross_wiki`; the batch
/// post-state validator accepts the same final state. An `approveFact` whose
/// `wikiId` names wiki B while the fact lives in A is a fact **lookup** miss:
/// `404 not_found` (the C4-pinned code), nothing applied and no attestation
/// document created in B.
#[tokio::test]
async fn c5_cross_wiki_citations_and_the_approvals_wiki_binding() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki_a = http_wiki_named(&client, &base, "Wiki A").await;
    let doc_a = http_document(&client, &base, &wiki_a).await;
    let (status, _) = http_set_graph(&client, &base, &doc_a, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let wiki_b = http_wiki_named(&client, &base, "Wiki B").await;
    let doc_b = http_document(&client, &base, &wiki_b).await;
    let (status, _) = http_set_graph(&client, &base, &doc_b, &["b1", "b2"], 0).await;
    assert_eq!(status, 200);

    // The A fact cites B's `b1` (a single write): it commits and the E1 view
    // marks the foreign wiki.
    let body = envelope(
        "createFact",
        json!({
            "caller": "user:alice",
            "authorship": authorship(),
            "wikiId": wiki_a,
            "documentId": doc_a,
            "nodeId": "n1",
            "factKey": "license",
            "value": "MIT",
            "citations": [{"documentId": doc_b, "nodeId": "b1"}],
        }),
    );
    let (status, response) = post_json(&client, &base, "/graph/facts", &body).await;
    assert_eq!(status, 200, "a cross-wiki citation commits: {response}");
    let view = &response["payload"]["result"];
    assert_eq!(view["citations"][0]["wiki_id"], json!(wiki_b));
    assert_eq!(view["citations"][0]["cross_wiki"], json!(true));
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki_a}/facts/license")).await;
    assert_eq!(status, 200, "the fact read: {fact}");
    assert_eq!(fact["citations"][0]["wiki_id"], json!(wiki_b));
    assert_eq!(fact["citations"][0]["cross_wiki"], json!(true));

    // A batch's post-state validator accepts the same cross-wiki resolution.
    let body = batch_body(
        vec![op(
            "createFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki_a,
                "documentId": doc_a,
                "nodeId": "n2",
                "factKey": "cross",
                "value": "B-derived",
                "citations": [{"documentId": doc_b, "nodeId": "b2"}],
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(
        status, 200,
        "the batch accepts the cross-wiki citation: {response}"
    );
    assert_eq!(
        response["payload"]["results"][0]["citations"][0]["cross_wiki"],
        json!(true)
    );

    // The mismatched approval wiki: the fact lives in A, the op names B.
    let before = http_feed(&client, &base, 0).await.0;
    let documents_b_before = http_document_total(&client, &base, &wiki_b).await;
    let body = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc_a,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc_a, &["n2"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki_b,
                    "factKey": "license",
                    "reason": "mismatched wiki",
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(
        status, 404,
        "the fact is looked up in the op's wiki; B has no such fact: {response}"
    );
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("not_found"));
    assert_eq!(response["applied"], json!(false));
    assert!(
        response.get("commitTokens").is_none(),
        "the refusal carries no token: {response}"
    );

    // Nothing applied: A's document/fact are unmoved and B gained no document.
    let (status, document) = http_document_view(&client, &base, &doc_a).await;
    assert_eq!(status, 200);
    assert_eq!(document["revision"], json!(1));
    assert_eq!(
        http_document_total(&client, &base, &wiki_b).await,
        documents_b_before,
        "no attestation document was created in the mismatched wiki"
    );
    let (_, fact) = get_json(&client, &base, &format!("/wikis/{wiki_a}/facts/license")).await;
    assert_eq!(fact["node_id"], json!("n1"));
    assert_eq!(fact["citations"][0]["document_id"], json!(doc_b));
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_eq!(head, before);
    assert!(rows.is_empty(), "the refused batch wrote no row: {rows:?}");
}

/// **C5 cell 8 — limits and shapes.** 101 ops and a body over 1 MiB are
/// request-level `400 validation_error`s; an unknown method and an args array
/// are `400 invalid_envelope` at the op index. None consumes a journal seq.
///
/// **The empty batch is the pinned no-op (user decision, 2026-12-19).** The C5
/// brief asked for `[]` to be refused; clause 1 defines `operations` as an
/// array and clause 6 bounds it **above** at 100, with no minimum stated. The
/// question was surfaced rather than decided, and the user then pinned **Rule
/// A**: an empty `operations` is a **`200` no-op** — `results:[]`,
/// `commitTokens:[]`, `cursor` = the prior cursor, `valid:true`, nothing
/// applied (`commit-batched-writes-review.md` §12.3, §14.10 clause 6). This
/// cell is the pin.
#[tokio::test]
async fn c5_request_shapes_and_limits_consume_no_journal() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let before = http_feed(&client, &base, 0).await.0;

    let assert_no_rows = |head: u64, rows: &[(u64, String)], context: &str| {
        assert_eq!(head, before, "{context}: the cursor did not move");
        assert!(rows.is_empty(), "{context}: no row landed: {rows:?}");
    };

    // 101 ops: one too many (a request-level limit, so no `failedOp`).
    let hundred_and_one: Vec<Value> = (0..101)
        .map(|_| {
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki.clone(),
                    "body": {"title": "overflow", "tags": null, "author": null},
                }),
            )
        })
        .collect();
    let (status, response) = post_batch(&client, &base, &batch_body(hundred_and_one, None)).await;
    assert_eq!(status, 400, "101 ops is refused: {response}");
    assert_eq!(response["code"], json!("validation_error"));
    assert!(
        response["message"]
            .as_str()
            .expect("the message")
            .contains("at most 100 operations"),
        "the limit is named: {response}"
    );
    assert!(
        response.get("failedOp").is_none(),
        "a request-level refusal names no op"
    );
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_no_rows(head, &rows, "101 ops");

    // A body over 1 MiB is refused before any decode.
    let oversized = json!({
        "schemaVersion": 1,
        "idFormat": "opaque-string-v1",
        "payload": {
            "operations": [],
            "atomic": true,
            "padding": "x".repeat(gnosis::wire::batch::MAX_BATCH_BODY_BYTES + 1),
        },
    });
    let (status, response) = post_batch(&client, &base, &oversized).await;
    assert_eq!(status, 400, "an oversize body is refused: {response}");
    assert_eq!(response["code"], json!("validation_error"));
    assert!(
        response["message"]
            .as_str()
            .expect("the message")
            .contains("1048576"),
        "the byte limit is named: {response}"
    );
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_no_rows(head, &rows, "oversize body");

    // `[]`: the pinned v1 no-op (Rule A, user decision 2026-12-19; §14.10
    // clause 6, review §12.3).
    let (status, response) = post_batch(&client, &base, &batch_body(vec![], None)).await;
    assert_eq!(
        status, 200,
        "an empty batch is the pinned no-op: {response}"
    );
    assert_eq!(response["payload"]["valid"], json!(true));
    assert_eq!(response["payload"]["results"], json!([]));
    assert_eq!(response["payload"]["commitTokens"], json!([]));
    assert_eq!(response["payload"]["cursor"], json!(decimal(before)));
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_no_rows(head, &rows, "empty batch");

    // An unknown method at index 1 (a per-op refusal naming the index).
    let body = batch_body(
        vec![
            op(
                "createDocument",
                json!({
                    "caller": "user:alice",
                    "wikiId": wiki,
                    "body": {"title": "before", "tags": null, "author": null},
                }),
            ),
            op("readDocument", json!({"documentId": "x"})),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 400, "an unknown method is refused: {response}");
    assert_eq!(response["failedOp"], json!(1));
    assert_eq!(response["error"]["code"], json!("invalid_envelope"));
    assert_eq!(response["applied"], json!(false));
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_no_rows(head, &rows, "unknown method");

    // `args` as an array at index 0 (a per-op shape refusal).
    let body = batch_body(vec![op("createDocument", json!([]))], None);
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 400, "an array args is refused: {response}");
    assert_eq!(response["failedOp"], json!(0));
    assert_eq!(response["error"]["code"], json!("invalid_envelope"));
    let (head, rows) = http_feed(&client, &base, before).await;
    assert_no_rows(head, &rows, "array args");

    // None of the refusals consumed a seq: the next real batch gets `before + 1`.
    let body = batch_body(
        vec![op(
            "createDocument",
            json!({
                "caller": "user:alice",
                "wikiId": wiki,
                "body": {"title": "after the refusals", "tags": null, "author": null},
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the follow-up batch commits: {response}");
    assert_eq!(
        response["payload"]["commitTokens"],
        json!([decimal(before + 1)]),
        "no refusal consumed a journal seq"
    );
    let (head, rows) = http_feed_rows(&client, &base, before, 1).await;
    assert_eq!(rows, vec![(before + 1, "create_document".to_string())]);
    assert_eq!(head, before + 1);
}

/// **C5 cell 9 — `dryRun` under load.** A `dryRun` submitted concurrently with a
/// real batch neither blocks the real batch beyond a bounded time nor leaves a
/// row, a token or a lock behind: the feed shows exactly the real row, and a
/// subsequent write reuses the next seq and completes promptly.
#[tokio::test]
async fn c5_dry_run_under_load_does_not_block_or_leave_rows() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, created) =
        http_create_fact(&client, &base, &wiki, &doc, "n1", "license", "n1").await;
    assert_eq!(status, 200);
    let token = created["payload"]["commitToken"]
        .as_str()
        .expect("the fact token")
        .parse::<u64>()
        .expect("a decimal token");
    let before = http_feed(&client, &base, 0).await.0;

    let real = batch_body(
        vec![op(
            "updateFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki.clone(),
                "factKey": "license",
                "value": "real",
                "nodeId": "n2",
                "citations": [{"documentId": doc.clone(), "nodeId": "n2"}],
                "precondition": decimal(token),
            }),
        )],
        None,
    );
    let preview = batch_body(
        vec![op(
            "updateFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki.clone(),
                "factKey": "license",
                "value": "preview",
                "nodeId": "n2",
                "citations": [{"documentId": doc.clone(), "nodeId": "n2"}],
            }),
        )],
        Some(true),
    );
    let started = std::time::Instant::now();
    let responses = post_batch_concurrently(&client, &base, vec![real, preview]).await;
    let elapsed = started.elapsed();
    eprintln!("C5 cell 9: real+dryRun concurrent round took {elapsed:?}");
    assert!(
        elapsed < C5_TIME_BOUND,
        "the real batch is bounded under load: {elapsed:?}"
    );
    assert_eq!(
        responses[0].0, 200,
        "the real batch commits: {:?}",
        responses[0]
    );
    assert_eq!(
        responses[1].0, 200,
        "the dry run validates: {:?}",
        responses[1]
    );
    assert_eq!(
        responses[0].1["payload"]["commitTokens"],
        json!([decimal(before + 1)])
    );
    assert_eq!(responses[1].1["payload"]["valid"], json!(true));
    assert!(
        responses[1].1["payload"].get("commitTokens").is_none()
            && responses[1].1["payload"].get("cursor").is_none(),
        "a preview carries no token/cursor: {:?}",
        responses[1].1
    );

    // Only the real row landed; the dry run left nothing behind.
    let (head, rows) = http_feed_rows(&client, &base, before, 1).await;
    assert_eq!(rows, vec![(before + 1, "update_fact".to_string())]);
    assert_eq!(head, before + 1);
    let (_, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(fact["value"], json!("real"), "the preview wrote nothing");

    // The lock was released: a subsequent chained write succeeds promptly and
    // reuses `before + 2` (the dry run consumed no seq).
    let started = std::time::Instant::now();
    let body = batch_body(
        vec![op(
            "updateFact",
            json!({
                "caller": "user:alice",
                "authorship": authorship(),
                "wikiId": wiki,
                "factKey": "license",
                "value": "after",
                "nodeId": "n2",
                "citations": [{"documentId": doc, "nodeId": "n2"}],
                "precondition": decimal(before + 1),
            }),
        )],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    let elapsed = started.elapsed();
    eprintln!("C5 cell 9: the subsequent chained write took {elapsed:?}");
    assert_eq!(status, 200, "the subsequent write commits: {response}");
    assert!(
        elapsed < C5_TIME_BOUND,
        "the lock was released: {elapsed:?}"
    );
    assert_eq!(
        response["payload"]["commitTokens"],
        json!([decimal(before + 2)])
    );
}

/// **C5 cell 10 — the one scripted live scenario.** Boot the real server, seed a
/// wiki + document + fact, run `[updateDocument(removing the cited node),
/// approveFact]`, assert the read's attestation block and the re-pointed
/// coordinate, then chain the approval's token into an `updateFact` that
/// supersedes it: the block disappears, the citation is a live node again, and
/// the attestation document survives as the audit record.
#[tokio::test]
async fn c5_live_scenario_approval_then_supersession() {
    let (guard, base, client) = spawn_server().await;
    let _guard = guard;
    let wiki = http_wiki(&client, &base).await;
    let doc = http_document(&client, &base, &wiki).await;
    let (status, _) = http_set_graph(&client, &base, &doc, &["n1", "n2"], 0).await;
    assert_eq!(status, 200);
    let (status, _) = http_create_fact(&client, &base, &wiki, &doc, "n2", "license", "n1").await;
    assert_eq!(status, 200);

    let reason = "live scenario: the operator accepts MIT";
    let body = batch_body(
        vec![
            op(
                "updateDocument",
                json!({
                    "caller": "user:alice",
                    "documentId": doc,
                    "body": {
                        "base_revision": 1,
                        "graph": wire_graph(&doc, &["n2"]),
                        "title": null,
                        "tags": null,
                    },
                }),
            ),
            op(
                "approveFact",
                json!({
                    "caller": "user:alice",
                    "authorship": authorship(),
                    "wikiId": wiki,
                    "factKey": "license",
                    "reason": reason,
                    "replaces": {"citation": {"documentId": doc, "nodeId": "n1"}},
                }),
            ),
        ],
        None,
    );
    let (status, response) = post_batch(&client, &base, &body).await;
    assert_eq!(status, 200, "the live approval commits: {response}");
    let approved = &response["payload"]["results"][1];
    let attestation_doc = approved["attestation"]["document_id"]
        .as_str()
        .expect("the attestation document id")
        .to_string();
    let attestation_node = approved["attestation"]["node_id"]
        .as_str()
        .expect("the attestation node id")
        .to_string();
    let approval_token = response["payload"]["commitTokens"][1]
        .as_str()
        .expect("the approval's chainable token")
        .to_string();

    // The read: the attestation block and the re-pointed coordinate.
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200, "the fact read: {fact}");
    assert_eq!(fact["attestation"]["document_id"], json!(attestation_doc));
    assert_eq!(fact["attestation"]["node_id"], json!(attestation_node));
    assert_eq!(fact["attestation"]["reason"], json!(reason));
    assert_eq!(fact["attestation"]["caller"], json!("user:alice"));
    assert_eq!(
        fact["node_id"],
        json!("n2"),
        "the home survived the rewrite"
    );
    assert_eq!(fact["citations"][0]["document_id"], json!(attestation_doc));
    assert_eq!(fact["citations"][0]["node_id"], json!(attestation_node));
    let (status, attestation) = http_document_view(&client, &base, &attestation_doc).await;
    assert_eq!(
        status, 200,
        "the attestation is a real document: {attestation}"
    );
    assert_eq!(attestation["wiki_id"], json!(wiki));
    assert!(
        attestation["title"]
            .as_str()
            .is_some_and(|title| title.contains("license") && title.contains(reason)),
        "the record names the fact and the reason: {attestation}"
    );

    // The supersession: chain the approval's token into a real re-point.
    let body = envelope(
        "updateFact",
        json!({
            "caller": "user:alice",
            "authorship": authorship(),
            "wikiId": wiki,
            "value": "MIT (re-pointed)",
            "citations": [{"documentId": doc, "nodeId": "n2"}],
            "precondition": approval_token,
        }),
    );
    let (status, response) = post_json(&client, &base, "/graph/facts/license/update", &body).await;
    assert_eq!(status, 200, "the chained supersession commits: {response}");

    // The block disappears (the coordinate is a live node again) and the audit
    // record survives — the contract's supersession rule.
    let (status, fact) = get_json(&client, &base, &format!("/wikis/{wiki}/facts/license")).await;
    assert_eq!(status, 200, "the superseded read: {fact}");
    assert!(
        fact.get("attestation").is_none(),
        "the superseded block disappears: {fact}"
    );
    assert_eq!(fact["value"], json!("MIT (re-pointed)"));
    assert_eq!(fact["citations"][0]["document_id"], json!(doc));
    assert_eq!(fact["citations"][0]["node_id"], json!("n2"));
    let (status, attestation) = http_document_view(&client, &base, &attestation_doc).await;
    assert_eq!(
        status, 200,
        "the superseded attestation document remains: {attestation}"
    );
}
