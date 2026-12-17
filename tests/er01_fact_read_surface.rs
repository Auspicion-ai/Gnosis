//! **ER-01 E1** — the fact read surface (`GET /wikis/:id/facts` and
//! `GET /wikis/:id/facts/:fact_key`) and its additive store filters.
//!
//! Authority: `docs/specs/er-01-fact-read-surface-review.md` §11 (all six
//! decisions in force) and §10; `docs/specs/gnosis.md` §4.3/§4.5.4;
//! `docs/specs/engine-wire-contract.md` §11 (the 24th row) and §12.
//!
//! The content tests drive the **lib-level** read surface (`gnosis::facts`),
//! which is the exact code the two bin handlers call; the one live test proves
//! the transport's token-less `401` on both routes. The scan bench is a
//! measured, `#[ignore]`d cost probe (run with `--ignored`; its numbers and
//! ceiling are recorded in the ER-01 review §12).

use std::collections::HashMap;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use gnosis::facts::{
    fact_effective_page, get_fact_view, list_facts_page, parse_fact_query, project_citations,
    FactReadQuery,
};
use gnosis::relate::PortStore as Store;
use gnosis::{
    Authority, Authorship, AuthorshipSource, CreateDocumentRequest, DocState, DocumentId, Edge,
    EdgeKind, Graph, ListFactsFilter, Node, NodeId, StoreError, UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn nid(id: &str) -> NodeId {
    NodeId(id.to_string())
}

fn agent_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    }
}

fn content_node(doc: &DocumentId, name: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: nid(name),
        kind: gnosis::NodeKind::Content,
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

async fn new_wiki(store: &Store, name: &str) -> WikiId {
    store.create_wiki(name).await.unwrap().wiki_id
}

async fn new_doc(store: &Store, wiki: &WikiId, title: &str) -> gnosis::Document {
    store
        .create_document(
            wiki,
            CreateDocumentRequest {
                title: title.to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .unwrap()
}

async fn seed_nodes(store: &Store, doc: &gnosis::Document, names: &[&str]) {
    let current = store.get_document(&doc.document_id).await.unwrap();
    store
        .update_document(
            &doc.document_id,
            UpdateDocumentRequest {
                base_revision: current.revision,
                graph: graph_with_nodes(&doc.document_id, names),
                title: None,
                tags: None,
            },
        )
        .await
        .unwrap();
}

async fn create_fact(
    store: &Store,
    wiki: &WikiId,
    doc: &gnosis::Document,
    key: &str,
    citations: &[(DocumentId, NodeId)],
) {
    store
        .create_fact(
            wiki,
            &doc.document_id,
            None,
            key,
            &format!("value of {key}"),
            citations,
            &agent_authorship(),
        )
        .await
        .unwrap();
}

/// A wiki + a home document with two content nodes; the common setup.
async fn fixture(store: &Store, name: &str) -> (WikiId, gnosis::Document) {
    let wiki = new_wiki(store, name).await;
    let doc = new_doc(store, &wiki, "home").await;
    seed_nodes(store, &doc, &["n1", "n2"]).await;
    (wiki, doc)
}

fn query() -> FactReadQuery {
    FactReadQuery::default()
}

// ---------------------------------------------------------------------------
// Both reads + the projection
// ---------------------------------------------------------------------------

/// `listFacts` returns the pinned page shape and the item projection, including
/// the read-only `authorship` and the per-citation wiki/cross-wiki marking.
#[tokio::test]
async fn list_facts_returns_the_page_shape_and_the_projection() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    let other = new_doc(&store, &wiki, "other").await;
    seed_nodes(&store, &other, &["m1"]).await;

    create_fact(
        &store,
        &wiki,
        &home,
        "license",
        &[
            (home.document_id.clone(), nid("n1")),
            (other.document_id.clone(), nid("m1")),
        ],
    )
    .await;

    let page = list_facts_page(&store, &wiki, query()).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.page, 1);
    assert_eq!(page.page_size, 20);
    assert!(!page.cursor.is_empty(), "the page carries a resume cursor");
    assert!(!page.watermark.is_empty(), "the page carries a watermark");
    assert_eq!(page.items.len(), 1);
    let item = &page.items[0];
    assert_eq!(item.fact_key, "license");
    assert_eq!(item.document_id, home.document_id.0);
    assert_eq!(item.node_id, "fact-license");
    assert_eq!(item.value, "value of license");
    assert!(!item.updated_at.is_empty());
    assert_eq!(item.authorship, agent_authorship());
    assert_eq!(item.citations.len(), 2, "both citations are projected");
    for citation in &item.citations {
        assert_eq!(
            citation.wiki_id.as_deref(),
            Some(wiki.0.as_str()),
            "a same-wiki citation names the scoped wiki"
        );
        assert!(!citation.cross_wiki);
    }
    // The cursor is the snapshot token `"<commit>:<page+1>"`.
    assert!(
        page.cursor.starts_with(&format!("{}:", page.watermark)),
        "cursor {:?} must carry the page watermark {:?}",
        page.cursor,
        page.watermark
    );
}

/// `getFact` returns one item in the same projection.
#[tokio::test]
async fn get_fact_returns_one_item_in_the_same_projection() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    create_fact(
        &store,
        &wiki,
        &home,
        "license",
        &[(home.document_id.clone(), nid("n1"))],
    )
    .await;

    let item = get_fact_view(&store, &wiki, "license").await.unwrap();
    assert_eq!(item.fact_key, "license");
    assert_eq!(item.document_id, home.document_id.0);
    assert_eq!(item.node_id, "fact-license");
    assert_eq!(item.value, "value of license");
    assert_eq!(item.authorship, agent_authorship());
    assert_eq!(item.citations.len(), 1);
    assert_eq!(item.citations[0].document_id, home.document_id.0);
    assert_eq!(item.citations[0].node_id, "n1");
    assert_eq!(item.citations[0].wiki_id.as_deref(), Some(wiki.0.as_str()));
    assert!(!item.citations[0].cross_wiki);
}

// ---------------------------------------------------------------------------
// The three filters (home, exact cited pair, cited document alone) + AND(state)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn home_filter_selects_the_facts_home_document() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    let other = new_doc(&store, &wiki, "other").await;
    seed_nodes(&store, &other, &["m1"]).await;
    create_fact(
        &store,
        &wiki,
        &home,
        "home",
        &[(home.document_id.clone(), nid("n1"))],
    )
    .await;
    create_fact(
        &store,
        &wiki,
        &other,
        "other",
        &[(other.document_id.clone(), nid("m1"))],
    )
    .await;

    let page = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            document_id: Some(home.document_id.0.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].fact_key, "home");
}

#[tokio::test]
async fn cited_pair_filter_selects_the_exact_chunk() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    let other = new_doc(&store, &wiki, "other").await;
    seed_nodes(&store, &other, &["m1", "m2"]).await;
    create_fact(
        &store,
        &wiki,
        &home,
        "exact",
        &[(other.document_id.clone(), nid("m1"))],
    )
    .await;
    create_fact(
        &store,
        &wiki,
        &home,
        "sibling",
        &[(other.document_id.clone(), nid("m2"))],
    )
    .await;

    let page = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            cited_document_id: Some(other.document_id.0.clone()),
            cited_node_id: Some("m1".to_string()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].fact_key, "exact");
}

#[tokio::test]
async fn cited_document_filter_selects_the_document_wide_set() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    let other = new_doc(&store, &wiki, "other").await;
    seed_nodes(&store, &other, &["m1", "m2"]).await;
    create_fact(
        &store,
        &wiki,
        &home,
        "a",
        &[(other.document_id.clone(), nid("m1"))],
    )
    .await;
    create_fact(
        &store,
        &wiki,
        &home,
        "b",
        &[(other.document_id.clone(), nid("m2"))],
    )
    .await;
    create_fact(
        &store,
        &wiki,
        &home,
        "c",
        &[(home.document_id.clone(), nid("n1"))],
    )
    .await;

    let page = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            cited_document_id: Some(other.document_id.0.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        page.total, 2,
        "both facts citing the document-wide set match"
    );
    assert_eq!(page.items[0].fact_key, "a");
    assert_eq!(page.items[1].fact_key, "b");
}

#[tokio::test]
async fn home_and_reverse_filters_and_with_state() {
    let store = Store::new();
    let wiki = new_wiki(&store, "w1").await;
    let published = new_doc(&store, &wiki, "published").await;
    seed_nodes(&store, &published, &["n1"]).await;
    let draft = new_doc(&store, &wiki, "draft").await;
    seed_nodes(&store, &draft, &["n2"]).await;
    store
        .publish_document(&published.document_id)
        .await
        .unwrap();

    create_fact(
        &store,
        &wiki,
        &published,
        "published-fact",
        &[(published.document_id.clone(), nid("n1"))],
    )
    .await;
    create_fact(
        &store,
        &wiki,
        &draft,
        "draft-fact",
        &[(draft.document_id.clone(), nid("n2"))],
    )
    .await;

    // home + state AND: the draft document's fact is excluded.
    let page = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            document_id: Some(draft.document_id.0.clone()),
            state: Some(DocState::Published),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(page.total, 0);

    // home + reverse + state all AND together.
    let page = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            document_id: Some(published.document_id.0.clone()),
            cited_document_id: Some(published.document_id.0.clone()),
            cited_node_id: Some("n1".to_string()),
            state: Some(DocState::Published),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].fact_key, "published-fact");
}

#[tokio::test]
async fn store_filter_refuses_a_cited_node_without_its_document() {
    let store = Store::new();
    let (wiki, _home) = fixture(&store, "w1").await;
    let err = store
        .list_facts(
            &wiki,
            &ListFactsFilter {
                cited_node_id: Some(nid("n1")),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert!(matches!(err, StoreError::ValidationError(_)), "{err:?}");
}

// ---------------------------------------------------------------------------
// Paging + the snapshot cursor restart
// ---------------------------------------------------------------------------

/// The load-bearing watermark choice: a **fact** write advances the raw commit
/// sequence (the page watermark) but writes **no** `:Change` row, so the change
/// sequence (`epoch()`) does not move. This is why the fact page cannot use
/// `epoch()`/`last_token()`.
#[tokio::test]
async fn fact_write_advances_the_commit_watermark_not_the_change_sequence() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    let commit_before = store.commit_epoch();
    let change_before = store.epoch();
    create_fact(
        &store,
        &wiki,
        &home,
        "probe",
        &[(home.document_id.clone(), nid("n1"))],
    )
    .await;
    assert!(
        store.commit_epoch() > commit_before,
        "the fact write commits, so the engine's raw commit sequence moves"
    );
    assert_eq!(
        store.epoch(),
        change_before,
        "a plain fact write appends no change row, so the change sequence does not move"
    );
}

#[tokio::test]
async fn paging_continues_the_same_snapshot_and_restarts_on_a_new_commit() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    for key in ["f1", "f2", "f3", "f4", "f5"] {
        create_fact(
            &store,
            &wiki,
            &home,
            key,
            &[(home.document_id.clone(), nid("n1"))],
        )
        .await;
    }

    let first = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            page_size: Some(2),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(first.page, 1);
    assert_eq!(first.items.len(), 2);
    assert_eq!(first.total, 5);
    let commit = first.watermark.clone();
    assert_eq!(first.cursor, format!("{commit}:2"));

    // The same snapshot's cursor continues at page 2.
    let second = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            page_size: Some(2),
            cursor: Some(first.cursor.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(second.page, 2);
    assert_eq!(second.items[0].fact_key, "f3");
    assert_eq!(second.watermark, commit);

    // An unrelated committed write advances the engine's raw commit sequence,
    // so the old snapshot token restarts at page 1 (the snapshot rule).
    let churn = new_wiki(&store, "churn").await;
    let churn_doc = new_doc(&store, &churn, "churn-doc").await;
    seed_nodes(&store, &churn_doc, &["c1"]).await;
    let restarted = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            page_size: Some(2),
            cursor: Some(first.cursor.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_ne!(restarted.watermark, commit, "the commit sequence moved");
    assert_eq!(restarted.page, 1, "a changed commit restarts at page 1");
    assert_eq!(restarted.items[0].fact_key, "f1");
}

#[test]
fn snapshot_cursor_rule_is_total() {
    assert_eq!(fact_effective_page(None, 3, 7), 3);
    assert_eq!(fact_effective_page(Some("7:2"), 1, 7), 2);
    assert_eq!(fact_effective_page(Some("6:2"), 1, 7), 1);
    assert_eq!(fact_effective_page(Some("7:0"), 1, 7), 1);
    assert_eq!(fact_effective_page(Some("nonsense"), 4, 7), 1);
}

// ---------------------------------------------------------------------------
// Unknown wiki / unknown fact / empty wiki / empty key
// ---------------------------------------------------------------------------

#[tokio::test]
async fn unknown_wiki_is_wiki_not_found_on_both_reads() {
    let store = Store::new();
    let ghost = WikiId("ghost".to_string());
    assert_eq!(
        list_facts_page(&store, &ghost, query()).await.unwrap_err(),
        StoreError::WikiNotFound
    );
    assert_eq!(
        get_fact_view(&store, &ghost, "license").await.unwrap_err(),
        StoreError::WikiNotFound
    );
}

#[tokio::test]
async fn unknown_fact_is_fact_not_found_and_distinct_from_document_not_found() {
    let store = Store::new();
    let (wiki, _home) = fixture(&store, "w1").await;
    let err = get_fact_view(&store, &wiki, "ghost").await.unwrap_err();
    assert_eq!(err, StoreError::FactNotFound);
    // The in-process canonical read keeps `DocumentNotFound` (the documented
    // divergence); only the served projection translates it.
    assert_eq!(
        store.get_fact(&wiki, "ghost").await.unwrap_err(),
        StoreError::DocumentNotFound
    );
    assert_ne!(
        StoreError::FactNotFound.wire_code(),
        StoreError::DocumentNotFound.wire_code()
    );
}

#[tokio::test]
async fn empty_fact_key_is_validation_error() {
    let store = Store::new();
    let (wiki, _home) = fixture(&store, "w1").await;
    assert!(matches!(
        get_fact_view(&store, &wiki, "   ").await.unwrap_err(),
        StoreError::ValidationError(_)
    ));
}

#[tokio::test]
async fn empty_wiki_lists_no_facts() {
    let store = Store::new();
    let wiki = new_wiki(&store, "empty").await;
    let page = list_facts_page(&store, &wiki, query()).await.unwrap();
    assert_eq!(page.total, 0);
    assert!(page.items.is_empty());
}

#[test]
fn malformed_filters_are_validation_errors() {
    let mut params = HashMap::new();
    params.insert("cited_node_id".to_string(), "n1".to_string());
    assert!(matches!(
        parse_fact_query(&params),
        Err(StoreError::ValidationError(_))
    ));

    let mut params = HashMap::new();
    params.insert("state".to_string(), "sideways".to_string());
    assert!(matches!(
        parse_fact_query(&params),
        Err(StoreError::ValidationError(_))
    ));

    let mut params = HashMap::new();
    params.insert("page".to_string(), "many".to_string());
    assert!(matches!(
        parse_fact_query(&params),
        Err(StoreError::ValidationError(_))
    ));

    let mut params = HashMap::new();
    params.insert("document_id".to_string(), "   ".to_string());
    assert!(matches!(
        parse_fact_query(&params),
        Err(StoreError::ValidationError(_))
    ));
}

#[tokio::test]
async fn page_bounds_are_validation_errors() {
    let store = Store::new();
    let (wiki, _home) = fixture(&store, "w1").await;
    for (page, page_size) in [(0, 20), (1, 0), (1, 101)] {
        let err = list_facts_page(
            &store,
            &wiki,
            FactReadQuery {
                page: Some(page),
                page_size: Some(page_size),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
        assert!(matches!(err, StoreError::ValidationError(_)), "{err:?}");
    }
}

// ---------------------------------------------------------------------------
// Cross-wiki marking + a multi-citation fact
// ---------------------------------------------------------------------------

#[tokio::test]
async fn cross_wiki_citations_are_marked_and_a_fact_may_carry_many() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    let other_wiki = new_wiki(&store, "w2").await;
    let foreign = new_doc(&store, &other_wiki, "foreign").await;
    seed_nodes(&store, &foreign, &["f1"]).await;

    create_fact(
        &store,
        &wiki,
        &home,
        "mixed",
        &[
            (home.document_id.clone(), nid("n1")),
            (home.document_id.clone(), nid("n2")),
            (foreign.document_id.clone(), nid("f1")),
        ],
    )
    .await;

    let item = get_fact_view(&store, &wiki, "mixed").await.unwrap();
    assert_eq!(item.citations.len(), 3, "all three citations survive");
    let same: Vec<_> = item.citations.iter().filter(|c| !c.cross_wiki).collect();
    let cross: Vec<_> = item.citations.iter().filter(|c| c.cross_wiki).collect();
    assert_eq!(same.len(), 2);
    assert_eq!(cross.len(), 1);
    assert_eq!(cross[0].document_id, foreign.document_id.0);
    assert_eq!(cross[0].wiki_id.as_deref(), Some(other_wiki.0.as_str()));
    for citation in &same {
        assert_eq!(citation.wiki_id.as_deref(), Some(wiki.0.as_str()));
    }
}

// ---------------------------------------------------------------------------
// The batched citation resolution (ER-01 E2)
// ---------------------------------------------------------------------------

/// **ER-01 E2 — the batched citation resolution.** A page of 20 facts × 3
/// citations (home, same-wiki and cross-wiki) resolves every citation's wiki
/// from the single per-page lookup map, with the marking unchanged. The pure
/// projection half is also pinned for a citation whose document is absent from
/// the map: `wiki_id: null`, `cross_wiki: false`, never dropped.
#[tokio::test]
async fn batched_citation_wikis_stay_correct_across_many_facts() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "w1").await;
    let same = new_doc(&store, &wiki, "same").await;
    seed_nodes(&store, &same, &["s1"]).await;
    let other_wiki = new_wiki(&store, "w2").await;
    let foreign = new_doc(&store, &other_wiki, "foreign").await;
    seed_nodes(&store, &foreign, &["f1"]).await;

    for i in 0..20 {
        create_fact(
            &store,
            &wiki,
            &home,
            &format!("f{i:02}"),
            &[
                (home.document_id.clone(), nid("n1")),
                (same.document_id.clone(), nid("s1")),
                (foreign.document_id.clone(), nid("f1")),
            ],
        )
        .await;
    }

    let page = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            page_size: Some(100),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(page.total, 20, "all 20 facts are on the page");
    assert_eq!(page.items.len(), 20);
    for item in &page.items {
        assert_eq!(item.citations.len(), 3, "every citation survives batching");
        for citation in &item.citations {
            let (expected_wiki, expected_cross) = if citation.document_id == home.document_id.0
                || citation.document_id == same.document_id.0
            {
                (Some(wiki.0.as_str()), false)
            } else {
                assert_eq!(citation.document_id, foreign.document_id.0);
                (Some(other_wiki.0.as_str()), true)
            };
            assert_eq!(citation.wiki_id.as_deref(), expected_wiki);
            assert_eq!(citation.cross_wiki, expected_cross);
        }
    }

    // The pure projection: an absent document is `null`, not a dropped citation.
    let mut known = HashMap::new();
    known.insert(same.document_id.clone(), wiki.clone());
    let projected = project_citations(
        &wiki,
        &known,
        &[
            (same.document_id.clone(), nid("s1")),
            (DocumentId("gone".to_string()), nid("g1")),
        ],
    );
    assert_eq!(projected.len(), 2);
    assert_eq!(
        projected[0].wiki_id.as_deref(),
        Some(wiki.0.as_str()),
        "a known citation names its wiki"
    );
    assert!(!projected[0].cross_wiki);
    assert_eq!(projected[1].document_id, "gone");
    assert_eq!(projected[1].wiki_id, None, "a missing document is null");
    assert!(!projected[1].cross_wiki);
}

// ---------------------------------------------------------------------------
// Token-less 401 on both routes (the live transport)
// ---------------------------------------------------------------------------

const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral port");
    listener.local_addr().expect("local addr").port()
}

struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn spawn_server() -> (ServerGuard, String) {
    let port = free_port();
    // The token line goes to stdout; this probe never reads it (it only asserts
    // the token-less refusal), so stdout is nulled to avoid an unread pipe.
    let child = Command::new(SERVER_BIN)
        .arg("--port")
        .arg(port.to_string())
        .env_remove("GNOSIS_SERVER_STORE_PATH")
        .stdout(Stdio::null())
        .spawn()
        .expect("spawn gnosis-server");
    let guard = ServerGuard(child);
    let base = format!("http://127.0.0.1:{port}");
    let client = reqwest::Client::new();
    for _ in 0..100 {
        if let Ok(resp) = client
            .get(format!("{base}/engine/status"))
            .timeout(Duration::from_millis(200))
            .send()
            .await
        {
            if resp.status().is_success() {
                return (guard, base);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("gnosis-server did not become ready on {base}");
}

#[tokio::test]
async fn both_fact_routes_refuse_a_token_less_request_with_401() {
    let (_guard, base) = spawn_server().await;
    let client = reqwest::Client::new();
    for path in ["/wikis/w/facts", "/wikis/w/facts/license"] {
        let resp = client
            .get(format!("{base}{path}"))
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .unwrap_or_else(|e| panic!("GET {path}: {e}"));
        assert_eq!(
            resp.status().as_u16(),
            401,
            "ER-01 E1: {path} is behind the per-request transport layer"
        );
        let body = resp.text().await.unwrap_or_default();
        assert!(
            body.contains("unauthenticated"),
            "the 401 body carries the closed transport code; got {body:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// The measured reverse-scan bench (ignored by default)
// ---------------------------------------------------------------------------

/// **The measured reverse scan.** Seeds 1k and 10k facts in one wiki, then times
/// `list_facts` with `cited_document_id` over the whole set (the O(facts)
/// containment scan, including the adapter's per-row document-state join).
/// The numbers and the stated ceiling are recorded in the ER-01 review §12.
///
/// Ignored by default because it is a cost probe, not a conformance cell; run
/// with `cargo test --test er01_fact_read_surface -- --ignored --test-threads=1 --nocapture`.
#[tokio::test]
#[ignore = "measured scan bench (cost probe); run with --ignored"]
async fn er01_reverse_scan_bench_1k_and_10k() {
    for count in [1_000usize, 10_000usize] {
        let store = Store::new();
        let (wiki, home) = fixture(&store, &format!("bench-{count}")).await;
        let cited = new_doc(&store, &wiki, "cited").await;
        seed_nodes(&store, &cited, &["n1"]).await;
        for i in 0..count {
            create_fact(
                &store,
                &wiki,
                &home,
                &format!("f{i:05}"),
                &[(cited.document_id.clone(), nid("n1"))],
            )
            .await;
        }
        let filter = ListFactsFilter {
            cited_document_id: Some(cited.document_id.clone()),
            page: Some(1),
            page_size: Some(100),
            ..Default::default()
        };
        let started = Instant::now();
        let list = store.list_facts(&wiki, &filter).await.unwrap();
        let scan_elapsed = started.elapsed();
        assert_eq!(list.total as usize, count);

        // **ER-01 E2** — the served page leg: the same scan plus the
        // citation-wiki projection (N per-citation lookups before E2, one
        // batched lookup after). Sampled three times beside the scan so the
        // projection's own delta is visible; the scan leg itself is untouched
        // by E2.
        let mut page_samples = Vec::new();
        for _ in 0..3 {
            let started = Instant::now();
            let page = list_facts_page(
                &store,
                &wiki,
                FactReadQuery {
                    cited_document_id: Some(cited.document_id.0.clone()),
                    page_size: Some(100),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
            page_samples.push(started.elapsed());
            assert_eq!(page.total as usize, count);
            assert_eq!(page.items.len(), 100);
        }
        println!(
            "[ER-01 scan] {count} facts: scan {:?} (total={}, page items={}); \
             page+projection samples {:?}",
            scan_elapsed,
            list.total,
            list.items.len(),
            page_samples
        );
    }
}

/// **ER-01 E2 — the projection leg in isolation.** One page of 100 facts × 3
/// citations (300 citation projections) over a trivial 100-fact scan, so the
/// timing is the citation-wiki resolution: 300 per-citation document lookups
/// before E2, one batched `IN $docs` lookup after. The big bench above is
/// scan-dominated; this probe is where the N+1 lived.
///
/// Ignored with the scan bench; run with the same `--ignored` filter.
#[tokio::test]
#[ignore = "measured projection bench (cost probe); run with --ignored"]
async fn er01_projection_bench_300_citations() {
    let store = Store::new();
    let (wiki, home) = fixture(&store, "projection").await;
    let same = new_doc(&store, &wiki, "same").await;
    seed_nodes(&store, &same, &["s1"]).await;
    let other_wiki = new_wiki(&store, "w2").await;
    let foreign = new_doc(&store, &other_wiki, "foreign").await;
    seed_nodes(&store, &foreign, &["f1"]).await;
    for i in 0..100 {
        create_fact(
            &store,
            &wiki,
            &home,
            &format!("f{i:03}"),
            &[
                (home.document_id.clone(), nid("n1")),
                (same.document_id.clone(), nid("s1")),
                (foreign.document_id.clone(), nid("f1")),
            ],
        )
        .await;
    }
    let warm = list_facts_page(
        &store,
        &wiki,
        FactReadQuery {
            page_size: Some(100),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(warm.items.len(), 100);
    let mut samples = Vec::new();
    for _ in 0..3 {
        let started = Instant::now();
        let page = list_facts_page(
            &store,
            &wiki,
            FactReadQuery {
                page_size: Some(100),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        samples.push(started.elapsed());
        assert_eq!(page.items.len(), 100);
        for item in &page.items {
            assert_eq!(item.citations.len(), 3);
        }
    }
    println!(
        "[ER-01 projection] 100 facts x 3 citations (300 projections): samples {:?}",
        samples
    );
}
