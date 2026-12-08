//! Option A rebase spike — the Gnosis spine over the vendored **relate** engine.
//!
//! Scope (deliberately small): prove the vertical slice that the parity
//! assessment's highest-risk items depend on —
//!
//! 1. domain schema + external-id/revision discipline on a generic property graph;
//! 2. a real lexical leg (D-6(b): **tantivy**, because relate v1.5.0's FTS is a
//!    live scan — see `docs/specs/relate-rebase-review.md` §8.1);
//! 3. a real ANN leg (`VECTOR INDEX … SEARCH`, cosine, in-search prefilter);
//! 4. hybrid RRF whose ordering is **identical** to Gnosis's `rrf_fuse` rule;
//! 5. the monotonic commit sequence (`QueryResult.bookmark` = `relate:<n>`)
//!    that the change cursor / commit token can be built on.
//!
//! What it is **not**: the RagStore port, the wire layer, durability modes,
//! communities/facts/authorship, or the test port. Those are phases 1–3 of
//! `docs/specs/relate-rebase-review.md`.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

use relate::{Database, Value};

mod lexical;
mod port;
mod store;
mod wire;

pub use lexical::LexicalIndex;
pub use port::PortStore;
pub use store::RelateStore;
pub use wire::{
    change_frame, cursor_frame, handle as wire_handle, handle_async as wire_handle_async,
    WireResponse,
};

/// The spike's error surface: the two engines plus I/O.
#[derive(Debug)]
pub enum SpikeError {
    Relate(relate::Error),
    Tantivy(tantivy::TantivyError),
    Io(std::io::Error),
    /// A domain fail-state carried as the landed `StoreError`, so the adapter
    /// and the landed engine fail with the same typed reason.
    Store(crate::StoreError),
}

impl fmt::Display for SpikeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Relate(e) => write!(f, "relate: {e}"),
            Self::Tantivy(e) => write!(f, "tantivy: {e}"),
            Self::Io(e) => write!(f, "io: {e}"),
            Self::Store(e) => write!(f, "store: {e}"),
        }
    }
}

impl std::error::Error for SpikeError {}

impl From<relate::Error> for SpikeError {
    fn from(e: relate::Error) -> Self {
        Self::Relate(e)
    }
}

impl From<tantivy::TantivyError> for SpikeError {
    fn from(e: tantivy::TantivyError) -> Self {
        Self::Tantivy(e)
    }
}

impl From<crate::StoreError> for SpikeError {
    fn from(e: crate::StoreError) -> Self {
        Self::Store(e)
    }
}

impl From<std::io::Error> for SpikeError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

pub type SpikeResult<T> = Result<T, SpikeError>;

/// A node as the spike indexes it. `node_id` is Gnosis's external id
/// (`(documentId, nodeId)` becomes `doc_id` + `node_id` here).
#[derive(Debug, Clone, PartialEq)]
pub struct SpikeNode {
    pub node_id: String,
    pub text: String,
    pub embedding: Option<Vec<f32>>,
}

/// A BM25/vector hit.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub document_id: String,
    pub node_id: String,
    pub score: f64,
}

/// The relate-backed engine spine.
pub struct RelateEngine {
    db: Database,
    dim: usize,
    /// The lexical sidecar. `RefCell` because a tantivy `IndexWriter` needs
    /// exclusive access while the engine's reads take `&self` (the spike is
    /// single-threaded; the port will hold the writer on its writer actor).
    lexical: Mutex<LexicalIndex>,
    /// The latest committed `relate:<n>` sequence (D-2: the wire commit token).
    /// `u64::MAX` is the "no write yet" sentinel.
    last_seq: AtomicU64,
    /// The next commit sequence a write will publish, kept one ahead of the
    /// last observed bookmark. U2b uses it to stamp a `:Change` row **inside**
    /// the mutation's own transaction (C-3), so the row's `seq` is the commit's
    /// own bookmark. It is learned at open by a probe commit (the schema-init
    /// commits make the first sequence unknowable otherwise) and re-set from
    /// every successful bookmark.
    next_seq: AtomicU64,
    /// Set when relate fences the handle after a failed durable write
    /// (`Error::Storage`), so the wire `durability` axis can read `"disabled"`.
    commit_failed: AtomicBool,
}

impl RelateEngine {
    /// Open an in-memory store and create the spike schema.
    pub fn open_memory(dim: usize) -> SpikeResult<Self> {
        Self::from_db(
            Database::open(":memory:")?,
            dim,
            LexicalIndex::new_in_ram()?,
        )
    }

    /// Open (or create) a durable store, then **rebuild** the lexical sidecar
    /// from the graph. The sidecar is a derived artifact; rebuilding at open is
    /// correct by construction (no staleness window, no cross-store commit).
    pub fn open_path(path: &str, dim: usize) -> SpikeResult<Self> {
        let db = Database::open(path)?;
        let lex_dir: PathBuf = lexical_dir(path);
        let lexical = LexicalIndex::open_or_create(&lex_dir)?;
        let engine = Self::from_db(db, dim, lexical)?;
        engine.rebuild_lexical()?;
        Ok(engine)
    }

    fn from_db(db: Database, dim: usize, lexical: LexicalIndex) -> SpikeResult<Self> {
        let engine = Self {
            db,
            dim,
            lexical: Mutex::new(lexical),
            last_seq: AtomicU64::new(u64::MAX),
            next_seq: AtomicU64::new(1),
            commit_failed: AtomicBool::new(false),
        };
        engine.init_schema()?;
        Ok(engine)
    }

    /// Domain schema. The unique constraints are how Gnosis's opaque string
    /// ids survive a store whose own element ids are integers; the vector index
    /// is the dense leg (the lexical leg is the tantivy sidecar).
    fn init_schema(&self) -> SpikeResult<()> {
        let mut c = self.db.connect()?;
        c.query(
            "CREATE CONSTRAINT wiki_id IF NOT EXISTS FOR (w:Wiki) REQUIRE w.wiki_id IS UNIQUE",
        )?;
        c.query("CREATE CONSTRAINT doc_id IF NOT EXISTS FOR (d:Doc) REQUIRE d.doc_id IS UNIQUE")?;
        c.query("CREATE CONSTRAINT node_key IF NOT EXISTS FOR (n:N) REQUIRE n.key IS UNIQUE")?;
        c.query(
            "CREATE CONSTRAINT community_id IF NOT EXISTS FOR (c:Community) \
             REQUIRE c.community_id IS UNIQUE",
        )?;
        c.query("CREATE CONSTRAINT alias_key IF NOT EXISTS FOR (a:Alias) REQUIRE a.key IS UNIQUE")?;
        c.query(
            "CREATE CONSTRAINT canonical_key IF NOT EXISTS FOR (c:Canonical) REQUIRE c.key IS UNIQUE",
        )?;
        c.query("CREATE CONSTRAINT fact_uid IF NOT EXISTS FOR (f:Fact) REQUIRE f.uid IS UNIQUE")?;
        // Kept only for the D-6(b) comparison (`bm25_relate`); the port does not
        // use relate FTS (it is a scan).
        c.query("CREATE FULLTEXT INDEX node_text IF NOT EXISTS FOR (n:N) ON EACH [n.text]")?;
        c.query(&format!(
            "CREATE VECTOR INDEX node_vec IF NOT EXISTS FOR (n:N) ON (n.embedding) \
             WITH [n.wiki_id] \
             OPTIONS {{indexConfig: {{`vector.dimensions`: {}, \
             `vector.similarity_function`: 'cosine'}}}}",
            self.dim
        ))?;
        Ok(())
    }

    /// A store-wide monotonic counter. `:memory:` is single-writer, and the
    /// durable path is one writer per store (relate's own lease), so a `MERGE`
    /// plus a `SET` is sufficient here; the port will run it inside the
    /// caller's transaction.
    pub(crate) fn next_id(&self, counter: &str) -> SpikeResult<u64> {
        let mut c = self.db.connect()?;
        self.next_id_on(&mut c, counter)
    }

    /// [`Self::next_id`] on a caller-held connection, so an id allocation can
    /// share the mutation's transaction (C-3: one commit per mutation).
    pub(crate) fn next_id_on(&self, c: &mut relate::Connection, counter: &str) -> SpikeResult<u64> {
        let mut p = BTreeMap::new();
        p.insert("name".to_string(), Value::String(counter.into()));
        let r = self.write(
            c,
            "MERGE (m:Meta {name: $name}) \
             ON CREATE SET m.next = 0 \
             SET m.next = m.next + 1 \
             RETURN m.next - 1 AS n",
            p,
        )?;
        Ok(as_u64(&r.rows[0][0]).unwrap_or(0))
    }

    /// Learn the live write epoch at open: the schema-init commits consume
    /// relate's sequence before any caller mutation, and the engine exposes no
    /// public read of the commit timestamp, so one benign `Meta` write reports
    /// the current sequence as its own bookmark. U2b needs it to stamp the
    /// `:Change` row inside the mutation's transaction without a wrong first
    /// token. It is a store-owning bookkeeping commit, never a change row.
    pub(crate) fn probe_sequence(&self) -> SpikeResult<u64> {
        let mut c = self.db.connect()?;
        let mut p = BTreeMap::new();
        p.insert(
            "now".to_string(),
            Value::String(format!("{}", std::process::id()).into()),
        );
        let r = self.write(
            &mut c,
            "MERGE (m:Meta {name: 'relate_open'}) SET m.pid = $now",
            p,
        )?;
        Ok(r.bookmark
            .as_deref()
            .and_then(Self::commit_seq_of)
            .unwrap_or(0))
    }

    /// `createWiki` — returns `wiki-N` and the commit bookmark it landed on.
    pub fn create_wiki(&self, name: &str) -> SpikeResult<(String, Option<String>)> {
        let n = self.next_id("id")?;
        let wiki_id = format!("wiki-{n}");
        let mut c = self.db.connect()?;
        let mut p = BTreeMap::new();
        p.insert("id".to_string(), Value::String(wiki_id.as_str().into()));
        p.insert("name".to_string(), Value::String(name.into()));
        let r = self.write(
            &mut c,
            "CREATE (w:Wiki {wiki_id: $id, name: $name}) RETURN w.wiki_id AS id",
            p,
        )?;
        Ok((
            as_str(&r.rows[0][0]).unwrap_or_default(),
            r.bookmark.clone(),
        ))
    }

    /// `createDocument` — a `:Doc` node carrying the external id, revision and
    /// state; returns the bookmark.
    pub fn create_document(
        &self,
        wiki_id: &str,
        title: &str,
    ) -> SpikeResult<(String, Option<String>)> {
        let n = self.next_id("id")?;
        let doc_id = format!("doc-{n}");
        let mut c = self.db.connect()?;
        let mut p = BTreeMap::new();
        p.insert("doc".to_string(), Value::String(doc_id.as_str().into()));
        p.insert("wiki".to_string(), Value::String(wiki_id.into()));
        p.insert("title".to_string(), Value::String(title.into()));
        let r = self.write(
            &mut c,
            "MATCH (w:Wiki {wiki_id: $wiki}) \
             CREATE (d:Doc {doc_id: $doc, wiki_id: $wiki, title: $title, \
                            revision: 0, state: 'Draft'}) \
             RETURN d.doc_id AS id",
            p,
        )?;
        if r.rows.is_empty() {
            // The one place the spike models a fail-state explicitly: a missing
            // wiki is an absence, not an error, in a Cypher write.
            return Err(SpikeError::Relate(relate::Error::Semantic(
                "WikiNotFound".into(),
            )));
        }
        Ok((
            as_str(&r.rows[0][0]).unwrap_or_default(),
            r.bookmark.clone(),
        ))
    }

    /// Index one document node (text + optional embedding): the graph commit
    /// first, then the lexical sidecar.
    pub fn add_node(
        &self,
        wiki_id: &str,
        doc_id: &str,
        node: &SpikeNode,
    ) -> SpikeResult<Option<String>> {
        let bookmark = self.add_node_graph(wiki_id, doc_id, node)?;
        self.lexical.lock().unwrap().add_nodes(
            wiki_id,
            doc_id,
            &[(node.node_id.clone(), node.text.clone())],
        )?;
        self.lexical.lock().unwrap().commit()?;
        Ok(bookmark)
    }

    /// Graph-only write (no lexical), for the batch path.
    fn add_node_graph(
        &self,
        wiki_id: &str,
        doc_id: &str,
        node: &SpikeNode,
    ) -> SpikeResult<Option<String>> {
        let mut c = self.db.connect()?;
        let mut p = BTreeMap::new();
        p.insert(
            "key".to_string(),
            Value::String(format!("{doc_id}/{}", node.node_id).into()),
        );
        p.insert("wiki".to_string(), Value::String(wiki_id.into()));
        p.insert("doc".to_string(), Value::String(doc_id.into()));
        p.insert(
            "nid".to_string(),
            Value::String(node.node_id.as_str().into()),
        );
        p.insert("text".to_string(), Value::String(node.text.as_str().into()));
        let with_embedding = node.embedding.is_some();
        if let Some(vec) = &node.embedding {
            p.insert(
                "vec".to_string(),
                Value::List(
                    vec.iter()
                        .map(|f| Value::Float(*f as f64))
                        .collect::<Vec<_>>()
                        .into(),
                ),
            );
        }
        let cypher = if with_embedding {
            format!(
                "MATCH (d:Doc {{doc_id: $doc}}) \
                 CREATE (n:N {{key: $key, wiki_id: $wiki, doc_id: $doc, node_id: $nid, \
                              text: $text, embedding: vector($vec, {}, FLOAT32)}}) \
                 RETURN n.node_id AS id",
                self.dim
            )
        } else {
            "MATCH (d:Doc {doc_id: $doc}) \
             CREATE (n:N {key: $key, wiki_id: $wiki, doc_id: $doc, node_id: $nid, text: $text}) \
             RETURN n.node_id AS id"
                .to_string()
        };
        let r = self.write(&mut c, &cypher, p)?;
        Ok(r.bookmark.clone())
    }

    /// Batch ingestion: one graph transaction (one commit) for many nodes, then
    /// one lexical commit. Embedded and text-only nodes take separate
    /// `UNWIND`s because `vector(null)` is not a value.
    pub fn add_nodes_batch(
        &self,
        wiki_id: &str,
        doc_id: &str,
        nodes: &[SpikeNode],
    ) -> SpikeResult<Option<String>> {
        let mut with_vec: Vec<Value> = Vec::new();
        let mut without_vec: Vec<Value> = Vec::new();
        for node in nodes {
            let mut m = BTreeMap::new();
            m.insert(
                "key".to_string(),
                Value::String(format!("{doc_id}/{}", node.node_id).into()),
            );
            m.insert(
                "nid".to_string(),
                Value::String(node.node_id.as_str().into()),
            );
            m.insert("text".to_string(), Value::String(node.text.as_str().into()));
            if let Some(vec) = &node.embedding {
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
            } else {
                without_vec.push(Value::Map(m.into()));
            }
        }

        let mut c = self.db.connect()?;
        let mut bookmark = None;
        if !with_vec.is_empty() {
            let mut p = BTreeMap::new();
            p.insert("rows".to_string(), Value::List(with_vec.into()));
            p.insert("wiki".to_string(), Value::String(wiki_id.into()));
            p.insert("doc".to_string(), Value::String(doc_id.into()));
            let r = self.write(
                &mut c,
                &format!(
                    "UNWIND $rows AS r \
                     CREATE (n:N {{key: r.key, wiki_id: $wiki, doc_id: $doc, node_id: r.nid, \
                                  text: r.text, embedding: vector(r.vec, {}, FLOAT32)}})",
                    self.dim
                ),
                p,
            )?;
            bookmark = r.bookmark.clone();
        }
        if !without_vec.is_empty() {
            let mut p = BTreeMap::new();
            p.insert("rows".to_string(), Value::List(without_vec.into()));
            p.insert("wiki".to_string(), Value::String(wiki_id.into()));
            p.insert("doc".to_string(), Value::String(doc_id.into()));
            let r = self.write(
                &mut c,
                "UNWIND $rows AS r \
                 CREATE (n:N {key: r.key, wiki_id: $wiki, doc_id: $doc, node_id: r.nid, \
                              text: r.text})",
                p,
            )?;
            bookmark = r.bookmark.clone();
        }

        // Lexical sidecar: one commit for the whole batch.
        let pairs: Vec<(String, String)> = nodes
            .iter()
            .map(|n| (n.node_id.clone(), n.text.clone()))
            .collect();
        self.lexical
            .lock()
            .unwrap()
            .add_nodes(wiki_id, doc_id, &pairs)?;
        self.lexical.lock().unwrap().commit()?;
        Ok(bookmark)
    }

    /// The lexical leg: tantivy (D-6(b)).
    pub fn bm25(&self, wiki_id: &str, query: &str, k: usize) -> SpikeResult<Vec<Hit>> {
        self.bm25_opt(Some(wiki_id), query, k)
    }

    /// `wiki = None` searches every wiki (the landed `ragQuery` allows an
    /// absent `wikiId`).
    pub fn bm25_opt(&self, wiki_id: Option<&str>, query: &str, k: usize) -> SpikeResult<Vec<Hit>> {
        self.lexical.lock().unwrap().search_opt(wiki_id, query, k)
    }

    /// The relate FTS leg, kept for the comparison that motivated D-6(b).
    /// **Not** the port's lexical path: it is a live BM25 scan (O(N)).
    pub fn bm25_relate(&self, wiki_id: &str, query: &str, k: usize) -> SpikeResult<Vec<Hit>> {
        let mut c = self.db.connect()?;
        let mut p = BTreeMap::new();
        p.insert("q".to_string(), Value::String(query.into()));
        p.insert("wiki".to_string(), Value::String(wiki_id.into()));
        p.insert("k".to_string(), Value::Int(k as i64));
        let r = self.write(
            &mut c,
            "MATCH (n:N) \
             SEARCH n IN (FULLTEXT INDEX node_text FOR $q LIMIT $k) SCORE AS score \
             WHERE n.wiki_id = $wiki \
             RETURN n.doc_id AS doc, n.node_id AS node, score \
             ORDER BY score DESC, doc ASC, node ASC",
            p,
        )?;
        Ok(r.rows.iter().map(|row| hit_from_row(row)).collect())
    }

    /// The dense leg: relate's ANN index, cosine, with the wiki prefilter
    /// declared in the index (`WITH [n.wiki_id]`) and applied **inside** the
    /// search, before ranking and `LIMIT`.
    pub fn vector(&self, wiki_id: &str, qvec: &[f32], k: usize) -> SpikeResult<Vec<Hit>> {
        self.vector_opt(Some(wiki_id), qvec, k)
    }

    /// `wiki = None` searches every wiki.
    pub fn vector_opt(
        &self,
        wiki_id: Option<&str>,
        qvec: &[f32],
        k: usize,
    ) -> SpikeResult<Vec<Hit>> {
        let mut c = self.db.connect()?;
        let mut p = BTreeMap::new();
        p.insert(
            "v".to_string(),
            Value::List(
                qvec.iter()
                    .map(|f| Value::Float(*f as f64))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        );
        p.insert("k".to_string(), Value::Int(k as i64));
        let cypher = match wiki_id {
            Some(_) => {
                p.insert(
                    "wiki".to_string(),
                    Value::String(wiki_id.unwrap_or_default().into()),
                );
                "MATCH (n:N) \
                 SEARCH n IN (VECTOR INDEX node_vec FOR $v WHERE n.wiki_id = $wiki LIMIT $k) \
                 SCORE AS score \
                 RETURN n.doc_id AS doc, n.node_id AS node, score \
                 ORDER BY score DESC, doc ASC, node ASC"
            }
            None => {
                "MATCH (n:N) \
                     SEARCH n IN (VECTOR INDEX node_vec FOR $v LIMIT $k) \
                     SCORE AS score \
                     RETURN n.doc_id AS doc, n.node_id AS node, score \
                     ORDER BY score DESC, doc ASC, node ASC"
            }
        };
        let r = self.write(&mut c, cypher, p)?;
        Ok(r.rows.iter().map(|row| hit_from_row(row)).collect())
    }

    /// Hybrid: tantivy BM25 + relate ANN, fused by the **Gnosis RRF rule** —
    /// k = 60, each key's contributions summed in ascending order (the
    /// associativity fix from decision `PBT-GATE-MANDATORY`), ties broken by
    /// `(documentId, nodeId)` ascending.
    pub fn hybrid(
        &self,
        wiki_id: &str,
        query: &str,
        qvec: &[f32],
        k: usize,
    ) -> SpikeResult<Vec<(String, String)>> {
        let lexical = self.bm25(wiki_id, query, k)?;
        let dense = self.vector(wiki_id, qvec, k)?;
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
        Ok(rrf(&lists, k))
    }

    /// Rebuild the lexical sidecar from the graph (the single source of truth).
    pub fn rebuild_lexical(&self) -> SpikeResult<()> {
        let mut c = self.db.connect()?;
        let r = c.query(
            "MATCH (n:N) \
             RETURN n.doc_id AS doc, n.node_id AS node, n.wiki_id AS wiki, n.text AS text",
        )?;
        let mut lx = self.lexical.lock().unwrap();
        lx.clear()?;
        for row in &r.rows {
            let doc = as_str(&row[0]).unwrap_or_default();
            let node = as_str(&row[1]).unwrap_or_default();
            let wiki = as_str(&row[2]).unwrap_or_default();
            let text = as_str(&row[3]).unwrap_or_default();
            lx.add_nodes(&wiki, &doc, &[(node, text)])?;
        }
        lx.commit()?;
        Ok(())
    }

    /// The configured embedding dimension (the adapter's schema statements).
    pub fn dim(&self) -> usize {
        self.dim
    }

    /// Run one statement and record its commit sequence (D-2's token) and a
    /// fenced-handle failure (`durability: "disabled"`). Reads have no bookmark,
    /// so they leave the token untouched.
    pub(crate) fn write(
        &self,
        c: &mut relate::Connection,
        cypher: &str,
        params: BTreeMap<String, Value>,
    ) -> SpikeResult<relate::QueryResult> {
        match c.query_with_params(cypher, params) {
            Ok(r) => {
                if let Some(b) = &r.bookmark {
                    if let Some(seq) = Self::commit_seq_of(b) {
                        self.last_seq.store(seq, Ordering::Release);
                        self.next_seq
                            .store(seq.saturating_add(1), Ordering::Release);
                        self.commit_failed.store(false, Ordering::Release);
                    }
                }
                Ok(r)
            }
            Err(e) => {
                if matches!(e, relate::Error::Storage(_)) {
                    self.commit_failed.store(true, Ordering::Release);
                }
                Err(SpikeError::Relate(e))
            }
        }
    }

    /// Record an explicit transaction's commit bookmark (a `commit()` is not a
    /// `write()`; the token must still advance).
    pub(crate) fn record_bookmark(&self, bookmark: Option<String>) {
        if let Some(seq) = bookmark.as_deref().and_then(Self::commit_seq_of) {
            self.last_seq.store(seq, Ordering::Release);
            self.next_seq
                .store(seq.saturating_add(1), Ordering::Release);
            self.commit_failed.store(false, Ordering::Release);
        }
    }

    /// Restore the public commit token from the persisted change head at open
    /// (U2b: the token is restart-comparable). This deliberately does **not**
    /// move `next_seq`: the probe commit that follows an open already learned
    /// the live write epoch, which may be ahead of the change head because
    /// non-change commits (schema init, audit) also consume relate sequences.
    pub(crate) fn record_token(&self, seq: u64) {
        if seq > 0 {
            self.last_seq.store(seq, Ordering::Release);
        }
    }

    /// The next commit sequence a write will publish (see [`Self::next_seq`]).
    pub(crate) fn next_seq(&self) -> u64 {
        self.next_seq.load(Ordering::Acquire)
    }

    /// The latest committed sequence (D-2's commit token), if any write landed.
    pub fn last_token(&self) -> Option<u64> {
        let v = self.last_seq.load(Ordering::Acquire);
        if v == u64::MAX {
            None
        } else {
            Some(v)
        }
    }

    /// Whether a durable write failed and relate fenced the handle.
    pub fn durability_disabled(&self) -> bool {
        self.commit_failed.load(Ordering::Acquire)
    }

    /// Latch the fenced-handle state (a commit returned `Error::Storage`).
    pub(crate) fn fence(&self) {
        self.commit_failed.store(true, Ordering::Release);
    }

    /// A fresh connection (the adapter's transaction seams use it).
    pub fn connection(&self) -> SpikeResult<relate::Connection> {
        Ok(self.db.connect()?)
    }

    /// Replace one document's lexical rows (the sidecar's write path).
    pub fn replace_lexical_doc(
        &self,
        wiki_id: &str,
        doc_id: &str,
        nodes: &[(String, String)],
    ) -> SpikeResult<()> {
        self.lexical
            .lock()
            .unwrap()
            .replace_doc(wiki_id, doc_id, nodes)
    }

    pub fn lexical_num_docs(&self) -> u64 {
        self.lexical.lock().unwrap().num_docs()
    }

    /// The store's commit sequence as a `u64`, parsed from the last write's
    /// bookmark (`relate:<n>`). This is the change-cursor / commit-token
    /// primitive: monotonic across every connection and surface (ADR-0502 §7).
    pub fn commit_seq_of(bookmark: &str) -> Option<u64> {
        bookmark.strip_prefix("relate:")?.parse().ok()
    }
}

fn lexical_dir(store_path: &str) -> PathBuf {
    // A sibling directory, never inside relate's store (whose layout is its
    // own): `<store>.lexical`.
    PathBuf::from(format!("{store_path}.lexical"))
}

/// The exact Gnosis RRF rule (see `crate::rrf_fuse`): contributions are
/// grouped per key and summed in ascending order, so mathematically-tied keys
/// cannot land one ULP apart by list order; the final order is score
/// descending then `(documentId, nodeId)` ascending.
pub fn rrf(lists: &[Vec<(String, String)>], top_k: usize) -> Vec<(String, String)> {
    const K: f64 = 60.0;
    let mut contributions: BTreeMap<(String, String), Vec<f64>> = BTreeMap::new();
    for list in lists {
        for (i, key) in list.iter().enumerate() {
            contributions
                .entry(key.clone())
                .or_default()
                .push(1.0 / (K + (i as f64 + 1.0)));
        }
    }
    let mut fused: Vec<((String, String), f64)> = contributions
        .into_iter()
        .map(|(key, mut cs)| {
            cs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            (key, cs.iter().sum())
        })
        .collect();
    fused.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    fused.into_iter().take(top_k).map(|(key, _)| key).collect()
}

fn as_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.to_string()),
        _ => None,
    }
}

fn as_u64(v: &Value) -> Option<u64> {
    match v {
        Value::Int(i) if *i >= 0 => Some(*i as u64),
        _ => None,
    }
}

fn as_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Float(f) => Some(*f),
        Value::Int(i) => Some(*i as f64),
        _ => None,
    }
}

fn hit_from_row(row: &[Value]) -> Hit {
    Hit {
        document_id: as_str(&row[0]).unwrap_or_default(),
        node_id: as_str(&row[1]).unwrap_or_default(),
        score: as_f64(&row[2]).unwrap_or_default(),
    }
}
