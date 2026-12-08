//! D-6(b): the lexical leg on **tantivy**, beside relate.
//!
//! relate v1.5.0 executes full-text `SEARCH` as a live BM25 scan (measured
//! linear: 13.5 ms @2k, 160 ms @20k — see
//! `docs/specs/relate-rebase-review.md` §8.1), so the lexical leg is hosted in
//! a real inverted index instead. The index is a **derived artifact**: the
//! graph in relate stays the single source of truth, every write indexes after
//! its graph commit, and a durable store **rebuilds the sidecar at open** —
//! correct by construction, no staleness window, no cross-store commit.

use std::path::{Path, PathBuf};

use tantivy::collector::TopDocs;
use tantivy::query::{BooleanQuery, Occur, QueryParser, TermQuery};
use tantivy::schema::{Field, IndexRecordOption, Schema, Value, STORED, STRING, TEXT};
use tantivy::{Index, IndexReader, IndexWriter, ReloadPolicy, TantivyDocument, Term};

use crate::relate::{Hit, SpikeResult};

/// A tantivy-backed BM25 index over node text.
pub struct LexicalIndex {
    index: Index,
    reader: IndexReader,
    writer: IndexWriter,
    schema: Schema,
    f_doc: Field,
    f_node: Field,
    f_wiki: Field,
    f_text: Field,
    dir: Option<PathBuf>,
}

fn schema() -> Schema {
    let mut b = Schema::builder();
    // Ids are exact-match strings, never tokenized; all stored so a hit can be
    // returned without a second lookup.
    b.add_text_field("doc_id", STRING | STORED);
    b.add_text_field("node_id", STRING | STORED);
    b.add_text_field("wiki_id", STRING | STORED);
    // The only analyzed field: default tokenizer (lowercase + split), BM25.
    b.add_text_field("text", TEXT | STORED);
    b.build()
}

impl LexicalIndex {
    /// A process-local index (tests, `:memory:`).
    pub fn new_in_ram() -> SpikeResult<Self> {
        Self::from_index(Index::create_in_ram(schema()), None)
    }

    /// A durable index at `dir` (created if absent). A stale or corrupt derived
    /// sidecar (the M-5 *behaviour*, D-3's survivor) costs a **rebuild**, never a
    /// refused boot: if the on-disk index cannot be opened, the derived directory
    /// is discarded and recreated empty; the caller (`open_path`) then rebuilds it
    /// from the graph.
    pub fn open_or_create(dir: &Path) -> SpikeResult<Self> {
        if dir.join("meta.json").exists() {
            if let Ok(index) = Index::open_in_dir(dir) {
                return Self::from_index(index, Some(dir.to_path_buf()));
            }
            // The sidecar is derived; a corrupt one is not user data. Drop it.
            let _ = std::fs::remove_dir_all(dir);
        }
        std::fs::create_dir_all(dir)?;
        let index = Index::create_in_dir(dir, schema())?;
        Self::from_index(index, Some(dir.to_path_buf()))
    }

    fn from_index(index: Index, dir: Option<PathBuf>) -> SpikeResult<Self> {
        let schema = index.schema();
        let f_doc = schema.get_field("doc_id").expect("doc_id field");
        let f_node = schema.get_field("node_id").expect("node_id field");
        let f_wiki = schema.get_field("wiki_id").expect("wiki_id field");
        let f_text = schema.get_field("text").expect("text field");
        let writer = index.writer(50_000_000)?;
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()?;
        Ok(Self {
            index,
            reader,
            writer,
            schema,
            f_doc,
            f_node,
            f_wiki,
            f_text,
            dir,
        })
    }

    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// Queue nodes for indexing; call [`Self::commit`] to publish.
    pub fn add_nodes(
        &mut self,
        wiki_id: &str,
        doc_id: &str,
        nodes: &[(String, String)],
    ) -> SpikeResult<()> {
        for (node_id, text) in nodes {
            let mut d = TantivyDocument::new();
            d.add_text(self.f_doc, doc_id);
            d.add_text(self.f_node, node_id);
            d.add_text(self.f_wiki, wiki_id);
            d.add_text(self.f_text, text);
            self.writer.add_document(d)?;
        }
        Ok(())
    }

    /// Replace one document's rows: delete every row whose `doc_id` term
    /// matches, then queue the new rows. The delete opstamp precedes the adds,
    /// so the new rows survive (tantivy deletes only what was indexed before
    /// the delete).
    pub fn replace_doc(
        &mut self,
        wiki_id: &str,
        doc_id: &str,
        nodes: &[(String, String)],
    ) -> SpikeResult<()> {
        self.writer
            .delete_term(Term::from_field_text(self.f_doc, doc_id));
        self.add_nodes(wiki_id, doc_id, nodes)?;
        self.commit()
    }

    /// Publish the queued documents and reload the reader (manual policy).
    pub fn commit(&mut self) -> SpikeResult<()> {
        self.writer.commit()?;
        self.reader.reload()?;
        Ok(())
    }

    /// Drop every document; a rebuild follows with `add_nodes` + `commit`.
    pub fn clear(&mut self) -> SpikeResult<()> {
        self.writer.delete_all_documents()?;
        Ok(())
    }

    /// BM25 search over one wiki. The wiki filter is a `Must` term on the
    /// exact-match field, so it is applied by the index, not after ranking.
    ///
    /// Ties are made deterministic the same way Gnosis's ordering is: fetch a
    /// wider window, sort by `(score desc, doc_id, node_id)`, then truncate.
    pub fn search(&self, wiki_id: &str, query: &str, k: usize) -> SpikeResult<Vec<Hit>> {
        self.search_opt(Some(wiki_id), query, k)
    }

    /// `wiki = None` searches every wiki (the landed `ragQuery` allows an absent
    /// `wikiId`).
    pub fn search_opt(
        &self,
        wiki_id: Option<&str>,
        query: &str,
        k: usize,
    ) -> SpikeResult<Vec<Hit>> {
        if query.trim().is_empty() || k == 0 {
            return Ok(Vec::new());
        }
        let parser = QueryParser::for_index(&self.index, vec![self.f_text]);
        let (text_query, _errors) = parser.parse_query_lenient(query);
        let mut clauses: Vec<(Occur, Box<dyn tantivy::query::Query>)> =
            vec![(Occur::Must, text_query)];
        if let Some(wiki) = wiki_id {
            let wiki_term = Term::from_field_text(self.f_wiki, wiki);
            clauses.push((
                Occur::Must,
                Box::new(TermQuery::new(wiki_term, IndexRecordOption::Basic)),
            ));
        }
        let boolean = BooleanQuery::new(clauses);

        let searcher = self.reader.searcher();
        let window = k.saturating_mul(8).max(k);
        let top = searcher.search(&boolean, &TopDocs::with_limit(window).order_by_score())?;
        let mut hits: Vec<Hit> = top
            .into_iter()
            .map(|(score, addr)| {
                let doc: TantivyDocument = searcher
                    .doc(addr)
                    .expect("stored document for a returned hit");
                Hit {
                    document_id: field_str(&doc, self.f_doc),
                    node_id: field_str(&doc, self.f_node),
                    score: f64::from(score),
                }
            })
            .collect();
        hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.document_id.cmp(&b.document_id))
                .then_with(|| a.node_id.cmp(&b.node_id))
        });
        hits.truncate(k);
        Ok(hits)
    }

    /// The number of indexed documents (diagnostics/tests).
    pub fn num_docs(&self) -> u64 {
        self.reader.searcher().num_docs()
    }

    pub fn schema(&self) -> &Schema {
        &self.schema
    }
}

fn field_str(doc: &TantivyDocument, field: Field) -> String {
    doc.get_first(field)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string()
}
