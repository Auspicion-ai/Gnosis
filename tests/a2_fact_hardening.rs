//! **A2 batch 2 — `FACT-WRITE` hardening (B2, 2026-12-18).**
//!
//! Authority: `docs/specs/ontology-facts-adversarial-report.md` **M3, M4, L1,
//! L9** and §2; `docs/specs/er-02-fact-lifecycle-review.md` (the home/update/
//! delete rules, **A3**); `docs/specs/er-01-fact-write-review.md`; the wire
//! contract §14.8/§14.9.
//!
//! Covered here:
//!
//! * **M3** — a fact's home document must belong to the fact's wiki on create
//!   (and a re-home is necessarily inside that document, hence that wiki).
//! * **A3** — the update's optional `nodeId` re-points the fact's home inside its
//!   existing home document, in the same transaction as the value/citations
//!   replacement and the change row.
//! * **L9** — citations are deduped **before** one batched existence query.
//! * **M4** — the mutation response is built from pre-resolved/just-committed
//!   data; an absent citation-wiki projection input degrades to `wiki_id:null`
//!   and the token still accompanies the committed write.
//! * **L1** — a presented `precondition:"0"` is `400 validation_error`
//!   ("precondition must be a positive commit token"), never the lib-only
//!   sentinel match.

use std::sync::Barrier;
use std::time::Instant;

use serde_json::{json, Value};

use gnosis::ontology::{OntologyEntity, OntologyValueType};
use gnosis::relate::{wire_handle, RelateStore, SpikeError};
use gnosis::{
    Authority, Authorship, AuthorshipSource, CandidateFact, DocumentId, Edge, EdgeKind, Graph,
    ListFactsFilter, Node, NodeId, NodeKind, StoreError, UpdateFactRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Fixtures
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
    node_id: Option<&str>,
    precondition: Option<&str>,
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
    if let Some(node) = node_id {
        args["nodeId"] = json!(node);
    }
    if let Some(p) = precondition {
        args["precondition"] = json!(p);
    }
    envelope("updateFact", args)
}

fn delete_envelope(wiki: &WikiId, precondition: Option<&str>) -> String {
    let mut args = json!({"caller": "shell-1", "wikiId": wiki.0});
    if let Some(p) = precondition {
        args["precondition"] = json!(p);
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

fn request(value: &str, citations: &[(&DocumentId, &str)]) -> UpdateFactRequest {
    UpdateFactRequest {
        value: value.to_string(),
        citations: citations
            .iter()
            .map(|(d, n)| ((*d).clone(), nid(n)))
            .collect(),
        node_id: None,
    }
}

// ---------------------------------------------------------------------------
// M3 — the home document must belong to the fact's wiki
// ---------------------------------------------------------------------------

#[test]
fn cross_wiki_home_is_refused_on_create() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki_a, home_a) = seeded_wiki(&store, "wiki-a");
    let wiki_b = store.create_wiki("wiki-b").expect("wiki b").wiki_id;
    let home_b = seeded_second_doc(&store, &wiki_b, "home-b");
    let before = store.change_cursor().unwrap();

    for changed in [false, true] {
        let err = if changed {
            store
                .create_fact_changed(
                    &wiki_a,
                    &home_b,
                    None,
                    "license",
                    "MIT",
                    &[(home_a.clone(), nid("n1"))],
                    &agent_authorship(),
                )
                .expect_err("a cross-wiki home is refused")
        } else {
            store
                .create_fact(
                    &wiki_a,
                    &home_b,
                    None,
                    "license",
                    "MIT",
                    &[(home_a.clone(), nid("n1"))],
                    &agent_authorship(),
                )
                .expect_err("a cross-wiki home is refused")
        };
        assert!(
            matches!(
                store_error(err),
                StoreError::ValidationError(ref m) if m.contains("does not belong to the fact's wiki")
            ),
            "the home-wiki refusal (changed = {changed})"
        );
    }

    // The wire carries the same 400 `validation_error`, with no token.
    let body = create_envelope(&wiki_a, &home_b, None, "license", "MIT", &[(&home_a, "n1")]);
    let resp = wire_handle(&store, "POST", "/graph/facts", &body);
    assert_eq!(resp.status, 400, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["error"]["code"], "validation_error");
    assert!(env["payload"].get("commitToken").is_none());

    assert!(
        matches!(
            store.get_fact(&wiki_a, "license"),
            Err(SpikeError::Store(StoreError::DocumentNotFound))
        ),
        "no cross-wiki fact landed"
    );
    assert!(
        matches!(
            store.get_fact(&wiki_b, "license"),
            Err(SpikeError::Store(StoreError::DocumentNotFound))
        ),
        "the foreign wiki's list cannot see it either"
    );
    assert_eq!(store.change_cursor().unwrap(), before, "no row moved");
}

// ---------------------------------------------------------------------------
// A3 — re-home inside the existing home document
// ---------------------------------------------------------------------------

#[test]
fn rehome_updates_the_home_the_change_row_and_both_reads() {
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
    assert_eq!(created.node_id, nid("n1"));

    let mut rehome = request("MIT", &[(&home, "n2")]);
    rehome.node_id = Some(nid("n2"));
    let (updated, token) = store
        .update_fact_changed(
            &wiki,
            "license",
            &rehome,
            &agent_authorship(),
            Some(create_token),
        )
        .expect("the re-home applies under the create token");
    assert_eq!(updated.node_id, nid("n2"), "the home is re-pointed");
    assert_eq!(
        updated.document_id, home,
        "the home document itself never moves"
    );
    assert_eq!(token, create_token + 1);
    assert_eq!(
        token,
        store.change_cursor().unwrap(),
        "token == feed cursor"
    );

    // The exact read and the list show the new home; the reverse filter too.
    assert_eq!(
        store.get_fact(&wiki, "license").expect("get").node_id,
        nid("n2")
    );
    let list = store
        .list_facts(&wiki, &ListFactsFilter::default())
        .expect("list");
    assert_eq!(list.items[0].node_id, nid("n2"));
    let by_citation = store
        .list_facts(
            &wiki,
            &ListFactsFilter {
                cited_document_id: Some(home.clone()),
                cited_node_id: Some(nid("n2")),
                ..Default::default()
            },
        )
        .expect("reverse filter");
    assert_eq!(
        by_citation.total, 1,
        "the impact read sees the new citation"
    );

    // The change row names the new home, exactly as the create names its home.
    let row = store
        .changes_since(token - 1)
        .expect("the row")
        .into_iter()
        .find(|r| r.seq == token)
        .expect("the update_fact row");
    assert_eq!(row.kind, "update_fact");
    assert_eq!(row.node_ids, vec!["n2".to_string()]);
    let frame = gnosis::relate::change_frame(&row);
    assert!(frame.contains("\"nodeIds\":[\"n2\"]"), "{frame}");

    // The precondition applies to the re-homed fact: the create token is stale.
    let err = store
        .update_fact_changed(
            &wiki,
            "license",
            &request("GPL-3.0", &[(&home, "n2")]),
            &agent_authorship(),
            Some(create_token),
        )
        .expect_err("the create token is stale after the re-home");
    assert!(matches!(store_error(err), StoreError::ConflictError));
    assert_eq!(
        store.get_fact(&wiki, "license").expect("get").node_id,
        nid("n2"),
        "the refused write did not move the home"
    );
}

#[test]
fn rehome_outside_the_home_document_is_validation_error() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let elsewhere = seeded_second_doc(&store, &wiki, "elsewhere");
    store
        .create_fact(
            &wiki,
            &home,
            Some(&nid("n1")),
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");
    let before = store.change_cursor().unwrap();

    for (what, node) in [
        ("unknown node", nid("no-such-node")),
        ("another document (same wiki)", nid("m1")),
    ] {
        let mut bad = request("Apache-2.0", &[(&home, "n2")]);
        bad.node_id = Some(node);
        let err = store
            .update_fact_changed(&wiki, "license", &bad, &agent_authorship(), None)
            .expect_err("the foreign-document home is refused");
        assert!(
            matches!(
                store_error(err),
                StoreError::ValidationError(ref m) if m.contains("does not resolve in the home document")
            ),
            "{what}"
        );
    }

    // The wire is the same 400, with no token; nothing changed.
    let body = update_envelope(&wiki, "Apache-2.0", &[(&home, "n2")], Some("m1"), None);
    let resp = wire_handle(&store, "POST", &update_path("license"), &body);
    assert_eq!(resp.status, 400, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["error"]["code"], "validation_error");
    assert!(env["payload"].get("commitToken").is_none());

    let fact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(fact.node_id, nid("n1"), "the home did not move");
    assert_eq!(fact.value, "MIT");
    assert_eq!(store.change_cursor().unwrap(), before, "no row moved");
    assert!(
        store.get_document(&elsewhere).expect("get").is_some(),
        "the other document is untouched"
    );
}

// ---------------------------------------------------------------------------
// L9 — dedup before one batched resolution
// ---------------------------------------------------------------------------

#[test]
fn citation_resolution_dedups_before_one_batched_lookup() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");

    // A document with 1,000 content nodes; cite every one twice plus a repeat.
    let names: Vec<String> = (0..1000).map(|i| format!("chunk-{i:04}")).collect();
    let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let doc = store
        .create_document(&wiki, "many", &[], None)
        .expect("create many-chunk document");
    let many = doc.document_id;
    store
        .update_document_meta(
            &many,
            &graph_with_nodes(&many, &name_refs),
            &[],
            0,
            None,
            None,
        )
        .expect("seed 1,000 nodes");

    let mut citations: Vec<(DocumentId, NodeId)> = Vec::new();
    for name in &names {
        citations.push((many.clone(), nid(name)));
        citations.push((many.clone(), nid(name)));
    }
    citations.push((many.clone(), nid("chunk-0000")));
    assert_eq!(citations.len(), 2001);

    let started = Instant::now();
    let (fact, _) = store
        .create_fact_changed(
            &wiki,
            &home,
            None,
            "many-citations",
            "v",
            &citations,
            &agent_authorship(),
        )
        .expect("the 1,000-citation create");
    let elapsed = started.elapsed();
    assert_eq!(
        fact.citations.len(),
        1000,
        "dedup runs BEFORE resolution and storage"
    );
    let mut unique = fact.citations.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 1000, "no duplicate survives");
    eprintln!(
        "L9 1k-citation create (dedup + one batched lookup): {:?}",
        elapsed
    );

    // The proposal path uses the same dedup-first batched resolution.
    let outcome = store
        .propose_candidate_fact(
            &wiki,
            &CandidateFact {
                fact_key: "proposed".into(),
                value: "v".into(),
                citations: vec![
                    (many.clone(), nid("chunk-0001")),
                    (many.clone(), nid("chunk-0001")),
                    (many.clone(), nid("chunk-0002")),
                ],
            },
            &agent_authorship(),
        )
        .expect("propose");
    assert!(outcome.accepted);
    assert_eq!(
        outcome.fact.expect("the fact").citations.len(),
        2,
        "the proposal stores the deduped set"
    );
}

// ---------------------------------------------------------------------------
// M4 — the post-commit response cannot lose the token
// ---------------------------------------------------------------------------

#[test]
fn absent_citation_wikis_project_null_and_still_carry_the_token() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");

    // Create: the citation-wiki map is resolved pre-commit; force the degraded
    // (empty) map and prove the committed create still returns its token.
    store.force_empty_citation_wikis_for_test();
    let body = create_envelope(&wiki, &home, Some("n1"), "license", "MIT", &[(&home, "n1")]);
    let resp = wire_handle(&store, "POST", "/graph/facts", &body);
    assert_eq!(resp.status, 200, "{}", resp.body);
    let env = parsed(&resp);
    let create_token = decimal(&env["payload"]["commitToken"]);
    assert_eq!(create_token, store.change_cursor().unwrap());
    assert_eq!(env["payload"]["result"]["node_id"], "n1");
    assert_eq!(
        env["payload"]["result"]["citations"][0]["wiki_id"],
        Value::Null,
        "an absent projection input degrades to wiki_id:null, never a refusal"
    );

    // Update: same shape, and the mutation is durable.
    store.force_empty_citation_wikis_for_test();
    let body = update_envelope(&wiki, "Apache-2.0", &[(&home, "n2")], None, None);
    let resp = wire_handle(&store, "POST", &update_path("license"), &body);
    assert_eq!(resp.status, 200, "{}", resp.body);
    let env = parsed(&resp);
    let update_token = decimal(&env["payload"]["commitToken"]);
    assert_eq!(update_token, create_token + 1);
    assert_eq!(
        store.get_fact(&wiki, "license").expect("the fact").value,
        "Apache-2.0"
    );
    assert_eq!(
        env["payload"]["result"]["citations"][0]["wiki_id"],
        Value::Null
    );

    // Delete: the pre-read/resolve happens before the retirement; the retired
    // view still returns the delete token.
    store.force_empty_citation_wikis_for_test();
    let resp = wire_handle(
        &store,
        "POST",
        &delete_path("license"),
        &delete_envelope(&wiki, Some(&update_token.to_string())),
    );
    assert_eq!(resp.status, 200, "{}", resp.body);
    let env = parsed(&resp);
    let delete_token = decimal(&env["payload"]["commitToken"]);
    assert_eq!(delete_token, update_token + 1);
    assert_eq!(
        env["payload"]["result"]["citations"][0]["wiki_id"],
        Value::Null
    );
    assert!(
        matches!(
            store.get_fact(&wiki, "license"),
            Err(SpikeError::Store(StoreError::DocumentNotFound))
        ),
        "the delete landed"
    );
}

// ---------------------------------------------------------------------------
// L1 — "0" is never a wire precondition
// ---------------------------------------------------------------------------

#[test]
fn precondition_zero_is_a_positive_token_validation_error() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    // A lib-only write leaves the sentinel `last_seq = 0`.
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
        .expect("lib-only createFact");
    assert_eq!(store.get_fact(&wiki, "license").expect("fact").value, "MIT");
    let before = store.change_cursor().unwrap();

    // Store boundary: Some(0) is refused for both mutations.
    let err = store
        .update_fact_changed(
            &wiki,
            "license",
            &request("Apache-2.0", &[(&home, "n2")]),
            &agent_authorship(),
            Some(0),
        )
        .expect_err("0 is not a wire token");
    assert!(
        matches!(
            store_error(err),
            StoreError::ValidationError(ref m) if m.contains("positive commit token")
        ),
        "update: 0 is refused"
    );
    let err = store
        .delete_fact(&wiki, "license", Some(0))
        .expect_err("0 is not a wire token");
    assert!(
        matches!(
            store_error(err),
            StoreError::ValidationError(ref m) if m.contains("positive commit token")
        ),
        "delete: 0 is refused"
    );
    assert_eq!(store.get_fact(&wiki, "license").expect("fact").value, "MIT");
    assert_eq!(store.change_cursor().unwrap(), before, "nothing wrote");

    // Wire: the same 400, no token, nothing written.
    let body = update_envelope(&wiki, "Apache-2.0", &[(&home, "n2")], None, Some("0"));
    let resp = wire_handle(&store, "POST", &update_path("license"), &body);
    assert_eq!(resp.status, 400, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["error"]["code"], "validation_error");
    assert!(
        env["payload"]["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("positive commit token"),
        "{}",
        resp.body
    );
    assert!(env["payload"].get("commitToken").is_none());
    let resp = wire_handle(
        &store,
        "POST",
        &delete_path("license"),
        &delete_envelope(&wiki, Some("0")),
    );
    assert_eq!(resp.status, 400, "{}", resp.body);
    assert!(parsed(&resp)["payload"].get("commitToken").is_none());

    // A non-numeric precondition keeps the landed refusal.
    let resp = wire_handle(
        &store,
        "POST",
        &delete_path("license"),
        &delete_envelope(&wiki, Some("not-a-number")),
    );
    assert_eq!(resp.status, 400, "{}", resp.body);
    assert_eq!(
        parsed(&resp)["payload"]["error"]["code"],
        "validation_error"
    );

    // Nothing landed. (The positive-token path is exercised by the create/
    // update/re-home tests above; this fact has only a lib-only write, whose
    // sentinel `0` no longer matches a presented precondition.)
    assert_eq!(store.get_fact(&wiki, "license").expect("fact").value, "MIT");
    assert_eq!(store.change_cursor().unwrap(), before);
}

// ---------------------------------------------------------------------------
// L7 (B3, 2026-12-18) — the concurrency claims, pinned
// ---------------------------------------------------------------------------

/// **L7** — two *identical* declarations released together are **one applied
/// mutation and one idempotent no-op** (spec §3.4 as corrected: the
/// `ontology_lock` serializes them, so the second sees the same content hash
/// and returns `200 applied:false`), never two applied versions. The store
/// serves exactly one declaration.
#[test]
fn concurrent_identical_declarations_are_one_apply_and_one_noop() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let wiki = store.create_wiki("W").expect("the fixture wiki").wiki_id.0;
    let barrier = Barrier::new(2);
    let store_ref = &store;
    let barrier_ref = &barrier;
    let outcomes = std::thread::scope(|s| {
        let wa = wiki.clone();
        let wb = wiki.clone();
        let a = s.spawn(move || {
            barrier_ref.wait();
            store_ref.declare_ontology_type_in(&wa, OntologyEntity::Node, "Person")
        });
        let b = s.spawn(move || {
            barrier_ref.wait();
            store_ref.declare_ontology_type_in(&wb, OntologyEntity::Node, "Person")
        });
        [
            a.join().expect("declaration thread"),
            b.join().expect("declaration thread"),
        ]
    });

    let mut applied = 0usize;
    let mut unchanged = 0usize;
    let mut conflicted = 0usize;
    for outcome in outcomes {
        match outcome {
            Ok(gnosis::relate::OntologyDeclareOutcome::Applied { .. })
            | Ok(gnosis::relate::OntologyDeclareOutcome::Provenance { .. }) => applied += 1,
            Ok(gnosis::relate::OntologyDeclareOutcome::Unchanged { .. }) => unchanged += 1,
            Err(SpikeError::Store(StoreError::ConflictError)) => conflicted += 1,
            Err(other) => panic!("an unexpected declaration error: {other:?}"),
        }
    }
    assert_eq!(applied, 1, "exactly one identical declaration applies");
    assert_eq!(
        unchanged + conflicted,
        1,
        "the loser is the idempotent no-op (the landed rule) or a documented 409"
    );
    assert_eq!(
        store.ontology_registry().version,
        1,
        "one declaration, one version bump"
    );
    assert_eq!(store.ontology_registry().counts.node_types, 1);
    assert_eq!(
        store
            .ontology_registry()
            .node_types
            .iter()
            .filter(|d| d["name"] == "Person")
            .count(),
        1,
        "exactly one declaration is served"
    );
}

/// **L7** — two instance writes for the same identity released together each
/// commit their own token; the annotation set converges to **one row** whose
/// value is one of the two writes, and the tokens are distinct (no duplicate
/// commit token). The `MERGE` is the identity guard.
#[test]
fn concurrent_instance_writes_leave_one_row_with_distinct_tokens() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    store
        .declare_ontology_type(OntologyEntity::Node, "Person")
        .expect("type");
    store
        .declare_ontology_property(
            OntologyEntity::Node,
            "Person",
            "email",
            OntologyValueType::String,
            false,
            None,
        )
        .expect("property");
    let identity = gnosis::ontology::OntologyIdentity::Node {
        document_id: home.0.clone(),
        node_id: "n1".to_string(),
    };
    let barrier = Barrier::new(2);
    let store_ref = &store;
    let identity_ref = &identity;
    let barrier_ref = &barrier;
    let outcomes = std::thread::scope(|s| {
        let a = s.spawn(move || {
            let mut supplied = std::collections::BTreeMap::new();
            supplied.insert("email".to_string(), serde_json::json!("a@b"));
            barrier_ref.wait();
            store_ref.assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                identity_ref,
                &supplied,
            )
        });
        let b = s.spawn(move || {
            let mut supplied = std::collections::BTreeMap::new();
            supplied.insert("email".to_string(), serde_json::json!("c@d"));
            barrier_ref.wait();
            store_ref.assign_ontology_instance(
                OntologyEntity::Node,
                "Person",
                identity_ref,
                &supplied,
            )
        });
        [
            a.join().expect("instance thread"),
            b.join().expect("instance thread"),
        ]
    });
    let outcomes: Vec<_> = outcomes
        .into_iter()
        .map(|o| o.expect("both serialized instance MERGEs commit"))
        .collect();
    assert_ne!(
        outcomes[0].token, outcomes[1].token,
        "each instance write carries its own commit token"
    );
    let (items, total) = store
        .list_ontology_instances("Person", 1, 100, Some(&home.0), Some("n1"))
        .expect("the instance read");
    assert_eq!(total, 1, "one identity, one annotation row");
    assert_eq!(items.len(), 1);
    let value = items[0].properties["email"]
        .as_str()
        .expect("the stored email");
    assert!(
        value == "a@b" || value == "c@d",
        "the surviving value is one writer's, never a torn row: {value:?}"
    );
    let _ = wiki;
}

/// **L7** — two `updateFact`s carrying the **same** precondition (one of them
/// also re-homes the fact) race: exactly one wins, the loser is `409 conflict`,
/// the winner's value **and** home are the stored ones, and the change cursor
/// moved exactly one row (no lost update, no second token).
#[test]
fn concurrent_updates_same_precondition_one_winner_and_no_lost_update() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let (_, token) = store
        .create_fact_changed(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("the create");

    let mut rehome = request("BSD", &[(&home, "n1")]);
    rehome.node_id = Some(nid("n2"));
    let keep_home = request("Apache", &[(&home, "n1")]);

    let barrier = Barrier::new(2);
    let store_ref = &store;
    let wiki_ref = &wiki;
    let barrier_ref = &barrier;
    let outcomes = std::thread::scope(|s| {
        let a = s.spawn(move || {
            barrier_ref.wait();
            store_ref.update_fact_changed(
                wiki_ref,
                "license",
                &keep_home,
                &agent_authorship(),
                Some(token),
            )
        });
        let b = s.spawn(move || {
            barrier_ref.wait();
            store_ref.update_fact_changed(
                wiki_ref,
                "license",
                &rehome,
                &agent_authorship(),
                Some(token),
            )
        });
        [
            a.join().expect("update thread"),
            b.join().expect("update thread"),
        ]
    });

    let mut winners = Vec::new();
    let mut conflicts = 0usize;
    for outcome in outcomes {
        match outcome {
            Ok((fact, seq)) => winners.push((fact, seq)),
            Err(SpikeError::Store(StoreError::ConflictError)) => conflicts += 1,
            Err(other) => panic!("an unexpected update error: {other:?}"),
        }
    }
    assert_eq!(winners.len(), 1, "exactly one update wins the stale base");
    assert_eq!(conflicts, 1, "the loser is the landed 409 conflict");
    let (winner, seq) = &winners[0];
    assert_ne!(*seq, token, "the winning update has its own token");
    let stored = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(stored.value, winner.value, "the winner's value is stored");
    assert_eq!(
        stored.node_id, winner.node_id,
        "the winner's home is stored"
    );
    // The fact was created with the derived home (`fact-license`), so the
    // `rehome` winner moves value and home together to BSD/`n2`, and the
    // `keep_home` winner writes Apache while the home stays the unchanged
    // derived location — never a mixed row.
    assert!(
        stored.value == "BSD" && stored.node_id == nid("n2")
            || stored.value == "Apache" && stored.node_id == nid("fact-license"),
        "value and home move together, never a mixed row"
    );
    assert_eq!(
        store.change_cursor().expect("cursor"),
        token + 1,
        "exactly one update row landed"
    );
}

/// **L7** — an `updateFact` and a `deleteFact` carrying the **same**
/// precondition race: exactly one wins, the loser is a refusal (409, or the
/// delete's transaction read of the updated fact), and the final fact is either
/// the winner's updated row or absent. One change row, one token, no lost
/// update.
#[test]
fn concurrent_update_and_delete_same_precondition_one_winner() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let (_, token) = store
        .create_fact_changed(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("the create");
    let update = request("Apache", &[(&home, "n1")]);

    let barrier = Barrier::new(2);
    let store_ref = &store;
    let wiki_ref = &wiki;
    let barrier_ref = &barrier;
    let outcomes = std::thread::scope(|s| {
        let a = s.spawn(move || {
            barrier_ref.wait();
            store_ref.update_fact_changed(
                wiki_ref,
                "license",
                &update,
                &agent_authorship(),
                Some(token),
            )
        });
        let b = s.spawn(move || {
            barrier_ref.wait();
            store_ref.delete_fact(wiki_ref, "license", Some(token))
        });
        [
            a.join().expect("update thread"),
            b.join().expect("delete thread"),
        ]
    });

    let mut update_won = false;
    let mut delete_won = false;
    let mut successes = 0usize;
    let mut refusals = 0usize;
    for outcome in outcomes {
        match outcome {
            Ok(_) => successes += 1,
            Err(SpikeError::Store(StoreError::ConflictError))
            | Err(SpikeError::Store(StoreError::FactNotFound))
            | Err(SpikeError::Store(StoreError::DocumentNotFound)) => refusals += 1,
            Err(other) => panic!("an unexpected race error: {other:?}"),
        }
    }
    assert_eq!(successes, 1, "exactly one mutation wins the stale base");
    assert_eq!(refusals, 1);

    match store.get_fact(&wiki, "license") {
        Ok(fact) => {
            update_won = true;
            assert_eq!(fact.value, "Apache", "the update's value is stored");
        }
        Err(SpikeError::Store(StoreError::FactNotFound))
        | Err(SpikeError::Store(StoreError::DocumentNotFound)) => {
            delete_won = true;
        }
        Err(other) => panic!("an unexpected final read: {other:?}"),
    }
    assert!(update_won ^ delete_won, "exactly one final state");
    assert_eq!(
        store.change_cursor().expect("cursor"),
        token + 1,
        "exactly one lifecycle row landed (no duplicate change row)"
    );
}
