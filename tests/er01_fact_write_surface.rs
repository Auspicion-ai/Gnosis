//! **ER-01W W1** — the C-3-compliant fact **create** (`POST /graph/facts`,
//! `payload.method = "createFact"`) and its one-transaction `:Change` row.
//!
//! Authority: `docs/specs/er-01-fact-write-review.md` §3–§5 and §8's decisions
//! (the route, the token only on the applied create, the required home
//! document); `docs/specs/er-01-fact-read-surface-review.md` §11 (the E1
//! FactView/projection/watermark); `docs/specs/engine-wire-contract.md` §11's
//! closed `kind` vocabulary (`create_fact` is already a member).
//!
//! Three layers are asserted here:
//!
//! * the store's transaction: the fact and its `:Change` row commit together,
//!   the token is that row's `seq`, and a forced commit failure leaves neither;
//! * the lib wire dispatcher (`gnosis::relate::wire::handle`): the exact request
//!   decode, the E1 item projection, the decimal token, and every refusal with
//!   no token;
//! * the live `gnosis-server`: the route is authenticated and wired end to end —
//!   create → both E1 read routes → the reverse filters → the `/changes` frame
//!   whose cursor equals the token → the duplicate 409 without a token.

use std::io::BufRead;
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::StreamExt;
use serde_json::{json, Value};

use gnosis::crud::{encode_crud_request, CrudMethod, CrudRequestArgs};
use gnosis::relate::{wire_handle, RelateStore};
use gnosis::store::UpdateDocumentRequest;
use gnosis::{
    Authority, Authorship, AuthorshipSource, CreateDocumentRequest, DocumentId, Edge, EdgeKind,
    Graph, ListFactsFilter, Node, NodeId, NodeKind, StoreError, WikiId,
};

// ---------------------------------------------------------------------------
// Fixtures (the E1 target's shapes)
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn did(s: &str) -> DocumentId {
    DocumentId(s.to_string())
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

/// A wiki + a home document carrying two content nodes.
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

/// A second wiki + document + one content node (the cross-wiki citation target).
fn seeded_cited_wiki(store: &RelateStore, name: &str) -> (WikiId, DocumentId) {
    seeded_wiki(store, name)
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

/// One `createFact` envelope with the A1/A2 spellings.
fn create_fact_envelope(
    wiki: &WikiId,
    document: &DocumentId,
    key: &str,
    value: &str,
    citations: &[(&DocumentId, &str)],
    caller: Option<&str>,
    authorship: Option<Value>,
) -> String {
    let mut args = json!({
        "wikiId": wiki.0,
        "documentId": document.0,
        "factKey": key,
        "value": value,
        "citations": citations
            .iter()
            .map(|(d, n)| json!({"documentId": d.0, "nodeId": n}))
            .collect::<Vec<_>>(),
    });
    if let Some(c) = caller {
        args["caller"] = json!(c);
    }
    if let Some(a) = authorship {
        args["authorship"] = a;
    }
    json!({
        "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
        "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
        "payload": {"method": "createFact", "args": args},
    })
    .to_string()
}

fn parsed(resp: &gnosis::relate::WireResponse) -> Value {
    serde_json::from_str(&resp.body).unwrap_or_else(|e| panic!("body is JSON: {e}: {}", resp.body))
}

// ---------------------------------------------------------------------------
// The store transaction (C-3)
// ---------------------------------------------------------------------------

/// The row and the fact share **one** commit: the token is the row's `seq`
/// (== the feed cursor), the row is `create_fact` scoped to the wiki with the
/// derived home node (`fact-<key>`) and no edges.
#[test]
fn create_fact_changed_commits_the_fact_and_its_change_row_together() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    assert_eq!(store.change_cursor().unwrap(), 0, "no change rows yet");

    let (fact, token) = store
        .create_fact_changed(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect("createFact");
    assert_eq!(
        token,
        store.change_cursor().unwrap(),
        "token == feed cursor"
    );
    assert_eq!(fact.fact_key, "license");
    assert_eq!(fact.node_id, nid("fact-license"));
    assert_eq!(fact.document_id, home);
    assert_eq!(fact.authorship, agent_authorship());

    let row = store
        .changes_since(token - 1)
        .expect("the retained change row")
        .into_iter()
        .find(|r| r.seq == token)
        .expect("the create_fact row is retained");
    assert_eq!(row.kind, "create_fact");
    assert_eq!(row.wiki_id.as_deref(), Some(wiki.0.as_str()));
    assert_eq!(row.node_ids, vec!["fact-license".to_string()]);
    assert!(row.edge_ids.is_empty(), "a fact create adds no edge");
    assert!(!row.timestamp.is_empty(), "the ISO timestamp is on the row");
    assert!(
        store.changes_since(token).unwrap().is_empty(),
        "the token is the row's own cursor, not a later head"
    );

    // The fact is genuinely persisted (not merely returned).
    let read = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(read, fact);
}

/// A forced commit failure rolls the whole transaction back: no fact, no row,
/// and the change head does not move.
#[test]
fn forced_commit_failure_leaves_no_fact_and_no_change_row() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let before = store.change_epoch();

    store.fail_next_commit_for_test();
    let err = store
        .create_fact_changed(
            &wiki,
            &home,
            None,
            "license",
            "MIT",
            &[(home.clone(), nid("n1"))],
            &agent_authorship(),
        )
        .expect_err("the injected commit failure refuses the write");
    assert!(
        matches!(
            err,
            gnosis::relate::SpikeError::Relate(relate::Error::Storage(_))
        ),
        "the fenced-handle class: {err:?}"
    );

    assert!(
        matches!(
            store.get_fact(&wiki, "license"),
            Err(gnosis::relate::SpikeError::Store(
                StoreError::DocumentNotFound
            ))
        ),
        "the rolled-back create left no fact"
    );
    assert!(
        store.changes_since(0).unwrap().is_empty(),
        "the rolled-back transaction left no change row"
    );
    assert_eq!(store.change_epoch(), before, "the change head did not move");
}

/// The home-document check lives in the store, so the in-process path and the
/// wire agree: a dangling home is `DocumentNotFound`, never a fact the list
/// join would later drop.
#[test]
fn a_missing_home_document_is_document_not_found_on_both_store_paths() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let dangling = did("doc-nope");

    for err in [
        store
            .create_fact(
                &wiki,
                &dangling,
                None,
                "k",
                "v",
                &[(home.clone(), nid("n1"))],
                &agent_authorship(),
            )
            .unwrap_err(),
        store
            .create_fact_changed(
                &wiki,
                &dangling,
                None,
                "k",
                "v",
                &[(home.clone(), nid("n1"))],
                &agent_authorship(),
            )
            .unwrap_err(),
    ] {
        assert!(
            matches!(
                err,
                gnosis::relate::SpikeError::Store(StoreError::DocumentNotFound)
            ),
            "a missing home document is the not-found class: {err:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// The wire shape (the lib dispatcher — the codec + store the bin calls)
// ---------------------------------------------------------------------------

/// The applied create answers 200 with `resultVersion: 2`, a **decimal** token
/// equal to the change row's cursor, and the E1 item projection (citations
/// resolved with `wiki_id`/`cross_wiki`, the authorship round-tripped).
#[test]
fn wire_create_returns_the_e1_view_and_a_decimal_token() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let (cited_wiki, cited_doc) = seeded_cited_wiki(&store, "w-other");

    let body = create_fact_envelope(
        &wiki,
        &home,
        "license",
        "MIT",
        &[(&home, "n1"), (&cited_doc, "n1")],
        Some("shell-1"),
        Some(authorship_json()),
    );
    let resp = wire_handle(&store, "POST", "/graph/facts", &body);
    assert_eq!(resp.status, 200, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["method"], "createFact");
    assert_eq!(env["payload"]["resultVersion"], 2);
    let token = env["payload"]["commitToken"]
        .as_str()
        .expect("the token is a decimal string");
    let token: u64 = token.parse().expect("the token is a decimal integer");
    assert_eq!(
        token,
        store.change_cursor().unwrap(),
        "token == feed cursor"
    );

    let result = &env["payload"]["result"];
    assert_eq!(result["fact_key"], "license");
    assert_eq!(result["document_id"], home.0);
    assert_eq!(result["node_id"], "fact-license");
    assert_eq!(result["value"], "MIT");
    assert!(
        !result["updated_at"].as_str().unwrap_or_default().is_empty(),
        "the ISO timestamp is projected"
    );
    assert_eq!(
        result["authorship"],
        json!({"source": "Agent", "authority": "HumanSenior"}),
        "the presented authorship round-trips"
    );
    let citations = result["citations"].as_array().expect("citations");
    assert_eq!(citations.len(), 2, "the two citations are projected");
    assert_eq!(citations[0]["document_id"], home.0);
    assert_eq!(citations[0]["node_id"], "n1");
    assert_eq!(citations[0]["wiki_id"], wiki.0);
    assert_eq!(citations[0]["cross_wiki"], false);
    assert_eq!(citations[1]["document_id"], cited_doc.0);
    assert_eq!(citations[1]["wiki_id"], cited_wiki.0);
    assert_eq!(
        citations[1]["cross_wiki"], true,
        "a citation out of the wiki is marked"
    );

    // The reads serve the same item, and both reverse filters select.
    let exact = store.get_fact(&wiki, "license").expect("the fact");
    assert_eq!(exact.value, "MIT");
    for filter in [
        ListFactsFilter {
            document_id: Some(home.clone()),
            ..Default::default()
        },
        ListFactsFilter {
            cited_document_id: Some(home.clone()),
            cited_node_id: Some(nid("n1")),
            ..Default::default()
        },
        // The document-wide reverse filter (the node omitted).
        ListFactsFilter {
            cited_document_id: Some(cited_doc.clone()),
            ..Default::default()
        },
    ] {
        let list = store.list_facts(&wiki, &filter).expect("the filtered list");
        assert_eq!(
            list.total, 1,
            "the filter selects the created fact: {filter:?}"
        );
        assert_eq!(list.items[0].fact_key, "license");
    }

    // The `/changes` frame names the row and its cursor equals the token.
    let rows = store.changes_since(token - 1).expect("the change row");
    assert_eq!(rows.len(), 1);
    let frame = gnosis::relate::change_frame(&rows[0]);
    assert!(
        frame.contains(&format!("\"cursor\":\"{token}\"")),
        "the frame cursor equals the token: {frame}"
    );
    assert!(frame.contains("\"kind\":\"create_fact\""), "{frame}");
    assert!(frame.contains("\"nodeIds\":[\"fact-license\"]"), "{frame}");
}

/// A duplicate `(wikiId, factKey)` is 409 and carries **no** token (decision 2).
#[test]
fn wire_duplicate_is_conflict_without_a_token() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");
    let body = create_fact_envelope(
        &wiki,
        &home,
        "license",
        "MIT",
        &[(&home, "n1")],
        Some("shell-1"),
        Some(authorship_json()),
    );
    assert_eq!(
        wire_handle(&store, "POST", "/graph/facts", &body).status,
        200
    );
    let resp = wire_handle(&store, "POST", "/graph/facts", &body);
    assert_eq!(resp.status, 409, "{}", resp.body);
    let env = parsed(&resp);
    assert_eq!(env["payload"]["error"]["code"], "conflict");
    assert!(
        env["payload"].get("commitToken").is_none(),
        "a refusal never carries a token: {}",
        resp.body
    );
}

/// The refusal matrix: unresolved citation / empty key / empty value are 400
/// `validation_error`; an unknown wiki or home document is 404; a missing
/// `caller` or `authorship` is 400 `invalid_envelope`.
#[test]
fn wire_create_refusals_are_the_pinned_statuses_and_never_carry_a_token() {
    let store = RelateStore::open_memory(2).expect("adapter");
    let (wiki, home) = seeded_wiki(&store, "w1");

    let cases: Vec<(&str, String, u16, &str)> = vec![
        (
            "unresolved citation",
            create_fact_envelope(
                &wiki,
                &home,
                "k1",
                "v",
                &[(&home, "no-such-node")],
                Some("shell-1"),
                Some(authorship_json()),
            ),
            400,
            "validation_error",
        ),
        (
            "empty fact key",
            create_fact_envelope(
                &wiki,
                &home,
                "  ",
                "v",
                &[(&home, "n1")],
                Some("shell-1"),
                Some(authorship_json()),
            ),
            400,
            "validation_error",
        ),
        (
            "empty value",
            create_fact_envelope(
                &wiki,
                &home,
                "k2",
                " ",
                &[(&home, "n1")],
                Some("shell-1"),
                Some(authorship_json()),
            ),
            400,
            "validation_error",
        ),
        (
            "unknown wiki",
            create_fact_envelope(
                &WikiId("wiki-nope".into()),
                &home,
                "k3",
                "v",
                &[(&home, "n1")],
                Some("shell-1"),
                Some(authorship_json()),
            ),
            404,
            "wiki_not_found",
        ),
        (
            "unknown home document",
            create_fact_envelope(
                &wiki,
                &did("doc-nope"),
                "k4",
                "v",
                &[(&home, "n1")],
                Some("shell-1"),
                Some(authorship_json()),
            ),
            404,
            // The §11 code for `StoreError::DocumentNotFound` is the landed
            // `not_found` (the fact read's `fact_not_found` is the distinct
            // 24th row); no new code is added by W1.
            "not_found",
        ),
        (
            "missing caller",
            create_fact_envelope(
                &wiki,
                &home,
                "k5",
                "v",
                &[(&home, "n1")],
                None,
                Some(authorship_json()),
            ),
            400,
            "invalid_envelope",
        ),
        (
            "missing authorship",
            create_fact_envelope(
                &wiki,
                &home,
                "k6",
                "v",
                &[(&home, "n1")],
                Some("shell-1"),
                None,
            ),
            400,
            "invalid_envelope",
        ),
        (
            "unknown authorship token",
            create_fact_envelope(
                &wiki,
                &home,
                "k7",
                "v",
                &[(&home, "n1")],
                Some("shell-1"),
                Some(json!({"source": "Robot", "authority": "HumanSenior"})),
            ),
            400,
            "invalid_envelope",
        ),
    ];

    for (what, body, status, code) in cases {
        let resp = wire_handle(&store, "POST", "/graph/facts", &body);
        assert_eq!(resp.status, status, "{what}: {}", resp.body);
        let env = parsed(&resp);
        if code == "invalid_envelope" {
            // A transport decode failure renders the NEW-2 `{code, message}`
            // shape (no envelope, no method, no token).
            assert_eq!(env["code"], code, "{what}: {}", resp.body);
            assert!(
                env.get("commitToken").is_none(),
                "{what} must not carry a token: {}",
                resp.body
            );
        } else {
            assert_eq!(env["payload"]["method"], "createFact", "{what}");
            assert_eq!(env["payload"]["error"]["code"], code, "{what}");
            assert!(
                env["payload"].get("commitToken").is_none(),
                "{what} must not carry a token: {}",
                resp.body
            );
        }
    }
    assert_eq!(
        store.change_cursor().unwrap(),
        0,
        "no refusal committed a change row"
    );
}

// ---------------------------------------------------------------------------
// The live transport (the bin's own route)
// ---------------------------------------------------------------------------

const SERVER_BIN: &str = env!("CARGO_BIN_EXE_gnosis-server");
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

fn read_hand_over_line(child: &mut Child) -> String {
    let stdout = child
        .stdout
        .take()
        .expect("the child's stdout must be piped");
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .expect("read the child's stdout");
        assert_ne!(read, 0, "the child closed stdout before its hand-over line");
        if let Some(token) = line.strip_prefix(FRAME_PREFIX) {
            return token.trim_end_matches('\n').to_string();
        }
    }
}

struct ServerGuard(Child);
impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn spawn_server() -> (ServerGuard, String, String) {
    let port = free_port();
    #[allow(clippy::zombie_processes)]
    let mut child = Command::new(SERVER_BIN)
        .arg("--port")
        .arg(port.to_string())
        .env_remove("GNOSIS_SERVER_STORE_PATH")
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn gnosis-server");
    let base = format!("http://127.0.0.1:{port}");
    let token = read_hand_over_line(&mut child);
    let client = reqwest::Client::new();
    for _ in 0..100 {
        if let Ok(resp) = client
            .get(format!("{base}/engine/status"))
            .timeout(Duration::from_millis(200))
            .send()
            .await
        {
            if resp.status().is_success() {
                return (ServerGuard(child), base, token);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("gnosis-server did not become ready on {base}");
}

fn bearer(token: &str) -> reqwest::header::HeaderMap {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
            .expect("a valid bearer header"),
    );
    headers
}

async fn post_json(
    client: &reqwest::Client,
    base: &str,
    path: &str,
    body: String,
    token: Option<&str>,
) -> (u16, String) {
    let mut req = client.post(format!("{base}{path}")).body(body);
    if let Some(token) = token {
        req = req.headers(bearer(token));
    }
    let resp = req
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    (status, text)
}

async fn get_json(
    client: &reqwest::Client,
    base: &str,
    path: &str,
    token: Option<&str>,
) -> (u16, String) {
    let mut req = client.get(format!("{base}{path}"));
    if let Some(token) = token {
        req = req.headers(bearer(token));
    }
    let resp = req
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .unwrap_or_else(|e| panic!("GET {path}: {e}"));
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    (status, text)
}

/// Seed a wiki + document + nodes over the **live** CRUD routes.
async fn live_seed(
    client: &reqwest::Client,
    base: &str,
    token: &str,
    name: &str,
) -> (WikiId, DocumentId) {
    let (status, body) = post_json(
        client,
        base,
        "/wikis",
        encode_crud_request(
            CrudMethod::CreateWiki,
            CrudRequestArgs::CreateWiki {
                caller: "shell-1".into(),
                name: name.into(),
            },
        )
        .to_json()
        .expect("encode createWiki"),
        Some(token),
    )
    .await;
    assert_eq!(status, 200, "createWiki: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    let wiki_id = env["payload"]["result"]["wiki_id"]
        .as_str()
        .expect("wiki id")
        .to_string();

    let (status, body) = post_json(
        client,
        base,
        "/documents",
        encode_crud_request(
            CrudMethod::CreateDocument,
            CrudRequestArgs::CreateDocument {
                caller: "shell-1".into(),
                wiki_id: WikiId(wiki_id.clone()),
                body: CreateDocumentRequest {
                    title: "home".into(),
                    tags: None,
                    author: None,
                },
            },
        )
        .to_json()
        .expect("encode createDocument"),
        Some(token),
    )
    .await;
    assert_eq!(status, 200, "createDocument: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    let document_id = env["payload"]["result"]["document_id"]
        .as_str()
        .expect("document id")
        .to_string();

    let (status, body) = post_json(
        client,
        base,
        &format!("/documents/{document_id}/update"),
        encode_crud_request(
            CrudMethod::UpdateDocument,
            CrudRequestArgs::UpdateDocument {
                caller: "shell-1".into(),
                document_id: did(&document_id),
                body: UpdateDocumentRequest {
                    base_revision: 0,
                    graph: graph_with_nodes(&did(&document_id), &["n1", "n2"]),
                    title: None,
                    tags: None,
                },
            },
        )
        .to_json()
        .expect("encode updateDocument"),
        Some(token),
    )
    .await;
    assert_eq!(status, 200, "updateDocument: {body}");

    (WikiId(wiki_id.clone()), did(&document_id))
}

/// The route is behind the per-request transport layer (the token-less 401).
#[tokio::test]
async fn token_less_create_is_401() {
    let (_guard, base, _token) = spawn_server().await;
    let client = reqwest::Client::new();
    let (status, body) = post_json(&client, &base, "/graph/facts", "{}".into(), None).await;
    assert_eq!(
        status, 401,
        "ER-01W W1: POST /graph/facts is behind the per-request transport layer"
    );
    assert!(
        body.contains("unauthenticated"),
        "the 401 body carries the closed transport code; got {body:?}"
    );
}

/// **The end-to-end live scenario.** Create over the route; read the item back
/// from both E1 read routes; select it through the home and reverse filters;
/// find the `create_fact` frame in `/changes` with the token as its cursor; then
/// repeat the create and get the token-less 409.
#[tokio::test]
async fn live_create_round_trips_through_both_reads_and_the_change_feed() {
    let (_guard, base, token) = spawn_server().await;
    let client = reqwest::Client::new();
    let (wiki, home) = live_seed(&client, &base, &token, "w1").await;
    let (_cited_wiki, cited_doc) = live_seed(&client, &base, &token, "w-other").await;

    let request = create_fact_envelope(
        &wiki,
        &home,
        "license",
        "MIT",
        &[(&home, "n1"), (&cited_doc, "n1")],
        Some("shell-1"),
        Some(authorship_json()),
    );
    let (status, body) = post_json(
        &client,
        &base,
        "/graph/facts",
        request.clone(),
        Some(&token),
    )
    .await;
    assert_eq!(status, 200, "createFact: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    assert_eq!(env["payload"]["method"], "createFact");
    assert_eq!(env["payload"]["resultVersion"], 2);
    let commit_token: u64 = env["payload"]["commitToken"]
        .as_str()
        .expect("decimal commitToken")
        .parse()
        .expect("the token is decimal");
    assert_eq!(env["payload"]["result"]["fact_key"], "license");
    assert_eq!(env["payload"]["result"]["authorship"], authorship_json());

    // Both E1 read routes return the item, in the same projection.
    let (status, page) = get_json(
        &client,
        &base,
        &format!("/wikis/{}/facts?document_id={}", wiki.0, home.0),
        Some(&token),
    )
    .await;
    assert_eq!(status, 200, "list facts: {page}");
    let page: Value = serde_json::from_str(&page).expect("page");
    assert_eq!(page["total"], 1);
    assert_eq!(page["items"][0]["fact_key"], "license");
    assert_eq!(page["items"][0]["authorship"], authorship_json());

    let (status, item) = get_json(
        &client,
        &base,
        &format!("/wikis/{}/facts/license", wiki.0),
        Some(&token),
    )
    .await;
    assert_eq!(status, 200, "get fact: {item}");
    let item: Value = serde_json::from_str(&item).expect("item");
    assert_eq!(item["node_id"], "fact-license");
    let citations = item["citations"].as_array().expect("citations");
    assert_eq!(citations.len(), 2);
    assert_eq!(
        citations[1]["cross_wiki"], true,
        "the cross-wiki citation is marked"
    );

    // The reverse filters select: the exact pair and the document alone.
    for query in [
        format!(
            "/wikis/{}/facts?cited_document_id={}&cited_node_id=n1",
            wiki.0, home.0
        ),
        format!("/wikis/{}/facts?cited_document_id={}", wiki.0, cited_doc.0),
    ] {
        let (status, body) = get_json(&client, &base, &query, Some(&token)).await;
        assert_eq!(status, 200, "{query}: {body}");
        let page: Value = serde_json::from_str(&body).expect("page");
        assert_eq!(page["total"], 1, "{query} selects the fact");
        assert_eq!(page["items"][0]["fact_key"], "license");
    }

    // The `create_fact` frame's cursor is the token. The live feed is the
    // streaming body; the retained tail is framed eagerly, so one short read
    // suffices (the guard kills the child on drop).
    let resp = client
        .get(format!(
            "{base}/changes?since={}",
            commit_token.saturating_sub(1)
        ))
        .headers(bearer(&token))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("GET /changes");
    assert_eq!(resp.status().as_u16(), 200);
    let mut stream = resp.bytes_stream();
    let mut feed = String::new();
    let mut found = false;
    for _ in 0..40 {
        match tokio::time::timeout(Duration::from_millis(250), stream.next()).await {
            Ok(Some(Ok(chunk))) => {
                feed.push_str(&String::from_utf8_lossy(&chunk));
                if feed.contains(&format!("\"cursor\":\"{commit_token}\"")) {
                    found = true;
                    break;
                }
            }
            Ok(Some(Err(e))) => panic!("the feed stream failed: {e}"),
            Ok(None) => break,
            Err(_) => break,
        }
    }
    assert!(
        found,
        "GET /changes?since=<prior> frames the create_fact row with cursor {commit_token}; got {feed:?}"
    );
    assert!(feed.contains("\"kind\":\"create_fact\""), "{feed}");
    assert!(feed.contains("\"nodeIds\":[\"fact-license\"]"), "{feed}");

    // The duplicate is 409 and never carries a token.
    let (status, body) = post_json(&client, &base, "/graph/facts", request, Some(&token)).await;
    assert_eq!(status, 409, "duplicate createFact: {body}");
    let env: Value = serde_json::from_str(&body).expect("envelope");
    assert_eq!(env["payload"]["error"]["code"], "conflict");
    assert!(
        env["payload"].get("commitToken").is_none(),
        "a refusal must not carry a token: {body}"
    );

    // The 404s are the store's own classes.
    let (status, body) = post_json(
        &client,
        &base,
        "/graph/facts",
        create_fact_envelope(
            &WikiId("wiki-nope".into()),
            &home,
            "k",
            "v",
            &[(&home, "n1")],
            Some("shell-1"),
            Some(authorship_json()),
        ),
        Some(&token),
    )
    .await;
    assert_eq!(status, 404, "unknown wiki: {body}");
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["payload"]["error"]["code"],
        "wiki_not_found"
    );

    let (status, body) = post_json(
        &client,
        &base,
        "/graph/facts",
        create_fact_envelope(
            &wiki,
            &did("doc-nope"),
            "k",
            "v",
            &[(&home, "n1")],
            Some("shell-1"),
            Some(authorship_json()),
        ),
        Some(&token),
    )
    .await;
    assert_eq!(status, 404, "unknown home document: {body}");
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["payload"]["error"]["code"],
        "not_found"
    );
}
