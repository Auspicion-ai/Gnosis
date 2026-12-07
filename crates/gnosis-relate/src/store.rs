//! Phase 1 (D-4): the **document-shaped adapter** over the spike engine.
//!
//! Slice 1: wikis, documents (metadata, revision, state), content/reference
//! nodes, edges (with the reference-state derivation), the publish gate and the
//! consistency report — returning the **landed** `gnosis` types so a parity test
//! compares the two stores field by field.
//!
//! Not here yet (phase 2): facts/citations, communities, entity resolution,
//! authorship, triples, `resolve_references`, the wire layer, durability modes.

use std::collections::{BTreeMap, HashMap};

use gnosis::{
    ConsistencyReferenceReport, DocState, Document, DocumentId, DocumentSummary, Edge, EdgeKind,
    Graph, Node, NodeId, NodeKind, RagResultItem, ReferenceState, Source, StoreError, Wiki, WikiId,
};
use relate::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::{rrf, RelateEngine, SpikeError, SpikeResult};

/// A `RagStore`-shaped facade over [`RelateEngine`].
pub struct RelateStore {
    engine: RelateEngine,
}

impl RelateStore {
    pub fn open_memory(dim: usize) -> SpikeResult<Self> {
        Ok(Self {
            engine: RelateEngine::open_memory(dim)?,
        })
    }

    pub fn open_path(path: &str, dim: usize) -> SpikeResult<Self> {
        Ok(Self {
            engine: RelateEngine::open_path(path, dim)?,
        })
    }

    pub fn engine(&self) -> &RelateEngine {
        &self.engine
    }

    // ------------------------------------------------------------------
    // Wikis and documents
    // ------------------------------------------------------------------

    pub fn create_wiki(&self, name: &str) -> SpikeResult<Wiki> {
        let (id, _) = self.engine.create_wiki(name)?;
        Ok(Wiki {
            wiki_id: WikiId(id),
            name: name.to_string(),
        })
    }

    pub fn create_document(
        &self,
        wiki_id: &WikiId,
        title: &str,
        tags: &[String],
        author: Option<&str>,
    ) -> SpikeResult<Document> {
        let (doc_id, _) = self.engine.create_document(&wiki_id.0, title)?;
        let now = now();
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc_id.as_str().into()));
        p.insert(
            "tags".to_string(),
            Value::List(
                tags.iter()
                    .map(|t| Value::String(t.as_str().into()))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        p.insert(
            "author".to_string(),
            Value::String(author.unwrap_or("").into()),
        );
        p.insert("now".to_string(), Value::String(now.as_str().into()));
        c.query_with_params(
            "MATCH (d:Doc {doc_id: $doc}) \
             SET d.tags = $tags, d.author = $author, d.created_at = $now, d.updated_at = $now",
            p,
        )?;
        self.get_document(&DocumentId(doc_id))?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))
    }

    /// `updateDocument`: replace the node + edge set, bump the revision, and
    /// refresh the lexical sidecar.
    pub fn update_document(
        &self,
        document_id: &DocumentId,
        graph: &Graph,
        vectors: &[(NodeId, Vec<f32>)],
        base_revision: u64,
    ) -> SpikeResult<Document> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let head = c.query_with_params(
            "MATCH (d:Doc {doc_id: $doc}) RETURN d.revision AS rev, d.wiki_id AS wiki",
            p.clone(),
        )?;
        if head.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::DocumentNotFound));
        }
        let revision = as_i64(&head.rows[0][0]).unwrap_or(-1);
        if revision != base_revision as i64 {
            return Err(SpikeError::Store(StoreError::ConflictError));
        }
        let wiki_id = as_str(&head.rows[0][1]).unwrap_or_default();

        // The new node set, for self-referential target resolution.
        let node_map: HashMap<NodeId, (Option<String>, NodeKind)> = graph
            .nodes
            .iter()
            .map(|n| (n.node_id.clone(), (n.value.clone(), n.kind)))
            .collect();

        // Edge states are derived for `state: None`, non-cross-wiki edges — the
        // landed rule (`derive_unstated_reference_states`).
        let mut edge_rows: Vec<Value> = Vec::new();
        for (ord, edge) in graph.edges.iter().enumerate() {
            let state = self.derive_edge_state(edge, document_id, &node_map)?;
            let mut m = BTreeMap::new();
            m.insert("id".to_string(), Value::String(edge_id(edge).into()));
            m.insert(
                "sd".to_string(),
                Value::String(edge.source.0 .0.as_str().into()),
            );
            m.insert(
                "sn".to_string(),
                Value::String(edge.source.1 .0.as_str().into()),
            );
            m.insert(
                "td".to_string(),
                Value::String(edge.target.0 .0.as_str().into()),
            );
            m.insert(
                "tn".to_string(),
                Value::String(edge.target.1 .0.as_str().into()),
            );
            m.insert(
                "kind".to_string(),
                Value::String(edge_kind_str(edge.kind).into()),
            );
            m.insert(
                "state".to_string(),
                match state {
                    Some(s) => Value::String(state_str(s).into()),
                    None => Value::Null,
                },
            );
            m.insert("cross".to_string(), Value::Bool(edge.cross_wiki));
            m.insert(
                "rt".to_string(),
                match &edge.relation_type {
                    Some(s) => Value::String(s.as_str().into()),
                    None => Value::Null,
                },
            );
            m.insert("ord".to_string(), Value::Int(ord as i64));
            edge_rows.push(Value::Map(m.into()));
        }

        // Node rows, split by the presence of an embedding.
        let mut with_vec: Vec<Value> = Vec::new();
        let mut without_vec: Vec<Value> = Vec::new();
        for (ord, node) in graph.nodes.iter().enumerate() {
            let mut m = BTreeMap::new();
            m.insert(
                "key".to_string(),
                Value::String(format!("{}/{}", document_id.0, node.node_id.0).into()),
            );
            m.insert(
                "nid".to_string(),
                Value::String(node.node_id.0.as_str().into()),
            );
            m.insert(
                "kind".to_string(),
                Value::String(node_kind_str(node.kind).into()),
            );
            m.insert(
                "value".to_string(),
                match &node.value {
                    Some(v) => Value::String(v.as_str().into()),
                    None => Value::Null,
                },
            );
            m.insert(
                "fk".to_string(),
                match &node.fact_key {
                    Some(s) => Value::String(s.as_str().into()),
                    None => Value::Null,
                },
            );
            let (td, tn) = match &node.target {
                Some((d, n)) => (
                    Value::String(d.0.as_str().into()),
                    Value::String(n.0.as_str().into()),
                ),
                None => (Value::Null, Value::Null),
            };
            m.insert("td".to_string(), td);
            m.insert("tn".to_string(), tn);
            m.insert("ord".to_string(), Value::Int(ord as i64));
            match vectors.iter().find(|(id, _)| id == &node.node_id) {
                Some((_, vec)) => {
                    m.insert(
                        "vec".to_string(),
                        Value::List(
                            vec.iter()
                                .map(|f| Value::Float(*f as f64))
                                .collect::<Vec<_>>()
                                .into(),
                        ),
                    );
                    with_vec.push(Value::Map(m.into()));
                }
                None => without_vec.push(Value::Map(m.into())),
            }
        }

        c.begin()?;
        let outcome = (|| -> SpikeResult<()> {
            c.query_with_params("MATCH (e:Edge {doc_id: $doc}) DELETE e", p.clone())?;
            c.query_with_params("MATCH (n:N {doc_id: $doc}) DETACH DELETE n", p.clone())?;
            let mut pw = p.clone();
            pw.insert("wiki".to_string(), Value::String(wiki_id.as_str().into()));
            if !with_vec.is_empty() {
                let mut pw = pw.clone();
                pw.insert("rows".to_string(), Value::List(with_vec.clone().into()));
                c.query_with_params(
                    &format!(
                        "UNWIND $rows AS r \
                         CREATE (n:N {{key: r.key, wiki_id: $wiki, doc_id: $doc, node_id: r.nid, \
                                      kind: r.kind, value: r.value, fact_key: r.fk, \
                                      target_doc: r.td, target_node: r.tn, ord: r.ord, \
                                      embedding: vector(r.vec, {}, FLOAT32)}})",
                        self.engine.dim()
                    ),
                    pw,
                )?;
            }
            if !without_vec.is_empty() {
                let mut pw = pw.clone();
                pw.insert("rows".to_string(), Value::List(without_vec.clone().into()));
                c.query_with_params(
                    "UNWIND $rows AS r \
                     CREATE (n:N {key: r.key, wiki_id: $wiki, doc_id: $doc, node_id: r.nid, \
                                  kind: r.kind, value: r.value, fact_key: r.fk, \
                                  target_doc: r.td, target_node: r.tn, ord: r.ord})",
                    pw,
                )?;
            }
            if !edge_rows.is_empty() {
                let mut pe = p.clone();
                pe.insert("wiki".to_string(), Value::String(wiki_id.as_str().into()));
                pe.insert("edges".to_string(), Value::List(edge_rows.clone().into()));
                c.query_with_params(
                    "UNWIND $edges AS e \
                     CREATE (:Edge {edge_id: e.id, doc_id: $doc, wiki_id: $wiki, \
                                    src_doc: e.sd, src_node: e.sn, tgt_doc: e.td, \
                                    tgt_node: e.tn, kind: e.kind, state: e.state, \
                                    cross_wiki: e.cross, relation_type: e.rt, ord: e.ord})",
                    pe,
                )?;
            }
            let mut pn = p.clone();
            pn.insert("now".to_string(), Value::String(now().as_str().into()));
            c.query_with_params(
                "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now",
                pn,
            )?;
            Ok(())
        })();
        match outcome {
            Ok(()) => {
                let _ = c.commit()?;
            }
            Err(e) => {
                let _ = c.rollback();
                return Err(e);
            }
        }

        let pairs: Vec<(String, String)> = graph
            .nodes
            .iter()
            .filter_map(|n| n.value.as_ref().map(|v| (n.node_id.0.clone(), v.clone())))
            .collect();
        self.engine
            .replace_lexical_doc(&wiki_id, &document_id.0, &pairs)?;

        self.get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))
    }

    pub fn get_document(&self, document_id: &DocumentId) -> SpikeResult<Option<Document>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let head = c.query_with_params(
            "MATCH (d:Doc {doc_id: $doc}) \
             RETURN d.wiki_id AS wiki, d.title AS title, d.revision AS rev, d.state AS state, \
                    d.tags AS tags, d.author AS author, d.created_at AS created, \
                    d.updated_at AS updated",
            p.clone(),
        )?;
        if head.rows.is_empty() {
            return Ok(None);
        }
        let row = &head.rows[0];
        let nodes = c.query_with_params(
            "MATCH (n:N {doc_id: $doc}) \
             RETURN n.node_id AS id, n.kind AS kind, n.value AS value, n.fact_key AS fk, \
                    n.target_doc AS td, n.target_node AS tn ORDER BY n.ord",
            p.clone(),
        )?;
        let edges = c.query_with_params(
            "MATCH (e:Edge {doc_id: $doc}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt ORDER BY e.ord",
            p,
        )?;
        Ok(Some(Document {
            document_id: document_id.clone(),
            wiki_id: WikiId(as_str(&row[0]).unwrap_or_default()),
            revision: as_i64(&row[2]).unwrap_or(0).max(0) as u64,
            state: parse_doc_state(&as_str(&row[3]).unwrap_or_default()),
            graph: Graph {
                nodes: nodes
                    .rows
                    .iter()
                    .map(|r| node_from_row(r, document_id))
                    .collect(),
                edges: edges.rows.iter().map(|r| edge_from_row(r)).collect(),
            },
            title: as_str(&row[1]).unwrap_or_default(),
            created_at: as_str(&row[6]).unwrap_or_default(),
            updated_at: as_str(&row[7]).unwrap_or_default(),
            tags: as_str_list(&row[4]),
            author: Some(as_str(&row[5]).unwrap_or_default()).filter(|s| !s.is_empty()),
        }))
    }

    pub fn list_documents(&self, wiki_id: &WikiId) -> SpikeResult<Vec<DocumentSummary>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = c.query_with_params(
            "MATCH (d:Doc {wiki_id: $wiki}) \
             RETURN d.doc_id AS id, d.title AS title, d.state AS state, d.revision AS rev, \
                    d.updated_at AS updated ORDER BY id",
            p,
        )?;
        Ok(r.rows
            .iter()
            .map(|row| DocumentSummary {
                document_id: DocumentId(as_str(&row[0]).unwrap_or_default()),
                wiki_id: wiki_id.clone(),
                title: as_str(&row[1]).unwrap_or_default(),
                state: parse_doc_state(&as_str(&row[2]).unwrap_or_default()),
                revision: as_i64(&row[3]).unwrap_or_default().max(0) as u64,
                updated_at: as_str(&row[4]).unwrap_or_default(),
            })
            .collect())
    }

    // ------------------------------------------------------------------
    // Edges and reference states
    // ------------------------------------------------------------------

    pub fn edges_for_document(&self, document_id: &DocumentId) -> SpikeResult<Vec<Edge>> {
        self.query_edges(
            "MATCH (e:Edge {doc_id: $doc}) RETURN e.src_doc AS sd, e.src_node AS sn, \
             e.tgt_doc AS td, e.tgt_node AS tn, e.kind AS kind, e.state AS state, \
             e.cross_wiki AS cross, e.relation_type AS rt ORDER BY e.ord",
            [("doc", document_id.0.clone())],
        )
    }

    pub fn edges_from(&self, document_id: &DocumentId, node_id: &NodeId) -> SpikeResult<Vec<Edge>> {
        self.query_edges(
            "MATCH (e:Edge {doc_id: $doc, src_node: $node}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt ORDER BY e.ord",
            [("doc", document_id.0.clone()), ("node", node_id.0.clone())],
        )
    }

    pub fn edges_to(&self, document_id: &DocumentId, node_id: &NodeId) -> SpikeResult<Vec<Edge>> {
        self.query_edges(
            "MATCH (e:Edge {tgt_doc: $doc, tgt_node: $node}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt ORDER BY e.ord",
            [("doc", document_id.0.clone()), ("node", node_id.0.clone())],
        )
    }

    pub fn edges_by_kind(
        &self,
        document_id: &DocumentId,
        node_id: &NodeId,
        kind: EdgeKind,
    ) -> SpikeResult<Vec<Edge>> {
        self.query_edges(
            "MATCH (e:Edge {doc_id: $doc, src_node: $node, kind: $kind}) \
             RETURN e.src_doc AS sd, e.src_node AS sn, e.tgt_doc AS td, e.tgt_node AS tn, \
                    e.kind AS kind, e.state AS state, e.cross_wiki AS cross, \
                    e.relation_type AS rt ORDER BY e.ord",
            [
                ("doc", document_id.0.clone()),
                ("node", node_id.0.clone()),
                ("kind", edge_kind_str(kind).to_string()),
            ],
        )
    }

    pub fn doc_head_for_document(&self, document_id: &DocumentId) -> SpikeResult<Node> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let r = c.query_with_params(
            "MATCH (e:Edge {doc_id: $doc, kind: 'DocHead'}) RETURN e.tgt_node AS n LIMIT 1",
            p,
        )?;
        if r.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        let node_id = as_str(&r.rows[0][0]).unwrap_or_default();
        let mut pn = BTreeMap::new();
        pn.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        pn.insert("node".to_string(), Value::String(node_id.as_str().into()));
        let n = c.query_with_params(
            "MATCH (n:N {doc_id: $doc, node_id: $node}) \
             RETURN n.node_id AS id, n.kind AS kind, n.value AS value, n.fact_key AS fk, \
                    n.target_doc AS td, n.target_node AS tn",
            pn,
        )?;
        if n.rows.is_empty() {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        Ok(node_from_row(&n.rows[0], document_id))
    }

    /// §4.4.3 — the publish gate: a `BROKEN`/`STALE` stored reference, or a
    /// non-cross-wiki reference whose target is not live, blocks publication.
    pub fn publish_document(&self, document_id: &DocumentId) -> SpikeResult<Document> {
        let current = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        for edge in &current.graph.edges {
            if !matches!(
                edge.kind,
                EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
            ) {
                continue;
            }
            if matches!(
                edge.state,
                Some(ReferenceState::Broken) | Some(ReferenceState::Stale)
            ) {
                return Err(SpikeError::Store(StoreError::UnresolvedReference));
            }
            if !edge.cross_wiki && !self.target_is_live(&edge.target.0 .0, &edge.target.1 .0)? {
                return Err(SpikeError::Store(StoreError::UnresolvedReference));
            }
        }
        if !current.state.can_transition_to(DocState::Published) {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        self.transition(document_id, DocState::Published)
    }

    pub fn unpublish_document(&self, document_id: &DocumentId) -> SpikeResult<Document> {
        let current = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        if !current.state.can_transition_to(DocState::Draft) {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        self.transition(document_id, DocState::Draft)
    }

    pub fn archive_document(&self, document_id: &DocumentId) -> SpikeResult<Document> {
        let current = self
            .get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))?;
        if !current.state.can_transition_to(DocState::Archived) {
            return Err(SpikeError::Store(StoreError::InvalidState));
        }
        self.transition(document_id, DocState::Archived)
    }

    fn transition(&self, document_id: &DocumentId, to: DocState) -> SpikeResult<Document> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        p.insert("state".to_string(), Value::String(doc_state_str(to).into()));
        p.insert("now".to_string(), Value::String(now().as_str().into()));
        c.query_with_params(
            "MATCH (d:Doc {doc_id: $doc}) \
             SET d.state = $state, d.revision = d.revision + 1, d.updated_at = $now",
            p,
        )?;
        self.get_document(document_id)?
            .ok_or(SpikeError::Store(StoreError::DocumentNotFound))
    }

    /// §4.4.5 — a document is in use when another document references it.
    pub fn delete_document(&self, document_id: &DocumentId) -> SpikeResult<()> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        let incoming = c.query_with_params(
            "MATCH (e:Edge {tgt_doc: $doc}) \
             WHERE e.doc_id <> $doc AND e.kind IN ['Link', 'Embed', 'Crosslink'] \
             RETURN count(e) AS n",
            p.clone(),
        )?;
        let n = incoming
            .rows
            .first()
            .and_then(|r| as_i64(&r[0]))
            .unwrap_or(0);
        if n > 0 {
            return Err(SpikeError::Store(StoreError::DocumentInUse));
        }
        c.query_with_params("MATCH (e:Edge {doc_id: $doc}) DELETE e", p.clone())?;
        c.query_with_params("MATCH (n:N {doc_id: $doc}) DETACH DELETE n", p.clone())?;
        c.query_with_params("MATCH (d:Doc {doc_id: $doc}) DELETE d", p)?;
        self.engine.replace_lexical_doc("", &document_id.0, &[])?;
        Ok(())
    }

    /// §4.4.2 — a targeted reference-state edit (`FRESH`/`STALE`/`RESOLVED`/`BROKEN`).
    pub fn set_reference_state(
        &self,
        document_id: &DocumentId,
        source: &NodeId,
        target: &NodeId,
        state: &str,
    ) -> SpikeResult<Edge> {
        let new_state = parse_reference_state(state).ok_or_else(|| {
            SpikeError::Store(StoreError::ValidationError(
                "invalid reference state".into(),
            ))
        })?;
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert(
            "doc".to_string(),
            Value::String(document_id.0.as_str().into()),
        );
        p.insert("src".to_string(), Value::String(source.0.as_str().into()));
        p.insert("tgt".to_string(), Value::String(target.0.as_str().into()));
        p.insert(
            "state".to_string(),
            Value::String(state_str(new_state).into()),
        );
        c.query_with_params(
            "MATCH (e:Edge {doc_id: $doc, src_node: $src, tgt_node: $tgt}) SET e.state = $state",
            p.clone(),
        )?;
        let mut pn = p.clone();
        pn.insert("now".to_string(), Value::String(now().as_str().into()));
        c.query_with_params(
            "MATCH (d:Doc {doc_id: $doc}) SET d.revision = d.revision + 1, d.updated_at = $now",
            pn,
        )?;
        let edges = self.edges_from(document_id, source)?;
        let edge = edges
            .into_iter()
            .find(|e| e.target.1 == *target)
            .ok_or_else(|| {
                SpikeError::Store(StoreError::ValidationError(
                    "reference edge not found".into(),
                ))
            })?;
        Ok(edge)
    }

    /// §4.4.4 — every reference edge in the wiki.
    pub fn get_consistency_report(
        &self,
        wiki_id: &WikiId,
    ) -> SpikeResult<Vec<ConsistencyReferenceReport>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("wiki".to_string(), Value::String(wiki_id.0.as_str().into()));
        let r = c.query_with_params(
            "MATCH (e:Edge {wiki_id: $wiki}) \
             WHERE e.kind IN ['Link', 'Embed', 'Crosslink'] \
             RETURN e.doc_id AS doc, e.src_node AS node, e.kind AS kind, e.state AS state, \
                    e.tgt_doc AS td, e.tgt_node AS tn, e.cross_wiki AS cross \
             ORDER BY doc, node, kind, td, tn",
            p,
        )?;
        let mut out = Vec::new();
        for row in &r.rows {
            let kind = parse_edge_kind(&as_str(&row[2]).unwrap_or_default());
            let cross = matches!(&row[6], Value::Bool(true));
            let td = as_str(&row[4]).unwrap_or_default();
            let tn = as_str(&row[5]).unwrap_or_default();
            let state = match parse_reference_state(&as_str(&row[3]).unwrap_or_default()) {
                Some(s) => s,
                None => {
                    let live = self.target_is_live(&td, &tn)?;
                    if matches!(kind, EdgeKind::Embed) {
                        if live {
                            ReferenceState::Fresh
                        } else {
                            ReferenceState::Stale
                        }
                    } else if live {
                        ReferenceState::Resolved
                    } else {
                        ReferenceState::Broken
                    }
                }
            };
            out.push(ConsistencyReferenceReport {
                document_id: DocumentId(as_str(&row[0]).unwrap_or_default()),
                node_id: NodeId(as_str(&row[1]).unwrap_or_default()),
                kind,
                state,
                target: (DocumentId(td), NodeId(tn)),
                cross_wiki: cross,
            });
        }
        Ok(out)
    }

    // ------------------------------------------------------------------
    // Retrieval
    // ------------------------------------------------------------------

    pub fn bm25(
        &self,
        wiki_id: &WikiId,
        query: &str,
        top_k: usize,
    ) -> SpikeResult<Vec<RagResultItem>> {
        let hits = self.engine.bm25(&wiki_id.0, query, top_k)?;
        Ok(hits.into_iter().map(item_from_hit).collect())
    }

    pub fn vector(
        &self,
        wiki_id: &WikiId,
        query_vector: &[f32],
        top_k: usize,
    ) -> SpikeResult<Vec<RagResultItem>> {
        let hits = self.engine.vector(&wiki_id.0, query_vector, top_k)?;
        Ok(hits.into_iter().map(item_from_hit).collect())
    }

    pub fn hybrid(
        &self,
        wiki_id: &WikiId,
        query: &str,
        query_vector: &[f32],
        top_k: usize,
    ) -> SpikeResult<Vec<(DocumentId, NodeId)>> {
        let lexical = self.engine.bm25(&wiki_id.0, query, top_k)?;
        let dense = self.engine.vector(&wiki_id.0, query_vector, top_k)?;
        let lists = vec![
            lexical
                .iter()
                .map(|h| (h.document_id.clone(), h.node_id.clone()))
                .collect(),
            dense
                .iter()
                .map(|h| (h.document_id.clone(), h.node_id.clone()))
                .collect(),
        ];
        Ok(rrf(&lists, top_k)
            .into_iter()
            .map(|(d, n)| (DocumentId(d), NodeId(n)))
            .collect())
    }

    // ------------------------------------------------------------------
    // Internals
    // ------------------------------------------------------------------

    fn query_edges<const N: usize>(
        &self,
        query: &str,
        params: [(&str, String); N],
    ) -> SpikeResult<Vec<Edge>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        for (k, v) in params {
            p.insert(k.to_string(), Value::String(v.as_str().into()));
        }
        let r = c.query_with_params(query, p)?;
        Ok(r.rows.iter().map(|row| edge_from_row(row)).collect())
    }

    fn target_is_live(&self, doc: &str, node: &str) -> SpikeResult<bool> {
        if doc.is_empty() || node.is_empty() {
            return Ok(false);
        }
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("td".to_string(), Value::String(doc.into()));
        p.insert("tn".to_string(), Value::String(node.into()));
        let r = c.query_with_params(
            "MATCH (n:N {doc_id: $td, node_id: $tn}) MATCH (d:Doc {doc_id: $td}) \
             RETURN d.state AS state",
            p,
        )?;
        Ok(r.rows
            .first()
            .map(|row| as_str(&row[0]).as_deref() != Some("Archived"))
            .unwrap_or(false))
    }

    fn target_canonical(&self, doc: &str, node: &str) -> SpikeResult<Option<String>> {
        let mut c = self.engine.connection()?;
        let mut p = BTreeMap::new();
        p.insert("td".to_string(), Value::String(doc.into()));
        p.insert("tn".to_string(), Value::String(node.into()));
        let r = c.query_with_params(
            "MATCH (n:N {doc_id: $td, node_id: $tn}) RETURN n.value AS v",
            p,
        )?;
        Ok(r.rows.first().and_then(|row| as_str(&row[0])))
    }

    fn derive_edge_state(
        &self,
        edge: &Edge,
        self_doc: &DocumentId,
        nodes: &HashMap<NodeId, (Option<String>, NodeKind)>,
    ) -> SpikeResult<Option<ReferenceState>> {
        if !matches!(
            edge.kind,
            EdgeKind::Link | EdgeKind::Embed | EdgeKind::Crosslink
        ) || edge.cross_wiki
            || edge.state.is_some()
        {
            return Ok(edge.state);
        }
        let source_value = nodes.get(&edge.source.1).and_then(|(v, _)| v.clone());
        let is_embed = matches!(edge.kind, EdgeKind::Embed)
            || (matches!(edge.kind, EdgeKind::Crosslink) && source_value.is_some());
        let (live, canonical) = if &edge.target.0 == self_doc {
            match nodes.get(&edge.target.1) {
                Some((v, _)) => (true, v.clone()),
                None => (false, None),
            }
        } else {
            (
                self.target_is_live(&edge.target.0 .0, &edge.target.1 .0)?,
                self.target_canonical(&edge.target.0 .0, &edge.target.1 .0)?,
            )
        };
        let state = if is_embed {
            if !live {
                ReferenceState::Stale
            } else {
                match (source_value, canonical) {
                    (Some(s), Some(c)) if s == c => ReferenceState::Fresh,
                    (Some(_), Some(_)) => ReferenceState::Stale,
                    _ => ReferenceState::Fresh,
                }
            }
        } else if live {
            ReferenceState::Resolved
        } else {
            ReferenceState::Broken
        };
        Ok(Some(state))
    }
}

fn item_from_hit(h: crate::Hit) -> RagResultItem {
    RagResultItem {
        document_id: DocumentId(h.document_id),
        node_id: NodeId(h.node_id),
        score: h.score,
        snippet: String::new(),
        source: Source::Local,
        parent: None,
        stale: None,
    }
}

fn node_from_row(row: &[Value], document_id: &DocumentId) -> Node {
    let td = as_str(&row[4]);
    let tn = as_str(&row[5]);
    Node {
        document_id: document_id.clone(),
        node_id: NodeId(as_str(&row[0]).unwrap_or_default()),
        kind: parse_node_kind(&as_str(&row[1]).unwrap_or_default()),
        value: as_str(&row[2]),
        fact_key: as_str(&row[3]),
        target: match (td, tn) {
            (Some(d), Some(n)) if !d.is_empty() && !n.is_empty() => {
                Some((DocumentId(d), NodeId(n)))
            }
            _ => None,
        },
    }
}

fn edge_from_row(row: &[Value]) -> Edge {
    Edge {
        source: (
            DocumentId(as_str(&row[0]).unwrap_or_default()),
            NodeId(as_str(&row[1]).unwrap_or_default()),
        ),
        target: (
            DocumentId(as_str(&row[2]).unwrap_or_default()),
            NodeId(as_str(&row[3]).unwrap_or_default()),
        ),
        kind: parse_edge_kind(&as_str(&row[4]).unwrap_or_default()),
        state: parse_reference_state(&as_str(&row[5]).unwrap_or_default()),
        cross_wiki: matches!(&row[6], Value::Bool(true)),
        relation_type: as_str(&row[7]),
    }
}

fn edge_id(edge: &Edge) -> String {
    format!(
        "{}/{}->{}/{}:{}",
        edge.source.0 .0,
        edge.source.1 .0,
        edge.target.0 .0,
        edge.target.1 .0,
        edge_kind_str(edge.kind)
    )
}

fn now() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default()
}

fn node_kind_str(k: NodeKind) -> &'static str {
    match k {
        NodeKind::Content => "Content",
        NodeKind::Fact => "Fact",
        NodeKind::Reference => "Reference",
        NodeKind::Community => "Community",
    }
}

fn parse_node_kind(s: &str) -> NodeKind {
    match s {
        "Fact" => NodeKind::Fact,
        "Reference" => NodeKind::Reference,
        "Community" => NodeKind::Community,
        _ => NodeKind::Content,
    }
}

fn edge_kind_str(k: EdgeKind) -> &'static str {
    match k {
        EdgeKind::Link => "Link",
        EdgeKind::Embed => "Embed",
        EdgeKind::Crosslink => "Crosslink",
        EdgeKind::DocHead => "DocHead",
        EdgeKind::NextSection => "NextSection",
        EdgeKind::DocEnd => "DocEnd",
        EdgeKind::DocChild => "DocChild",
        EdgeKind::Relation => "Relation",
        EdgeKind::Member => "Member",
    }
}

fn parse_edge_kind(s: &str) -> EdgeKind {
    match s {
        "Embed" => EdgeKind::Embed,
        "Crosslink" => EdgeKind::Crosslink,
        "DocHead" => EdgeKind::DocHead,
        "NextSection" => EdgeKind::NextSection,
        "DocEnd" => EdgeKind::DocEnd,
        "DocChild" => EdgeKind::DocChild,
        "Relation" => EdgeKind::Relation,
        "Member" => EdgeKind::Member,
        _ => EdgeKind::Link,
    }
}

fn state_str(s: ReferenceState) -> &'static str {
    match s {
        ReferenceState::Fresh => "Fresh",
        ReferenceState::Stale => "Stale",
        ReferenceState::Resolved => "Resolved",
        ReferenceState::Broken => "Broken",
    }
}

fn parse_reference_state(s: &str) -> Option<ReferenceState> {
    match s.to_ascii_uppercase().as_str() {
        "FRESH" => Some(ReferenceState::Fresh),
        "STALE" => Some(ReferenceState::Stale),
        "RESOLVED" => Some(ReferenceState::Resolved),
        "BROKEN" => Some(ReferenceState::Broken),
        _ => None,
    }
}

fn doc_state_str(s: DocState) -> &'static str {
    match s {
        DocState::Draft => "Draft",
        DocState::Published => "Published",
        DocState::Archived => "Archived",
    }
}

fn parse_doc_state(s: &str) -> DocState {
    match s {
        "Published" => DocState::Published,
        "Archived" => DocState::Archived,
        _ => DocState::Draft,
    }
}

fn as_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.to_string()),
        _ => None,
    }
}

fn as_i64(v: &Value) -> Option<i64> {
    match v {
        Value::Int(i) => Some(*i),
        _ => None,
    }
}

fn as_str_list(v: &Value) -> Vec<String> {
    match v {
        Value::List(items) => items.iter().filter_map(as_str).collect(),
        _ => Vec::new(),
    }
}
