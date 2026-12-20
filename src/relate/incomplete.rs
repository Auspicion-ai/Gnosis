//! `ONTOLOGY-SHOULD-HAVE` **unit 2** — the incomplete view's evaluation.
//!
//! Contract: `docs/specs/ontology-should-have-review.md` — clauses
//! **SH-8–SH-10, SH-13, SH-14, SH-16–SH-29, SH-31, SH-32, SH-41, SH-46, SH-47**,
//! decisions D3-1…D3-10, errata **E1** (§13), **E2** (§14), **E3** (§15) and
//! **E4** (§16).
//!
//! This module owns the **derived half**: candidate enumeration over the live
//! rules' subject arms (SH-44), the four-term score in quarter-units (SH-21/
//! SH-41), the three violation predicates (SH-12/SH-13/SH-16), the field-wise
//! ordering (SH-25), waiver suppression (SH-42) and the aggregates (SH-46). It
//! is a **pure function over an already-read snapshot** ([`EvaluationInput`]) —
//! every read lives in `src/relate/store.rs::incomplete_view`, so the evaluation
//! itself never issues a per-candidate call (SH-32) and never writes (SH-26).
//!
//! **The four E3 decisions** (§15), implemented literally:
//!
//! * **E3-1** a non-document predicate (`required_property`, `reference_state`)
//!   carries `measuredDocuments: 0` — the field means "distinct citing
//!   documents", and the kind-specific count lives in the `reason` text.
//! * **E3-2** the item, component and violation objects are **exact**: no key
//!   beyond those SH-20/§4.3 list. L-8's tolerance is an **input** tolerance
//!   (an authored `params`/envelope may carry extra keys) and does not extend to
//!   this view's output.
//! * **E3-3** the view has **no `cursor`**: `limit`/`offset` only, and a stray
//!   `cursor` param is ignored like any unknown query param.
//! * **E3-4** an unparseable `limit` is `400 validation_error` (the handler's
//!   parse, `1..=100`, default 20).
//!
//! **The E4 corrections** (§16), both of them behavioural:
//!
//! * **E4(a)** a node subject's attestation-bound set is the **union over the
//!   facts homed on it** — a fiat approval credits neither the fact nor the node
//!   that hosts it (SH-9/SH-10).
//! * **E4(b)** `required_property` reads the instance map of the **rule's own
//!   arm type**, never the candidate's reported (lexicographically first) type: a
//!   node annotated with two declared types has one map per type.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;
use serde_json::Value as JsonValue;

use crate::relate::should::{
    RuleArm, RuleSubject, ShouldRegistry, ShouldRule, ShouldWaiver, SubjectView,
    SHOULD_BUILTIN_NODE_TOKENS, SHOULD_COMMUNITY_UNENUMERABLE,
};
use crate::{Edge, EdgeKind, Fact, Node, NodeKind, ReferenceState};

/// SH-27 — `order`'s closed set of one (E3-3: a change simply re-pages).
pub const INCOMPLETE_ORDER: &str = "interconnectedness";

/// SH-28 — the view's window: `limit` 1..=100 (default 20), `offset` ≥ 0.
pub const INCOMPLETE_LIMIT_DEFAULT: u64 = 20;
pub const INCOMPLETE_LIMIT_MAX: u64 = 100;

/// The subject-kind filter's closed set (SH-29). `type` implies [`Self::Node`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubjectKindFilter {
    Node,
    Fact,
}

/// A parsed `GET /wikis/:id/incomplete` query. Every value here has already
/// passed the wire's closed-set/range gates; the only check left is `type`'s
/// addressability, which needs the store's registry (`incomplete_view`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncompleteQuery {
    pub type_filter: Option<String>,
    pub subject_kind: Option<SubjectKindFilter>,
    pub limit: u64,
    pub offset: u64,
}

// ---------------------------------------------------------------------------
// The wire shapes (§4.3, §5.5, SH-20, SH-46)
// ---------------------------------------------------------------------------

/// SH-21/SH-41 — the score's four terms, **capped** (`min(R,C)` etc.): the
/// `score` is exactly their weighted sum, which is why a zero-citation subject
/// reads `0,0,0,0` (§4.5's normative case). All four keys are always present.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Components {
    pub citation_documents: u64,
    pub reference_documents: u64,
    pub relation_peers: u64,
    pub community_memberships: u64,
}

/// SH-20 — one violated rule on one subject. Exactly four keys (E3-2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Violation {
    pub rule_key: String,
    pub kind: String,
    /// The rule's **own** measured count (§4.4/item 4): the citation term with
    /// the rule's `citingFilter` applied. `0` for the two non-document
    /// predicates (E3-1).
    pub measured_documents: u64,
    /// Rendered from the predicate and its numbers (SH-20/L-1: the wording is
    /// non-normative, the numbers it names are).
    pub reason: String,
}

/// §4.3/SH-20 — one evaluation item. Exactly six keys (E3-2): `subject`,
/// `type`, `typeResolvable`, `score`, `components`, `violations`. `type` and
/// `typeResolvable` are present-and-`null` on a fact subject.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluationItem {
    pub subject: SubjectView,
    #[serde(rename = "type")]
    pub type_name: Option<String>,
    pub type_resolvable: Option<bool>,
    pub score: f64,
    pub components: Components,
    /// `ruleKey` ascending (SH-20).
    pub violations: Vec<Violation>,
}

/// SH-46 — `bySubjectKind`: **both keys always present**, summing to `total`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectKindCounts {
    pub node: u64,
    pub fact: u64,
}

/// §5.5 — the view's response. The aggregates describe the **whole** evaluation
/// over the requested filters, never the page (SH-46).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncompletePage {
    pub wiki_id: String,
    pub order: String,
    /// SH-29 — the commit read at evaluation start (the change feed's head). A
    /// snapshot **token**, never a cursor: the view has no cursor (E3-3).
    pub watermark: String,
    pub limit: u64,
    pub offset: u64,
    pub candidates: u64,
    pub total: u64,
    pub waived: u64,
    pub by_type: BTreeMap<String, u64>,
    pub by_subject_kind: SubjectKindCounts,
    pub items: Vec<EvaluationItem>,
}

// ---------------------------------------------------------------------------
// The snapshot the evaluation reads (gathered once, in store.rs)
// ---------------------------------------------------------------------------

/// One enumerated candidate (SH-44): the subject key plus every rule type it
/// was enumerated under (a node that is an instance of two rule types is **one**
/// subject, evaluated against both rules).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub key: CandidateKey,
    pub types: BTreeSet<String>,
}

impl Candidate {
    /// The item's `type`: the first enumerated type in ascending order (the
    /// enumeration order is deterministic, so this is too). `None` for a fact.
    fn type_name(&self) -> Option<String> {
        self.types.iter().next().cloned()
    }
}

/// A subject's identity, ordered **field-wise** (SH-25): the enum's declaration
/// order gives `fact < node`, and each variant compares its fields in the
/// documented order — never a concatenated key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CandidateKey {
    Fact(String),
    Node(String, String),
}

impl CandidateKey {
    pub fn subject_kind(&self) -> &'static str {
        match self {
            Self::Fact(_) => "fact",
            Self::Node(..) => "node",
        }
    }

    /// SH-25's tuple: `(subjectKind, documentId, nodeId, factKey)`, absent
    /// fields as the empty string. The enum's `Ord` is the field-wise order.
    fn subject(&self, wiki_id: &str) -> RuleSubject {
        match self {
            Self::Fact(fact_key) => RuleSubject::Fact {
                wiki_id: wiki_id.to_string(),
                fact_key: fact_key.clone(),
            },
            Self::Node(document_id, node_id) => RuleSubject::Node {
                document_id: document_id.clone(),
                node_id: node_id.clone(),
            },
        }
    }
}

/// A waiver's identity for suppression: `(ruleKey, subjectKind, a, b, c)` where
/// the fields are the arm's own values. A waiver whose subject arm differs from
/// the rule's is inert (SH-42/E1-5) because its kind term never matches.
fn waiver_identity(
    rule_key: &str,
    subject: &RuleSubject,
) -> (String, String, String, String, String) {
    match subject {
        RuleSubject::Node {
            document_id,
            node_id,
        } => (
            rule_key.to_string(),
            "node".to_string(),
            document_id.clone(),
            node_id.clone(),
            String::new(),
        ),
        RuleSubject::Fact { wiki_id, fact_key } => (
            rule_key.to_string(),
            "fact".to_string(),
            wiki_id.clone(),
            String::new(),
            fact_key.clone(),
        ),
    }
}

fn candidate_identity(
    rule_key: &str,
    wiki_id: &str,
    key: &CandidateKey,
) -> (String, String, String, String, String) {
    match key {
        CandidateKey::Node(doc, node) => (
            rule_key.to_string(),
            "node".to_string(),
            doc.clone(),
            node.clone(),
            String::new(),
        ),
        CandidateKey::Fact(fact_key) => (
            rule_key.to_string(),
            "fact".to_string(),
            wiki_id.to_string(),
            String::new(),
            fact_key.clone(),
        ),
    }
}

/// Everything the evaluation needs, read **once** by the store (SH-32).
#[derive(Debug, Clone)]
pub struct EvaluationInput {
    pub wiki_id: String,
    /// Live rules only (SH-18), ordered `ruleKey` ascending.
    pub rules: Vec<ShouldRule>,
    /// Live waivers only (SH-18).
    pub waivers: Vec<ShouldWaiver>,
    /// Every live node of the wiki (`list_wiki_nodes`).
    pub nodes: Vec<Node>,
    /// Every edge of the wiki (`list_wiki_edges`).
    pub edges: Vec<Edge>,
    /// Every `:Fact` row of the wiki (`list_facts`, SH-44).
    pub facts: Vec<Fact>,
    /// `documentId → tags`, one whole-wiki read (the `citingFilter`'s input).
    pub doc_tags: HashMap<String, Vec<String>>,
    /// `factKey → the documents whose stored (attests_wiki, attests_fact) binds
    /// them to it` — the **set-valued** fiat exclusion (SH-9/SH-10).
    pub attestations: HashMap<String, BTreeSet<String>>,
    /// `(type, documentId, nodeId) → the instance's declared property values`
    /// (the `required_property` predicate's input).
    pub instances: HashMap<(String, String, String), BTreeMap<String, JsonValue>>,
    /// The enumerated candidates, in enumeration order (SH-44).
    pub candidates: Vec<Candidate>,
    pub registry: ShouldRegistry,
}

// ---------------------------------------------------------------------------
// The evaluation
// ---------------------------------------------------------------------------

/// The node coordinate `(documentId, nodeId)` of a subject, when it has one.
type Coord = (String, String);

fn is_reference_edge(kind: EdgeKind) -> bool {
    matches!(kind, EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink)
}

fn edge_kind_name(kind: EdgeKind) -> &'static str {
    match kind {
        EdgeKind::Link => "link",
        EdgeKind::Embed => "embed",
        EdgeKind::Crosslink => "crosslink",
        EdgeKind::DocHead => "dochead",
        EdgeKind::NextSection => "nextsection",
        EdgeKind::DocEnd => "docend",
        EdgeKind::DocChild => "docchild",
        EdgeKind::Relation => "relation",
        EdgeKind::Member => "member",
    }
}

/// SH-16 — the selected reference edge kinds. The default (`link`, `crosslink`,
/// `embed`) applies only when `edgeKinds` is **absent** (E1-3: defaults are
/// evaluation defaults, never materialised). An **authored** array is honoured
/// as authored, including an empty one — which selects no edge and is therefore
/// satisfied vacuously ("no selected edge ⇒ satisfied").
fn selected_kinds(rule: &ShouldRule) -> Vec<String> {
    match rule.params.get("edgeKinds").and_then(JsonValue::as_array) {
        Some(values) => values
            .iter()
            .filter_map(JsonValue::as_str)
            .map(str::to_string)
            .collect(),
        None => vec![
            "link".to_string(),
            "crosslink".to_string(),
            "embed".to_string(),
        ],
    }
}

/// SH-41 — `score = C + 0.5·min(R,C) + 0.5·min(P,C) + 0.25·min(M,C)` in integer
/// quarter-units, so the rendered decimal is exact (SH-21).
fn score_quarter_units(c: u64, r: u64, p: u64, m: u64) -> u64 {
    4u64.saturating_mul(c)
        .saturating_add(2u64.saturating_mul(r.min(c)))
        .saturating_add(2u64.saturating_mul(p.min(c)))
        .saturating_add(m.min(c))
}

struct Graph<'a> {
    nodes: HashMap<Coord, &'a Node>,
    incoming: HashMap<Coord, Vec<&'a Edge>>,
    outgoing: HashMap<Coord, Vec<&'a Edge>>,
    facts_by_key: HashMap<&'a str, &'a Fact>,
    facts_by_home: HashMap<Coord, Vec<&'a Fact>>,
    doc_tags: &'a HashMap<String, Vec<String>>,
    attestations: &'a HashMap<String, BTreeSet<String>>,
}

impl<'a> Graph<'a> {
    fn build(input: &'a EvaluationInput) -> Self {
        let mut nodes: HashMap<Coord, &Node> = HashMap::with_capacity(input.nodes.len());
        for node in &input.nodes {
            nodes.insert((node.document_id.0.clone(), node.node_id.0.clone()), node);
        }
        let mut incoming: HashMap<Coord, Vec<&Edge>> = HashMap::new();
        let mut outgoing: HashMap<Coord, Vec<&Edge>> = HashMap::new();
        for edge in &input.edges {
            let target = (edge.target.0 .0.clone(), edge.target.1 .0.clone());
            let source = (edge.source.0 .0.clone(), edge.source.1 .0.clone());
            incoming.entry(target).or_default().push(edge);
            outgoing.entry(source).or_default().push(edge);
        }
        let mut facts_by_key = HashMap::new();
        let mut facts_by_home: HashMap<Coord, Vec<&Fact>> = HashMap::new();
        for fact in &input.facts {
            facts_by_key.insert(fact.fact_key.as_str(), fact);
            facts_by_home
                .entry((fact.document_id.0.clone(), fact.node_id.0.clone()))
                .or_default()
                .push(fact);
        }
        Self {
            nodes,
            incoming,
            outgoing,
            facts_by_key,
            facts_by_home,
            doc_tags: &input.doc_tags,
            attestations: &input.attestations,
        }
    }

    /// The subject's coordinate: the node itself, or a fact's **home** when that
    /// coordinate is a live node (§4.4/SH-41).
    fn subject_coord(&self, key: &CandidateKey) -> Option<Coord> {
        match key {
            CandidateKey::Node(doc, node) => Some((doc.clone(), node.clone())),
            CandidateKey::Fact(fact_key) => {
                let fact = self.facts_by_key.get(fact_key.as_str())?;
                let home = (fact.document_id.0.clone(), fact.node_id.0.clone());
                self.nodes.contains_key(&home).then_some(home)
            }
        }
    }

    /// The subject's own document: a node's document, or a fact's home (§4.4).
    fn own_document(&self, key: &CandidateKey) -> Option<String> {
        match key {
            CandidateKey::Node(doc, _) => Some(doc.clone()),
            CandidateKey::Fact(fact_key) => self
                .facts_by_key
                .get(fact_key.as_str())
                .map(|fact| fact.document_id.0.clone()),
        }
    }

    /// §4.4/SH-22 — `citingDocs(S)`, the **union deduped by citing document**.
    fn citing_docs(&self, key: &CandidateKey) -> BTreeSet<String> {
        let mut docs: BTreeSet<String> = BTreeSet::new();
        match key {
            CandidateKey::Fact(fact_key) => {
                let Some(fact) = self.facts_by_key.get(fact_key.as_str()) else {
                    return docs;
                };
                for (document_id, _) in &fact.citations {
                    docs.insert(document_id.0.clone());
                }
                if let Some(home) = self.subject_coord(key) {
                    if let Some(edges) = self.incoming.get(&home) {
                        for edge in edges.iter().filter(|edge| is_reference_edge(edge.kind)) {
                            docs.insert(edge.source.0 .0.clone());
                        }
                    }
                }
            }
            CandidateKey::Node(doc, node) => {
                if let Some(edges) = self.incoming.get(&(doc.clone(), node.clone())) {
                    for edge in edges.iter().filter(|edge| is_reference_edge(edge.kind)) {
                        docs.insert(edge.source.0 .0.clone());
                    }
                }
                if let Some(facts) = self.facts_by_home.get(&(doc.clone(), node.clone())) {
                    for fact in facts {
                        for (document_id, _) in &fact.citations {
                            docs.insert(document_id.0.clone());
                        }
                    }
                }
            }
        }
        docs
    }

    /// The documents bound to the subject by a fiat approval (SH-9/SH-10). A
    /// binding is keyed `(wikiId, factKey)`, so a **fact** subject reads its own
    /// key's set and a **node** subject reads the **union over the facts homed on
    /// it** (E4): `approveFact` re-points the fact's citation to the attestation
    /// coordinate, so an empty node-arm set would let that coordinate credit the
    /// node that hosts the fact — a fiat approval measuring 1 and judging the
    /// node complete, which SH-9/SH-10 forbid.
    fn attestation_docs(&self, key: &CandidateKey) -> BTreeSet<String> {
        match key {
            CandidateKey::Fact(fact_key) => {
                self.attestations.get(fact_key).cloned().unwrap_or_default()
            }
            CandidateKey::Node(doc, node) => {
                let mut bound: BTreeSet<String> = BTreeSet::new();
                if let Some(facts) = self.facts_by_home.get(&(doc.clone(), node.clone())) {
                    for fact in facts {
                        if let Some(docs) = self.attestations.get(fact.fact_key.as_str()) {
                            bound.extend(docs.iter().cloned());
                        }
                    }
                }
                bound
            }
        }
    }

    /// SH-22/§4.4 — the two deliberately different quantities. The returned
    /// pair is `(scoreCitationDocuments, measuredDocuments)` with the rule's
    /// `citingFilter` applied to the second.
    fn citation_counts(&self, key: &CandidateKey, rule_filter: Option<&str>) -> (u64, u64) {
        let docs = self.citing_docs(key);
        let bound = self.attestation_docs(key);
        let own = self.own_document(key);
        let grounding: Vec<&String> = docs.iter().filter(|doc| !bound.contains(*doc)).collect();
        let score_docs: BTreeSet<&String> = grounding
            .iter()
            .copied()
            .filter(|doc| Some((*doc).clone()) != own)
            .collect();
        match key {
            // A fact's measured count **includes** its home (the canonical
            // shape, §4.3.2); a node's **excludes** its own document.
            CandidateKey::Fact(_) => {
                let measured = match rule_filter {
                    Some(tag) => grounding
                        .iter()
                        .filter(|doc| self.has_tag(doc, tag))
                        .count(),
                    None => grounding.len(),
                };
                (score_docs.len() as u64, measured as u64)
            }
            CandidateKey::Node(..) => {
                let measured: BTreeSet<&String> = grounding
                    .iter()
                    .copied()
                    .filter(|doc| Some((*doc).clone()) != own)
                    .collect();
                let measured = match rule_filter {
                    Some(tag) => measured.iter().filter(|doc| self.has_tag(doc, tag)).count(),
                    None => measured.len(),
                };
                (score_docs.len() as u64, measured as u64)
            }
        }
    }

    fn has_tag(&self, document_id: &str, tag: &str) -> bool {
        self.doc_tags
            .get(document_id)
            .is_some_and(|tags| tags.iter().any(|present| present == tag))
    }

    /// SH-41 — `R`: distinct document ids targeted by the subject's **outgoing**
    /// `link`/`embed`/`crosslink` edges (a fact's home coordinate, else `0`).
    fn reference_documents(&self, key: &CandidateKey) -> u64 {
        let Some(coord) = self.subject_coord(key) else {
            return 0;
        };
        let mut docs: BTreeSet<&str> = BTreeSet::new();
        if let Some(edges) = self.outgoing.get(&coord) {
            for edge in edges.iter().filter(|edge| is_reference_edge(edge.kind)) {
                docs.insert(edge.target.0 .0.as_str());
            }
        }
        docs.len() as u64
    }

    /// SH-41 — `P`: distinct peers joined by a `Relation` edge in either
    /// direction, excluding same-document peers.
    fn relation_peers(&self, key: &CandidateKey) -> u64 {
        let Some(coord) = self.subject_coord(key) else {
            return 0;
        };
        let own_document = self.own_document(key);
        let mut peers: BTreeSet<Coord> = BTreeSet::new();
        if let Some(edges) = self.outgoing.get(&coord) {
            for edge in edges.iter().filter(|edge| edge.kind == EdgeKind::Relation) {
                peers.insert((edge.target.0 .0.clone(), edge.target.1 .0.clone()));
            }
        }
        if let Some(edges) = self.incoming.get(&coord) {
            for edge in edges.iter().filter(|edge| edge.kind == EdgeKind::Relation) {
                peers.insert((edge.source.0 .0.clone(), edge.source.1 .0.clone()));
            }
        }
        peers
            .iter()
            .filter(|(document_id, _)| Some(document_id.clone()) != own_document)
            .count() as u64
    }

    /// SH-22/SH-41 — `M`: incoming `Member` edges **from a `Community` node**
    /// (the direction is community → member).
    fn community_memberships(&self, key: &CandidateKey) -> u64 {
        let Some(coord) = self.subject_coord(key) else {
            return 0;
        };
        let mut communities: BTreeSet<Coord> = BTreeSet::new();
        if let Some(edges) = self.incoming.get(&coord) {
            for edge in edges.iter().filter(|edge| edge.kind == EdgeKind::Member) {
                let source = (edge.source.0 .0.clone(), edge.source.1 .0.clone());
                if self
                    .nodes
                    .get(&source)
                    .is_some_and(|node| node.kind == NodeKind::Community)
                {
                    communities.insert(source);
                }
            }
        }
        communities.len() as u64
    }

    fn components(&self, key: &CandidateKey) -> (Components, f64) {
        let (citation_documents, _) = self.citation_counts(key, None);
        let r = self.reference_documents(key);
        let p = self.relation_peers(key);
        let m = self.community_memberships(key);
        let quarters = score_quarter_units(citation_documents, r, p, m);
        (
            Components {
                citation_documents,
                reference_documents: r.min(citation_documents),
                relation_peers: p.min(citation_documents),
                community_memberships: m.min(citation_documents),
            },
            quarters as f64 / 4.0,
        )
    }
}

/// SH-17 — the per-rule violation predicates. `None` means the rule is
/// satisfied by this subject.
///
/// `arm_type` is the **rule's own** node-arm type (`None` on the fact arm) — the
/// key into the instance maps, which the store populates per rule arm type
/// (E4(b)). It is deliberately *not* the candidate's reported type: a node
/// annotated with two declared types reports the lexicographically first one
/// (E4's M-1 pin) while carrying one map **per type**, so passing the reported
/// type would judge a rule on `Beta` against `Alpha`'s properties.
fn violation_of(
    graph: &Graph<'_>,
    input: &EvaluationInput,
    rule: &ShouldRule,
    key: &CandidateKey,
    arm_type: Option<&str>,
) -> Option<Violation> {
    match rule.kind.as_str() {
        "grounded_by" => {
            let min = rule
                .params
                .get("minDistinctDocuments")
                .and_then(JsonValue::as_u64)
                .unwrap_or(0);
            let tag = rule
                .params
                .get("citingFilter")
                .and_then(|filter| filter.get("documentTag"))
                .and_then(JsonValue::as_str);
            let (_, measured) = graph.citation_counts(key, tag);
            (measured < min).then(|| Violation {
                rule_key: rule.rule_key.clone(),
                kind: rule.kind.clone(),
                measured_documents: measured,
                reason: format!("cited by {measured} documents; rule requires >= {min}"),
            })
        }
        "required_property" => {
            let property = rule
                .params
                .get("property")
                .and_then(JsonValue::as_str)
                .unwrap_or_default();
            let non_empty = rule
                .params
                .get("nonEmpty")
                .and_then(JsonValue::as_bool)
                .unwrap_or(false);
            let arm_type = arm_type?;
            let CandidateKey::Node(document_id, node_id) = key else {
                return None;
            };
            let properties =
                input
                    .instances
                    .get(&(arm_type.to_string(), document_id.clone(), node_id.clone()));
            let value = properties.and_then(|properties| properties.get(property));
            let absent = matches!(value, None | Some(JsonValue::Null));
            if absent {
                // E3-1: `measuredDocuments` is "distinct citing documents" and
                // this predicate counts none; the property name and the
                // requirement live in the reason.
                return Some(Violation {
                    rule_key: rule.rule_key.clone(),
                    kind: rule.kind.clone(),
                    measured_documents: 0,
                    reason: format!("property '{property}' is not set on this instance"),
                });
            }
            if non_empty {
                let blank = match value {
                    Some(JsonValue::String(text)) => text.trim().is_empty(),
                    Some(JsonValue::Array(items)) => items.is_empty(),
                    _ => false,
                };
                if blank {
                    return Some(Violation {
                        rule_key: rule.rule_key.clone(),
                        kind: rule.kind.clone(),
                        measured_documents: 0,
                        reason: format!(
                            "property '{property}' is blank; nonEmpty requires a non-empty value"
                        ),
                    });
                }
            }
            None
        }
        "reference_state" => {
            let selected = selected_kinds(rule);
            let Some(coord) = graph.subject_coord(key) else {
                // SH-16: a fact whose home coordinate is not a live node is
                // satisfied vacuously.
                return None;
            };
            let edges = graph.outgoing.get(&coord)?;
            // SH-16 — stated over the four states directly: `Stale`, `Broken`
            // and `null` violate; `Resolved` and `Fresh` satisfy.
            let violating = edges
                .iter()
                .filter(|edge| {
                    selected
                        .iter()
                        .any(|kind| kind == edge_kind_name(edge.kind))
                })
                .filter(|edge| {
                    matches!(
                        edge.state,
                        Some(ReferenceState::Stale) | Some(ReferenceState::Broken) | None
                    )
                })
                .count();
            (violating > 0).then(|| Violation {
                rule_key: rule.rule_key.clone(),
                kind: rule.kind.clone(),
                measured_documents: 0,
                reason: format!(
                    "{violating} outgoing reference(s) are Stale, Broken or unknown; rule requires 0"
                ),
            })
        }
        // `kind` is closed at three (SH-11), and the declare path validates it,
        // so an unknown kind is unreachable here (never a silent pass: the rule
        // simply has no predicate and cannot flag).
        _ => None,
    }
}

/// Evaluate the snapshot and cut the requested window (§5.5/SH-46).
pub fn evaluate(input: &EvaluationInput, query: &IncompleteQuery) -> IncompletePage {
    let graph = Graph::build(input);

    // SH-42/SH-43 — the live waivers as an identity set. A retired waiver is
    // excluded (SH-18) and a waiver on a satisfied subject is inert because it
    // never suppresses a violation.
    let waived_set: BTreeSet<(String, String, String, String, String)> = input
        .waivers
        .iter()
        .filter(|waiver| waiver.retired_at.is_none())
        .map(|waiver| waiver_identity(&waiver.rule_key, &waiver.subject))
        .collect();

    let mut items: Vec<EvaluationItem> = Vec::new();
    let mut candidates_count: u64 = 0;
    let mut waived_count: u64 = 0;

    for candidate in &input.candidates {
        // SH-29 — the AND filters, applied to the candidate set (so the
        // aggregates describe the filtered evaluation, SH-46).
        if let Some(kind) = query.subject_kind {
            let wanted = match kind {
                SubjectKindFilter::Node => "node",
                SubjectKindFilter::Fact => "fact",
            };
            if candidate.key.subject_kind() != wanted {
                continue;
            }
        }
        let type_name = candidate.type_name();
        if let Some(filter) = &query.type_filter {
            if type_name.as_deref() != Some(filter.as_str()) {
                continue;
            }
        }
        candidates_count += 1;

        let mut violations: Vec<Violation> = Vec::new();
        for rule in &input.rules {
            let applies = match (&rule.arm, &candidate.key) {
                (RuleArm::Fact, CandidateKey::Fact(_)) => true,
                (RuleArm::Node { type_name }, CandidateKey::Node(..)) => {
                    candidate.types.contains(type_name)
                }
                _ => false,
            };
            if !applies {
                continue;
            }
            // E4(b) — the instance map is keyed by the **rule arm's** type. The
            // candidate's reported `type` is the lexicographically first of the
            // types it instantiates (one item, counted once), which is the wrong
            // key for a rule on the other type.
            let arm_type = match &rule.arm {
                RuleArm::Node { type_name } => Some(type_name.as_str()),
                RuleArm::Fact => None,
            };
            if let Some(violation) = violation_of(&graph, input, rule, &candidate.key, arm_type) {
                violations.push(violation);
            }
        }
        if violations.is_empty() {
            continue;
        }
        violations.sort_by(|a, b| a.rule_key.cmp(&b.rule_key));

        // SH-17/SH-42 — a live waiver excludes its violation from the subject's
        // set; when every violation is waived the subject is suppressed and
        // counted in `waived` (SH-46), never in `total`.
        let live: Vec<Violation> = violations
            .into_iter()
            .filter(|violation| {
                !waived_set.contains(&candidate_identity(
                    &violation.rule_key,
                    &input.wiki_id,
                    &candidate.key,
                ))
            })
            .collect();
        if live.is_empty() {
            waived_count += 1;
            continue;
        }

        let (components, score) = graph.components(&candidate.key);
        let subject = candidate.key.subject(&input.wiki_id);
        let type_resolvable = type_name.as_ref().map(|name| {
            RuleArm::Node {
                type_name: name.clone(),
            }
            .resolvable(&input.registry)
            .unwrap_or(true)
        });
        items.push(EvaluationItem {
            subject: subject.view(),
            type_name: type_name.clone(),
            type_resolvable,
            score,
            components,
            violations: live,
        });
    }

    // SH-25 — score descending, then the field-wise tuple ascending. Score
    // values are exact quarter-units, so the float comparison is total.
    items.sort_by(|a, b| {
        let (a_key, b_key) = (order_tuple(a), order_tuple(b));
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a_key.cmp(&b_key))
    });

    let total = items.len() as u64;
    let mut by_type: BTreeMap<String, u64> = BTreeMap::new();
    let mut by_subject_kind = SubjectKindCounts { node: 0, fact: 0 };
    for item in &items {
        match (&item.subject.subject_kind[..], &item.type_name) {
            ("node", Some(type_name)) => {
                by_subject_kind.node += 1;
                *by_type.entry(type_name.clone()).or_insert(0) += 1;
            }
            ("node", None) => by_subject_kind.node += 1,
            _ => by_subject_kind.fact += 1,
        }
    }

    let window: Vec<EvaluationItem> = items
        .into_iter()
        .skip(usize::try_from(query.offset).unwrap_or(usize::MAX))
        .take(usize::try_from(query.limit).unwrap_or(usize::MAX))
        .collect();

    IncompletePage {
        wiki_id: input.wiki_id.clone(),
        order: INCOMPLETE_ORDER.to_string(),
        // The store fills the watermark in (`change_cursor` at evaluation
        // start); the evaluator never reads the feed (SH-26).
        watermark: String::new(),
        limit: query.limit,
        offset: query.offset,
        candidates: candidates_count,
        total,
        waived: waived_count,
        by_type,
        by_subject_kind,
        items: window,
    }
}

fn order_tuple(item: &EvaluationItem) -> (&'static str, &str, &str, &str) {
    let subject = &item.subject;
    match subject.subject_kind.as_str() {
        "fact" => ("fact", "", "", subject.fact_key.as_deref().unwrap_or("")),
        _ => (
            "node",
            subject.document_id.as_deref().unwrap_or(""),
            subject.node_id.as_deref().unwrap_or(""),
            "",
        ),
    }
}

/// SH-45/E1-2 (L-4) — the `type` filter's addressability gate, expressed as its
/// refusal. `None` means the token is addressable: one of the three built-in node
/// tokens or a **declared** custom node type (SH-3). A **known-but-unaddressable**
/// token (`Community`: a `:Community` row has no `(documentId, nodeId)` identity)
/// answers with the **declare path's own sentence** — one spelling for both entry
/// points — and anything else is the unknown-type sentence (SH-29/L-5/N-21: a typo
/// is a 400, never a silent `candidates: 0`).
pub fn type_refusal(type_name: &str, registry: &ShouldRegistry) -> Option<String> {
    if SHOULD_BUILTIN_NODE_TOKENS.contains(&type_name)
        || registry
            .node_types
            .iter()
            .any(|(name, _)| name == type_name)
    {
        return None;
    }
    if type_name == "Community" {
        return Some(SHOULD_COMMUNITY_UNENUMERABLE.to_string());
    }
    Some(format!("unknown type '{type_name}'"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarter_units_are_the_weighted_sum() {
        assert_eq!(score_quarter_units(0, 30, 10, 5), 0);
        assert_eq!(score_quarter_units(4, 4, 4, 4) as f64 / 4.0, 9.0);
        assert_eq!(score_quarter_units(8, 0, 0, 0) as f64 / 4.0, 8.0);
        assert_eq!(score_quarter_units(1, 5, 5, 5) as f64 / 4.0, 2.25);
        assert_eq!(score_quarter_units(2, 1, 1, 2) as f64 / 4.0, 3.5);
    }

    #[test]
    fn candidate_order_is_field_wise() {
        let mut keys = vec![
            CandidateKey::Node("a".into(), "b".into()),
            CandidateKey::Fact("z".into()),
            CandidateKey::Node("a".into(), "a".into()),
        ];
        keys.sort();
        assert_eq!(
            keys,
            vec![
                CandidateKey::Fact("z".into()),
                CandidateKey::Node("a".into(), "a".into()),
                CandidateKey::Node("a".into(), "b".into()),
            ],
            "fact < node, then (documentId, nodeId) ascending"
        );
    }
}
