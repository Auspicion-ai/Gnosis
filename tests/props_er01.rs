//! ER-01 fact read/create surface — EXECUTED property layer (PBT-gate artifact
//! #2, `R8b`).
//!
//! One `#[test]` per row of `docs/specs/er-01-property-register.md` (`P-SM-19`,
//! `P-SM-20`, `P-IM-60`, `P-IM-61`, `P-IM-62`, `P-IM-63`, `P-TP-16`,
//! `P-TP-17`). A hand-rolled deterministic **SplitMix64** PRNG (pinned seed — no
//! external crate, no proptest) drives each row; a genuinely-failing row FAILS
//! its `#[test]` with the retained minimal counterexamples (stop-after-5).
//!
//! ---------------------------------------------------------------------------
//! PINNED SEED (recorded in the file header and the report):
//!    BASE_SEED = 0xE201_5EED_0BAD_F00D
//! Every row derives its own instance seed as `BASE_SEED ^ ROW_TAG`.
//! ---------------------------------------------------------------------------
//!
//! Budget: ≤100 generated cases per row; per-row budgets sum to exactly **325**
//! (P-SM-19=50, P-SM-20=45, P-IM-60=40, P-IM-61=40, P-IM-62=45, P-IM-63=30,
//! P-TP-16=40, P-TP-17=35). stop-after-5 as in the landed layers.
//!
//! The `R8a` sub-legs this layer owns are explicit deterministic legs (NOT
//! charged to the generated budget): the **percent-encoded path segment**
//! (`p_er01_im63_leg_percent_encoded_path`), the **create × document-delete
//! race** (`p_er01_tp17_leg_create_document_delete_race`), and the change-kind
//! **census** (`p_er01_tp16_leg_change_kind_census`).
//!
//! **EXECUTED (2026-12-18): 325 generated cases; 6 rows HELD, 2 rows BROKEN** —
//! `P-TP-17` (finding **R8b-1**: the create × document-delete race leaves a
//! dangling home) and `P-IM-63` (finding **R8b-2**: a non-ASCII percent-encoded
//! key answers 404). Both were red **explicit legs**; the rows' generated corpora
//! held. A failing row is the finding, never a weakened test.
//!
//! **RE-EXECUTED (2026-12-18, `R8c`): 8/8 rows HELD.** The two findings above are
//! closed by the `R8c` fixes — `P-TP-17` by the store's fact/home serialization
//! lock plus the create's in-transaction home re-check, and `P-IM-63` by the
//! dispatcher's byte-then-UTF-8 percent decode (`src/relate/wire.rs`). No
//! assertion in this file moved; only the two legs' outcomes changed (red → green)
//! and the `R8b` records above stand as the dated history.
//!
//! The `R8b` pass itself modified no `src/` file, existing test file or spec.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Barrier};

use serde_json::{json, Value};

use gnosis::facts::{
    fact_effective_page, get_fact_view, list_facts_page, parse_fact_query, project_citations,
    FactReadQuery, FACT_PAGE_MAX,
};
use gnosis::relate::{wire_handle, PortStore, RelateStore, SpikeError};
use gnosis::{
    Authority, Authorship, AuthorshipSource, CreateDocumentRequest, DocState, DocumentId, Edge,
    EdgeKind, Fact, FactList, Graph, ListFactsFilter, Node, NodeId, NodeKind, StoreError,
    UpdateDocumentRequest, WikiId,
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

const BASE_SEED: u64 = 0xE201_5EED_0BAD_F00D;

// ---------------------------------------------------------------------------
// Fixtures (the ER-01 target's shapes) + store helpers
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
) -> Result<Fact, StoreError> {
    store
        .create_fact(wiki, doc, node, key, value, cites, &agent())
        .map_err(store_err)
}

#[allow(clippy::too_many_arguments)]
fn create_changed(
    store: &RelateStore,
    wiki: &WikiId,
    doc: &DocumentId,
    node: Option<&NodeId>,
    key: &str,
    value: &str,
    cites: &[(DocumentId, NodeId)],
) -> Result<(Fact, u64), StoreError> {
    store
        .create_fact_changed(wiki, doc, node, key, value, cites, &agent())
        .map_err(store_err)
}

fn get(store: &RelateStore, wiki: &WikiId, key: &str) -> Result<Fact, StoreError> {
    store.get_fact(wiki, key).map_err(store_err)
}

fn epoch(store: &RelateStore) -> u64 {
    store.engine().last_token().unwrap_or(0)
}

fn list_default() -> ListFactsFilter {
    ListFactsFilter {
        state: None,
        page: None,
        page_size: None,
        ..Default::default()
    }
}

fn list_opts(page: Option<u64>, page_size: Option<u64>) -> ListFactsFilter {
    ListFactsFilter {
        state: None,
        page,
        page_size,
        ..Default::default()
    }
}

fn all_facts(store: &RelateStore, wiki: &WikiId) -> FactList {
    store
        .list_facts(wiki, &list_default())
        .expect("the default list")
}

/// The full fact table by page-walking (page_size = 100, the maximum).
fn fact_table(store: &RelateStore, wiki: &WikiId) -> Vec<Fact> {
    let mut out = Vec::new();
    let mut page = 1u64;
    loop {
        let fl = store
            .list_facts(wiki, &list_opts(Some(page), Some(100)))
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

/// The PortStore twin of [`fact_table`] (the served read's facade).
async fn port_fact_table(store: &PortStore, wiki: &WikiId) -> Vec<Fact> {
    let mut out = Vec::new();
    let mut page = 1u64;
    loop {
        let fl = store
            .list_facts(wiki, &list_opts(Some(page), Some(100)))
            .await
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

fn create_rows_for(store: &RelateStore, key: &str) -> usize {
    store
        .changes_since(0)
        .expect("the feed")
        .into_iter()
        .filter(|row| {
            row.kind == "create_fact" && row.node_ids.iter().any(|n| n == &format!("fact-{key}"))
        })
        .count()
}

// ===========================================================================
// P-SM-19 — er01_wiki_home  (budget 50)
// ===========================================================================

const ROW_SM19_TAG: u64 = 0x00_00_00_00_00_00_00_19u64;
const ROW_SM19_BUDGET: u64 = 50;

#[test]
fn p_er01_sm19_wiki_home() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_SM19_TAG);
    let mut cex: Vec<String> = Vec::new();

    let a = new_wiki(&store, "A");
    let b = new_wiki(&store, "B");
    let doc_a = new_doc(&store, &a, "da", &["n1", "n2"]);
    let doc_b = new_doc(&store, &b, "db", &["m1", "m2"]);

    let mut budget = 0u64;
    while budget < ROW_SM19_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = match case % 4 {
            0 => format!("k{case}"),
            1 => format!("Key{case}").to_uppercase(),
            2 => format!("pad{case} "),
            _ => format!("long{case}{}", "x".repeat((case as usize) % 40)),
        };
        let foreign = case % 2 == 1;
        let (wiki, doc, cites) = if foreign {
            (&a, &doc_b, vec![(doc_b.clone(), nid("m1"))])
        } else {
            (&a, &doc_a, vec![(doc_a.clone(), nid("n1"))])
        };
        let before_total = all_facts(&store, &a).total;
        let before_epoch = epoch(&store);
        let outcome = create(&store, wiki, doc, None, &key, "v", &cites);
        match outcome {
            Ok(fact) => {
                if foreign {
                    record(&mut cex, format!("{ctx}: a foreign-wiki home was accepted"));
                }
                if fact.document_id != *doc {
                    record(
                        &mut cex,
                        format!("{ctx}: the home document is not the presented one"),
                    );
                }
                match get(&store, &a, &key) {
                    Ok(read) => {
                        if read.document_id != *doc {
                            record(&mut cex, format!("{ctx}: A read returns a foreign home"));
                        }
                    }
                    Err(e) => record(&mut cex, format!("{ctx}: the A read missed: {e:?}")),
                }
                if all_facts(&store, &b)
                    .items
                    .iter()
                    .any(|f| f.fact_key == key)
                {
                    record(&mut cex, format!("{ctx}: B returns A's fact"));
                }
                match get(&store, &b, &key) {
                    Err(_) => {}
                    Ok(f) => {
                        if f.document_id == *doc {
                            record(&mut cex, format!("{ctx}: B resolves A's home"));
                        }
                    }
                }
            }
            Err(e) => {
                if !foreign {
                    record(&mut cex, format!("{ctx}: a same-wiki create failed: {e:?}"));
                } else {
                    if !matches!(e, StoreError::ValidationError(_)) {
                        record(
                            &mut cex,
                            format!("{ctx}: a foreign home refused with {e:?}"),
                        );
                    }
                    if get(&store, &a, &key).is_ok() {
                        record(&mut cex, format!("{ctx}: a refused create left a fact"));
                    }
                    if all_facts(&store, &a).total != before_total || epoch(&store) != before_epoch
                    {
                        record(&mut cex, format!("{ctx}: a refused create wrote something"));
                    }
                }
            }
        }
        let _ = rng.below(4);
    }

    eprintln!(
        "[P-SM-19][strat:er01_wiki_home] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-SM-19");
}

// ===========================================================================
// P-SM-20 — er01_dedup_keys  (budget 45)
// ===========================================================================

const ROW_SM20_TAG: u64 = 0x00_00_00_00_00_00_00_20u64;
const ROW_SM20_BUDGET: u64 = 45;

#[test]
fn p_er01_sm20_dedup_keys() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_SM20_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = new_wiki(&store, "dedup");
    let doc = new_doc(&store, &w, "d", &["n1", "n2"]);
    let second = new_doc(&store, &w, "d2", &["m1"]);
    let mut keys: Vec<String> = Vec::new();
    for i in 0..5 {
        let key = format!("pre{i}");
        create_changed(
            &store,
            &w,
            &doc,
            None,
            &key,
            &format!("value {i}"),
            &[(doc.clone(), nid("n1"))],
        )
        .expect("a pre-seeded fact");
        keys.push(key);
    }

    let mut budget = 0u64;
    while budget < ROW_SM20_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = keys[rng.pick(keys.len())].clone();
        let pre = get(&store, &w, &key).expect("the pre-image");
        let rows_before = create_rows_for(&store, &key);
        let total_before = fact_table(&store, &w).len();
        let different_cites = if case.is_multiple_of(2) {
            vec![(second.clone(), nid("m1"))]
        } else {
            vec![(doc.clone(), nid("n2"))]
        };
        let err = create_changed(
            &store,
            &w,
            &doc,
            None,
            &key,
            &format!("duplicate {case}"),
            &different_cites,
        )
        .expect_err("a duplicate key must conflict");
        if !matches!(err, StoreError::ConflictError) {
            record(&mut cex, format!("{ctx}: the duplicate returned {err:?}"));
        }
        let after = get(&store, &w, &key).expect("the fact still exists");
        if after.value != pre.value
            || after.updated_at != pre.updated_at
            || fact_canon(&after) != fact_canon(&pre)
        {
            record(
                &mut cex,
                format!("{ctx}: the duplicate mutated the pre-image"),
            );
        }
        if fact_table(&store, &w).len() != total_before {
            record(&mut cex, format!("{ctx}: the duplicate added a row"));
        }
        let count = fact_table(&store, &w)
            .iter()
            .filter(|f| f.fact_key == key)
            .count();
        if count != 1 {
            record(&mut cex, format!("{ctx}: {count} rows carry the key"));
        }
        if create_rows_for(&store, &key) != rows_before {
            record(
                &mut cex,
                format!("{ctx}: the duplicate committed a change row"),
            );
        }
        // A key that differs only by a trailing space: observed to collide with
        // the unpadded key (the store's key equality ignores trailing
        // whitespace). The invariant is uniqueness, and a stricter equality does
        // not violate it, so this is a **shape note**, not a counterexample: the
        // pre-image must simply be untouched by the refused padded write.
        if case.is_multiple_of(7) {
            let spaced = format!("{key} ");
            let outcome = create(
                &store,
                &w,
                &doc,
                None,
                &spaced,
                "spaced",
                &[(doc.clone(), nid("n1"))],
            );
            if let Err(e) = outcome {
                if !matches!(e, StoreError::ConflictError) {
                    record(
                        &mut cex,
                        format!("{ctx}: a padded key refused with {e:?} (not a conflict)"),
                    );
                }
                if get(&store, &w, &key).expect("the pre-image").value != pre.value {
                    record(
                        &mut cex,
                        format!("{ctx}: the padded write mutated the pre-image"),
                    );
                }
            }
        }
    }

    eprintln!(
        "[P-SM-20][strat:er01_dedup_keys] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-SM-20");
}

/// **P-SM-20 explicit leg (not budgeted): the concurrent create.** Two threads
/// released together create the same key; exactly one commits and the other is
/// `ConflictError`, so exactly one fact and one change row exist.
#[test]
fn p_er01_sm20_leg_concurrent_create_one_wins() {
    let store = Arc::new(RelateStore::open_memory(4).expect("adapter"));
    let w = new_wiki(&store, "race");
    let doc = new_doc(&store, &w, "d", &["n1"]);
    for i in 0..5u64 {
        let key = format!("race{i}");
        let barrier = Arc::new(Barrier::new(2));
        let spawn = |value: &'static str| {
            let store = store.clone();
            let barrier = barrier.clone();
            let w = w.clone();
            let doc = doc.clone();
            let key = key.clone();
            std::thread::spawn(move || {
                barrier.wait();
                create_changed(
                    &store,
                    &w,
                    &doc,
                    None,
                    &key,
                    value,
                    &[(doc.clone(), nid("n1"))],
                )
            })
        };
        let first = spawn("one");
        let second = spawn("two");
        let one = first.join().expect("the first thread");
        let two = second.join().expect("the second thread");
        let wins = usize::from(one.is_ok()) + usize::from(two.is_ok());
        let conflicts = usize::from(matches!(one, Err(StoreError::ConflictError)))
            + usize::from(matches!(two, Err(StoreError::ConflictError)));
        assert_eq!(
            wins, 1,
            "iteration {i}: exactly one create wins ({one:?}/{two:?})"
        );
        assert_eq!(conflicts, 1, "iteration {i}: exactly one create conflicts");
        assert!(
            fact_table(&store, &w)
                .iter()
                .filter(|f| f.fact_key == key)
                .count()
                == 1,
            "iteration {i}: the race left a duplicate row"
        );
        let rows: Vec<String> = store
            .changes_since(0)
            .expect("the feed")
            .into_iter()
            .map(|r| format!("{}:{}:{:?}", r.seq, r.kind, r.node_ids))
            .collect();
        let cursor = store.change_cursor().expect("the cursor");
        assert_eq!(
            create_rows_for(&store, &key),
            1,
            "iteration {i}: the race committed one create row; feed={rows:?} cursor={cursor}"
        );
    }
}

// ===========================================================================
// P-IM-60 — er01_ground_cites  (budget 40)
// ===========================================================================

const ROW_IM60_TAG: u64 = 0x00_00_00_00_00_00_00_60u64;
const ROW_IM60_BUDGET: u64 = 40;

#[test]
fn p_er01_im60_ground_cites() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM60_TAG);
    let mut cex: Vec<String> = Vec::new();

    let a = new_wiki(&store, "A");
    let b = new_wiki(&store, "B");
    let doc = new_doc(&store, &a, "d", &["n1", "n2", "n3", "n4", "n5"]);
    let doc_b = new_doc(&store, &b, "db", &["m1"]);

    let mut budget = 0u64;
    while budget < ROW_IM60_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = format!("g{case}");
        let cites: Vec<(DocumentId, NodeId)> = match case % 5 {
            0 => vec![],
            1 => vec![(doc.clone(), nid("n1"))],
            2 => vec![
                (doc.clone(), nid("n1")),
                (doc.clone(), nid("n1")),
                (doc.clone(), nid("n2")),
            ],
            3 => vec![(doc.clone(), nid("ghost_node"))],
            _ => vec![(doc.clone(), nid("n3")), (doc_b.clone(), nid("m1"))],
        };
        let outcome = create(&store, &a, &doc, None, &key, "v", &cites);
        match outcome {
            Ok(fact) => {
                if cites.is_empty() {
                    record(
                        &mut cex,
                        format!("{ctx}: an empty citation set was accepted"),
                    );
                }
                let expected: Vec<(String, String)> = {
                    let mut unique: Vec<(DocumentId, NodeId)> = Vec::new();
                    for pair in &cites {
                        if !unique.contains(pair) {
                            unique.push(pair.clone());
                        }
                    }
                    canon(&unique)
                };
                if fact_canon(&fact) != expected {
                    record(
                        &mut cex,
                        format!(
                            "{ctx}: citations {:?} != deduped input {expected:?}",
                            fact_canon(&fact)
                        ),
                    );
                }
                if fact.citations.is_empty() {
                    record(
                        &mut cex,
                        format!("{ctx}: an accepted write has no citation"),
                    );
                }
                if get(&store, &a, &key).is_err() {
                    record(&mut cex, format!("{ctx}: the accepted fact is unreadable"));
                }
            }
            Err(e) => {
                let must_refuse =
                    cites.is_empty() || cites.iter().any(|(_, n)| n == &nid("ghost_node"));
                if !must_refuse {
                    record(
                        &mut cex,
                        format!("{ctx}: a valid citation set failed: {e:?}"),
                    );
                } else if !matches!(e, StoreError::ValidationError(_)) {
                    record(
                        &mut cex,
                        format!("{ctx}: a refused grounding returned {e:?}"),
                    );
                }
                if get(&store, &a, &key).is_ok() {
                    record(&mut cex, format!("{ctx}: a refused write committed a fact"));
                }
            }
        }

        // The replace (never append) leg on its own key.
        if case.is_multiple_of(10) {
            let rkey = format!("replace{case}");
            create(
                &store,
                &a,
                &doc,
                None,
                &rkey,
                "original",
                &[(doc.clone(), nid("n4")), (doc.clone(), nid("n5"))],
            )
            .expect("the original fact");
            let replacement = vec![(doc_b.clone(), nid("m1"))];
            store
                .update_fact(
                    &a,
                    &rkey,
                    &gnosis::UpdateFactRequest {
                        value: "replaced".into(),
                        citations: replacement.clone(),
                        node_id: None,
                    },
                    &agent(),
                )
                .map_err(store_err)
                .expect("the replacement");
            let after = get(&store, &a, &rkey).expect("the updated fact");
            if fact_canon(&after) != canon(&replacement) {
                record(
                    &mut cex,
                    format!(
                        "{ctx}: the update appended instead of replacing: {:?}",
                        fact_canon(&after)
                    ),
                );
            }
        }
        let _ = rng.below(5);
    }

    eprintln!(
        "[P-IM-60][strat:er01_ground_cites] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-60");
}

// ===========================================================================
// P-IM-61 — er01_read_projection  (budget 40)
// ===========================================================================

const ROW_IM61_TAG: u64 = 0x00_00_00_00_00_00_00_61u64;
const ROW_IM61_BUDGET: u64 = 40;

#[tokio::test]
async fn p_er01_im61_read_projection() {
    let store = PortStore::open_memory(2).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM61_TAG);
    let mut cex: Vec<String> = Vec::new();

    let a = store.create_wiki("A").await.expect("wiki A").wiki_id;
    let b = store.create_wiki("B").await.expect("wiki B").wiki_id;
    let doc_a = store
        .create_document(
            &a,
            CreateDocumentRequest {
                title: "da".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc a")
        .document_id;
    let doc_b = store
        .create_document(
            &b,
            CreateDocumentRequest {
                title: "db".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc b")
        .document_id;
    let second_a = store
        .create_document(
            &a,
            CreateDocumentRequest {
                title: "da2".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc a2")
        .document_id;
    for (doc, names) in [
        (&doc_a, vec!["n1", "n2"]),
        (&doc_b, vec!["m1"]),
        (&second_a, vec!["s1"]),
    ] {
        let current = store.get_document(doc).await.expect("read doc");
        store
            .update_document(
                doc,
                UpdateDocumentRequest {
                    base_revision: current.revision,
                    graph: graph_with_nodes(doc, &names),
                    title: None,
                    tags: None,
                },
            )
            .await
            .expect("seed nodes");
    }
    // Publish the second A document so the state filter has two classes.
    store.publish_document(&second_a).await.expect("publish");

    // A small population with mixed citation shapes.
    let population: Vec<(String, Vec<(DocumentId, NodeId)>)> = vec![
        ("same".into(), vec![(doc_a.clone(), nid("n1"))]),
        (
            "cross".into(),
            vec![(doc_a.clone(), nid("n1")), (doc_b.clone(), nid("m1"))],
        ),
        ("other-home".into(), vec![(second_a.clone(), nid("s1"))]),
        (
            "two-same".into(),
            vec![(doc_a.clone(), nid("n2")), (doc_b.clone(), nid("m1"))],
        ),
    ];
    for (key, cites) in &population {
        store
            .create_fact(&a, &doc_a, None, key, "v", cites, &agent())
            .await
            .expect("a population fact");
    }

    let mut budget = 0u64;
    while budget < ROW_IM61_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let (key, cites) = &population[rng.pick(population.len())];
        let view = get_fact_view(&store, &a, key)
            .await
            .expect("the served view");
        if view.fact_key != *key || view.document_id != doc_a.0 {
            record(&mut cex, format!("{ctx}: the view's identity moved"));
        }
        let unique_docs: Vec<DocumentId> = {
            let mut set = BTreeSet::new();
            for (d, _) in cites {
                set.insert(d.clone());
            }
            set.into_iter().collect()
        };
        let map = store
            .wiki_ids_for_documents(&unique_docs)
            .await
            .expect("the batched lookup");
        let expected = project_citations(&a, &map, cites);
        if view.citations != expected {
            record(
                &mut cex,
                format!("{ctx}: the projection disagrees with the batched answer"),
            );
        }
        if view.citations.len() != cites.len() {
            record(&mut cex, format!("{ctx}: a citation was dropped"));
        }
        for citation in &view.citations {
            let (expected_wiki, expected_cross) =
                match map.get(&DocumentId(citation.document_id.clone())) {
                    Some(w) => (Some(w.0.clone()), w.0 != a.0),
                    None => (None, false),
                };
            if citation.wiki_id != expected_wiki || citation.cross_wiki != expected_cross {
                record(
                    &mut cex,
                    format!("{ctx}: a citation's wiki/cross flag is wrong"),
                );
            }
        }
        // The missing-document shape (the corrupt-store case) never drops.
        let missing = project_citations(&a, &HashMap::new(), cites);
        if missing.len() != cites.len()
            || missing.iter().any(|c| c.wiki_id.is_some() || c.cross_wiki)
        {
            record(
                &mut cex,
                format!("{ctx}: a missing cited document did not read null/false"),
            );
        }

        // The filters agree with the hand-computed predicate.
        let by_home = store
            .list_facts(
                &a,
                &ListFactsFilter {
                    document_id: Some(doc_a.clone()),
                    page: Some(1),
                    page_size: Some(100),
                    ..Default::default()
                },
            )
            .await
            .expect("the home filter");
        let expected_home = port_fact_table(&store, &a)
            .await
            .iter()
            .filter(|f| f.document_id == doc_a)
            .count() as u64;
        if by_home.total != expected_home {
            record(&mut cex, format!("{ctx}: the home filter total is wrong"));
        }
        let by_cited = store
            .list_facts(
                &a,
                &ListFactsFilter {
                    cited_document_id: Some(doc_b.clone()),
                    page: Some(1),
                    page_size: Some(100),
                    ..Default::default()
                },
            )
            .await
            .expect("the reverse filter");
        let expected_cited = port_fact_table(&store, &a)
            .await
            .iter()
            .filter(|f| f.citations.iter().any(|(d, _)| d == &doc_b))
            .count() as u64;
        if by_cited.total != expected_cited {
            record(
                &mut cex,
                format!("{ctx}: the cited-document filter total is wrong"),
            );
        }
        let by_pair = store
            .list_facts(
                &a,
                &ListFactsFilter {
                    cited_document_id: Some(doc_b.clone()),
                    cited_node_id: Some(nid("m1")),
                    page: Some(1),
                    page_size: Some(100),
                    ..Default::default()
                },
            )
            .await
            .expect("the exact-pair filter");
        if by_pair.total != expected_cited {
            record(
                &mut cex,
                format!("{ctx}: the exact-pair filter total is wrong"),
            );
        }
        let published = store
            .list_facts(
                &a,
                &ListFactsFilter {
                    state: Some(DocState::Published),
                    page: Some(1),
                    page_size: Some(100),
                    ..Default::default()
                },
            )
            .await
            .expect("the state filter");
        if published.total != 0 {
            record(
                &mut cex,
                format!("{ctx}: a draft-home fact matched the published filter"),
            );
        }
    }

    // The query parser is total.
    let mut params = HashMap::new();
    params.insert("cited_node_id".to_string(), "n1".to_string());
    if parse_fact_query(&params).is_ok() {
        record(
            &mut cex,
            "cited_node_id without cited_document_id parsed".into(),
        );
    }
    let mut params = HashMap::new();
    params.insert("document_id".to_string(), String::new());
    if parse_fact_query(&params).is_ok() {
        record(&mut cex, "an empty document_id parsed".into());
    }
    let mut params = HashMap::new();
    params.insert("page".to_string(), "abc".to_string());
    if parse_fact_query(&params).is_ok() {
        record(&mut cex, "a non-numeric page parsed".into());
    }
    let mut params = HashMap::new();
    params.insert("unknown_param".to_string(), "x".to_string());
    if parse_fact_query(&params).is_err() {
        record(
            &mut cex,
            "an unknown query parameter was not ignored".into(),
        );
    }

    eprintln!(
        "[P-IM-61][strat:er01_read_projection] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-61");
}

// ===========================================================================
// P-IM-62 — er01_page_cursor  (budget 45)
// ===========================================================================

const ROW_IM62_TAG: u64 = 0x00_00_00_00_00_00_00_62u64;
const ROW_IM62_BUDGET: u64 = 45;

#[tokio::test]
async fn p_er01_im62_page_cursor() {
    let store = PortStore::open_memory(2).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM62_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = store.create_wiki("pages").await.expect("wiki").wiki_id;
    let doc = store
        .create_document(
            &w,
            CreateDocumentRequest {
                title: "d".into(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc")
        .document_id;
    let current = store.get_document(&doc).await.expect("read doc");
    store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph: graph_with_nodes(&doc, &["n1", "n2"]),
                title: None,
                tags: None,
            },
        )
        .await
        .expect("seed nodes");
    for i in 0..12 {
        store
            .create_fact(
                &w,
                &doc,
                None,
                &format!("f{i}"),
                "v",
                &[(doc.clone(), nid("n1"))],
                &agent(),
            )
            .await
            .expect("a fact");
    }
    let total = store
        .list_facts(&w, &list_default())
        .await
        .expect("the default list")
        .total;
    let full: BTreeSet<String> = {
        let mut set = BTreeSet::new();
        let mut page = 1u64;
        loop {
            let page_body = list_facts_page(
                &store,
                &w,
                FactReadQuery {
                    page: Some(page),
                    page_size: Some(FACT_PAGE_MAX),
                    ..Default::default()
                },
            )
            .await
            .expect("a page");
            let empty = page_body.items.is_empty();
            for item in page_body.items {
                set.insert(item.fact_key);
            }
            if empty || page > 100 {
                break;
            }
            page += 1;
        }
        set
    };
    if full.len() as u64 != total {
        record(
            &mut cex,
            "the reference walk does not match the total".into(),
        );
    }

    let mut budget = 0u64;
    while budget < ROW_IM62_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let page_size = [1u64, 5, 100][rng.pick(3)];
        // A full walk: every fact exactly once, the total stable.
        let mut walked: Vec<String> = Vec::new();
        let mut page = 1u64;
        loop {
            let body = list_facts_page(
                &store,
                &w,
                FactReadQuery {
                    page: Some(page),
                    page_size: Some(page_size),
                    ..Default::default()
                },
            )
            .await
            .expect("a page");
            if body.total != total {
                record(&mut cex, format!("{ctx}: a page's total moved"));
            }
            if body.page != page || body.page_size != page_size {
                record(&mut cex, format!("{ctx}: the page echo moved"));
            }
            let empty = body.items.is_empty();
            for item in body.items {
                walked.push(item.fact_key);
            }
            if empty || page > 1000 {
                break;
            }
            page += 1;
        }
        let unique: BTreeSet<&String> = walked.iter().collect();
        if walked.len() != unique.len() || unique.len() as u64 != total {
            record(
                &mut cex,
                format!("{ctx}: the page walk is not lossless/exhaustive"),
            );
        }
        // Identical calls are identical.
        let first = list_facts_page(
            &store,
            &w,
            FactReadQuery {
                page: Some(1),
                page_size: Some(page_size),
                ..Default::default()
            },
        )
        .await
        .expect("page 1");
        let again = list_facts_page(
            &store,
            &w,
            FactReadQuery {
                page: Some(1),
                page_size: Some(page_size),
                ..Default::default()
            },
        )
        .await
        .expect("page 1 again");
        if first.items != again.items || first.cursor != again.cursor {
            record(&mut cex, format!("{ctx}: two identical page reads differ"));
        }
        // The cursor continues while the commit is the same, and restarts on a
        // changed one; a malformed/foreign token restarts at 1 (no error).
        let watermark: u64 = first
            .watermark
            .parse()
            .expect("the watermark is a decimal string");
        let expected_next = format!("{}:{}", watermark, 2);
        if first.cursor != expected_next {
            record(
                &mut cex,
                format!("{ctx}: the cursor is not <commit>:<next page>"),
            );
        }
        let continued = list_facts_page(
            &store,
            &w,
            FactReadQuery {
                page: Some(1),
                cursor: Some(first.cursor.clone()),
                page_size: Some(page_size),
                ..Default::default()
            },
        )
        .await
        .expect("the continued page");
        if continued.page != 2 {
            record(
                &mut cex,
                format!("{ctx}: a matching cursor did not continue"),
            );
        }
        for stale in [
            format!("{}:3", watermark.wrapping_sub(1)),
            "not-a-token".to_string(),
            format!("{}:nope", watermark),
        ] {
            let restarted = list_facts_page(
                &store,
                &w,
                FactReadQuery {
                    page: Some(3),
                    cursor: Some(stale.clone()),
                    page_size: Some(page_size),
                    ..Default::default()
                },
            )
            .await
            .expect("a stale cursor is not an error");
            if restarted.page != 1 {
                record(
                    &mut cex,
                    format!("{ctx}: a stale cursor {stale} did not restart"),
                );
            }
        }
        if fact_effective_page(Some(&format!("{watermark}:4")), 1, watermark) != 4
            || fact_effective_page(Some(&format!("{}:4", watermark + 1)), 1, watermark) != 1
            || fact_effective_page(Some("garbage"), 9, watermark) != 1
            || fact_effective_page(None, 7, watermark) != 7
        {
            record(
                &mut cex,
                format!("{ctx}: the pure cursor rule is not total"),
            );
        }
        // Bounds and the u64 page.
        for (p, ps) in [(0u64, 20u64), (1, 0), (1, 101)] {
            if list_facts_page(
                &store,
                &w,
                FactReadQuery {
                    page: Some(p),
                    page_size: Some(ps),
                    ..Default::default()
                },
            )
            .await
            .is_ok()
            {
                record(
                    &mut cex,
                    format!("{ctx}: page {p}/pageSize {ps} was not refused"),
                );
            }
        }
        let boundary = list_facts_page(
            &store,
            &w,
            FactReadQuery {
                page: Some(u64::MAX),
                page_size: Some(100),
                ..Default::default()
            },
        )
        .await;
        match boundary {
            Ok(body) => {
                if !body.items.is_empty() || body.total != total {
                    record(&mut cex, format!("{ctx}: a u64 page is not total"));
                }
            }
            Err(e) => record(&mut cex, format!("{ctx}: a u64 page errored: {e:?}")),
        }
    }

    // A fact write advances the watermark.
    let before = list_facts_page(&store, &w, FactReadQuery::default())
        .await
        .expect("the watermark")
        .watermark
        .parse::<u64>()
        .expect("decimal");
    store
        .create_fact(
            &w,
            &doc,
            None,
            "watermark",
            "v",
            &[(doc.clone(), nid("n2"))],
            &agent(),
        )
        .await
        .expect("a create");
    let after = list_facts_page(&store, &w, FactReadQuery::default())
        .await
        .expect("the watermark")
        .watermark
        .parse::<u64>()
        .expect("decimal");
    if after <= before {
        record(
            &mut cex,
            "the fact write did not advance the watermark".into(),
        );
    }

    eprintln!(
        "[P-IM-62][strat:er01_page_cursor] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-62");
}

// ===========================================================================
// P-IM-63 — er01_key_grammar  (budget 30)
// ===========================================================================

const ROW_IM63_TAG: u64 = 0x00_00_00_00_00_00_00_63u64;
const ROW_IM63_BUDGET: u64 = 30;

#[test]
fn p_er01_im63_key_grammar() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_IM63_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = new_wiki(&store, "keys");
    let doc = new_doc(&store, &w, "d", &["n1", "n2"]);

    let blanks = ["", " ", "\t", "   ", " \t "];
    let mut budget = 0u64;
    while budget < ROW_IM63_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let blank = blanks[rng.pick(blanks.len())];
        let epoch_before = epoch(&store);
        // A blank key on create.
        let err = create(
            &store,
            &w,
            &doc,
            None,
            blank,
            "v",
            &[(doc.clone(), nid("n1"))],
        )
        .expect_err("a blank key must be refused");
        if !matches!(err, StoreError::ValidationError(_)) {
            record(&mut cex, format!("{ctx}: a blank key returned {err:?}"));
        }
        // A blank value on create.
        let key = format!("k{case}");
        let err = create(
            &store,
            &w,
            &doc,
            None,
            &key,
            blank,
            &[(doc.clone(), nid("n1"))],
        )
        .expect_err("a blank value must be refused");
        if !matches!(err, StoreError::ValidationError(_)) {
            record(&mut cex, format!("{ctx}: a blank value returned {err:?}"));
        }
        if get(&store, &w, &key).is_ok() {
            record(&mut cex, format!("{ctx}: a refused write left a fact"));
        }
        if epoch(&store) != epoch_before {
            record(
                &mut cex,
                format!("{ctx}: a refused write moved the commit epoch"),
            );
        }
        // A blank value on update.
        create(
            &store,
            &w,
            &doc,
            None,
            &key,
            "valid",
            &[(doc.clone(), nid("n1"))],
        )
        .expect("a valid fact");
        let pre = get(&store, &w, &key).expect("the pre-image");
        let err = store
            .update_fact(
                &w,
                &key,
                &gnosis::UpdateFactRequest {
                    value: blank.to_string(),
                    citations: vec![(doc.clone(), nid("n1"))],
                    node_id: None,
                },
                &agent(),
            )
            .map_err(store_err)
            .expect_err("a blank update value must be refused");
        if !matches!(err, StoreError::ValidationError(_)) {
            record(&mut cex, format!("{ctx}: a blank update returned {err:?}"));
        }
        let after = get(&store, &w, &key).expect("the fact survives");
        if after.value != pre.value || fact_canon(&after) != fact_canon(&pre) {
            record(&mut cex, format!("{ctx}: a blank update mutated the fact"));
        }
        // A non-blank but padded value is a value (verbatim, no trimming claim).
        create(
            &store,
            &w,
            &doc,
            None,
            &format!("pad{case}"),
            " a ",
            &[(doc.clone(), nid("n1"))],
        )
        .expect("a padded non-blank value is accepted");
    }

    eprintln!(
        "[P-IM-63][strat:er01_key_grammar] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-IM-63");
}

/// **P-IM-63 explicit leg (not budgeted): the key as a percent-encoded URL path
/// segment.** A key containing `/`, a space and a non-ASCII char is legal; the
/// action routes decode its percent-encoded form and address the same fact.
/// **This leg was P-IM-63's red cell in `R8b`** (finding **R8b-2**: the
/// dispatcher's percent-decode pushed each byte as a `char`, so a multi-byte
/// UTF-8 key became mojibake and the route answered 404). **Green since `R8c`:
/// the decode collects bytes and converts once (`String::from_utf8_lossy`), so
/// `%C3%BC` addresses the fact whose key is `ü`; the assertion is unchanged.**
#[test]
fn p_er01_im63_leg_percent_encoded_path() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let w = new_wiki(&store, "encoded");
    let doc = new_doc(&store, &w, "d", &["n1"]);
    let mut cex: Vec<String> = Vec::new();

    for key in ["a/b", "a b", "a%20b", "\u{fc}"] {
        if let Err(e) = create(
            &store,
            &w,
            &doc,
            None,
            key,
            "v",
            &[(doc.clone(), nid("n1"))],
        ) {
            record(&mut cex, format!("the key {key:?} was not accepted: {e:?}"));
            continue;
        }

        let encoded = percent_encode(key);
        let body = json!({
            "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
            "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
            "payload": {"method": "updateFact", "args": {
                "caller": "prop",
                "authorship": {"source": "Agent", "authority": "HumanSenior"},
                "wikiId": w.0,
                "value": "updated",
                "citations": [{"documentId": doc.0, "nodeId": "n1"}],
            }},
        })
        .to_string();
        let response = wire_handle(
            &store,
            "POST",
            &format!("/graph/facts/{encoded}/update"),
            &body,
        );
        if response.status != 200 {
            record(
                &mut cex,
                format!(
                    "the percent-encoded update did not address {key:?} (path {encoded}): {} {}",
                    response.status, response.body
                ),
            );
            continue;
        }
        let value: Value = serde_json::from_str(&response.body).expect("the envelope");
        if value["payload"]["result"]["fact_key"] != json!(key) {
            record(
                &mut cex,
                format!(
                    "the served view's key {:?} != {key:?}",
                    value["payload"]["result"]["fact_key"]
                ),
            );
        }

        let delete_body = json!({
            "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
            "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
            "payload": {"method": "deleteFact", "args": {"caller": "prop", "wikiId": w.0}},
        })
        .to_string();
        let deleted = wire_handle(
            &store,
            "POST",
            &format!("/graph/facts/{encoded}/delete"),
            &delete_body,
        );
        if deleted.status != 200 {
            record(
                &mut cex,
                format!(
                    "the percent-encoded delete did not address {key:?}: {} {}",
                    deleted.status, deleted.body
                ),
            );
            continue;
        }
        if get(&store, &w, key).is_ok() {
            record(&mut cex, format!("{key:?}: the fact survived its delete"));
        }
    }
    // An empty path segment is the router's 404, never a decoded mutation.
    let empty = wire_handle(
        &store,
        "POST",
        "/graph/facts//update",
        &json!({
            "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
            "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
            "payload": {"method": "updateFact", "args": {"caller": "p", "wikiId": w.0}},
        })
        .to_string(),
    );
    if empty.status != 404 {
        record(&mut cex, "the empty path segment was not a 404".into());
    }

    finisher(&cex, "P-IM-63 (percent-encoded path segment leg)");
}

fn percent_encode(key: &str) -> String {
    let mut out = String::new();
    for byte in key.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

// ===========================================================================
// P-TP-16 — er01_create_row  (budget 40)
// ===========================================================================

const ROW_TP16_TAG: u64 = 0x00_00_00_00_00_00_00_16u64;
const ROW_TP16_BUDGET: u64 = 40;

#[test]
fn p_er01_tp16_create_row() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_TP16_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = new_wiki(&store, "tokens");
    let doc = new_doc(&store, &w, "d", &["n1", "n2"]);

    let mut budget = 0u64;
    while budget < ROW_TP16_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = format!("t{case}");
        match create_changed(
            &store,
            &w,
            &doc,
            None,
            &key,
            "v",
            &[(doc.clone(), nid("n1"))],
        ) {
            Ok((fact, seq)) => {
                if fact.node_id != nid(&format!("fact-{key}")) {
                    record(&mut cex, format!("{ctx}: the derived home moved"));
                }
                let rows = store.changes_since(seq - 1).expect("the feed");
                let row = rows.iter().find(|r| r.seq == seq);
                match row {
                    Some(row) => {
                        if row.kind != "create_fact" {
                            record(&mut cex, format!("{ctx}: the row kind is {:?}", row.kind));
                        }
                        if row.wiki_id.as_deref() != Some(w.0.as_str()) {
                            record(&mut cex, format!("{ctx}: the row is not wiki-scoped"));
                        }
                        if row.node_ids != vec![fact.node_id.0.clone()] {
                            record(&mut cex, format!("{ctx}: the row names the wrong home"));
                        }
                    }
                    None => record(&mut cex, format!("{ctx}: the token has no row")),
                }
                if store.change_cursor().expect("the cursor") != seq {
                    record(&mut cex, format!("{ctx}: the token is not the feed cursor"));
                }
                if get(&store, &w, &key).expect("the read").value != "v" {
                    record(
                        &mut cex,
                        format!("{ctx}: the response is not the stored fact"),
                    );
                }
            }
            Err(e) => record(&mut cex, format!("{ctx}: an accepted create failed: {e:?}")),
        }
        // A duplicate is a 409 with no token and no row.
        let rows_before = store.changes_since(0).expect("the feed").len();
        let err = create_changed(
            &store,
            &w,
            &doc,
            None,
            &key,
            "dup",
            &[(doc.clone(), nid("n2"))],
        )
        .expect_err("a duplicate must refuse");
        if !matches!(err, StoreError::ConflictError) {
            record(&mut cex, format!("{ctx}: the duplicate returned {err:?}"));
        }
        if store.changes_since(0).expect("the feed").len() != rows_before {
            record(&mut cex, format!("{ctx}: the duplicate wrote a row"));
        }
        let _ = rng.below(3);
    }

    // A refused create (blank key / empty citations) writes nothing.
    for (i, (key, cites)) in [
        ("".to_string(), vec![(doc.clone(), nid("n1"))]),
        ("emptycites".to_string(), vec![]),
        ("unresolved".to_string(), vec![(doc.clone(), nid("ghost"))]),
    ]
    .into_iter()
    .enumerate()
    {
        let total_before = fact_table(&store, &w).len();
        let cursor_before = store.change_cursor().expect("the cursor");
        let err = create_changed(&store, &w, &doc, None, &key, "v", &cites)
            .expect_err("the create must refuse");
        assert!(
            matches!(err, StoreError::ValidationError(_)),
            "refusal {i} is a validation refusal: {err:?}"
        );
        assert_eq!(
            fact_table(&store, &w).len(),
            total_before,
            "refusal {i} committed a fact"
        );
        assert_eq!(
            store.change_cursor().expect("the cursor"),
            cursor_before,
            "refusal {i} moved the feed"
        );
    }

    // A forced commit failure leaves no fact and no row.
    let total_before = fact_table(&store, &w).len();
    let cursor_before = store.change_cursor().expect("the cursor");
    store.fail_next_commit_for_test();
    let forced = create_changed(
        &store,
        &w,
        &doc,
        None,
        "forced",
        "v",
        &[(doc.clone(), nid("n1"))],
    );
    if forced.is_ok() {
        record(&mut cex, "a forced commit failure was accepted".into());
    }
    if fact_table(&store, &w).len() != total_before {
        record(&mut cex, "a forced failure left a fact".into());
    }
    if store.change_cursor().expect("the cursor") != cursor_before {
        record(&mut cex, "a forced failure moved the feed".into());
    }
    // The next create succeeds with the next seq.
    let recovered = create_changed(
        &store,
        &w,
        &doc,
        None,
        "recovered",
        "v",
        &[(doc.clone(), nid("n2"))],
    )
    .expect("the store recovers");
    if store.change_cursor().expect("the cursor") != recovered.1 {
        record(&mut cex, "the recovered token is not the cursor".into());
    }

    eprintln!(
        "[P-TP-16][strat:er01_create_row] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-TP-16");
}

/// **P-TP-16 explicit leg (not budgeted): the change-kind census.** The closed
/// `/changes` kind set is 21 tokens (the contract's 20 + `delete_fact`); every
/// kind the fact lifecycle emits is one of them, and the three fact kinds are
/// the observed fact set. The live `router()` registration count (30) and the
/// closed-set *membership table* are not reachable from the property layer.
#[test]
fn p_er01_tp16_leg_change_kind_census() {
    let closed: BTreeSet<&str> = [
        "create_document",
        "update_document",
        "delete_document",
        "publish_document",
        "unpublish_document",
        "archive_document",
        "create_wiki",
        "add_triple",
        "declare_community",
        "update_community_summary",
        "set_reference_state",
        "resolve_entities",
        "merge_facts",
        "create_fact",
        "update_fact",
        "propose_candidate_fact",
        "re_sync_embed",
        "re_derive_community",
        "propagate_fact_staleness",
        "propagate_archived_target",
        "delete_fact",
    ]
    .into_iter()
    .collect();
    assert_eq!(closed.len(), 21, "the closed kind set is 21 tokens");

    let store = RelateStore::open_memory(4).expect("adapter");
    let w = new_wiki(&store, "census");
    let doc = new_doc(&store, &w, "d", &["n1"]);
    let (_, create_seq) = create_changed(
        &store,
        &w,
        &doc,
        None,
        "c",
        "v",
        &[(doc.clone(), nid("n1"))],
    )
    .expect("a create");
    let (_, update_seq) = store
        .update_fact_changed(
            &w,
            "c",
            &gnosis::UpdateFactRequest {
                value: "v2".into(),
                citations: vec![(doc.clone(), nid("n1"))],
                node_id: None,
            },
            &agent(),
            None,
        )
        .map_err(store_err)
        .expect("an update");
    let (_, delete_seq) = store
        .delete_fact(&w, "c", None)
        .map_err(store_err)
        .expect("a delete");
    let observed: Vec<String> = store
        .changes_since(create_seq - 1)
        .expect("the feed")
        .into_iter()
        .map(|row| row.kind)
        .collect();
    assert_eq!(
        observed,
        vec!["create_fact", "update_fact", "delete_fact"],
        "the fact lifecycle emits exactly its three kinds"
    );
    assert_eq!(
        update_seq + 1,
        delete_seq,
        "the three rows are consecutive commits"
    );
    for kind in &observed {
        assert!(
            closed.contains(kind.as_str()),
            "a kind outside the closed set: {kind}"
        );
    }
}

// ===========================================================================
// P-TP-17 — er01_home_node  (budget 35)
// ===========================================================================

const ROW_TP17_TAG: u64 = 0x00_00_00_00_00_00_00_17u64;
const ROW_TP17_BUDGET: u64 = 35;

#[test]
fn p_er01_tp17_home_node() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_TP17_TAG);
    let mut cex: Vec<String> = Vec::new();

    let w = new_wiki(&store, "homes");
    let doc = new_doc(&store, &w, "d", &["n1", "n2", "n3"]);
    let other = new_doc(&store, &w, "other", &["m1"]);

    let mut budget = 0u64;
    while budget < ROW_TP17_BUDGET && cex.len() < 5 {
        let case = budget;
        budget += 1;
        let ctx = format!("case {case}");
        let key = format!("h{case}");
        match case % 3 {
            0 => {
                let home = ["n1", "n2", "n3"][rng.pick(3)];
                let (fact, seq) = create_changed(
                    &store,
                    &w,
                    &doc,
                    Some(&nid(home)),
                    &key,
                    "v",
                    &[(doc.clone(), nid("n1"))],
                )
                .expect("a presented home resolves");
                if fact.node_id != nid(home) {
                    record(
                        &mut cex,
                        format!("{ctx}: the home is not the presented node"),
                    );
                }
                let row = store
                    .changes_since(seq - 1)
                    .expect("the feed")
                    .into_iter()
                    .find(|r| r.seq == seq)
                    .expect("the row");
                if row.node_ids != vec![home.to_string()] {
                    record(&mut cex, format!("{ctx}: the row names the wrong home"));
                }
            }
            1 => {
                let (fact, _) = create_changed(
                    &store,
                    &w,
                    &doc,
                    None,
                    &key,
                    "v",
                    &[(doc.clone(), nid("n1"))],
                )
                .expect("the derived home");
                if fact.node_id != nid(&format!("fact-{key}")) {
                    record(&mut cex, format!("{ctx}: the derived home moved"));
                }
            }
            _ => {
                // A node of another document is refused; nothing is written.
                let before = fact_table(&store, &w).len();
                let cursor_before = store.change_cursor().expect("the cursor");
                let err = create_changed(
                    &store,
                    &w,
                    &doc,
                    Some(&nid("m1")),
                    &key,
                    "v",
                    &[(doc.clone(), nid("n1"))],
                )
                .expect_err("a foreign-document home must refuse");
                if !matches!(err, StoreError::ValidationError(_)) {
                    record(&mut cex, format!("{ctx}: a foreign home returned {err:?}"));
                }
                if get(&store, &w, &key).is_ok()
                    || fact_table(&store, &w).len() != before
                    || store.change_cursor().expect("the cursor") != cursor_before
                {
                    record(&mut cex, format!("{ctx}: a refused home wrote something"));
                }
                let _ = &other;
            }
        }
    }

    eprintln!(
        "[P-TP-17][strat:er01_home_node] generated cases: {} HELD={}",
        budget,
        cex.is_empty()
    );
    finisher(&cex, "P-TP-17");
}

/// **P-TP-17 explicit leg (not budgeted): fact create × document delete.** Each
/// iteration seeds a fresh home document in its own wiki, releases a create and
/// a delete of that document together, and checks the two defined winners. A
/// third outcome — **both land** — is a counterexample: the fact then carries a
/// home document that no longer exists (the dangling-home shape the R8a pass
/// could not drive). **This leg was P-TP-17's red cell in `R8b`** (finding
/// **R8b-1**, 5/5 retained iterations); **green since `R8c`** — the store's
/// `fact_home_lock` serializes the create/update write paths against the
/// delete/rewrite fact gates, and the create re-checks its home inside its own
/// transaction. The assertion is unchanged.
#[test]
fn p_er01_tp17_leg_create_document_delete_race() {
    let store = Arc::new(RelateStore::open_memory(4).expect("adapter"));
    let mut cex: Vec<String> = Vec::new();
    for i in 0..20u64 {
        let w = new_wiki(&store, &format!("race{i}"));
        let doc = new_doc(&store, &w, "d", &["n1"]);
        let barrier = Arc::new(Barrier::new(2));
        let creator = {
            let store = store.clone();
            let barrier = barrier.clone();
            let w = w.clone();
            let doc = doc.clone();
            let key = format!("r{i}");
            std::thread::spawn(move || {
                barrier.wait();
                create_changed(
                    &store,
                    &w,
                    &doc,
                    None,
                    &key,
                    "v",
                    &[(doc.clone(), nid("n1"))],
                )
            })
        };
        let deleter = {
            let store = store.clone();
            let barrier = barrier.clone();
            let doc = doc.clone();
            std::thread::spawn(move || {
                barrier.wait();
                store.delete_document(&doc).map_err(store_err)
            })
        };
        let created = creator.join().expect("the create thread");
        let deleted = deleter.join().expect("the delete thread");

        match (&created, &deleted) {
            (Ok((fact, seq)), Err(e)) => {
                // The create won; the delete must be the pinned gate refusal.
                if !matches!(e, StoreError::DocumentInUse) {
                    record(
                        &mut cex,
                        format!("iteration {i}: the losing delete is {e:?}, not DocumentInUse"),
                    );
                }
                if store
                    .changes_since(seq - 1)
                    .expect("the feed")
                    .into_iter()
                    .filter(|r| r.seq == *seq && r.kind == "create_fact")
                    .count()
                    != 1
                {
                    record(
                        &mut cex,
                        format!("iteration {i}: the create row is missing"),
                    );
                }
                match get(&store, &w, &fact.fact_key) {
                    Ok(read) => {
                        if read.document_id != doc {
                            record(&mut cex, format!("iteration {i}: the home moved"));
                        }
                    }
                    Err(e) => record(
                        &mut cex,
                        format!("iteration {i}: the won create's fact is unreadable: {e:?}"),
                    ),
                }
            }
            (Err(e), Ok(())) => {
                // The delete won; the create must have been refused and landed
                // nothing (no fact, no create row).
                if !matches!(
                    e,
                    StoreError::ValidationError(_) | StoreError::DocumentNotFound
                ) {
                    record(
                        &mut cex,
                        format!("iteration {i}: the losing create is {e:?}, not a refusal"),
                    );
                }
                if get(&store, &w, &format!("r{i}")).is_ok() {
                    record(
                        &mut cex,
                        format!("iteration {i}: the losing create left a fact"),
                    );
                }
                if store
                    .changes_since(0)
                    .expect("the feed")
                    .into_iter()
                    .filter(|r| {
                        r.kind == "create_fact"
                            && r.node_ids.iter().any(|n| n == &format!("fact-r{i}"))
                    })
                    .count()
                    != 0
                {
                    record(
                        &mut cex,
                        format!("iteration {i}: the losing create wrote a row"),
                    );
                }
            }
            (Ok(_), Ok(())) => {
                // Both landed: the fact's home document is gone. Record the
                // evidence (the row is broken, not the test).
                let home = store.get_document(&doc).expect("the home read");
                let fact = get(&store, &w, &format!("r{i}")).expect("the fact landed");
                record(
                    &mut cex,
                    format!(
                        "iteration {i}: both landed — the fact {}/{}'s home document exists: {}, \
                         its change row committed: {}",
                        fact.fact_key,
                        fact.node_id.0,
                        home.is_some(),
                        store
                            .changes_since(0)
                            .expect("the feed")
                            .iter()
                            .any(|r| r.kind == "create_fact")
                    ),
                );
            }
            (Err(e1), Err(e2)) => {
                record(
                    &mut cex,
                    format!("iteration {i}: both lost (create {e1:?}, delete {e2:?}) — no defined winner"),
                );
            }
        }
        if cex.len() >= 5 {
            break;
        }
    }
    finisher(&cex, "P-TP-17");
}
