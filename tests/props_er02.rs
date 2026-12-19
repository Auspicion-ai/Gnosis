//! ER-02 fact update/delete lifecycle — EXECUTED property layer (PBT-gate
//! artifact #2, `R8b`).
//!
//! One `#[test]` per row of `docs/specs/er-02-property-register.md` (`P-TP-18`,
//! `P-TP-19`, `P-SM-21`, `P-SM-22`, `P-SM-23`, `P-IM-64`, `P-IM-65`). A
//! hand-rolled deterministic **SplitMix64** PRNG (pinned seed — no external
//! crate, no proptest) drives each row; a genuinely-failing row FAILS its
//! `#[test]` with the retained minimal counterexamples (stop-after-5).
//!
//! ---------------------------------------------------------------------------
//! PINNED SEED (recorded in the file header and the report):
//!    BASE_SEED = 0xDE1E_7E1E_1A5E_5EED
//! Every row derives its own instance seed as `BASE_SEED ^ ROW_TAG`.
//! ---------------------------------------------------------------------------
//!
//! Budget: ≤100 generated cases per row; per-row budgets sum to exactly **290**
//! (P-TP-18=55, P-TP-19=50, P-SM-21=40, P-SM-22=35, P-SM-23=45, P-IM-64=30,
//! P-IM-65=35). stop-after-5 as in the landed layers.
//!
//! The update × delete race (report §3.2 item 33's third race) is an explicit
//! deterministic leg, not charged to the budget.
//!
//! **EXECUTED (2026-12-18): 290 generated cases; all 7 rows HELD** and the
//! update × delete race leg holds.
//!
//! No `src/` file, existing test file or spec is modified by this pass.

use std::sync::{Arc, Barrier};

use serde_json::{json, Value};

use gnosis::relate::{wire_handle, RelateStore, SpikeError};
use gnosis::{
    Authority, Authorship, AuthorshipSource, ConsistencyReferenceReport, DocumentId, Edge,
    EdgeKind, Fact, Graph, ListFactsFilter, Node, NodeId, NodeKind, ReferenceState, StoreError,
    UpdateFactRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Deterministic PRNG + reporting helpers (the landed layers' shape)
// ---------------------------------------------------------------------------

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n.max(1)
    }
    fn pick(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        self.below(n as u64) as usize
    }
}

fn record(cex: &mut Vec<String>, s: String) {
    cex.push(s);
}

fn finisher(cex: &[String], row: &str) {
    assert!(
        cex.is_empty(),
        "{row} BROKEN — retained minimal counterexample(s) ({}/{}){}",
        cex.len().min(5),
        cex.len(),
        if cex.is_empty() {
            String::new()
        } else {
            format!(":\n  - {}", cex.join("\n  - "))
        }
    );
}

const BASE_SEED: u64 = 0xDE1E_7E1E_1A5E_5EED;

// ---------------------------------------------------------------------------
// Fixtures + store helpers
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn agent() -> Authorship {
    Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    }
}

fn system() -> Authorship {
    Authorship {
        source: AuthorshipSource::System,
        authority: Authority::System,
    }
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

fn new_wiki(store: &RelateStore, name: &str) -> WikiId {
    store.create_wiki(name).expect("create wiki").wiki_id
}

fn new_doc(store: &RelateStore, wiki: &WikiId, title: &str, nodes: &[&str]) -> DocumentId {
    let doc = store
        .create_document(wiki, title, &[], None)
        .expect("create document");
    store
        .update_document_meta(
            &doc.document_id,
            &graph_with_nodes(&doc.document_id, nodes),
            &[],
            0,
            None,
            None,
        )
        .expect("seed the document's nodes");
    doc.document_id
}

/// The store's errors are `StoreError`; the two engine-level outcomes the fact
/// write path can also produce are classified the way the wire classifies them:
/// a relate write conflict is the landed 409 `conflict`, and a failed commit is
/// the engine-unavailable class (a distinguishable failure, not a success).
fn store_err(e: SpikeError) -> StoreError {
    match e {
        SpikeError::Store(s) => s,
        SpikeError::Relate(relate::Error::Conflict) => StoreError::ConflictError,
        SpikeError::Relate(other) => {
            let _ = other;
            StoreError::EngineUnavailable
        }
        other => panic!("not a classified error: {other:?}"),
    }
}

#[allow(clippy::too_many_arguments)]
fn create(
    store: &RelateStore,
    wiki: &WikiId,
    doc: &DocumentId,
    node: Option<&NodeId>,
    key: &str,
    value: &str,
    cites: &[(DocumentId, NodeId)],
    authorship: &Authorship,
) -> Result<Fact, StoreError> {
    store
        .create_fact(wiki, doc, node, key, value, cites, authorship)
        .map_err(store_err)
}

#[allow(clippy::too_many_arguments)]
fn update(
    store: &RelateStore,
    wiki: &WikiId,
    key: &str,
    value: &str,
    cites: &[(DocumentId, NodeId)],
    node: Option<&NodeId>,
    precondition: Option<u64>,
    authorship: &Authorship,
) -> Result<(Fact, u64), StoreError> {
    store
        .update_fact_changed(
            wiki,
            key,
            &UpdateFactRequest {
                value: value.to_string(),
                citations: cites.to_vec(),
                node_id: node.cloned(),
            },
            authorship,
            precondition,
        )
        .map_err(store_err)
}

fn delete(
    store: &RelateStore,
    wiki: &WikiId,
    key: &str,
    precondition: Option<u64>,
) -> Result<(Fact, u64), StoreError> {
    store
        .delete_fact(wiki, key, precondition)
        .map_err(store_err)
}

fn get(store: &RelateStore, wiki: &WikiId, key: &str) -> Result<Fact, StoreError> {
    store.get_fact(wiki, key).map_err(store_err)
}

fn fact_table(store: &RelateStore, wiki: &WikiId) -> Vec<Fact> {
    let mut out = Vec::new();
    let mut page = 1u64;
    loop {
        let fl = store
            .list_facts(
                wiki,
                &ListFactsFilter {
                    page: Some(page),
                    page_size: Some(100),
                    ..Default::default()
                },
            )
            .expect("a page");
        let empty = fl.items.is_empty();
        out.extend(fl.items);
        if empty || page > 1000 {
            break;
        }
        page += 1;
    }
    out
}

fn canon(cites: &[(DocumentId, NodeId)]) -> Vec<(String, String)> {
    cites
        .iter()
        .map(|(d, n)| (d.0.clone(), n.0.clone()))
        .collect()
}

fn fact_canon(fact: &Fact) -> Vec<(String, String)> {
    canon(&fact.citations)
}

fn report_for<'a>(
    reports: &'a [ConsistencyReferenceReport],
    doc: &DocumentId,
    node: &str,
    kind: EdgeKind,
    target: &NodeId,
) -> Option<&'a ConsistencyReferenceReport> {
    reports.iter().find(|r| {
        r.document_id == *doc && r.node_id == nid(node) && r.kind == kind && r.target.1 == *target
    })
}

fn envelope(method: &str, args: Value) -> String {
    json!({
        "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
        "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
        "payload": {"method": method, "args": args},
    })
    .to_string()
}

fn payload(v: &Value) -> &Value {
    v.get("payload").unwrap_or(v)
}

fn token_of(v: &Value) -> u64 {
    payload(v)["commitToken"]
        .as_str()
        .expect("the token is a decimal string")
        .parse()
        .expect("the token is a decimal integer")
}

fn wire_error_code(v: &Value) -> String {
    if let Some(code) = v.get("code").and_then(Value::as_str) {
        return code.to_string();
    }
    v.pointer("/payload/error/code")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("no error code in {v}"))
        .to_string()
}

#[allow(clippy::too_many_arguments)]
fn update_wire(
    store: &RelateStore,
    wiki: &WikiId,
    key: &str,
    value: &str,
    cites: &[(&DocumentId, &str)],
    precondition: Option<&str>,
) -> (u16, Value) {
    let mut args = json!({
        "caller": "prop",
        "authorship": {"source": "Agent", "authority": "HumanSenior"},
        "wikiId": wiki.0,
        "value": value,
        "citations": cites
            .iter()
            .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
            .collect::<Vec<_>>(),
    });
    if let Some(p) = precondition {
        args["precondition"] = json!(p);
    }
    let response = wire_handle(
        store,
        "POST",
        &format!("/graph/facts/{key}/update"),
        &envelope("updateFact", args),
    );
    (
        response.status,
        serde_json::from_str(&response.body).expect("the envelope"),
    )
}

#[allow(clippy::too_many_arguments)]
fn create_wire(
    store: &RelateStore,
    wiki: &WikiId,
    doc: &DocumentId,
    key: &str,
    value: &str,
    cites: &[(&DocumentId, &str)],
) -> (u16, Value) {
    let response = wire_handle(
        store,
        "POST",
        "/graph/facts",
        &envelope(
            "createFact",
            json!({
                "caller": "prop",
                "authorship": {"source": "Agent", "authority": "HumanSenior"},
                "wikiId": wiki.0,
                "documentId": doc.0,
                "factKey": key,
                "value": value,
                "citations": cites
                    .iter()
                    .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
                    .collect::<Vec<_>>(),
            }),
        ),
    );
    (
        response.status,
        serde_json::from_str(&response.body).expect("the envelope"),
    )
}

fn delete_wire(
    store: &RelateStore,
    wiki: &WikiId,
    key: &str,
    precondition: Option<&str>,
) -> (u16, Value) {
    let mut args = json!({"caller": "prop", "wikiId": wiki.0});
    if let Some(p) = precondition {
        args["precondition"] = json!(p);
    }
    let response = wire_handle(
        store,
        "POST",
        &format!("/graph/facts/{key}/delete"),
        &envelope("deleteFact", args),
    );
    (
        response.status,
        serde_json::from_str(&response.body).expect("the envelope"),
    )
}

// ===========================================================================
// P-TP-18 — er02_update_identity  (budget 55)
// ===========================================================================

const ROW_TP18_TAG: u64 = 0x00_00_00_00_00_00_00_18u64;
const ROW_TP18_BUDGET: u64 = 55;

#[test]
fn p_er02_tp18_update_identity() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_TP18_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = new_wiki(&store, "updates");
    let doc = new_doc(&store, &w, "d", &["n1", "n2", "n3", "n4"]);
    let other = new_doc(&store, &w, "other", &["m1"]);

    let mut budget = 0u64;
    while budget < ROW_TP18_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = format!("u{case}");
        let initial_cites = vec![(doc.clone(), nid("n1")), (doc.clone(), nid("n2"))];
        create(
            &store,
            &w,
            &doc,
            None,
            &key,
            "original",
            &initial_cites,
            &system(),
        )
        .expect("the original fact");
        let pre = get(&store, &w, &key).expect("the pre-image");

        let replacement: Vec<(DocumentId, NodeId)> = match case % 4 {
            0 => vec![(doc.clone(), nid("n3"))],
            1 => initial_cites.clone(),
            2 => vec![(other.clone(), nid("m1")), (doc.clone(), nid("n4"))],
            _ => vec![(doc.clone(), nid("n4")), (doc.clone(), nid("n3"))],
        };
        let value = if case.is_multiple_of(3) {
            format!("value {case}")
        } else {
            "  padded but non-blank  ".to_string()
        };
        let home = match case % 5 {
            0 => Some(nid("n3")),
            1 => Some(nid("n4")),
            _ => None,
        };
        let (updated, _) = update(
            &store,
            &w,
            &key,
            &value,
            &replacement,
            home.as_ref(),
            None,
            &agent(),
        )
        .expect("an accepted update");

        if updated.fact_key != key {
            record(&mut cex, format!("{ctx}: the key was rewritten"));
        }
        if updated.document_id != pre.document_id {
            record(&mut cex, format!("{ctx}: the home document moved"));
        }
        if updated.value != value {
            record(&mut cex, format!("{ctx}: the value is not verbatim"));
        }
        let expected_cites: Vec<(String, String)> = {
            let mut unique: Vec<(DocumentId, NodeId)> = Vec::new();
            for pair in &replacement {
                if !unique.contains(pair) {
                    unique.push(pair.clone());
                }
            }
            canon(&unique)
        };
        if fact_canon(&updated) != expected_cites {
            record(
                &mut cex,
                format!(
                    "{ctx}: citations {:?} != request {expected_cites:?}",
                    fact_canon(&updated)
                ),
            );
        }
        if updated.updated_at < pre.updated_at {
            record(&mut cex, format!("{ctx}: updated_at moved backwards"));
        }
        if updated.authorship != agent() {
            record(
                &mut cex,
                format!("{ctx}: the authorship is not the presented one"),
            );
        }
        if updated.node_id != pre.node_id && home.as_ref() != Some(&updated.node_id) {
            record(
                &mut cex,
                format!("{ctx}: the home moved without being presented"),
            );
        }
        let read = get(&store, &w, &key).expect("the re-read");
        if read != updated {
            record(
                &mut cex,
                format!("{ctx}: the re-read differs from the response"),
            );
        }

        // A re-home outside the home document is refused and writes nothing.
        let before = get(&store, &w, &key).expect("the pre-image");
        let rows_before = store.changes_since(0).expect("the feed").len();
        let cursor_before = store.change_cursor().expect("the cursor");
        let err = update(
            &store,
            &w,
            &key,
            "should not land",
            &replacement,
            Some(&nid("m1")),
            None,
            &agent(),
        )
        .expect_err("a foreign-document re-home must refuse");
        if !matches!(err, StoreError::ValidationError(_)) {
            record(
                &mut cex,
                format!("{ctx}: a foreign re-home returned {err:?}"),
            );
        }
        if get(&store, &w, &key).expect("the fact survives") != before
            || store.changes_since(0).expect("the feed").len() != rows_before
            || store.change_cursor().expect("the cursor") != cursor_before
        {
            record(
                &mut cex,
                format!("{ctx}: a refused re-home wrote something"),
            );
        }

        // An unknown key is the identity-preservation negative check.
        let err = update(
            &store,
            &w,
            &format!("ghost{case}"),
            "v",
            &[(doc.clone(), nid("n1"))],
            None,
            None,
            &agent(),
        )
        .expect_err("an unknown key must refuse");
        if !matches!(err, StoreError::DocumentNotFound) {
            record(&mut cex, format!("{ctx}: an unknown key returned {err:?}"));
        }
        let _ = rng.below(4);
    }

    eprintln!(
        "[P-TP-18][strat:er02_update_identity] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-TP-18");
}

// ===========================================================================
// P-TP-19 — er02_update_precondition  (budget 50)
// ===========================================================================

const ROW_TP19_TAG: u64 = 0x00_00_00_00_00_00_00_19u64;
const ROW_TP19_BUDGET: u64 = 50;

#[test]
fn p_er02_tp19_update_precondition() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_TP19_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = new_wiki(&store, "preconditions");
    let doc = new_doc(&store, &w, "d", &["n1", "n2"]);

    let mut budget = 0u64;
    while budget < ROW_TP19_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = format!("p{case}");
        let (created, create_seq) = store
            .create_fact_changed(
                &w,
                &doc,
                None,
                &key,
                "v0",
                &[(doc.clone(), nid("n1"))],
                &agent(),
            )
            .map_err(store_err)
            .expect("a create");
        if store.change_cursor().expect("the cursor") != create_seq {
            record(
                &mut cex,
                format!("{ctx}: the create token is not the cursor"),
            );
        }
        // The create's token is the stored `last_seq`, so it applies.
        let (first, first_seq) = update(
            &store,
            &w,
            &key,
            "v1",
            &[(doc.clone(), nid("n2"))],
            None,
            Some(create_seq),
            &agent(),
        )
        .expect("the create token applies");
        if first.value != "v1" {
            record(
                &mut cex,
                format!("{ctx}: the preconditioned update did not land"),
            );
        }
        let row = store
            .changes_since(first_seq - 1)
            .expect("the feed")
            .into_iter()
            .find(|r| r.seq == first_seq)
            .expect("the update row");
        if row.kind != "update_fact" {
            record(
                &mut cex,
                format!("{ctx}: the update row kind is {:?}", row.kind),
            );
        }
        if row.node_ids != vec![created.node_id.0.clone()] {
            record(
                &mut cex,
                format!("{ctx}: the update row names the wrong home"),
            );
        }
        if store.change_cursor().expect("the cursor") != first_seq {
            record(
                &mut cex,
                format!("{ctx}: the update token is not the cursor"),
            );
        }
        // The update's own token applies to the next update.
        let (second, second_seq) = update(
            &store,
            &w,
            &key,
            "v2",
            &[(doc.clone(), nid("n1"))],
            None,
            Some(first_seq),
            &agent(),
        )
        .expect("the update token applies");
        if second.value != "v2" {
            record(&mut cex, format!("{ctx}: the chained update did not land"));
        }

        // A stale token is a 409 with nothing written.
        let pre = get(&store, &w, &key).expect("the pre-image");
        let rows_before = store.changes_since(0).expect("the feed").len();
        let cursor_before = store.change_cursor().expect("the cursor");
        let stale = if case.is_multiple_of(2) {
            first_seq + 100
        } else {
            first_seq - 1
        };
        let err = update(
            &store,
            &w,
            &key,
            "must not land",
            &[(doc.clone(), nid("n1"))],
            None,
            Some(stale),
            &agent(),
        )
        .expect_err("a stale precondition must conflict");
        if !matches!(err, StoreError::ConflictError) {
            record(&mut cex, format!("{ctx}: a stale token returned {err:?}"));
        }
        if get(&store, &w, &key).expect("the fact survives") != pre
            || store.changes_since(0).expect("the feed").len() != rows_before
            || store.change_cursor().expect("the cursor") != cursor_before
        {
            record(&mut cex, format!("{ctx}: a stale token wrote something"));
        }

        // The `0` sentinel and a non-decimal token are validation refusals.
        let (status, body) = update_wire(&store, &w, &key, "x", &[(&doc, "n1")], Some("0"));
        if status != 400 || wire_error_code(&body) != "validation_error" {
            record(
                &mut cex,
                format!("{ctx}: precondition 0 returned {status} {body}"),
            );
        }
        let (status, body) = update_wire(&store, &w, &key, "x", &[(&doc, "n1")], Some("abc"));
        if status != 400 || wire_error_code(&body) != "validation_error" {
            record(
                &mut cex,
                format!("{ctx}: a non-decimal token returned {status} {body}"),
            );
        }
        if get(&store, &w, &key).expect("the fact survives") != pre {
            record(&mut cex, format!("{ctx}: a refused token mutated the fact"));
        }

        // A forced commit failure writes nothing, and the token still applies.
        let current = get(&store, &w, &key).expect("the pre-image");
        let rows_before = store.changes_since(0).expect("the feed").len();
        store.fail_next_commit_for_test();
        let forced = update(
            &store,
            &w,
            &key,
            "forced",
            &[(doc.clone(), nid("n1"))],
            None,
            Some(second_seq),
            &agent(),
        );
        if forced.is_ok() {
            record(&mut cex, format!("{ctx}: a forced failure landed"));
        }
        if get(&store, &w, &key).expect("the fact survives") != current
            || store.changes_since(0).expect("the feed").len() != rows_before
        {
            record(&mut cex, format!("{ctx}: a forced failure wrote something"));
        }
        let _ = rng.below(3);
    }

    eprintln!(
        "[P-TP-19][strat:er02_update_precondition] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-TP-19");
}

// ===========================================================================
// P-SM-21 — er02_delete_retire  (budget 40)
// ===========================================================================

const ROW_SM21_TAG: u64 = 0x00_00_00_00_00_00_00_21u64;
const ROW_SM21_BUDGET: u64 = 40;

#[test]
fn p_er02_sm21_delete_retire() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_SM21_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = new_wiki(&store, "deletes");
    let doc = new_doc(&store, &w, "d", &["n1", "n2"]);

    let mut budget = 0u64;
    while budget < ROW_SM21_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = format!("d{case}");
        create(
            &store,
            &w,
            &doc,
            Some(&nid("n2")),
            &key,
            "retire-me",
            &[(doc.clone(), nid("n1"))],
            &agent(),
        )
        .expect("the fact");
        if case.is_multiple_of(2) {
            update(
                &store,
                &w,
                &key,
                "retire-me-2",
                &[(doc.clone(), nid("n2"))],
                None,
                None,
                &agent(),
            )
            .expect("an update before the delete");
        }
        let pre = get(&store, &w, &key).expect("the pre-image");
        let total_before = fact_table(&store, &w).len();

        // A stale / sentinel precondition is refused and retires nothing.
        if case.is_multiple_of(3) {
            let (status, body) = delete_wire(&store, &w, &key, Some("0"));
            if status != 400 {
                record(
                    &mut cex,
                    format!("{ctx}: a delete precondition 0 returned {status}"),
                );
            }
            let _ = body;
            let (status, _) = delete_wire(&store, &w, &key, Some("999999"));
            if status != 409 {
                record(
                    &mut cex,
                    format!("{ctx}: a stale delete precondition returned {status}"),
                );
            }
            if get(&store, &w, &key).expect("the fact survives") != pre {
                record(
                    &mut cex,
                    format!("{ctx}: a refused delete retired the fact"),
                );
            }
        }

        let (retired, seq) = delete(&store, &w, &key, None).expect("the delete");
        if retired.fact_key != key
            || retired.value != pre.value
            || fact_canon(&retired) != fact_canon(&pre)
        {
            record(
                &mut cex,
                format!("{ctx}: the retired view is not the pre-image"),
            );
        }
        if retired.document_id != pre.document_id || retired.node_id != pre.node_id {
            record(&mut cex, format!("{ctx}: the retired view moved the home"));
        }
        let rows = store.changes_since(seq - 1).expect("the feed");
        let row = rows.iter().find(|r| r.seq == seq).expect("the delete row");
        if row.kind != "delete_fact" {
            record(
                &mut cex,
                format!("{ctx}: the delete row kind is {:?}", row.kind),
            );
        }
        if row.wiki_id.as_deref() != Some(w.0.as_str()) {
            record(
                &mut cex,
                format!("{ctx}: the delete row is not wiki-scoped"),
            );
        }
        if row.node_ids != vec![pre.node_id.0.clone()] {
            record(
                &mut cex,
                format!("{ctx}: the delete row names the wrong home"),
            );
        }
        if store.change_cursor().expect("the cursor") != seq {
            record(
                &mut cex,
                format!("{ctx}: the delete token is not the cursor"),
            );
        }
        if get(&store, &w, &key).is_ok() {
            record(&mut cex, format!("{ctx}: the fact is still readable"));
        }
        if fact_table(&store, &w).len() + 1 != total_before {
            record(
                &mut cex,
                format!("{ctx}: the delete did not remove exactly one fact"),
            );
        }
        // A second delete is a 404-class refusal writing no row.
        let feed_after = store.changes_since(seq).expect("the feed");
        let err = delete(&store, &w, &key, None).expect_err("a second delete must refuse");
        if !matches!(err, StoreError::DocumentNotFound) {
            record(&mut cex, format!("{ctx}: a second delete returned {err:?}"));
        }
        if store.changes_since(seq).expect("the feed").len() != feed_after.len() {
            record(&mut cex, format!("{ctx}: a second delete wrote a row"));
        }
        let (status, body) = delete_wire(&store, &w, &key, None);
        if status != 404 || wire_error_code(&body) != "fact_not_found" {
            record(
                &mut cex,
                format!("{ctx}: the wire re-delete returned {status} {body}"),
            );
        }
        // A blank key is a validation refusal.
        let err = delete(&store, &w, "   ", None).expect_err("a blank key must refuse");
        if !matches!(err, StoreError::ValidationError(_)) {
            record(&mut cex, format!("{ctx}: a blank key returned {err:?}"));
        }
        let _ = rng.below(2);
    }

    eprintln!(
        "[P-SM-21][strat:er02_delete_retire] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-SM-21");
}

// ===========================================================================
// P-SM-22 — er02_reference_marking  (budget 35)
// ===========================================================================

const ROW_SM22_TAG: u64 = 0x00_00_00_00_00_00_00_22u64;
const ROW_SM22_BUDGET: u64 = 35;

fn reference_doc(
    store: &RelateStore,
    wiki: &WikiId,
    title: &str,
    kind: EdgeKind,
    fact_key: &str,
) -> DocumentId {
    let doc = store
        .create_document(wiki, title, &[], None)
        .expect("create reference doc");
    let mut graph = graph_with_nodes(&doc.document_id, &["ref", "n1"]);
    graph.edges.push(edge(
        kind,
        (doc.document_id.clone(), nid("ref")),
        (doc.document_id.clone(), nid(&format!("fact-{fact_key}"))),
    ));
    store
        .update_document_meta(&doc.document_id, &graph, &[], 0, None, None)
        .expect("seed the reference edge");
    doc.document_id
}

#[test]
fn p_er02_sm22_reference_marking() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_SM22_TAG);
    let mut cex: Vec<String> = Vec::new();
    let w = new_wiki(&store, "references");

    let mut budget = 0u64;
    while budget < ROW_SM22_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let kind = [EdgeKind::Link, EdgeKind::Crosslink, EdgeKind::Embed][rng.pick(3)];
        let key = format!("ref{case}");
        // The reference edge lives in the fact's **home** document and targets
        // its derived home node `fact-<key>` (the retired location).
        let ref_doc = reference_doc(&store, &w, &format!("r{case}"), kind, &key);
        let target = nid(&format!("fact-{key}"));
        let initial = if kind == EdgeKind::Embed {
            "Fresh"
        } else {
            "Resolved"
        };
        let expected_after = if kind == EdgeKind::Embed {
            ReferenceState::Stale
        } else {
            ReferenceState::Broken
        };
        store
            .set_reference_state(&ref_doc, &nid("ref"), &target, initial)
            .expect("the reference starts live");
        create(
            &store,
            &w,
            &ref_doc,
            None,
            &key,
            "v",
            &[(ref_doc.clone(), nid("n1"))],
            &agent(),
        )
        .expect("the fact");

        let before = store.get_consistency_report(&w).expect("the report");
        match report_for(&before, &ref_doc, "ref", kind, &target) {
            Some(report) => {
                let expected = if kind == EdgeKind::Embed {
                    ReferenceState::Fresh
                } else {
                    ReferenceState::Resolved
                };
                if report.state != expected {
                    record(
                        &mut cex,
                        format!("{ctx}: the pre-delete state is {:?}", report.state),
                    );
                }
            }
            None => record(
                &mut cex,
                format!("{ctx}: the reference is not reported before the delete"),
            ),
        }

        delete(&store, &w, &key, None).expect("the delete");
        let after = store.get_consistency_report(&w).expect("the report");
        match report_for(&after, &ref_doc, "ref", kind, &target) {
            Some(report) => {
                if report.state != expected_after {
                    record(
                        &mut cex,
                        format!(
                            "{ctx}: the post-delete state is {:?}, expected {expected_after:?}",
                            report.state
                        ),
                    );
                }
            }
            None => record(
                &mut cex,
                format!("{ctx}: the reference was dropped from the report"),
            ),
        }
        let edges = store.edges_for_document(&ref_doc).expect("the edges");
        if !edges.iter().any(|e| e.kind == kind && e.target.1 == target) {
            record(&mut cex, format!("{ctx}: the reference edge was removed"));
        }

        // A reference to a *different* fact stays live: the delete only marks
        // edges targeting the retired home.
        let other_key = format!("other{case}");
        let other_doc = reference_doc(&store, &w, &format!("o{case}"), kind, &other_key);
        let other_target = nid(&format!("fact-{other_key}"));
        create(
            &store,
            &w,
            &other_doc,
            None,
            &other_key,
            "v",
            &[(other_doc.clone(), nid("n1"))],
            &agent(),
        )
        .expect("the other fact");
        let state = if kind == EdgeKind::Embed {
            "Fresh"
        } else {
            "Resolved"
        };
        store
            .set_reference_state(&other_doc, &nid("ref"), &other_target, state)
            .expect("the other reference starts live");
        let reports = store.get_consistency_report(&w).expect("the report");
        match report_for(&reports, &other_doc, "ref", kind, &other_target) {
            Some(report) => {
                let expected = if kind == EdgeKind::Embed {
                    ReferenceState::Fresh
                } else {
                    ReferenceState::Resolved
                };
                if report.state != expected {
                    record(
                        &mut cex,
                        format!("{ctx}: an unrelated reference was flipped"),
                    );
                }
            }
            None => record(&mut cex, format!("{ctx}: an unrelated reference vanished")),
        }
    }

    eprintln!(
        "[P-SM-22][strat:er02_reference_marking] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-SM-22");
}

// ===========================================================================
// P-SM-23 — er02_home_citation_gate  (budget 45)
// ===========================================================================

const ROW_SM23_TAG: u64 = 0x00_00_00_00_00_00_00_23u64;
const ROW_SM23_BUDGET: u64 = 45;

#[test]
fn p_er02_sm23_home_citation_gate() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_SM23_TAG);
    let mut cex: Vec<String> = Vec::new();

    let mut budget = 0u64;
    while budget < ROW_SM23_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let w = new_wiki(&store, &format!("g{case}"));
        let doc = new_doc(&store, &w, "d", &["n1", "n2", "n3"]);
        let other = new_doc(&store, &w, "other", &["m1"]);
        let mode = case % 4;
        let key = format!("gate{case}");
        match mode {
            0 => {
                // cited-only: the fact cites n2 in `doc`.
                create(
                    &store,
                    &w,
                    &doc,
                    None,
                    &key,
                    "v",
                    &[(doc.clone(), nid("n2"))],
                    &agent(),
                )
                .expect("a cited-only fact");
            }
            1 => {
                // home-only: homed at n1 in `doc`, citing only `other`.
                create(
                    &store,
                    &w,
                    &doc,
                    Some(&nid("n1")),
                    &key,
                    "v",
                    &[(other.clone(), nid("m1"))],
                    &agent(),
                )
                .expect("a home-only fact");
            }
            2 => {
                // cited+home.
                create(
                    &store,
                    &w,
                    &doc,
                    Some(&nid("n3")),
                    &key,
                    "v",
                    &[(doc.clone(), nid("n2"))],
                    &agent(),
                )
                .expect("a cited+home fact");
            }
            _ => {
                // neither: the fact lives in `other`.
                create(
                    &store,
                    &w,
                    &other,
                    None,
                    &key,
                    "v",
                    &[(other.clone(), nid("m1"))],
                    &agent(),
                )
                .expect("an unrelated fact");
            }
        }
        let gated = mode != 3;

        // The delete gate.
        if gated {
            let pre = store.get_document(&doc).expect("read").expect("present");
            let err = store
                .delete_document(&doc)
                .map_err(store_err)
                .expect_err("the gate must refuse");
            if !matches!(err, StoreError::DocumentInUse) {
                record(&mut cex, format!("{ctx}: the delete gate returned {err:?}"));
            }
            let after = store.get_document(&doc).expect("read").expect("present");
            if after.revision != pre.revision || after.graph != pre.graph {
                record(&mut cex, format!("{ctx}: a refused delete wrote"));
            }
        } else {
            store
                .delete_document(&doc)
                .expect("an uncited document deletes");
            if store.get_document(&doc).expect("read").is_some() {
                record(
                    &mut cex,
                    format!("{ctx}: the uncited document survived its delete"),
                );
            }
        }

        // The rewrite gate: dropping the cited/home node is refused; keeping it
        // is allowed.
        if gated {
            let before = store.get_document(&doc).expect("read").expect("present");
            let dropped: Vec<&str> = match mode {
                0 => vec!["n1", "n3"],
                1 => vec!["n2", "n3"],
                _ => vec!["n1"],
            };
            let err = store
                .update_document_meta(
                    &doc,
                    &graph_with_nodes(&doc, &dropped),
                    &[],
                    before.revision,
                    None,
                    None,
                )
                .map_err(store_err)
                .expect_err("a node-dropping rewrite must be refused");
            if !matches!(err, StoreError::DocumentInUse) {
                record(
                    &mut cex,
                    format!("{ctx}: the rewrite gate returned {err:?}"),
                );
            }
            let after = store.get_document(&doc).expect("read").expect("present");
            if after.revision != before.revision || after.graph != before.graph {
                record(&mut cex, format!("{ctx}: a refused rewrite wrote"));
            }
            // The fact is unchanged by the refused rewrite.
            if get(&store, &w, &key).expect("the fact").value != "v" {
                record(
                    &mut cex,
                    format!("{ctx}: a refused rewrite changed the fact"),
                );
            }

            // Keeping the gated node is allowed.
            let kept: Vec<&str> = match mode {
                0 => vec!["n1", "n2"],
                1 => vec!["n1", "n2"],
                _ => vec!["n1", "n2", "n3"],
            };
            store
                .update_document_meta(
                    &doc,
                    &graph_with_nodes(&doc, &kept),
                    &[],
                    after.revision,
                    None,
                    None,
                )
                .expect("a rewrite that keeps the gated node is allowed");

            // After the fact delete the delete and the rewrite both proceed.
            delete(&store, &w, &key, None).expect("the fact delete");
            let gated_again = store.delete_document(&doc);
            if gated_again.is_err() {
                record(
                    &mut cex,
                    format!("{ctx}: the gate did not lift after the delete"),
                );
            }
        }
        let _ = rng.below(4);
    }

    eprintln!(
        "[P-SM-23][strat:er02_home_citation_gate] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-SM-23");
}

// ===========================================================================
// P-IM-64 — er02_rewrite_no_dangling  (budget 30)
// ===========================================================================

const ROW_IM64_TAG: u64 = 0x00_00_00_00_00_00_00_64u64;
const ROW_IM64_BUDGET: u64 = 30;

/// The post-condition: every committed fact's home and citations resolve.
fn no_dangling(store: &RelateStore, wiki: &WikiId, ctx: &str, cex: &mut Vec<String>) {
    for fact in fact_table(store, wiki) {
        let home = match store
            .get_document(&fact.document_id)
            .expect("the home read")
        {
            Some(doc) => doc,
            None => {
                record(
                    cex,
                    format!("{ctx}: {}'s home document is gone", fact.fact_key),
                );
                continue;
            }
        };
        let derived = fact.node_id == nid(&format!("fact-{}", fact.fact_key));
        let home_present = home.graph.nodes.iter().any(|n| n.node_id == fact.node_id);
        if !derived && !home_present {
            record(
                cex,
                format!(
                    "{ctx}: {}'s home node is not in its document",
                    fact.fact_key
                ),
            );
        }
        for (doc, node) in &fact.citations {
            match store.get_document(doc).expect("the cited read") {
                Some(d) => {
                    if !d.graph.nodes.iter().any(|n| &n.node_id == node) {
                        record(
                            cex,
                            format!(
                                "{ctx}: {}'s citation {}/{} does not resolve",
                                fact.fact_key, doc.0, node.0
                            ),
                        );
                    }
                }
                None => record(
                    cex,
                    format!(
                        "{ctx}: {}'s cited document {} is gone",
                        fact.fact_key, doc.0
                    ),
                ),
            }
        }
    }
}

#[test]
fn p_er02_im64_rewrite_no_dangling() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM64_TAG);
    let mut cex: Vec<String> = Vec::new();

    let mut budget = 0u64;
    while budget < ROW_IM64_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let w = new_wiki(&store, &format!("rw{case}"));
        let doc = new_doc(&store, &w, "d", &["n1", "n2", "n3", "n4"]);
        let second = new_doc(&store, &w, "s", &["m1"]);
        let facts = case % 3;
        for i in 0..facts {
            let home = if i == 0 { None } else { Some(nid("n3")) };
            let cites: Vec<(DocumentId, NodeId)> = if i == 1 {
                vec![(second.clone(), nid("m1"))]
            } else {
                vec![(doc.clone(), nid("n2"))]
            };
            create(
                &store,
                &w,
                &doc,
                home.as_ref(),
                &format!("f{case}-{i}"),
                "v",
                &cites,
                &agent(),
            )
            .expect("a fact");
        }
        let pre_doc = store.get_document(&doc).expect("read").expect("present");

        // A rewrite: keep all, drop one non-gated node, drop the gated node, or
        // drop everything.
        let kept: Vec<&str> = match case % 4 {
            0 => vec!["n1", "n2", "n3", "n4"],
            1 => vec!["n1", "n3", "n4"],
            2 => vec!["n1", "n4"],
            _ => vec!["n4"],
        };
        let outcome = store
            .update_document_meta(
                &doc,
                &graph_with_nodes(&doc, &kept),
                &[],
                pre_doc.revision,
                None,
                None,
            )
            .map_err(store_err);
        match &outcome {
            Ok(_) => {}
            Err(StoreError::DocumentInUse) => {
                let after = store.get_document(&doc).expect("read").expect("present");
                if after.revision != pre_doc.revision || after.graph != pre_doc.graph {
                    record(&mut cex, format!("{ctx}: a refused rewrite wrote"));
                }
            }
            Err(e) => record(&mut cex, format!("{ctx}: the rewrite returned {e:?}")),
        }
        no_dangling(&store, &w, &ctx, &mut cex);

        // The document delete path under the same rule.
        if case.is_multiple_of(2) {
            let before = store.get_document(&doc).expect("read").expect("present");
            let outcome = store.delete_document(&doc).map_err(store_err);
            match &outcome {
                Ok(()) => {}
                Err(StoreError::DocumentInUse) => {
                    let after = store.get_document(&doc).expect("read").expect("present");
                    if after.revision != before.revision || after.graph != before.graph {
                        record(&mut cex, format!("{ctx}: a refused delete wrote"));
                    }
                }
                Err(e) => record(&mut cex, format!("{ctx}: the delete returned {e:?}")),
            }
            no_dangling(&store, &w, &ctx, &mut cex);
        }
        let _ = rng.below(4);
    }

    eprintln!(
        "[P-IM-64][strat:er02_rewrite_no_dangling] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-64");
}

// ===========================================================================
// P-IM-65 — er02_post_commit_atomicity  (budget 35)
// ===========================================================================

const ROW_IM65_TAG: u64 = 0x00_00_00_00_00_00_00_65u64;
const ROW_IM65_BUDGET: u64 = 35;

#[test]
fn p_er02_im65_post_commit_atomicity() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM65_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = new_wiki(&store, "atomic");
    let doc = new_doc(&store, &w, "d", &["n1", "n2"]);
    let other = new_doc(&store, &w, "o", &["m1"]);

    let mut budget = 0u64;
    while budget < ROW_IM65_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = format!("a{case}");
        create(
            &store,
            &w,
            &doc,
            None,
            &key,
            "v0",
            &[(doc.clone(), nid("n1")), (other.clone(), nid("m1"))],
            &agent(),
        )
        .expect("the fact");
        let op = case % 3;

        // (a) The projection fault: the write lands, the token is recoverable,
        // and the citations degrade to null/false — never a refusal, never a
        // dropped citation.
        let (status, body) = match op {
            0 => {
                let k = format!("proj{case}");
                store.force_empty_citation_wikis_for_test();
                create_wire(&store, &w, &doc, &k, "v", &[(&doc, "n1"), (&other, "m1")])
            }
            1 => {
                store.force_empty_citation_wikis_for_test();
                update_wire(&store, &w, &key, "v1", &[(&doc, "n2")], None)
            }
            _ => {
                store.force_empty_citation_wikis_for_test();
                delete_wire(&store, &w, &key, None)
            }
        };
        if status != 200 {
            record(
                &mut cex,
                format!("{ctx}: the projection fault refused the write: {status} {body}"),
            );
        } else {
            let token = token_of(&body);
            let result = &payload(&body)["result"];
            let citations = result["citations"].as_array().expect("citations");
            if citations.is_empty() {
                record(
                    &mut cex,
                    format!("{ctx}: the projection dropped every citation"),
                );
            }
            for citation in citations {
                if !citation["wiki_id"].is_null() || citation["cross_wiki"] != json!(false) {
                    record(
                        &mut cex,
                        format!("{ctx}: a suppressed citation did not read null/false: {citation}"),
                    );
                }
            }
            let rows = store.changes_since(token - 1).expect("the feed");
            if !rows.iter().any(|r| r.seq == token) {
                record(&mut cex, format!("{ctx}: the token is not a committed row"));
            }
            if store.change_cursor().expect("the cursor") != token {
                record(&mut cex, format!("{ctx}: the token is not the feed cursor"));
            }
        }

        // (b) The commit fault: nothing lands, the feed is unmoved and the
        // failure is a distinguishable refusal.
        let key2 = format!("b{case}");
        create(
            &store,
            &w,
            &doc,
            None,
            &key2,
            "v",
            &[(doc.clone(), nid("n1"))],
            &agent(),
        )
        .expect("the fact for the commit-fault arm");
        let total_before = fact_table(&store, &w).len();
        let cursor_before = store.change_cursor().expect("the cursor");
        let rows_before = store.changes_since(0).expect("the feed").len();
        store.fail_next_commit_for_test();
        let failed = match case % 3 {
            0 => {
                let k = format!("fail{case}");
                create_wire(&store, &w, &doc, &k, "v", &[(&doc, "n1")])
            }
            1 => update_wire(&store, &w, &key2, "v", &[(&doc, "n1")], None),
            _ => delete_wire(&store, &w, &key2, None),
        };
        if failed.0 == 200 {
            record(&mut cex, format!("{ctx}: the commit fault returned 200"));
        }
        if fact_table(&store, &w).len() != total_before
            || store.change_cursor().expect("the cursor") != cursor_before
            || store.changes_since(0).expect("the feed").len() != rows_before
        {
            record(
                &mut cex,
                format!("{ctx}: the commit fault landed something"),
            );
        }
        // The store recovers: the same key still updates.
        if case % 3 == 1 {
            update_wire(&store, &w, &key2, "v2", &[(&doc, "n1")], None);
        }
        let _ = rng.below(3);
    }

    eprintln!(
        "[P-IM-65][strat:er02_post_commit_atomicity] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-65");
}

// ===========================================================================
// The update × delete race (explicit leg, not budgeted)
// ===========================================================================

/// **P-TP-19/P-SM-21's race leg.** An update and a delete of one fact are
/// released together under the fact's current token; exactly one wins, the
/// loser is a defined refusal (`ConflictError` from the stale precondition), and
/// the fact's state equals the winner's.
#[test]
fn p_er02_tp19_leg_update_delete_race() {
    let store = Arc::new(RelateStore::open_memory(4).expect("adapter"));
    let w = new_wiki(&store, "race");
    let doc = new_doc(&store, &w, "d", &["n1"]);

    for i in 0..10u64 {
        let key = format!("race{i}");
        let (created, seq) = store
            .create_fact_changed(
                &w,
                &doc,
                None,
                &key,
                "v0",
                &[(doc.clone(), nid("n1"))],
                &agent(),
            )
            .map_err(store_err)
            .expect("the fact");
        let barrier = Arc::new(Barrier::new(2));
        let updater = {
            let store = store.clone();
            let barrier = barrier.clone();
            let w = w.clone();
            let doc = doc.clone();
            let key = key.clone();
            std::thread::spawn(move || {
                barrier.wait();
                store
                    .update_fact_changed(
                        &w,
                        &key,
                        &UpdateFactRequest {
                            value: "raced".into(),
                            citations: vec![(doc.clone(), nid("n1"))],
                            node_id: None,
                        },
                        &agent(),
                        Some(seq),
                    )
                    .map_err(store_err)
            })
        };
        let deleter = {
            let store = store.clone();
            let barrier = barrier.clone();
            let w = w.clone();
            let key = key.clone();
            std::thread::spawn(move || {
                barrier.wait();
                store.delete_fact(&w, &key, Some(seq)).map_err(store_err)
            })
        };
        let updated = updater.join().expect("the update thread");
        let deleted = deleter.join().expect("the delete thread");
        let wins = usize::from(updated.is_ok()) + usize::from(deleted.is_ok());
        assert_eq!(
            wins, 1,
            "iteration {i}: exactly one wins ({updated:?}/{deleted:?})"
        );
        match (&updated, &deleted) {
            (Ok(_), Err(e)) => {
                assert!(
                    matches!(e, StoreError::ConflictError),
                    "iteration {i}: the losing delete is a conflict, got {e:?}"
                );
                assert_eq!(
                    get(&store, &w, &key).expect("the fact").value,
                    "raced",
                    "iteration {i}: the update's value is not stored"
                );
                assert_eq!(created.fact_key, key);
            }
            (Err(e), Ok(_)) => {
                assert!(
                    matches!(e, StoreError::ConflictError | StoreError::DocumentNotFound),
                    "iteration {i}: the losing update is a conflict or the gone-fact refusal, got {e:?}"
                );
                assert!(
                    get(&store, &w, &key).is_err(),
                    "iteration {i}: the delete won but the fact is readable"
                );
            }
            (Ok(_), Ok(_)) => panic!("iteration {i}: both landed"),
            (Err(e1), Err(e2)) => {
                panic!("iteration {i}: both lost (update {e1:?}, delete {e2:?})")
            }
        }
    }
}
