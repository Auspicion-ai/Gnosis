//! The commit-batched-writes surface — EXECUTED property layer
//! (`tests/props_batch.rs`, the C6 blind/PBT extension).
//!
//! One `#[test]` per row of this file's own register. Each row is a real
//! observable property check driven by a hand-rolled deterministic
//! **SplitMix64** PRNG (pinned seed — no external crate), in the landed
//! `props_*.rs` idiom: a genuinely-failing row FAILS its `#[test]` with the
//! retained minimal counterexamples (stop-after-5).
//!
//! ---------------------------------------------------------------------------
//! PINNED SEED (recorded here and in the report):
//!    BASE_SEED = 0x0A17_0A17_0A17_5EED
//! Every row derives its own instance seed as `BASE_SEED ^ ROW_TAG`.
//! ---------------------------------------------------------------------------
//!
//! Property register (this file). Σ caps = **78** (≤ 100 per row as the landed
//! layers pin; every case is a fresh in-memory store so the suite stays fast on
//! a memory-tight box).
//!
//! | id | property | clause | cap |
//! | --- | --- | --- | --- |
//! | `P-BW-1` | **atomicity** — every op's effect is visible or none is | §14.10 cl. 3, review §3 item 1 | 20 |
//! | `P-BW-2` | **token monotonicity** — `commitTokens` strictly increase across row-writing ops in op order; `cursor` == the last written row's seq | §14.10 cl. 4, review §12.1 | 20 |
//! | `P-BW-3` | **dry-run equivalence** — `valid`/`results` equal the committed run; nothing is written | §14.10 cl. 6, C4b/L7/L8 | 16 |
//! | `P-BW-4` | **precondition symmetry** — a re-derived chain succeeds; a replayed stale batch deterministically `409`s | §14.10 cl. 5, review §12.1 | 12 |
//! | `P-BW-5` | **rollback idempotence** — a failed batch leaves the feed and the next-issued token exactly as they were | §14.10 cl. 5, review §5 | 10 |
//!
//! Derived from the contract ALONE (`engine-wire-contract.md` §14.10,
//! `commit-batched-writes-review.md` §3–§6/§12). `src/` and
//! `tests/batched_writes.rs` were NOT read.
//!
//! **Interpretations recorded for C6 (the contract leaves these open):**
//! 1. The preview-equals-commit equality (C4b/L8) is asserted over the op
//!    effects, not over the engine clock or over engine-assigned ids: the live
//!    `updated_at`/`created_at`/`at` timestamps are stripped before comparison
//!    (a preview and the later real run can straddle a clock tick). `P-BW-3`'s
//!    generator creates no new documents, so no engine-assigned id is compared.
//! 2. `P-BW-4` reads review §12.1's chaining rule literally: a presented token
//!    that no longer equals the fact's `last_seq` is a `409 conflict` with
//!    nothing applied; a token re-derived from the previous run's response is
//!    the success case. Both halves are asserted, not chosen between.

use serde_json::{json, Value};

use gnosis::ontology::OntologyEntity;
use gnosis::relate::{wire_handle, RelateStore, WireResponse};
use gnosis::{
    DocumentId, Edge, EdgeKind, Graph, ListDocumentsFilter, ListFactsFilter, Node, NodeId,
    NodeKind, WikiId,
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

const BASE_SEED: u64 = 0x0A17_0A17_0A17_5EED;

const ROW_1_TAG: u64 = 0x00B1;
const ROW_2_TAG: u64 = 0x00B2;
const ROW_3_TAG: u64 = 0x00B3;
const ROW_4_TAG: u64 = 0x00B4;
const ROW_5_TAG: u64 = 0x00B5;

const CAP_1: u64 = 20;
const CAP_2: u64 = 20;
const CAP_3: u64 = 16;
const CAP_4: u64 = 12;
const CAP_5: u64 = 10;

// ---------------------------------------------------------------------------
// Fixtures / plumbing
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

fn seeded_doc(store: &RelateStore, wiki: &WikiId, title: &str, nodes: &[&str]) -> DocumentId {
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
        .expect("seed document nodes");
    doc.document_id
}

fn fresh() -> (RelateStore, WikiId, DocumentId) {
    let store = RelateStore::open_memory(4).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w");
    (store, wiki, home)
}

fn authorship_json() -> Value {
    json!({"source": "Agent", "authority": "HumanSenior"})
}

fn envelope_value(payload: Value) -> String {
    json!({
        "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
        "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
        "payload": payload,
    })
    .to_string()
}

fn json_of(resp: &WireResponse) -> Value {
    let value: Value = serde_json::from_str(&resp.body)
        .unwrap_or_else(|e| panic!("body must be JSON ({e}): {}", resp.body));
    match value.get("payload") {
        Some(payload) => payload.clone(),
        None => value,
    }
}

fn post(store: &RelateStore, path: &str, method: &str, args: Value) -> (u16, Value) {
    let body = envelope_value(json!({"method": method, "args": args}));
    let resp = wire_handle(store, "POST", path, &body);
    (resp.status, json_of(&resp))
}

fn op(method: &str, args: Value) -> Value {
    json!({"method": method, "args": args})
}

fn batch(store: &RelateStore, ops: &[Value]) -> (u16, Value) {
    let body = envelope_value(json!({"operations": ops, "atomic": true}));
    let resp = wire_handle(store, "POST", "/batch", &body);
    (resp.status, json_of(&resp))
}

fn dry_batch(store: &RelateStore, ops: &[Value]) -> (u16, Value) {
    let body = envelope_value(json!({"operations": ops, "atomic": true, "dryRun": true}));
    let resp = wire_handle(store, "POST", "/batch", &body);
    (resp.status, json_of(&resp))
}

fn keyset(v: &Value) -> std::collections::BTreeSet<String> {
    v.as_object()
        .unwrap_or_else(|| panic!("not a JSON object: {v}"))
        .keys()
        .cloned()
        .collect()
}

fn keys(items: &[&str]) -> std::collections::BTreeSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn code(v: &Value) -> &str {
    v["error"]["code"]
        .as_str()
        .or_else(|| v["code"].as_str())
        .unwrap_or_else(|| panic!("no error.code in {v}"))
}

fn cursor_of(body: &Value) -> u64 {
    body["cursor"]
        .as_str()
        .unwrap_or_else(|| panic!("no decimal-string cursor in {body}"))
        .parse()
        .expect("a decimal cursor")
}

fn tokens_of(body: &Value) -> Vec<u64> {
    body["commitTokens"]
        .as_array()
        .expect("commitTokens is an array")
        .iter()
        .map(|t| {
            t.as_str()
                .expect("a decimal-string token")
                .parse()
                .expect("a decimal token")
        })
        .collect()
}

fn doc_total(store: &RelateStore, wiki: &WikiId) -> u64 {
    store
        .list_documents(wiki, &ListDocumentsFilter::default())
        .expect("list_documents")
        .total
}

fn fact_total(store: &RelateStore, wiki: &WikiId) -> u64 {
    store
        .list_facts(wiki, &ListFactsFilter::default())
        .expect("list_facts")
        .total
}

fn doc_of(store: &RelateStore, id: &DocumentId) -> gnosis::Document {
    store
        .get_document(id)
        .expect("get_document")
        .unwrap_or_else(|| panic!("the document {} must exist", id.0))
}

fn fact_of(store: &RelateStore, wiki: &WikiId, key: &str) -> Option<gnosis::Fact> {
    store.get_fact(wiki, key).ok()
}

fn create_fact_wire(
    store: &RelateStore,
    wiki: &WikiId,
    doc: &DocumentId,
    node_id: Option<&str>,
    key: &str,
    value: &str,
    citations: &[(&DocumentId, &str)],
) -> (u16, Value) {
    let mut args = json!({
        "caller": "shell-1",
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "documentId": doc.0,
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
    post(store, "/graph/facts", "createFact", args)
}

fn create_doc_op(wiki: &WikiId, title: &str) -> Value {
    op(
        "createDocument",
        json!({
            "caller": "shell-1",
            "wikiId": wiki.0,
            "body": {"title": title, "tags": [], "author": null},
        }),
    )
}

fn update_fact_op(
    wiki: &WikiId,
    key: &str,
    value: &str,
    citations: &[(&DocumentId, &str)],
    precondition: Option<&str>,
) -> Value {
    let mut args = json!({
        "caller": "shell-1",
        "authorship": authorship_json(),
        "wikiId": wiki.0,
        "factKey": key,
        "value": value,
        "citations": citations
            .iter()
            .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
            .collect::<Vec<_>>(),
    });
    if let Some(p) = precondition {
        args["precondition"] = json!(p);
    }
    op("updateFact", args)
}

fn update_doc_op(doc: &DocumentId, base_revision: u64, title: &str, nodes: &[&str]) -> Value {
    op(
        "updateDocument",
        json!({
            "caller": "shell-1",
            "documentId": doc.0,
            "body": {
                "base_revision": base_revision,
                "graph": serde_json::to_value(graph_with_nodes(doc, nodes)).expect("graph JSON"),
                "title": title,
                "tags": [],
            },
        }),
    )
}

fn dangling_fact_op(wiki: &WikiId, home: &DocumentId, key: &str) -> Value {
    op(
        "createFact",
        json!({
            "caller": "shell-1", "authorship": authorship_json(),
            "wikiId": wiki.0, "documentId": home.0, "factKey": key,
            "value": "v",
            "citations": [{"documentId": "missing-doc", "nodeId": "n1"}],
        }),
    )
}

/// Strip the engine clock (not an op effect; a preview and the later real run
/// can straddle a tick). See interpretation (1) in the file header.
fn strip_clocks(v: &Value) -> Value {
    match v {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(k, _)| !matches!(k.as_str(), "updated_at" | "created_at" | "at"))
                .map(|(k, v)| (k.clone(), strip_clocks(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(strip_clocks).collect()),
        other => other.clone(),
    }
}

// ===========================================================================
// P-BW-1 — atomicity: every op's effect is visible or none is.
// (§14.10 clause 3; review §3 item 1)
// ===========================================================================

#[test]
fn p_bw1_atomicity_no_partial_batch() {
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_1_TAG);
    let mut cex: Vec<String> = Vec::new();

    let mut case = 0u64;
    while case < CAP_1 && cex.len() < 5 {
        case += 1;
        let (store, wiki, home) = fresh();
        store
            .declare_ontology_type(OntologyEntity::Node, "Widget")
            .expect("declare type");
        let before = store.change_cursor().expect("cursor");
        let docs_before = doc_total(&store, &wiki);

        let creates = 1 + rng.below(4) as usize; // 1..=4
        let poison = rng.below(4) == 0;
        let mut ops: Vec<Value> = (0..creates)
            .map(|i| create_doc_op(&wiki, &format!("c{case}-{i}")))
            .collect();
        if poison {
            let at = rng.pick(ops.len());
            ops.insert(at, dangling_fact_op(&wiki, &home, &format!("bad{case}")));
        }
        let (status, body) = batch(&store, &ops);

        if status == 200 {
            if poison {
                record(
                    &mut cex,
                    format!("case {case}: a dangling-citation op committed a 200 batch: {body}"),
                );
            }
            let results = match body["results"].as_array() {
                Some(r) if r.len() == ops.len() => r.clone(),
                other => {
                    record(
                        &mut cex,
                        format!(
                            "case {case}: results ({:?}) not aligned to {} ops",
                            other.map(Vec::len),
                            ops.len()
                        ),
                    );
                    continue;
                }
            };
            if doc_total(&store, &wiki) != docs_before + creates as u64 {
                record(
                    &mut cex,
                    format!(
                        "case {case}: a committed batch's {creates} creates are not all visible (total {} vs {})",
                        doc_total(&store, &wiki),
                        docs_before + creates as u64
                    ),
                );
            }
            for r in &results {
                let id = match r["document_id"].as_str() {
                    Some(id) => DocumentId(id.to_string()),
                    None => continue, // the poison op, had it run, is not here
                };
                if store.get_document(&id).expect("get_document").is_none() {
                    record(
                        &mut cex,
                        format!(
                            "case {case}: a committed create's document {} is not visible",
                            id.0
                        ),
                    );
                }
            }
            let toks = tokens_of(&body);
            if toks.len() != ops.len() || !toks.windows(2).all(|w| w[0] < w[1]) {
                record(
                    &mut cex,
                    format!("case {case}: a committed batch's tokens are not strictly increasing: {toks:?}"),
                );
            }
            if toks.last().copied() != Some(cursor_of(&body))
                || cursor_of(&body) != store.change_cursor().expect("cursor")
            {
                record(
                    &mut cex,
                    format!("case {case}: cursor is not the last token/the feed cursor: {body}"),
                );
            }
            if fact_total(&store, &wiki) != 0 {
                record(&mut cex, format!("case {case}: a poison fact landed"));
            }
        } else {
            if status != 400 && status != 409 {
                record(
                    &mut cex,
                    format!(
                        "case {case}: a failed batch's status is {status}, not 400/409: {body}"
                    ),
                );
                continue;
            }
            if body["applied"] != json!(false) {
                record(
                    &mut cex,
                    format!("case {case}: a refusal did not carry applied:false: {body}"),
                );
            }
            let failed = body["failedOp"].as_u64();
            if failed.map(|i| i as usize >= ops.len()).unwrap_or(true) {
                record(
                    &mut cex,
                    format!(
                        "case {case}: failedOp {:?} does not name an op of {}: {body}",
                        failed,
                        ops.len()
                    ),
                );
            }
            let total_after = doc_total(&store, &wiki);
            if total_after != docs_before {
                record(
                    &mut cex,
                    format!(
                        "case {case}: PARTIAL — a failed batch left {total_after} documents (was {docs_before})"
                    ),
                );
            }
            if store.change_cursor().expect("cursor") != before {
                record(
                    &mut cex,
                    format!("case {case}: a failed batch consumed journal seq"),
                );
            }
            if !store.changes_since(before).expect("changes").is_empty() {
                record(
                    &mut cex,
                    format!("case {case}: a failed batch emitted a feed row"),
                );
            }
            if fact_total(&store, &wiki) != 0 {
                record(&mut cex, format!("case {case}: a failed batch left a fact"));
            }
        }
    }

    finisher(&cex, "P-BW-1");
}

// ===========================================================================
// P-BW-2 — token monotonicity: strictly increasing across row-writing ops in
// op order; cursor == the last written row's seq; the row-less op is "0".
// (§14.10 clause 4; review §12.1)
// ===========================================================================

#[test]
fn p_bw2_tokens_are_strictly_increasing_and_the_cursor_is_the_last_row() {
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_2_TAG);
    let mut cex: Vec<String> = Vec::new();

    let mut case = 0u64;
    while case < CAP_2 && cex.len() < 5 {
        case += 1;
        let (store, wiki, home) = fresh();
        store
            .declare_ontology_type(OntologyEntity::Node, "Widget")
            .expect("declare type");
        let (s, base) = create_fact_wire(&store, &wiki, &home, None, "base", "v", &[(&home, "n1")]);
        assert_eq!(s, 200, "seed the base fact: {base}");
        let before = store.change_cursor().expect("cursor");

        let rows = 1 + rng.below(4) as usize; // 1..=4 row-writing ops
        let mut ops: Vec<Value> = Vec::new();
        let mut row_ops = 0usize;
        for i in 0..rows {
            match rng.below(3) {
                0 => {
                    ops.push(update_fact_op(
                        &wiki,
                        "base",
                        &format!("u{case}-{i}"),
                        &[(&home, "n1")],
                        None,
                    ));
                    row_ops += 1;
                }
                1 => {
                    ops.push(op(
                        "createFact",
                        json!({
                            "caller": "shell-1", "authorship": authorship_json(),
                            "wikiId": wiki.0, "documentId": home.0,
                            "factKey": format!("k{case}-{i}"),
                            "value": "v",
                            "citations": [{"documentId": home.0, "nodeId": "n1"}],
                        }),
                    ));
                    row_ops += 1;
                }
                _ => {
                    ops.push(create_doc_op(&wiki, &format!("d{case}-{i}")));
                    row_ops += 1;
                }
            }
        }
        // Insert the one row-less op at a random index: it keeps its own "0"
        // and must not disturb the other ops' order or the cursor.
        let assign_at = rng.pick(ops.len() + 1);
        ops.insert(assign_at, assign_assign(&home));

        let (status, body) = batch(&store, &ops);
        if status != 200 {
            record(
                &mut cex,
                format!("case {case}: a valid batch was refused ({status}): {body}"),
            );
            continue;
        }
        let toks = tokens_of(&body);
        if toks.len() != ops.len() {
            record(
                &mut cex,
                format!("case {case}: {} tokens for {} ops", toks.len(), ops.len()),
            );
            continue;
        }
        if toks[assign_at] != 0 {
            record(
                &mut cex,
                format!(
                    "case {case}: the row-less op's token is {} not 0",
                    toks[assign_at]
                ),
            );
        }
        let written: Vec<u64> = toks
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != assign_at)
            .map(|(_, t)| *t)
            .collect();
        if written.len() != row_ops || !written.windows(2).all(|w| w[0] < w[1]) {
            record(
                &mut cex,
                format!(
                    "case {case}: row tokens are not strictly increasing in op order: {written:?}"
                ),
            );
        }
        let last = written.last().copied().unwrap_or(before);
        if cursor_of(&body) != last {
            record(
                &mut cex,
                format!(
                    "case {case}: cursor {} is not the last written row {last}",
                    cursor_of(&body)
                ),
            );
        }
        if store.change_cursor().expect("cursor") != last {
            record(
                &mut cex,
                format!("case {case}: the feed cursor is not the last row"),
            );
        }
        let feed = store.changes_since(before).expect("changes");
        if feed.len() != row_ops {
            record(
                &mut cex,
                format!(
                    "case {case}: {} feed rows for {row_ops} row-writing ops",
                    feed.len()
                ),
            );
        } else {
            for (i, row) in feed.iter().enumerate() {
                if row.seq != written[i] {
                    record(
                        &mut cex,
                        format!(
                            "case {case}: token {} != its row's seq {} at written index {i}",
                            written[i], row.seq
                        ),
                    );
                }
                if row.seq != before + 1 + i as u64 {
                    record(
                        &mut cex,
                        format!("case {case}: the batch's rows are not contiguous from the prior cursor"),
                    );
                }
            }
        }
    }

    finisher(&cex, "P-BW-2");
}

/// The row-less ontology instance op (its assigned identity is `n2`, which the
/// seeded home document carries). A free function to keep the match compact.
fn assign_assign(home: &DocumentId) -> Value {
    op(
        "assignOntologyInstance",
        json!({
            "caller": "blind", "entity": "node", "type": "Widget",
            "documentId": home.0, "nodeId": "n2", "properties": {},
        }),
    )
}

// ===========================================================================
// P-BW-3 — dry-run equivalence: the preview's `valid`/`results` equal the
// committed run's and nothing is written.
// (§14.10 clause 6; C4b/L7/L8)
// ===========================================================================

#[test]
fn p_bw3_dry_run_equals_the_committed_run_and_writes_nothing() {
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_3_TAG);
    let mut cex: Vec<String> = Vec::new();

    let mut case = 0u64;
    while case < CAP_3 && cex.len() < 5 {
        case += 1;
        let (store, wiki, home) = fresh();
        store
            .declare_ontology_type(OntologyEntity::Node, "Widget")
            .expect("declare type");
        let victim = seeded_doc(&store, &wiki, "victim", &["v1"]);
        let vrev = doc_of(&store, &victim).revision;
        let (s, base) =
            create_fact_wire(&store, &wiki, &home, None, "base", "v0", &[(&home, "n1")]);
        assert_eq!(s, 200, "seed the base fact: {base}");
        let t0 = base["commitToken"].as_str().expect("a token").to_string();
        let before = store.change_cursor().expect("cursor");
        let docs_before = doc_total(&store, &wiki);
        let facts_before = fact_total(&store, &wiki);

        // Non-creating ops only (no engine-assigned id is compared), at most one
        // document update (its `base_revision` is a per-op pre-state).
        let m = 1 + rng.below(3) as usize;
        let mut ops: Vec<Value> = Vec::new();
        let mut doc_updated = false;
        for i in 0..m {
            match rng.below(3) {
                0 => ops.push(update_fact_op(
                    &wiki,
                    "base",
                    &format!("u{case}-{i}"),
                    &[(&home, "n1")],
                    Some(&t0),
                )),
                1 if !doc_updated => {
                    doc_updated = true;
                    let node = format!("q{i}");
                    ops.push(update_doc_op(
                        &victim,
                        vrev,
                        &format!("t{case}-{i}"),
                        &[node.as_str()],
                    ));
                }
                _ => ops.push(assign_assign(&home)),
            }
        }

        let (ds, preview) = dry_batch(&store, &ops);
        if ds != 200 {
            record(
                &mut cex,
                format!("case {case}: the dry run was refused ({ds}): {preview}"),
            );
            continue;
        }
        if keyset(&preview) != keys(&["valid", "results"]) {
            record(
                &mut cex,
                format!("case {case}: the dry-run body is not {{valid,results}}: {preview}"),
            );
        }
        if preview["valid"] != json!(true) {
            record(
                &mut cex,
                format!("case {case}: a valid preview is not valid:true"),
            );
        }

        // Nothing written: the feed, the fact, the document and the totals.
        if store.change_cursor().expect("cursor") != before
            || !store.changes_since(before).expect("changes").is_empty()
        {
            record(
                &mut cex,
                format!("case {case}: the dry run consumed the journal"),
            );
        }
        let read = fact_of(&store, &wiki, "base").expect("the base fact exists");
        if read.value != "v0" {
            record(
                &mut cex,
                format!("case {case}: the dry run changed the fact: {}", read.value),
            );
        }
        let doc = doc_of(&store, &victim);
        if doc.revision != vrev || doc.title != "victim" {
            record(
                &mut cex,
                format!("case {case}: the dry run changed the document"),
            );
        }
        if doc_total(&store, &wiki) != docs_before || fact_total(&store, &wiki) != facts_before {
            record(
                &mut cex,
                format!("case {case}: the dry run changed a total"),
            );
        }

        let (rs, committed) = batch(&store, &ops);
        if rs != 200 {
            record(
                &mut cex,
                format!("case {case}: the committed run was refused ({rs}): {committed}"),
            );
            continue;
        }
        if committed["valid"] != preview["valid"] {
            record(
                &mut cex,
                format!("case {case}: valid differs between preview and commit"),
            );
        }
        if strip_clocks(&preview["results"]) != strip_clocks(&committed["results"]) {
            record(
                &mut cex,
                format!(
                    "case {case}: C4b/L8 preview != commit\n    preview: {}\n    commit:  {}",
                    strip_clocks(&preview["results"]),
                    strip_clocks(&committed["results"])
                ),
            );
        }
        if cursor_of(&committed) != store.change_cursor().expect("cursor") {
            record(
                &mut cex,
                format!("case {case}: the committed cursor is not the feed cursor"),
            );
        }
    }

    finisher(&cex, "P-BW-3");
}

// ===========================================================================
// P-BW-4 — precondition symmetry: a re-derived chain succeeds; a replay of the
// stale batch deterministically 409s and applies nothing.
// (§14.10 clause 5; review §12.1)
// ===========================================================================

#[test]
fn p_bw4_a_rederived_chain_succeeds_and_a_replayed_stale_batch_is_409() {
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_4_TAG);
    let mut cex: Vec<String> = Vec::new();

    let mut case = 0u64;
    while case < CAP_4 && cex.len() < 5 {
        case += 1;
        let (store, wiki, home) = fresh();
        let (s, created) =
            create_fact_wire(&store, &wiki, &home, None, "k", "v0", &[(&home, "n1")]);
        assert_eq!(s, 200, "seed the fact: {created}");
        let mut tok = created["commitToken"]
            .as_str()
            .expect("a token")
            .to_string();

        let depth = 1 + rng.below(3); // 1..=3 chained updates
        for step in 0..depth {
            let ops = vec![
                update_fact_op(
                    &wiki,
                    "k",
                    &format!("a{case}-{step}"),
                    &[(&home, "n1")],
                    Some(&tok),
                ),
                update_fact_op(
                    &wiki,
                    "k",
                    &format!("b{case}-{step}"),
                    &[(&home, "n2")],
                    Some(&tok),
                ),
            ];
            let (s, chained) = batch(&store, &ops);
            if s != 200 {
                record(
                    &mut cex,
                    format!("case {case} step {step}: the token from the previous run was refused ({s}): {chained}"),
                );
                break;
            }
            let new_tok = tokens_of(&chained)
                .last()
                .copied()
                .expect("a chained token");
            if new_tok <= tok.parse::<u64>().expect("a decimal token") {
                record(
                    &mut cex,
                    format!("case {case} step {step}: the chained token did not advance"),
                );
            }

            // The same batch replayed with the SAME (now stale) precondition: a
            // deterministic conflict, nothing applied, no seq consumed.
            let (rs, replay) = batch(&store, &ops);
            if rs != 409 || code(&replay) != "conflict" {
                record(
                    &mut cex,
                    format!(
                        "case {case} step {step}: a replayed stale batch is ({rs}, {}) not 409 conflict: {replay}",
                        replay["error"]["code"]
                    ),
                );
            }
            if replay["applied"] != json!(false) {
                record(
                    &mut cex,
                    format!("case {case} step {step}: a 409 applied something"),
                );
            }
            if store.change_cursor().expect("cursor") != new_tok {
                record(
                    &mut cex,
                    format!("case {case} step {step}: the replayed 409 consumed a seq"),
                );
            }
            let read = fact_of(&store, &wiki, "k").expect("the fact exists");
            if read.value != format!("b{case}-{step}") {
                record(
                    &mut cex,
                    format!(
                        "case {case} step {step}: the value after the 409 is {}, not the chained run's",
                        read.value
                    ),
                );
            }

            // Re-derive from the committed run's own token: this succeeds.
            let redo = vec![update_fact_op(
                &wiki,
                "k",
                &format!("c{case}-{step}"),
                &[(&home, "n1")],
                Some(&new_tok.to_string()),
            )];
            let (cs, committed) = batch(&store, &redo);
            if cs != 200 {
                record(
                    &mut cex,
                    format!("case {case} step {step}: a re-derived precondition was refused ({cs}): {committed}"),
                );
                break;
            }
            tok = tokens_of(&committed)
                .last()
                .copied()
                .expect("a token")
                .to_string();
        }
    }

    finisher(&cex, "P-BW-4");
}

// ===========================================================================
// P-BW-5 — rollback idempotence: a failed batch leaves the feed and the
// next-issued token exactly as they were.
// (§14.10 clause 5; review §5)
// ===========================================================================

#[test]
fn p_bw5_a_failed_batch_leaves_the_feed_and_the_next_token_exactly_as_they_were() {
    let mut rng = SplitMix64::new(BASE_SEED ^ ROW_5_TAG);
    let mut cex: Vec<String> = Vec::new();

    let mut case = 0u64;
    while case < CAP_5 && cex.len() < 5 {
        case += 1;
        let (store, wiki, home) = fresh();
        let before = store.change_cursor().expect("cursor");
        let docs_before = doc_total(&store, &wiki);

        let mut ops: Vec<Value> = (0..3)
            .map(|i| create_doc_op(&wiki, &format!("c{case}-{i}")))
            .collect();
        let at = rng.pick(ops.len());
        ops.insert(at, dangling_fact_op(&wiki, &home, &format!("bad{case}")));

        let (status, body) = batch(&store, &ops);
        if status == 200 {
            record(
                &mut cex,
                format!("case {case}: a dangling-citation batch committed: {body}"),
            );
            continue;
        }
        if body["applied"] != json!(false) {
            record(
                &mut cex,
                format!("case {case}: a refusal is not applied:false: {body}"),
            );
        }
        if doc_total(&store, &wiki) != docs_before {
            record(
                &mut cex,
                format!("case {case}: a failed batch left documents behind"),
            );
        }
        if store.change_cursor().expect("cursor") != before {
            record(
                &mut cex,
                format!("case {case}: a failed batch consumed a seq"),
            );
        }
        if !store.changes_since(before).expect("changes").is_empty() {
            record(
                &mut cex,
                format!("case {case}: a failed batch emitted a feed row"),
            );
        }

        // The very next commit gets exactly the seq the failed batch would have
        // used: the counter/epoch did not move.
        let (s, next) = batch(&store, &[create_doc_op(&wiki, &format!("after{case}"))]);
        if s != 200 {
            record(
                &mut cex,
                format!("case {case}: the follow-up batch was refused ({s}): {next}"),
            );
            continue;
        }
        let t = tokens_of(&next)[0];
        if t != before + 1 {
            record(
                &mut cex,
                format!(
                    "case {case}: the next token is {t}, not the pre-batch cursor + 1 ({})",
                    before + 1
                ),
            );
        }
        if cursor_of(&next) != before + 1 {
            record(
                &mut cex,
                format!(
                    "case {case}: the follow-up cursor is {} not {}",
                    cursor_of(&next),
                    before + 1
                ),
            );
        }
        let feed = store.changes_since(before).expect("changes");
        if feed.len() != 1 || feed[0].seq != before + 1 {
            record(
                &mut cex,
                format!("case {case}: the feed after the failed batch is not exactly one new row at prior+1"),
            );
        }
    }

    finisher(&cex, "P-BW-5");
}
