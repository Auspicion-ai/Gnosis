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

use std::collections::BTreeMap;

use gnosis::ontology::{OntologyEntity, OntologyIdentity, OntologyValueType};
use gnosis::relate::{BatchError, BatchOp, BatchResult, RelateStore, SpikeError};
use gnosis::{
    Authority, Authorship, AuthorshipSource, Document, DocumentId, Graph, ListDocumentsFilter,
    Node, NodeId, NodeKind, StoreError, UpdateFactRequest, WikiId,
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
