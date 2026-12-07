//! Phase 1 (D-4): the **document-shaped adapter** over the spike engine.
//!
//! This is the first slice of the `RagStore` port: wikis, documents (metadata,
//! revision, state), content nodes, and the three retrieval legs, returning the
//! **landed** `gnosis` types (`Document`, `Wiki`, `DocumentSummary`,
//! `RagResultItem`) so a parity test can compare the two stores field by field.
//!
//! Not here yet (phase 2): edges/reference states, facts, communities, entity
//! resolution, authorship, triples, the wire layer, durability modes.

use std::collections::BTreeMap;

use gnosis::{
    DocState, Document, DocumentId, DocumentSummary, Edge, Graph, Node, NodeId, NodeKind,
    RagResultItem, Source, Wiki, WikiId,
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
            .ok_or_else(|| not_found("DocumentNotFound"))
    }

    /// `updateDocument`: replace the node set, bump the revision, and refresh the
    /// lexical sidecar. `vectors` supplies the optional embeddings keyed by node
    /// id (the phase-1 shape; the port reads them from the provider seam).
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
            return Err(not_found("DocumentNotFound"));
        }
        let revision = as_i64(&head.rows[0][0]).unwrap_or(-1);
        if revision != base_revision as i64 {
            return Err(not_found("ConflictError"));
        }
        let wiki_id = as_str(&head.rows[0][1]).unwrap_or_default();

        // One transaction: delete the old nodes, write the new ones, bump the
        // document. A failure rolls the whole replace back.
        let mut with_vec: Vec<Value> = Vec::new();
        let mut without_vec: Vec<Value> = Vec::new();
        for node in &graph.nodes {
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
                "text".to_string(),
                Value::String(node.value.clone().unwrap_or_default().into()),
            );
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
                                      text: r.text, embedding: vector(r.vec, {}, FLOAT32)}})",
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
                                  text: r.text})",
                    pw,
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

        // Derived lexical sidecar (after the graph commit; the next open heals a
        // crash between the two).
        let pairs: Vec<(String, String)> = graph
            .nodes
            .iter()
            .filter_map(|n| n.value.as_ref().map(|v| (n.node_id.0.clone(), v.clone())))
            .collect();
        self.engine
            .replace_lexical_doc(&wiki_id, &document_id.0, &pairs)?;

        self.get_document(document_id)?
            .ok_or_else(|| not_found("DocumentNotFound"))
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
            "MATCH (n:N {doc_id: $doc}) RETURN n.node_id AS id, n.text AS text ORDER BY id",
            p,
        )?;
        Ok(Some(Document {
            document_id: document_id.clone(),
            wiki_id: WikiId(as_str(&row[0]).unwrap_or_default()),
            revision: as_i64(&row[2]).unwrap_or(0).max(0) as u64,
            state: parse_state(&as_str(&row[3]).unwrap_or_default()),
            graph: Graph {
                nodes: nodes
                    .rows
                    .iter()
                    .map(|r| Node {
                        document_id: document_id.clone(),
                        node_id: NodeId(as_str(&r[0]).unwrap_or_default()),
                        kind: NodeKind::Content,
                        value: Some(as_str(&r[1]).unwrap_or_default()),
                        fact_key: None,
                        target: None,
                    })
                    .collect(),
                edges: Vec::<Edge>::new(),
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
                state: parse_state(&as_str(&row[2]).unwrap_or_default()),
                revision: as_i64(&row[3]).unwrap_or_default().max(0) as u64,
                updated_at: as_str(&row[4]).unwrap_or_default(),
            })
            .collect())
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

fn not_found(code: &str) -> SpikeError {
    SpikeError::Relate(relate::Error::Semantic(code.to_string()))
}

fn now() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default()
}

fn parse_state(s: &str) -> DocState {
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
