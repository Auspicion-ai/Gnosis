//! **ER-02 W2–W4** — the fact lifecycle on the wire: the optional **home node**
//! (W2), **update** with the register's rules and the stored `last_seq`
//! precondition (W3), and **delete** with the new `delete_fact` change kind plus
//! the option-A home-document gate (W4).
//!
//! Authority: `docs/specs/er-02-fact-lifecycle-review.md` C1–C6, §4's shape and
//! §7's decisions (POST actions; mark-broken on a referenced-fact delete; the
//! stored `last_seq` precondition; the retired `FactView`; option A for the
//! home-document gate), §9's landed record. The register's rules are the update
//! contract (`docs/specs/4-3-facts-property-register.md` P-TP-1, P-SM-3, P-SM-4
//! as amended to "cites **or homes**"); the wire shape is
//! `docs/specs/engine-wire-contract.md` §11 (`update_fact` existing,
//! `delete_fact` the closed set's 21st kind).
//!
//! Three layers, as ER-01W W1's target:
//!
//! * the store: the home node's resolution, the register's update rules, the
//!   `last_seq` token/precondition, the one-transaction `:Change` row for each
//!   mutation, and the rollback evidence (a forced commit failure leaves no row
//!   and no fact change);
//! * the lib wire dispatcher (`gnosis::relate::wire_handle`): the exact request
//!   decodes, the E1 FactView, the decimal token, and every refusal;
//! * the live `gnosis-server`: the two routes are authenticated and wired end to
//!   end — create → update → read → delete → the `fact_not_found` read and the
//!   feed frames whose cursors equal the tokens.

use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::StreamExt;
use serde_json::{json, Value};

use gnosis::crud::{encode_crud_request, CrudMethod, CrudRequestArgs};
use gnosis::relate::{wire_handle, RelateStore, SpikeError};
use gnosis::store::UpdateDocumentRequest;
use gnosis::{
    Authority, Authorship, AuthorshipSource, CreateDocumentRequest, DocumentId, Edge, EdgeKind,
    Graph, ListFactsFilter, Node, NodeId, NodeKind, ReferenceState, StoreError, UpdateFactRequest,
    WikiId,
};

// ---------------------------------------------------------------------------
// Fixtures (the ER-01 targets' shapes)
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn did(s: &str) -> DocumentId {
    DocumentId(s.to_string())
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

fn reference_node(doc: &DocumentId, name: &str, target: (DocumentId, NodeId)) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: nid(name),
        kind: NodeKind::Reference,
        value: None,
        fact_key: None,
        target: Some(target),
    }
}

fn edge(kind: EdgeKind, source: (DocumentId, NodeId), target: (DocumentId, NodeId)) -> Edge {
    Edge {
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
                EdgeKind::DocHead,
                (doc.clone(), nid("ROOT")),
                (doc.clone(), nodes[0].node_id.clone()),
            ),
            edge(
                EdgeKind::DocEnd,
                (doc.clone(), nodes[0].node_id.clone()),
                (doc.clone(), nid("END")),
            ),
        ],
    }
}

/// A wiki + a home document carrying two content nodes.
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

/// A second document in the same wiki with one content node (`m1`).
fn seeded_second_doc(store: &RelateStore, wiki: &WikiId, title: &str) -> DocumentId {
    let doc = store
        .create_document(wiki, title, &[], None)
        .expect("create second document");
    store
        .update_document_meta(
            &doc.document_id,
            &graph_with_nodes(&doc.document_id, &["m1"]),
            &[],
            0,
            None,
            None,
        )
        .expect("seed second document nodes");
    doc.document_id
}

fn agent_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    }
}

fn authorship_json() -> Value {
    json!({"source": "Agent", "authority": "HumanSenior"})
}

fn parsed(resp: &gnosis::relate::WireResponse) -> Value {
    serde_json::from_str(&resp.body).unwrap_or_else(|e| panic!("body is JSON: {e}: {}", resp.body))
}

fn decimal(value: &Value) -> u64 {
    value
        .as_str()
        .expect("the token is a decimal string")
        .parse()
        .expect("the token is a decimal integer")
}

fn envelope(method: &str, args: Value) -> String {
    json!({
        "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
        "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
        "payload": {"method": method, "args": args},
    })
    .to_string()
}

fn create_envelope(
    wiki: &WikiId,
    document: &DocumentId,
    node_id: Option<&str>,
    key: &str,
    value: &str,
    citations: &[(&DocumentId, &str)],
) -> String {
    let mut args = json!({
        "caller": "shell-1",
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "documentId": document.0,
        "factKey": key,
        "value": value,
        "citations": citations
            .iter()
            .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
            .collect::<Vec<_>>(),
    });
    if let Some(node) = node_id {
        args["nodeId"] = json!(node);
    }
    envelope("createFact", args)
}

fn update_envelope(
    wiki: &WikiId,
    value: &str,
    citations: &[(&DocumentId, &str)],
    precondition: Option<u64>,
) -> String {
    let mut args = json!({
        "caller": "shell-1",
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "value": value,
        "citations": citations
            .iter()
            .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
            .collect::<Vec<_>>(),
    });
    if let Some(p) = precondition {
        args["precondition"] = json!(p.to_string());
    }
    envelope("updateFact", args)
}

fn delete_envelope(wiki: &WikiId, precondition: Option<u64>) -> String {
    let mut args = json!({"caller": "shell-1", "wikiId": wiki.0});
    if let Some(p) = precondition {
        args["precondition"] = json!(p.to_string());
    }
    envelope("deleteFact", args)
}

fn update_path(key: &str) -> String {
    format!("/graph/facts/{key}/update")
}

fn delete_path(key: &str) -> String {
    format!("/graph/facts/{key}/delete")
}

fn store_error(e: SpikeError) -> StoreError {
    match e {
        SpikeError::Store(s) => s,
        other => panic!("not a StoreError: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// W2 — the home node (C1)
// ---------------------------------------------------------------------------

/// A **content-chunk home** round-trips through the create and both reads, and
/// the derived default is unchanged when `node_id` is absent.
#[test]
fn create_with_a_content_chunk_home_round_trips_through_both_reads() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");

    let fact = store
        .create_fact(
            &wiki,
            &home,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact with a home node");
    assert_eq!(fact.node_id, nid("n1"), "the presented home is stored");
    assert_eq!(fact.document_id, home);

    // Both in-process reads serve the presented home.
    let exact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(exact.node_id, nid("n1"));
    let list = store
        .list_facts(&wiki, &ListFactsFilter::default())
        .expect("the list");
    assert_eq!(list.total, 1);
    assert_eq!(list.items[0].node_id, nid("n1"));

    // The derived default is byte-for-byte the pre-W2 shape.
    let derived = store
        .create_fact(
            &wiki,
            &home,
            None,
            "default-home",
            "v",
            &[(home.clone(), nid("n2"))],
            &agent_authorship(),
        )
        .expect("createFact without a home node");
    assert_eq!(derived.node_id, nid("fact-default-home"));

    // The change-aware create names the presented home on its row.
    let (changed, token) = store
        .create_fact_changed(
            &wiki,
            &home,
            Some(&nid("n2")),
            "chunk-home",
            "v",
            &[(home.clone(), nid("n2"))],
            &agent_authorship(),
        )
        .expect("createFact_changed with a home node");
    assert_eq!(changed.node_id, nid("n2"));
    assert_eq!(
        token,
        store.change_cursor().unwrap(),
        "token == feed cursor"
    );
    let row = store
        .changes_since(token - 1)
        .expect("the row")
        .into_iter()
        .find(|r| r.seq == token)
        .expect("the create_fact row");
    assert_eq!(row.kind, "create_fact");
    assert_eq!(row.node_ids, vec!["n2".to_string()]);
}

/// A home node that does not resolve **inside** the home document is the
/// citation-miss validation class: an unknown node, and a node that exists in a
/// *different* document, are both refused and nothing is written.
#[test]
fn a_home_node_outside_the_document_is_validation_error() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let other = seeded_second_doc(&store, &wiki, "other");
    let before = store.change_cursor().unwrap();

    for (what, node) in [
        ("unknown node", nid("no-such-node")),
        ("other document", nid("m1")),
    ] {
        let err = store
            .create_fact_changed(
                &wiki,
                &home,
                Some(&node),
                "k",
                "v",
                &[(home.clone(), nid("n1"))],
                &agent_authorship(),
            )
            .expect_err("the home node does not resolve in the home document");
        assert!(
            matches!(
                store_error(err),
                StoreError::ValidationError(ref m) if m.contains("does not resolve")
            ),
            "{what}: the citation-miss validation class"
        );
    }

    assert!(
        matches!(
            store.get_fact(&wiki, "k"),
            Err(SpikeError::Store(StoreError::DocumentNotFound))
        ),
        "no refused create left a fact"
    );
    assert_eq!(
        store.change_cursor().unwrap(),
        before,
        "no refused create moved the cursor"
    );
    // The other document's node is genuinely live; only its *document* is wrong.
    assert!(
        store.get_document(&other).expect("get other").is_some(),
        "the other document (and its node m1) is untouched"
    );
}

/// The W1 route's args gain `nodeId`: the applied create projects the presented
/// home, the change row names it, and an unresolvable home is 400
/// `validation_error` without a token.
#[test]
fn wire_create_with_node_id_projects_the_home_and_names_it_on_the_row() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");

    let body = create_envelope(&wiki, &home, Some("n2"), "license", "MIT", &[(&home, "n2")]);
    let resp = wire_handle(&store, "POST", "/graph/facts", &body);
    assert_eq!(resp.status, 200, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["resultVersion"], 2);
    assert_eq!(env["payload"]["result"]["node_id"], "n2");
    let token = decimal(&env["payload"]["commitToken"]);
    assert_eq!(token, store.change_cursor().unwrap());
    let row = store
        .changes_since(token - 1)
        .expect("the row")
        .into_iter()
        .find(|r| r.seq == token)
        .expect("the create_fact row");
    assert_eq!(row.node_ids, vec!["n2".to_string()]);

    // An unknown home node is refused, un-tokened.
    let body = create_envelope(&wiki, &home, Some("nope"), "k2", "v", &[(&home, "n1")]);
    let resp = wire_handle(&store, "POST", "/graph/facts", &body);
    assert_eq!(resp.status, 400, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["error"]["code"], "validation_error");
    assert!(env["payload"].get("commitToken").is_none());
}

// ---------------------------------------------------------------------------
// W3 — update (C2/C4/C5)
// ---------------------------------------------------------------------------

/// The register's rules: the value and the **citations array** are replaced
/// verbatim, the key is never rewritten, `updated_at` is non-decreasing, and the
/// `update_fact` row shares the transaction (token == row seq == cursor).
#[test]
fn update_replaces_value_and_citations_and_keeps_the_key() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let created = store
        .create_fact(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");
    let before_seq = store.change_cursor().unwrap();

    let (updated, token) = store
        .update_fact_changed(
            &wiki,
            "license",
            &UpdateFactRequest {
                value: "Apache-2.0".into(),
                citations: vec![(home.clone(), nid("n2"))],
                node_id: None,
            },
            &agent_authorship(),
            None,
        )
        .expect("updateFact");
    assert_eq!(
        updated.fact_key, "license",
        "the key is the path, never rewritten"
    );
    assert_eq!(updated.value, "Apache-2.0", "the value is applied verbatim");
    assert_eq!(
        updated.citations,
        vec![(home.clone(), nid("n2"))],
        "citations REPLACE the array (a re-point is an overwrite)"
    );
    assert!(
        updated.updated_at >= created.updated_at,
        "updated_at is non-decreasing: {} < {}",
        updated.updated_at,
        created.updated_at
    );
    assert_eq!(token, before_seq + 1, "one change row, one step");
    assert_eq!(
        token,
        store.change_cursor().unwrap(),
        "token == feed cursor"
    );

    let row = store
        .changes_since(token - 1)
        .expect("the row")
        .into_iter()
        .find(|r| r.seq == token)
        .expect("the update_fact row");
    assert_eq!(row.kind, "update_fact");
    assert_eq!(row.wiki_id.as_deref(), Some(wiki.0.as_str()));
    assert!(row.edge_ids.is_empty());

    // The replaced citation no longer selects; the new one does.
    let old = store
        .list_facts(
            &wiki,
            &ListFactsFilter {
                cited_document_id: Some(home.clone()),
                cited_node_id: Some(nid("n1")),
                ..Default::default()
            },
        )
        .expect("the old reverse filter");
    assert_eq!(old.total, 0, "the old citation was replaced, not appended");
    let fresh = store
        .list_facts(
            &wiki,
            &ListFactsFilter {
                cited_document_id: Some(home.clone()),
                cited_node_id: Some(nid("n2")),
                ..Default::default()
            },
        )
        .expect("the new reverse filter");
    assert_eq!(fresh.total, 1, "the new citation selects");
}

/// The register's refusals are `validation_error`s that write nothing: an empty
/// citation list, an unresolved citation, and a blank value.
#[test]
fn update_refusals_are_validation_errors_and_write_nothing() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");
    let before = store.change_cursor().unwrap();

    let cases = [
        (
            "empty citations",
            UpdateFactRequest {
                value: "v".into(),
                citations: vec![],
                node_id: None,
            },
        ),
        (
            "unresolved citation",
            UpdateFactRequest {
                value: "v".into(),
                citations: vec![(home.clone(), nid("no-such-node"))],
                node_id: None,
            },
        ),
        (
            "blank value",
            UpdateFactRequest {
                value: "  ".into(),
                citations: vec![(home.clone(), nid("n1"))],
                node_id: None,
            },
        ),
    ];
    for (what, request) in cases {
        let err = store
            .update_fact_changed(&wiki, "license", &request, &agent_authorship(), None)
            .expect_err("the register refuses the write");
        assert!(
            matches!(store_error(err), StoreError::ValidationError(_)),
            "{what}"
        );
    }
    let fact = store
        .get_fact(&wiki, "license")
        .expect("the untouched fact");
    assert_eq!(fact.value, "MIT");
    assert_eq!(store.change_cursor().unwrap(), before, "no row was written");
}

/// **C4** — the stored `last_seq` is the token: a matching precondition applies,
/// a stale one is 409 `conflict` and writes nothing (no SET, no row, no cursor
/// move).
#[test]
fn a_stale_precondition_is_conflict_and_writes_nothing() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let (_, create_token) = store
        .create_fact_changed(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");

    let request = UpdateFactRequest {
        value: "Apache-2.0".into(),
        citations: vec![(home.clone(), nid("n1"))],
        node_id: None,
    };
    let (_, update_token) = store
        .update_fact_changed(
            &wiki,
            "license",
            &request,
            &agent_authorship(),
            Some(create_token),
        )
        .expect("the fresh precondition applies");
    assert_eq!(update_token, create_token + 1);

    let stale = UpdateFactRequest {
        value: "GPL-3.0".into(),
        citations: vec![(home.clone(), nid("n2"))],
        node_id: None,
    };
    let err = store
        .update_fact_changed(
            &wiki,
            "license",
            &stale,
            &agent_authorship(),
            Some(create_token),
        )
        .expect_err("the stale precondition refuses the write");
    assert!(matches!(store_error(err), StoreError::ConflictError));

    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.value, "Apache-2.0", "the stale write wrote nothing");
    assert_eq!(fact.citations, vec![(home.clone(), nid("n1"))]);
    assert_eq!(store.change_cursor().unwrap(), update_token, "no row moved");
    assert!(
        store.changes_since(update_token).unwrap().is_empty(),
        "the conflict wrote no change row"
    );
}

/// The transaction evidence: a forced commit failure leaves the fact unchanged
/// and writes no `update_fact` row.
#[test]
fn a_forced_update_commit_failure_leaves_the_fact_unchanged_and_no_row() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");
    let before = store.change_epoch();

    store.fail_next_commit_for_test();
    let err = store
        .update_fact_changed(
            &wiki,
            "license",
            &UpdateFactRequest {
                value: "Apache-2.0".into(),
                citations: vec![(home.clone(), nid("n2"))],
                node_id: None,
            },
            &agent_authorship(),
            None,
        )
        .expect_err("the injected commit failure refuses the write");
    assert!(matches!(err, SpikeError::Relate(relate::Error::Storage(_))));

    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.value, "MIT", "the rolled-back SET left the fact");
    assert_eq!(fact.citations, vec![(home.clone(), nid("n1"))]);
    assert!(
        store.changes_since(0).unwrap().is_empty(),
        "the rolled-back transaction left no row"
    );
    assert_eq!(store.change_epoch(), before, "the head did not move");
}

/// The wire update: the E1 FactView, `resultVersion: 2`, the decimal token, the
/// `update_fact` frame whose cursor equals it, and the 409 on a stale token.
#[test]
fn wire_update_returns_the_e1_view_and_the_frame_cursor_matches_the_token() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let created = wire_handle(
        &store,
        "POST",
        "/graph/facts",
        &create_envelope(&wiki, &home, None, "license", "MIT", &[(&home, "n1")]),
    );
    assert_eq!(created.status, 200, "{}", created.body);
    let create_token = decimal(&parsed(&created)["payload"]["commitToken"]);

    let body = update_envelope(&wiki, "Apache-2.0", &[(&home, "n2")], Some(create_token));
    let resp = wire_handle(&store, "POST", &update_path("license"), &body);
    assert_eq!(resp.status, 200, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["method"], "updateFact");
    assert_eq!(env["payload"]["resultVersion"], 2);
    let token = decimal(&env["payload"]["commitToken"]);
    assert_eq!(
        token,
        store.change_cursor().unwrap(),
        "token == feed cursor"
    );
    let result = &env["payload"]["result"];
    assert_eq!(result["fact_key"], "license");
    assert_eq!(result["value"], "Apache-2.0");
    assert_eq!(result["node_id"], "fact-license");
    assert_eq!(result["citations"][0]["node_id"], "n2");
    assert_eq!(result["authorship"], authorship_json());

    let rows = store.changes_since(token - 1).expect("the row");
    assert_eq!(rows.len(), 1);
    let frame = gnosis::relate::change_frame(&rows[0]);
    assert!(
        frame.contains(&format!("\"cursor\":\"{token}\"")),
        "the frame cursor equals the token: {frame}"
    );
    assert!(frame.contains("\"kind\":\"update_fact\""), "{frame}");

    // A stale precondition is 409 `conflict` without a token.
    let stale = update_envelope(&wiki, "GPL-3.0", &[(&home, "n1")], Some(create_token));
    let resp = wire_handle(&store, "POST", &update_path("license"), &stale);
    assert_eq!(resp.status, 409, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["error"]["code"], "conflict");
    assert!(env["payload"].get("commitToken").is_none());

    // An unknown fact is the E1 `fact_not_found`; a non-decimal token is 400.
    let missing = update_envelope(&wiki, "v", &[(&home, "n1")], None);
    let resp = wire_handle(&store, "POST", &update_path("nope"), &missing);
    assert_eq!(resp.status, 404, "{}", resp.body);
    assert_eq!(parsed(&resp)["payload"]["error"]["code"], "fact_not_found");

    let mut malformed = json!({
        "caller": "shell-1",
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "value": "v",
        "citations": [{"documentId": home.0, "nodeId": "n1"}],
        "precondition": "not-a-number",
    });
    malformed["wikiId"] = json!(wiki.0);
    let resp = wire_handle(
        &store,
        "POST",
        &update_path("license"),
        &envelope("updateFact", malformed),
    );
    assert_eq!(resp.status, 400, "{}", resp.body);
    assert_eq!(
        parsed(&resp)["payload"]["error"]["code"],
        "validation_error"
    );
}

// ---------------------------------------------------------------------------
// W4 — delete (C3/C5/C6) and the home gate (option A)
// ---------------------------------------------------------------------------

/// The in-process delete: the retired fact comes back, the row is the new
/// `delete_fact` kind naming the home node, and the token is that row's cursor.
#[test]
fn delete_retires_the_fact_and_writes_the_delete_fact_row() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let (created, create_token) = store
        .create_fact_changed(
            &wiki,
            &home,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");
    assert_eq!(create_token, store.change_cursor().unwrap());

    let (retired, token) = store
        .delete_fact(&wiki, "license", Some(create_token))
        .expect("deleteFact");
    assert_eq!(retired, created, "the response is the retired projection");
    assert_eq!(token, create_token + 1);
    assert_eq!(
        token,
        store.change_cursor().unwrap(),
        "token == feed cursor"
    );

    let row = store
        .changes_since(token - 1)
        .expect("the row")
        .into_iter()
        .find(|r| r.seq == token)
        .expect("the delete_fact row");
    assert_eq!(row.kind, "delete_fact", "the closed set's 21st kind");
    assert_eq!(row.wiki_id.as_deref(), Some(wiki.0.as_str()));
    assert_eq!(row.node_ids, vec!["n1".to_string()], "the retired home");
    assert!(row.edge_ids.is_empty());
    assert!(
        store.changes_since(token).unwrap().is_empty(),
        "the token is the row's own cursor"
    );

    assert!(
        matches!(
            store.get_fact(&wiki, "license"),
            Err(SpikeError::Store(StoreError::DocumentNotFound))
        ),
        "the fact is retired"
    );
    assert_eq!(
        store
            .list_facts(&wiki, &ListFactsFilter::default())
            .expect("the list")
            .total,
        0,
        "the retired fact leaves the list"
    );
}

/// **C4** on the delete: a stale precondition is 409 and the fact survives; a
/// forced commit failure leaves both the fact and the row count untouched.
#[test]
fn a_delete_precondition_mismatch_and_a_forced_failure_leave_the_fact() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let (_, create_token) = store
        .create_fact_changed(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");

    let err = store
        .delete_fact(&wiki, "license", Some(create_token + 7))
        .expect_err("the stale precondition refuses the delete");
    assert!(matches!(store_error(err), StoreError::ConflictError));
    store.get_fact(&wiki, "license").expect("the fact survived");
    assert_eq!(store.change_cursor().unwrap(), create_token, "no row moved");

    let before = store.change_epoch();
    store.fail_next_commit_for_test();
    let err = store
        .delete_fact(&wiki, "license", None)
        .expect_err("the injected commit failure refuses the delete");
    assert!(matches!(err, SpikeError::Relate(relate::Error::Storage(_))));
    store
        .get_fact(&wiki, "license")
        .expect("the rolled-backed delete kept the fact");
    assert_eq!(store.change_cursor().unwrap(), create_token, "no row");
    assert_eq!(store.change_epoch(), before, "the head did not move");
}

/// The wire delete: the **retired FactView** as `result`, `resultVersion: 2`, the
/// decimal token, the `delete_fact` frame; then the fact is gone (`fact_not_found`
/// on the E1 read) and a second delete is 404.
#[test]
fn wire_delete_returns_the_retired_view_and_result_version_2() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let created = wire_handle(
        &store,
        "POST",
        "/graph/facts",
        &create_envelope(&wiki, &home, Some("n1"), "license", "MIT", &[(&home, "n1")]),
    );
    assert_eq!(created.status, 200, "{}", created.body);
    let create_token = decimal(&parsed(&created)["payload"]["commitToken"]);

    let resp = wire_handle(
        &store,
        "POST",
        &delete_path("license"),
        &delete_envelope(&wiki, Some(create_token)),
    );
    assert_eq!(resp.status, 200, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["method"], "deleteFact");
    assert_eq!(env["payload"]["resultVersion"], 2);
    let token = decimal(&env["payload"]["commitToken"]);
    assert_eq!(token, create_token + 1);
    assert_eq!(token, store.change_cursor().unwrap());
    let result = &env["payload"]["result"];
    assert_eq!(result["fact_key"], "license", "the retired projection");
    assert_eq!(result["node_id"], "n1");
    assert_eq!(result["value"], "MIT");
    assert_eq!(result["citations"][0]["node_id"], "n1");
    assert_eq!(result["authorship"], authorship_json());

    let rows = store.changes_since(token - 1).expect("the row");
    assert_eq!(rows.len(), 1);
    let frame = gnosis::relate::change_frame(&rows[0]);
    assert!(
        frame.contains(&format!("\"cursor\":\"{token}\"")),
        "{frame}"
    );
    assert!(frame.contains("\"kind\":\"delete_fact\""), "{frame}");
    assert!(frame.contains("\"nodeIds\":[\"n1\"]"), "{frame}");

    // Gone from the served read; a second delete is the fact-not-found class.
    let read = wire_handle(
        &store,
        "GET",
        &format!("/wikis/{}/facts/license", wiki.0),
        "",
    );
    assert_eq!(read.status, 404, "{}", read.body);
    let resp = wire_handle(
        &store,
        "POST",
        &delete_path("license"),
        &delete_envelope(&wiki, None),
    );
    assert_eq!(resp.status, 404, "{}", resp.body);
    assert_eq!(parsed(&resp)["payload"]["error"]["code"], "fact_not_found");
}

/// **Decision 2 — mark broken.** A document's `reference` node points at the
/// fact's home; the report reads it `Resolved` while the fact lives, and
/// `Broken` after the delete (the edge is kept, never silently dropped).
#[test]
fn a_referenced_fact_is_deletable_and_the_report_marks_the_reference_broken() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    store
        .create_fact_changed(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");

    // The referencing document: a `reference` node with a Link edge to the fact
    // location (the §4.2.6 shape; no stored state, so the report derives it).
    let reader = store
        .create_document(&wiki, "reader", &[], None)
        .expect("create reader");
    let target = (home.clone(), nid("fact-license"));
    store
        .update_document_meta(
            &reader.document_id,
            &Graph {
                nodes: vec![
                    reference_node(&reader.document_id, "ref", target.clone()),
                    content_node(&reader.document_id, "body"),
                ],
                edges: vec![
                    edge(
                        EdgeKind::DocHead,
                        (reader.document_id.clone(), nid("ROOT")),
                        (reader.document_id.clone(), nid("ref")),
                    ),
                    edge(
                        EdgeKind::Link,
                        (reader.document_id.clone(), nid("ref")),
                        target.clone(),
                    ),
                    edge(
                        EdgeKind::DocEnd,
                        (reader.document_id.clone(), nid("body")),
                        (reader.document_id.clone(), nid("END")),
                    ),
                ],
            },
            &[],
            0,
            None,
            None,
        )
        .expect("seed the reference");

    let report = store.get_consistency_report(&wiki).expect("the report");
    let row = report
        .iter()
        .find(|r| r.document_id == reader.document_id && r.node_id == nid("ref"))
        .expect("the reference row");
    assert_eq!(row.kind, EdgeKind::Link);
    assert_eq!(row.target, target);
    assert_eq!(
        row.state,
        ReferenceState::Resolved,
        "a live fact location reads Resolved"
    );

    // Delete the fact: allowed (decision 2), and the reference flips to BROKEN.
    store
        .delete_fact(&wiki, "license", None)
        .expect("deleteFact");
    let report = store.get_consistency_report(&wiki).expect("the report");
    let row = report
        .iter()
        .find(|r| r.document_id == reader.document_id && r.node_id == nid("ref"))
        .expect("the reference row survives the delete");
    assert_eq!(
        row.state,
        ReferenceState::Broken,
        "the reference to the missing fact is BROKEN"
    );
    assert_eq!(
        row.target, target,
        "the edge still names the retired location"
    );
}

/// **Option A (C6).** A fact whose **home** is in the document blocks its
/// delete — even when every citation is elsewhere — and the fact delete is the
/// documented way to proceed.
#[test]
fn a_home_only_fact_blocks_the_document_delete_until_it_is_deleted() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let elsewhere = seeded_second_doc(&store, &wiki, "elsewhere");
    store
        .create_fact(
            &wiki,
            &home,
            None,
            "homed",
            "the home is in the deleted document",
            &[(elsewhere.clone(), nid("m1"))],
            &agent_authorship(),
        )
        .expect("createFact");

    let err = store
        .delete_document(&home)
        .expect_err("the home-only fact blocks the delete");
    assert!(
        matches!(store_error(err), StoreError::DocumentInUse),
        "P-SM-4 as amended: cites OR homes"
    );
    assert!(store.get_document(&home).expect("get").is_some());

    store.delete_fact(&wiki, "homed", None).expect("deleteFact");
    store
        .delete_document(&home)
        .expect("the fact delete lifted the refusal");
    assert!(store.get_document(&home).expect("get").is_none());
}

/// **P-SM-4 unchanged.** A fact that **cites** a node of the document still
/// blocks its delete, and the fact delete is again the mitigation.
#[test]
fn a_citing_fact_still_blocks_the_document_delete() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let cited = seeded_second_doc(&store, &wiki, "cited");
    store
        .create_fact(
            &wiki,
            &home,
            None,
            "citing",
            "cites the other document",
            &[(cited.clone(), nid("m1"))],
            &agent_authorship(),
        )
        .expect("createFact");

    let err = store
        .delete_document(&cited)
        .expect_err("the citing fact blocks the delete");
    assert!(matches!(store_error(err), StoreError::DocumentInUse));
    store
        .delete_fact(&wiki, "citing", None)
        .expect("deleteFact");
    store
        .delete_document(&cited)
        .expect("the fact delete lifted the refusal");
}

// ---------------------------------------------------------------------------
// A2-R2 (H3) — the rewrite gate: the same P-SM-4 predicate over updateDocument
// ---------------------------------------------------------------------------

/// **A2-R2 (H3, decision A).** A rewrite that would remove a committed fact's
/// **cited** node is refused `DocumentInUse` (409 `doc_in_use`); nothing changes.
/// Re-pointing the citation with the fact update route is the remedy, after which
/// the same rewrite succeeds.
#[test]
fn a_rewrite_that_would_remove_a_cited_node_is_refused_until_the_fact_is_repointed() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &home,
            None,
            "cite-n2",
            "cites n2",
            &[(home.clone(), nid("n2"))],
            &agent_authorship(),
        )
        .expect("createFact");

    let before = store.get_document(&home).unwrap().unwrap();
    let err = store
        .update_document_meta_changed(
            &home,
            &graph_with_nodes(&home, &["n1"]),
            &[],
            before.revision,
            None,
            None,
        )
        .expect_err("a rewrite dropping the cited node is refused");
    assert!(
        matches!(store_error(err), StoreError::DocumentInUse),
        "the rewrite gate is the P-SM-4 class: 409 doc_in_use"
    );
    assert!(
        store
            .changes_since(0)
            .expect("the change feed is readable")
            .is_empty(),
        "a refused rewrite writes no change row"
    );

    // Nothing was written: the revision, both nodes, and the fact are intact.
    let after = store.get_document(&home).unwrap().unwrap();
    assert_eq!(
        after.revision, before.revision,
        "a refusal bumps no revision"
    );
    assert!(
        after.graph.nodes.iter().any(|n| n.node_id == nid("n2")),
        "the cited node still exists"
    );
    let fact = store
        .get_fact(&wiki, "cite-n2")
        .expect("the fact is intact");
    assert_eq!(fact.citations, vec![(home.clone(), nid("n2"))]);

    // Re-point the citation with the fact update route; then the rewrite lands.
    let request = UpdateFactRequest {
        value: "cites n1".to_string(),
        citations: vec![(home.clone(), nid("n1"))],
        node_id: None,
    };
    store
        .update_fact_changed(&wiki, "cite-n2", &request, &agent_authorship(), None)
        .expect("the fact update re-points the citation");
    store
        .update_document_meta(
            &home,
            &graph_with_nodes(&home, &["n1"]),
            &[],
            before.revision,
            None,
            None,
        )
        .expect("the rewrite succeeds once no committed citation names n2");
    let fact = store.get_fact(&wiki, "cite-n2").expect("the fact survives");
    assert_eq!(fact.citations, vec![(home.clone(), nid("n1"))]);
}

/// **A2-R2 (H3, decision A).** A rewrite that would remove a committed fact's
/// **home** node is refused; the fact delete (the retired view) is the remedy
/// (the home cannot be re-pointed yet — A3 is future).
#[test]
fn a_rewrite_that_would_remove_the_home_node_is_refused_until_the_fact_is_deleted() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let elsewhere = seeded_second_doc(&store, &wiki, "elsewhere");
    store
        .create_fact(
            &wiki,
            &home,
            Some(&nid("n2")),
            "homed-n2",
            "homed at n2",
            &[(elsewhere.clone(), nid("m1"))],
            &agent_authorship(),
        )
        .expect("createFact with a presented home");

    let before = store.get_document(&home).unwrap().unwrap();
    let err = store
        .update_document_meta(
            &home,
            &graph_with_nodes(&home, &["n1"]),
            &[],
            before.revision,
            None,
            None,
        )
        .expect_err("a rewrite dropping the home node is refused");
    assert!(matches!(store_error(err), StoreError::DocumentInUse));
    let fact = store
        .get_fact(&wiki, "homed-n2")
        .expect("the fact is intact");
    assert_eq!(fact.document_id, home);
    assert_eq!(fact.node_id, nid("n2"));

    store
        .delete_fact(&wiki, "homed-n2", None)
        .expect("the fact delete retires it");
    store
        .update_document_meta(
            &home,
            &graph_with_nodes(&home, &["n1"]),
            &[],
            before.revision,
            None,
            None,
        )
        .expect("the fact delete lifted the rewrite refusal");
}

/// **A2-R2 (H3, decision A).** A rewrite that keeps every cited/home node is
/// allowed — the gate is about removed identities, not about rewriting at all.
#[test]
fn a_rewrite_that_keeps_the_cited_and_home_nodes_is_allowed() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &home,
            Some(&nid("n2")),
            "kept",
            "cited and homed at n2",
            &[(home.clone(), nid("n2"))],
            &agent_authorship(),
        )
        .expect("createFact");

    let before = store.get_document(&home).unwrap().unwrap();
    let after = store
        .update_document_meta(
            &home,
            &graph_with_nodes(&home, &["n1", "n2"]),
            &[],
            before.revision,
            None,
            None,
        )
        .expect("keeping the cited/home node is allowed");
    assert_eq!(after.revision, before.revision + 1);
    let fact = store.get_fact(&wiki, "kept").expect("the fact is intact");
    assert_eq!(fact.citations, vec![(home.clone(), nid("n2"))]);
}

/// **A2-R2 (H3)** — the gate mirrors `delete_document`'s scope: **every** committed
/// fact, cross-wiki citations included. A fact in wiki `w2` citing a node of
/// `w1`'s document still blocks that document's rewrite.
#[test]
fn a_rewrite_refuses_a_cross_wiki_fact_citation() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (w1, doc1) = seeded_wiki(&store, "w1");
    let w2 = store.create_wiki("w2").expect("second wiki").wiki_id;
    let home2 = store
        .create_document(&w2, "home", &[], None)
        .expect("second home")
        .document_id;
    let current = store.get_document(&home2).unwrap().unwrap();
    store
        .update_document_meta(
            &home2,
            &graph_with_nodes(&home2, &["m1"]),
            &[],
            current.revision,
            None,
            None,
        )
        .expect("second home graph");
    store
        .create_fact(
            &w2,
            &home2,
            None,
            "cross",
            "cites w1 across the wiki",
            &[(doc1.clone(), nid("n2"))],
            &agent_authorship(),
        )
        .expect("cross-wiki citation create");

    let before = store.get_document(&doc1).unwrap().unwrap();
    let err = store
        .update_document_meta(
            &doc1,
            &graph_with_nodes(&doc1, &["n1"]),
            &[],
            before.revision,
            None,
            None,
        )
        .expect_err("the cross-wiki citation blocks the rewrite");
    assert!(matches!(store_error(err), StoreError::DocumentInUse));
    let _ = w1;
}

/// **A2-R2 (H3)** — the wire refusal is the §11 `doc_in_use` code on `409` (no new
/// route or code), and the fact/document remain intact.
#[test]
fn wire_rewrite_that_would_remove_a_cited_node_is_409_doc_in_use() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    store
        .create_fact(
            &wiki,
            &home,
            None,
            "wire-gate",
            "cites n2",
            &[(home.clone(), nid("n2"))],
            &agent_authorship(),
        )
        .expect("createFact");
    let current = store.get_document(&home).unwrap().unwrap();
    let body = encode_crud_request(
        CrudMethod::UpdateDocument,
        CrudRequestArgs::UpdateDocument {
            caller: "shell-1".into(),
            document_id: home.clone(),
            body: UpdateDocumentRequest {
                base_revision: current.revision,
                graph: graph_with_nodes(&home, &["n1"]),
                title: None,
                tags: None,
            },
        },
    )
    .to_json()
    .expect("encode updateDocument");
    let resp = wire_handle(&store, "POST", "/documents/:id/update", &body);
    assert_eq!(resp.status, 409, "{}", resp.body);
    assert_eq!(
        parsed(&resp)["payload"]["error"]["code"],
        "doc_in_use",
        "the rewrite gate reuses the §11 code"
    );
    assert!(
        store.get_document(&home).unwrap().is_some(),
        "the document remains"
    );
    assert!(
        store.get_fact(&wiki, "wire-gate").is_ok(),
        "the fact remains"
    );
}

// ---------------------------------------------------------------------------
// The live transport (the bin's own routes)
// ---------------------------------------------------------------------------

const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child
        .stdout
        .take()
        .expect("the child's stdout must be piped");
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

struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn spawn_server() -> (ServerGuard, String, String) {
    let port = free_port();
    #[allow(clippy::zombie_processes)]
    let mut child = Command::new(SERVER_BIN)
        .arg("--port")
        .arg(port.to_string())
        .env_remove("GNOSIS_SERVER_STORE_PATH")
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let base = format!("http://127.0.0.1:{port}");
    let token = read_hand_over_line(&mut child);
    let client = reqwest::Client::new();
    for _ in 0..100 {
        if let Ok(resp) = client
            .get(format!("{base}/engine/status"))
            .timeout(Duration::from_millis(200))
            .send()
            .await
        {
            if resp.status().is_success() {
                return (ServerGuard(child), base, token);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("gnosis-server did not become ready on {base}");
}

fn bearer(token: &str) -> reqwest::header::HeaderMap {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .expect("a valid bearer header"),
    );
    headers
}

async fn post_json(
    client: &reqwest::Client,
    base: &str,
    path: &str,
    body: String,
    token: Option<&str>,
) -> (u16, String) {
    let mut req = client.post(format!("{base}{path}")).body(body);
    if let Some(token) = token {
        req = req.headers(bearer(token));
    }
    let resp = req
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    (status, text)
}

async fn get_json(
    client: &reqwest::Client,
    base: &str,
    path: &str,
    token: Option<&str>,
) -> (u16, String) {
    let mut req = client.get(format!("{base}{path}"));
    if let Some(token) = token {
        req = req.headers(bearer(token));
    }
    let resp = req
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .unwrap_or_else(|e| panic!("GET {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    (status, text)
}

/// Seed a wiki + document + nodes over the **live** CRUD routes.
async fn live_seed(
    client: &reqwest::Client,
    base: &str,
    token: &str,
    name: &str,
) -> (WikiId, DocumentId) {
    let (status, body) = post_json(
        client,
        base,
        "/wikis",
        encode_crud_request(
            CrudMethod::CreateWiki,
            CrudRequestArgs::CreateWiki {
                caller: "shell-1".into(),
                name: name.into(),
            },
        )
        .to_json()
        .expect("encode createWiki"),
        Some(token),
    )
    .await;
    assert_eq!(status, 200, "createWiki: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    let wiki_id = env["payload"]["result"]["wiki_id"]
        .as_str()
        .expect("wiki id")
        .to_string();

    let (status, body) = post_json(
        client,
        base,
        "/documents",
        encode_crud_request(
            CrudMethod::CreateDocument,
            CrudRequestArgs::CreateDocument {
                caller: "shell-1".into(),
                wiki_id: WikiId(wiki_id.clone()),
                body: CreateDocumentRequest {
                    title: "home".into(),
                    tags: None,
                    author: None,
                },
            },
        )
        .to_json()
        .expect("encode createDocument"),
        Some(token),
    )
    .await;
    assert_eq!(status, 200, "createDocument: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    let document_id = env["payload"]["result"]["document_id"]
        .as_str()
        .expect("document id")
        .to_string();

    let (status, body) = post_json(
        client,
        base,
        &format!("/documents/{document_id}/update"),
        encode_crud_request(
            CrudMethod::UpdateDocument,
            CrudRequestArgs::UpdateDocument {
                caller: "shell-1".into(),
                document_id: did(&document_id),
                body: UpdateDocumentRequest {
                    base_revision: 0,
                    graph: graph_with_nodes(&did(&document_id), &["n1", "n2"]),
                    title: None,
                    tags: None,
                },
            },
        )
        .to_json()
        .expect("encode updateDocument"),
        Some(token),
    )
    .await;
    assert_eq!(status, 200, "updateDocument: {body}");

    (WikiId(wiki_id.clone()), did(&document_id))
}

/// Both lifecycle routes are behind the per-request transport layer.
#[tokio::test]
async fn token_less_update_and_delete_are_401() {
    let (_guard, base, _token) = spawn_server().await;
    let client = reqwest::Client::new();
    for path in [update_path("k"), delete_path("k")] {
        let (status, body) = post_json(&client, &base, &path, "{}".into(), None).await;
        assert_eq!(status, 401, "ER-02: POST {path} is authenticated");
        assert!(body.contains("unauthenticated"), "{path}: {body:?}");
    }
}

/// **The end-to-end live scenario.** Create (with a content-chunk home) →
/// update under its token → read → delete under the update's token → the read's
/// `fact_not_found` → the `update_fact`/`delete_fact` feed frames whose cursors
/// equal the two tokens.
#[tokio::test]
async fn live_lifecycle_create_update_delete_round_trips() {
    let (_guard, base, token) = spawn_server().await;
    let client = reqwest::Client::new();
    let (wiki, home) = live_seed(&client, &base, &token, "w1").await;

    let request = create_envelope(&wiki, &home, Some("n2"), "license", "MIT", &[(&home, "n2")]);
    let (status, body) = post_json(&client, &base, "/graph/facts", request, Some(&token)).await;
    assert_eq!(status, 200, "createFact: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    assert_eq!(env["payload"]["result"]["node_id"], "n2");
    let create_token = decimal(&env["payload"]["commitToken"]);

    // Update under the create's token: the value and the citations replace.
    let (status, body) = post_json(
        &client,
        &base,
        &update_path("license"),
        update_envelope(&wiki, "Apache-2.0", &[(&home, "n1")], Some(create_token)),
        Some(&token),
    )
    .await;
    assert_eq!(status, 200, "updateFact: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    assert_eq!(env["payload"]["result"]["value"], "Apache-2.0");
    assert_eq!(env["payload"]["result"]["citations"][0]["node_id"], "n1");
    assert_eq!(
        env["payload"]["result"]["node_id"], "n2",
        "the home is unmoved"
    );
    let update_token = decimal(&env["payload"]["commitToken"]);
    assert!(update_token > create_token);

    // The read serves the updated fact.
    let (status, item) = get_json(
        &client,
        &base,
        &format!("/wikis/{}/facts/license", wiki.0),
        Some(&token),
    )
    .await;
    assert_eq!(status, 200, "get fact: {item}");
    let item: Value = serde_json::from_str(&item).expect("item");
    assert_eq!(item["value"], "Apache-2.0");
    assert_eq!(item["node_id"], "n2");

    // Delete under the update's token: the retired view comes back.
    let (status, body) = post_json(
        &client,
        &base,
        &delete_path("license"),
        delete_envelope(&wiki, Some(update_token)),
        Some(&token),
    )
    .await;
    assert_eq!(status, 200, "deleteFact: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    assert_eq!(env["payload"]["resultVersion"], 2);
    assert_eq!(env["payload"]["result"]["fact_key"], "license");
    assert_eq!(env["payload"]["result"]["value"], "Apache-2.0");
    let delete_token = decimal(&env["payload"]["commitToken"]);
    assert!(delete_token > update_token);

    let (status, body) = get_json(
        &client,
        &base,
        &format!("/wikis/{}/facts/license", wiki.0),
        Some(&token),
    )
    .await;
    assert_eq!(status, 404, "the retired fact is gone: {body}");
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["code"],
        "fact_not_found"
    );

    // The feed frames both rows, each with its own token as the cursor.
    let resp = client
        .get(format!("{base}/changes?since={}", create_token))
        .headers(bearer(&token))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("GET /changes");
    assert_eq!(resp.status().as_u16(), 200);
    let mut stream = resp.bytes_stream();
    let mut feed = String::new();
    for _ in 0..60 {
        if feed.contains(&format!("\"cursor\":\"{delete_token}\"")) {
            break;
        }
        match tokio::time::timeout(Duration::from_millis(250), stream.next()).await {
            Ok(Some(Ok(chunk))) => feed.push_str(&String::from_utf8_lossy(&chunk)),
            Ok(Some(Err(e))) => panic!("the feed stream failed: {e}"),
            Ok(None) => break,
            Err(_) => break,
        }
    }
    assert!(
        feed.contains(&format!("\"cursor\":\"{update_token}\"")),
        "the update_fact frame carries its token: {feed:?}"
    );
    assert!(
        feed.contains(&format!("\"cursor\":\"{delete_token}\"")),
        "the delete_fact frame carries its token: {feed:?}"
    );
    assert!(feed.contains("\"kind\":\"update_fact\""), "{feed:?}");
    assert!(feed.contains("\"kind\":\"delete_fact\""), "{feed:?}");
}
