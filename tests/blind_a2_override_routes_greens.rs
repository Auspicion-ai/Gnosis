//! `A2` — the override / traversal routes — **BLIND-GREENS executable set** (gate 5).
//!
//! **Author-role:** `blind_test_writer` (documentation-only). **No `src/` file and no existing
//! `tests/` file was read** while this set was authored; every expectation below is traceable to a
//! clause of `docs/specs/a2-override-routes-spec.md` (cited per test) or of the documents that spec
//! cites, and the only non-doc input for compilation is the **public API signature surface**
//! (resolved from the generated rustdoc, the `A1` blind-set precedent — no body was read).
//!
//! **Layer (RCA-12): lib + doc-probe.** `A2`'s live half (the spawned `gnosis-server`, the HTTP
//! statuses, the wrong-verb `405`, the `POST /graph/nope` control) belongs to the live row `R-L9`
//! (spec §9, owed by the live-scenario gate) and is reported NOT-VERIFIED, never guessed. `A2` is a
//! headless backend: there is no MCP and no GUI surface in this repo (D4 parity lives at the
//! Astrographer shell).
//!
//! **Hermetic:** no network, no ambient environment read, no sleep, no shared state. The only
//! filesystem reads are the four `docs/specs/*.md` probes, addressed through
//! `CARGO_MANIFEST_DIR` (the `P-TP-6`/`P-IM-18` anchor form).
//!
//! **DATED RECORD — the `AUTH`-stage host fix (gate 4, 2026-09-22, `A-6`).** The blind set's
//! authorship claim above describes the AUTHORING pass and stands. One limb was **re-homed by the
//! `AUTH` unit's TestWriter** under that unit's adversarial finding `A-6`: `a2g23`'s row-count
//! tolerance (*"any spelled total ≥ SIX"*, which passed on a battery left **stale at SIX** — the
//! exact drift `AUTH` owes) is replaced by a **real assertion** over the battery's own terms
//! (main-table rows + `R-L4` = the stated total, the total pinned at the in-force **SEVEN** with
//! `R-L10` present and enumerated). `R-L9`'s own half is untouched, and no `A2` criterion moved.

use gnosis::server::{request_decode_status, route_bijection, server_status};
use gnosis::wire::crud::ENGINE_ENDPOINTS;
use gnosis::wire::decode::DecodeError;
use gnosis::wire::envelope::{Envelope, CURRENT_SCHEMA_VERSION, ID_FORMAT_OPAQUE_STRING_V1};
use gnosis::wire::error::code_table;
use gnosis::wire::graph::{
    decode_override_request, encode_override_response_with_token, override_result_value,
    CommunityWireBody, FactWireBody, OverrideMethod, OverrideRequestArgs, ResolutionResultWireBody,
    ENDPOINT_DECLARE_COMMUNITY, ENDPOINT_MERGE_FACTS, ENDPOINT_RESOLVE_ENTITIES,
    ENDPOINT_UPDATE_COMMUNITY_SUMMARY, OVERRIDE_ENDPOINTS,
};
use gnosis::{
    request_decode_code, Authority, Authorship, AuthorshipSource, Community, CommunityId,
    CreateDocumentRequest, DeclareCommunityOptions, DocumentId, Edge, EdgeKind, Fact, Graph,
    MergeFactsOptions, Node, NodeId, NodeKind, RagStore, ResolutionResult, ResolveEntitiesOptions,
    Store, StoreError, UpdateDocumentRequest, WikiId,
};

// ---------------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------------

const SPEC_A2: &str = "/docs/specs/a2-override-routes-spec.md";
const SPEC_WIRE: &str = "/docs/specs/engine-wire-contract.md";
const SPEC_P2: &str = "/docs/specs/p2-gnosis-server.md";

fn read_doc(rel: &str) -> String {
    let path = format!("{}{}", env!("CARGO_MANIFEST_DIR"), rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

/// §2.2's four rows in the table's own `"<VERB> <path>"` spelling (§13.1 `P-IM-38`'s
/// `(verb, path)` form — the same spelling `ENGINE_ENDPOINTS` carries, which is what makes §4.4's
/// `engine_paths.contains(p)` filter work).
const FOUR_ROWS: [&str; 4] = [
    "POST /graph/communities",
    "POST /graph/communities/:id/summary",
    "POST /graph/entities/resolve",
    "POST /graph/facts/merge",
];
/// The four paths alone (§2.2 note 1 pins them by name; used by the doc probes and the negatives).
const FOUR_PATHS: [&str; 4] = [
    "/graph/communities",
    "/graph/communities/:id/summary",
    "/graph/entities/resolve",
    "/graph/facts/merge",
];

/// §2.1: the pre-growth table's non-CRUD rows (the retrieval trio + the 3 U4 rows).
const TRIO_ROWS: [&str; 3] = ["POST /rag/query", "GET /rag/stream", "GET /engine/status"];
const U4_ROWS: [&str; 3] = [
    "GET /changes",
    "GET /wikis/:id/nodes",
    "GET /wikis/:id/edges",
];

/// **§8.3 N9 — `U5-INDEX-AVAILABILITY`'s row**, in the table's own spelling. The
/// closure roster above is a `Vec`, so this addition is what keeps it exact.
const MAINTENANCE_ROWS: [&str; 1] = ["POST /engine/maintenance"];

/// **O1 (`ONTOLOGY-SURFACE`, 2026-12-11)** — the ontology read row, in the
/// table's own spelling. Appended after the maintenance row; the closure roster
/// below gains it by construction.
const ONTOLOGY_ROWS: [&str; 1] = ["GET /ontology"];

/// **O2 (`ONTOLOGY-SURFACE`, 2026-12-11)** — the ontology declaration row.
const ONTOLOGY_TYPE_ROWS: [&str; 1] = ["POST /ontology/types"];

/// **O3 (`ONTOLOGY-SURFACE`, 2026-12-11)** — the property declaration and the
/// two instance rows (one shared path).
const ONTOLOGY_PROPERTY_ROWS: [&str; 1] = ["POST /ontology/properties"];
const ONTOLOGY_CONSTRAINT_ROWS: [&str; 1] = ["POST /ontology/constraints"];
const ONTOLOGY_INSTANCE_ROWS: [&str; 2] = ["GET /ontology/instances", "POST /ontology/instances"];

/// **ER-01 E1 (2026-12-16)** — the two fact **read** rows, appended after the
/// ontology family (29/30).
const FACT_READ_ROWS: [&str; 2] = ["GET /wikis/:id/facts", "GET /wikis/:id/facts/:fact_key"];

/// **ER-01W W1 (2026-12-16)** — the fact **create** row, appended after the two
/// reads (31). It is a fifth `/graph/*` row but **not** an A2 `OverrideMethod`
/// row (`OVERRIDE_ENDPOINTS` stays four).
const FACT_WRITE_ROWS: [&str; 1] = ["POST /graph/facts"];
/// **ER-02 W3/W4 (2026-12-17):** the two fact lifecycle POST rows, appended as
/// the 32nd/33rd paths.
const FACT_LIFECYCLE_ROWS: [&str; 2] = [
    "POST /graph/facts/:fact_key/update",
    "POST /graph/facts/:fact_key/delete",
];
/// **C3 (2026-12-19):** the batch route, appended as the 34th path.
const BATCH_ROWS: [&str; 1] = ["POST /batch"];
/// `ONTOLOGY-SHOULD-HAVE` unit 1 — the six record rows appended after row 34.
const SHOULD_ROWS: [&str; 6] = [
    "POST /wikis/:id/rules",
    "GET /wikis/:id/rules",
    "POST /wikis/:id/rules/:rule_key/retire",
    "POST /wikis/:id/waivers",
    "GET /wikis/:id/waivers",
    "POST /wikis/:id/waivers/retire",
];
/// `ONTOLOGY-SHOULD-HAVE` unit 2 — the derived view read, appended as row 41.
const SHOULD_VIEW_ROWS: [&str; 1] = ["GET /wikis/:id/incomplete"];
/// `WIKI-COMPILATION-SETTINGS` (2026-12-22) — the opaque settings record,
/// appended as rows 42–44. A **blind** set's re-scope: the rows are the landed
/// table's own spelling (`src/server.rs`), not a redesign.
const SETTINGS_ROWS: [&str; 3] = [
    "POST /wikis/:id/settings",
    "GET /wikis/:id/settings",
    "POST /wikis/:id/settings/:setting_key/retire",
];

/// **`WIKI-EXPORT` (2026-12-23):** the per-wiki graph export, appended as row 45
/// (GET-only, so the path count grows by one and the two-verb roster does not).
const EXPORT_ROWS: [&str; 1] = ["GET /wikis/:id/export"];
/// **`WIKI-IMPORT` (2026-12-23):** the per-wiki graph import, appended as row 46
/// (POST-only, so the path count grows by one and the two-verb roster does not).
const IMPORT_ROWS: [&str; 1] = ["POST /wikis/:id/import"];
/// **`ONTOLOGY-WIKI-SCOPED` (2026-12-24):** the per-wiki ontology read, row 47.
const WIKI_ONTOLOGY_ROWS: [&str; 1] = ["GET /wikis/:id/ontology"];

fn a(source: AuthorshipSource, authority: Authority) -> Authorship {
    Authorship { source, authority }
}

fn system() -> Authorship {
    a(AuthorshipSource::System, Authority::System)
}

/// `ENGINE_ENDPOINTS`' rows and the route table's rows share the `"<VERB> <path>"` spelling.
fn bare_path(endpoint: &str) -> &str {
    endpoint.rsplit(' ').next().unwrap_or(endpoint)
}

fn engine_rows() -> Vec<&'static str> {
    ENGINE_ENDPOINTS.iter().map(|(e, _)| *e).collect()
}

fn route_rows() -> Vec<&'static str> {
    route_bijection().iter().map(|(r, _)| *r).collect()
}

fn is_validation_error(e: &StoreError) -> bool {
    matches!(e, StoreError::ValidationError(_))
}

fn envelope(method: &str, args: serde_json::Value) -> Envelope {
    Envelope {
        schema_version: CURRENT_SCHEMA_VERSION,
        id_format: ID_FORMAT_OPAQUE_STRING_V1.to_string(),
        payload: serde_json::json!({ "method": method, "args": args }),
    }
}

/// §9.5.5's corpus-seeding clause (`p2-gnosis-server.md`): one wiki, one document, and a graph
/// carrying the seeded nodes plus **exactly one** `DocHead` and **one** `DocEnd` edge.
async fn seed_document(
    store: &Store,
    nodes: &[&str],
) -> (WikiId, DocumentId, Vec<(DocumentId, NodeId)>) {
    let wiki = store.create_wiki("w").await.expect("create_wiki");
    let w = wiki.wiki_id;
    let doc = store
        .create_document(
            &w,
            CreateDocumentRequest {
                title: "t".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("create_document");
    let did = doc.document_id.clone();
    let ids: Vec<(DocumentId, NodeId)> = nodes
        .iter()
        .map(|n| (did.clone(), NodeId((*n).to_string())))
        .collect();
    let node_list: Vec<Node> = ids
        .iter()
        .map(|(d, n)| Node {
            document_id: d.clone(),
            node_id: n.clone(),
            kind: NodeKind::Content,
            value: Some(format!("text-{}", n.0)),
            fact_key: None,
            target: None,
        })
        .collect();
    let head = ids[0].clone();
    let tail = ids[ids.len() - 1].clone();
    let edges = vec![
        Edge {
            source: head.clone(),
            target: head,
            kind: EdgeKind::DocHead,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
        Edge {
            source: tail.clone(),
            target: tail,
            kind: EdgeKind::DocEnd,
            state: None,
            cross_wiki: false,
            relation_type: None,
        },
    ];
    let cur = store.get_document(&did).await.expect("get_document");
    store
        .update_document(
            &did,
            UpdateDocumentRequest {
                base_revision: cur.revision,
                graph: Graph {
                    nodes: node_list,
                    edges,
                },
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update_document");
    (w, did, ids)
}

// ---------------------------------------------------------------------------------------------
// The pure/lib table scenarios (§2, §4.4, §13.1 P-IM-38/P-IM-39/P-IM-43)
// ---------------------------------------------------------------------------------------------

/// **`a2g01`** — §2.2's table + §2.3's arithmetic + §13.1 `P-IM-38`: `route_bijection()` carries
/// exactly **22** rows (`U5-INDEX-AVAILABILITY` §8.3 N9 — the pre-unit `21` is the dated record);
/// the **four** override rows are **appended** after row 17 (rows 17–20, in
/// §2.2's order, with §2.2's handler names); the **3** U4 rows keep positions 14–16; paths and
/// handlers are pairwise distinct (the §2.2 note 2 handler bijection).
#[test]
fn a2g01_route_bijection_carries_the_21_pinned_rows_with_the_four_appended() {
    let table = route_bijection();
    assert_eq!(
        table.len(),
        47,
        "§2.3 / O4 / ER-01 E1 / ER-01W W1 / ER-02 W3/W4 / C3 / SHOULD-HAVE U1+U2 / \
         WIKI-COMPILATION-SETTINGS / WIKI-EXPORT / WIKI-IMPORT / ONTOLOGY-WIKI-SCOPED: \
         route_bijection() carries 17 + 4 + 1 + 1 + 1 + 1 + 1 + 2 + 2 + 1 + 2 + 1 + 6 + 1 + \
         3 + 1 + 1 + 1 = 47 rows (the pre-unit 27 is the dated record)"
    );

    let rows: Vec<&str> = table.iter().map(|(p, _)| *p).collect();
    let handlers: Vec<&str> = table.iter().map(|(_, h)| *h).collect();

    // The four rows are APPENDED, never interleaved (§2.2 note 3, §13.1 P-IM-38).
    assert_eq!(
        &rows[17..21],
        &FOUR_ROWS[..],
        "§2.2/§2.3: the four override rows are appended after row 17, in §2.2's order"
    );
    // The 3 U4 rows keep their positions (rows 14–16) — §13.1 P-IM-38.
    assert_eq!(
        &rows[14..17],
        &U4_ROWS[..],
        "§13.1 P-IM-38: the 3 U4 rows keep positions 14–16"
    );
    // §2.2's handler names, one distinct handler per row (§2.2 note 2).
    assert_eq!(
        handlers[17..21],
        [
            "declare_community_handler",
            "update_community_summary_handler",
            "resolve_entities_handler",
            "merge_facts_handler"
        ],
        "§2.2's table pins the four handlers by name"
    );

    let mut sorted_rows = rows.clone();
    sorted_rows.sort_unstable();
    sorted_rows.dedup();
    assert_eq!(
        sorted_rows.len(),
        47,
        "§13.1 P-IM-38 / O4 / ER-01 E1 / ER-01W W1 / ER-02 / C3 / WIKI-COMPILATION-SETTINGS / \
         WIKI-EXPORT / WIKI-IMPORT / ONTOLOGY-WIKI-SCOPED: the table's rows stay pairwise distinct"
    );

    let mut sorted_handlers = handlers.clone();
    sorted_handlers.sort_unstable();
    sorted_handlers.dedup();
    assert_eq!(
        sorted_handlers.len(),
        47,
        "§2.2 note 2: every handler is reachable by exactly one path — the handler bijection \
         (§2.2's four rows may not share one generic handler)"
    );
}

/// **`a2g02`** — §13.1 `P-IM-43` + §7.1 + §2.2 note 1: the route surface is **closed** at the
/// pinned paths — no read route (the seven named traversal reads stay unrouted), no
/// excluded-override route, no fact-writing route.
///
/// **`U5-INDEX-AVAILABILITY` §8.3 N9 (the round-3-verified form):** the roster is
/// **MUTATED** — this assertion is a **`Vec`-equality closure over the TABLE**, not a
/// hard-coded 21-element literal, so it gains this unit's row by construction and
/// **needs no edit to stay exact**; only its printed count moves.
#[test]
fn a2g02_route_surface_is_closed_at_the_pinned_paths() {
    let mut expected: Vec<String> = engine_rows().iter().map(|p| (*p).to_string()).collect();
    expected.extend(TRIO_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(U4_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(FOUR_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(MAINTENANCE_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(ONTOLOGY_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(ONTOLOGY_TYPE_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(ONTOLOGY_PROPERTY_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(ONTOLOGY_CONSTRAINT_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(ONTOLOGY_INSTANCE_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(FACT_READ_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(FACT_WRITE_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(FACT_LIFECYCLE_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(BATCH_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(SHOULD_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(SHOULD_VIEW_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(SETTINGS_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(EXPORT_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(IMPORT_ROWS.iter().map(|p| (*p).to_string()));
    expected.extend(WIKI_ONTOLOGY_ROWS.iter().map(|p| (*p).to_string()));
    expected.sort();
    assert_eq!(
        expected.len(),
        47,
        "§2.3 / O4 / ER-01 E1 / ER-01W W1 / ER-02 / C3 / SHOULD-HAVE U1+U2 / \
         WIKI-COMPILATION-SETTINGS / WIKI-EXPORT / WIKI-IMPORT / ONTOLOGY-WIKI-SCOPED: \
         11 + 3 + 3 + 4 + 1 + 1 + 1 + 1 + 1 + 2 + 2 + 1 + 2 + 1 + 6 + 1 + 3 + 1 + 1 + 1 = 47 \
         pinned paths"
    );

    let mut actual: Vec<String> = route_rows().iter().map(|p| (*p).to_string()).collect();
    actual.sort();

    assert_eq!(
        actual, expected,
        "§13.1 P-IM-43: the table's path set equals the pinned 47-path set exactly — no extra, \
         no missing (a read route or an excluded-override route would be an extra path; \
         ER-01W W1's createFact row, ER-02's two lifecycle rows, C3's batch row, the two \
         WIKI-COMPILATION-SETTINGS paths and WIKI-IMPORT's import path are pinned)"
    );

    // §13.1 P-IM-43's named negatives: no pagination/snapshot/revision surface rides a row.
    for row in route_rows() {
        let path = bare_path(row);
        for needle in ["snapshot", "since=", "revision="] {
            assert!(
                !path.contains(needle),
                "§13.1 P-IM-43: no route path carries `{needle}` (found `{row}`)"
            );
        }
    }
}

/// **`a2g03`** — §2.3 + §4.3/§4.4 + §13.1 `P-IM-39`: `ENGINE_ENDPOINTS` stays **11**, its paths are
/// pairwise distinct, and the table's CRUD-path subset is **exactly** the 11 endpoint paths (the
/// verbatim-equality guard's filter, §4.4).
#[test]
fn a2g03_engine_endpoints_stays_11_with_the_crud_rows_unmoved() {
    assert_eq!(
        ENGINE_ENDPOINTS.len(),
        11,
        "§2.3/§3.1: ENGINE_ENDPOINTS stays 11 — A2 adds no CrudMethod variant"
    );
    let eps = engine_rows();
    let mut distinct = eps.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        11,
        "§4.3: the 11 endpoint rows are distinct"
    );

    let rows = route_rows();
    let crud_rows: Vec<&str> = rows.iter().copied().filter(|p| eps.contains(p)).collect();
    assert_eq!(
        crud_rows.len(),
        11,
        "§4.4's verbatim-equality guard: the table's CRUD-row subset is exactly 11"
    );
    for r in &crud_rows {
        assert!(
            eps.contains(r),
            "§4.4: every selected CRUD row is an `ENGINE_ENDPOINTS` row (mutual containment)"
        );
    }

    // The three non-CRUD pre-growth families are present in their own right.
    for p in TRIO_ROWS.iter().chain(U4_ROWS.iter()) {
        assert!(
            rows.contains(p),
            "§2.1: the pre-growth table carries `{p}` (the retrieval trio + the 3 U4 rows)"
        );
    }
}

/// **`a2g04`** — §3.1 item 1 + §13.1 `P-IM-38`/`P-IM-43`: the override family's own endpoint table
/// is **4** rows and spells the four paths of §2.2 exactly; the four paths it names are the four
/// appended route rows (the family is `A2`'s own, and `ENGINE_ENDPOINTS` is untouched by it).
#[test]
fn a2g04_override_endpoints_are_the_four_pinned_paths() {
    assert_eq!(
        OVERRIDE_ENDPOINTS.len(),
        4,
        "§3.1 item 1: OVERRIDE_ENDPOINTS carries the four override endpoints"
    );
    assert_eq!(
        [
            ENDPOINT_DECLARE_COMMUNITY,
            ENDPOINT_UPDATE_COMMUNITY_SUMMARY,
            ENDPOINT_RESOLVE_ENTITIES,
            ENDPOINT_MERGE_FACTS
        ],
        [
            "POST /graph/communities",
            "POST /graph/communities/:id/summary",
            "POST /graph/entities/resolve",
            "POST /graph/facts/merge"
        ],
        "§2.2 note 1: the four paths are pinned by name"
    );
    let override_rows: Vec<&str> = OVERRIDE_ENDPOINTS.iter().map(|(e, _)| *e).collect();
    assert_eq!(
        override_rows,
        FOUR_ROWS.to_vec(),
        "§2.2's four route rows are the family's four endpoints, in order"
    );
    let selected: Vec<&str> = route_rows()
        .into_iter()
        .filter(|r| override_rows.contains(r))
        .collect();
    assert_eq!(
        selected.len(),
        4,
        "§13.1 P-IM-38: the four routes are in the table too (both halves, consistently)"
    );
}

// ---------------------------------------------------------------------------------------------
// The four `*_checked` operations (§3.4 note 1a(i), §5.2, §5.3, §6)
// ---------------------------------------------------------------------------------------------

/// **`a2g05`** — §3.4 note 1a(i) + §13.1 `P-IM-41`: the four checked operations exist with the
/// **pinned return shapes** — `(Community, u64)`, `(Community, u64)`, `(ResolutionResult,
/// Authorship, u64)`, `(Fact, u64)` — and the returned `u64` **is the seq the operation's own
/// commit published** (observable as equality with `committed_seq()` on a quiescent store).
#[tokio::test]
async fn a2g05_the_four_checked_operations_return_the_pinned_shapes_and_their_own_seq() {
    let store = Store::new();
    let (w, did, ids) = seed_document(&store, &["n1", "n2"]).await;
    let nodes = vec![(did.clone(), ids[0].1.clone())];

    // Route 1 — `Result<(Community, u64), StoreError>` (the seq is the SECOND tuple term).
    let presented = a(AuthorshipSource::Human, Authority::HumanSenior);
    let r1: Result<(Community, u64), StoreError> = store
        .declare_community_checked(
            &nodes,
            &DeclareCommunityOptions {
                summary: "s1".to_string(),
                wiki_id: w.clone(),
            },
            &presented,
        )
        .await;
    let (community, seq1) = r1.expect("§5.2 route 1: a declaration has no pre-image and proceeds");
    assert_eq!(
        seq1,
        store.committed_seq(),
        "§3.4 note 1a(i): the returned u64 IS the seq this call's own commit published"
    );
    assert!(
        seq1 > 0,
        "§6.3: each commit publishes a head, so the token is non-zero"
    );

    // Route 2 — `Result<(Community, u64), StoreError>`.
    let r2: Result<(Community, u64), StoreError> = store
        .update_community_summary_checked(&community.community_id, "s2", &presented)
        .await;
    let (updated, seq2) = r2.expect("§5.2 route 2: an exact presentation is accepted");
    assert_eq!(updated.summary, "s2");
    assert_eq!(
        seq2,
        store.committed_seq(),
        "§3.4 note 1a(i): route 2's own seq"
    );

    // Route 3 — `Result<(ResolutionResult, Authorship, u64), StoreError>` (the Authorship is the
    // SECOND term, the seq the THIRD).
    let r3: Result<(ResolutionResult, Authorship, u64), StoreError> = store
        .resolve_entities_checked(
            &ids,
            &ResolveEntitiesOptions {
                canonical_id: None,
                wiki_id: w.clone(),
            },
            &system(),
        )
        .await;
    let (resolution, recorded, seq3) =
        r3.expect("§5.2 route 3: the engine-chosen branch admits System");
    assert_eq!(
        resolution.canonical_id, ids[0],
        "§4.1 item 2: the first declared id is chosen"
    );
    assert_eq!(
        recorded,
        system(),
        "§5.2 route 3's `None` branch records exactly {{System, System}}"
    );
    assert_eq!(
        seq3,
        store.committed_seq(),
        "§3.4 note 1a(i): route 3's own seq"
    );

    // Route 4 — `Result<(Fact, u64), StoreError>`.
    let f1 = store
        .create_fact(
            &w,
            &did,
            None,
            "f1",
            "v",
            &ids[0..1],
            &a(AuthorshipSource::Agent, Authority::Agent),
        )
        .await
        .expect("create_fact f1");
    let f2 = store
        .create_fact(
            &w,
            &did,
            None,
            "f2",
            "v",
            &ids[1..2],
            &a(AuthorshipSource::Human, Authority::HumanJunior),
        )
        .await
        .expect("create_fact f2");
    let keys = vec![f1.fact_key.clone(), f2.fact_key.clone()];
    let max = a(AuthorshipSource::Human, Authority::HumanJunior);
    let r4: Result<(Fact, u64), StoreError> = store
        .merge_facts_checked(
            &keys,
            &MergeFactsOptions {
                canonical_key: f1.fact_key.clone(),
                wiki_id: w.clone(),
            },
            &max,
        )
        .await;
    let (merged, seq4) = r4.expect("§5.2 route 4: presenting the R-C max is accepted");
    assert_eq!(merged.fact_key, f1.fact_key);
    assert_eq!(
        seq4,
        store.committed_seq(),
        "§3.4 note 1a(i): route 4's own seq"
    );
}

/// **`a2g06`** — §5.2 route 1 + §5.3 item 3/5: a declaration **records the presented `Authorship`
/// verbatim** and **never refuses** — vacuous by *absence of a pre-image*, not by identity with the
/// argument; and the acceptance is **authority-blind** (an off-diagonal pair and a low rank are
/// accepted on their own terms, which a rank gate could not do).
#[tokio::test]
async fn a2g06_route1_records_the_presented_authorship_verbatim_and_never_refuses() {
    let store = Store::new();
    let (_w, did, _ids) = seed_document(&store, &["n1"]).await;
    let nodes = vec![(did.clone(), NodeId("n1".to_string()))];

    for presented in [
        a(AuthorshipSource::Agent, Authority::HumanJunior),
        a(AuthorshipSource::Human, Authority::System),
        a(AuthorshipSource::LlmHost, Authority::HumanSenior),
    ] {
        let (community, _seq) = store
            .declare_community_checked(
                &nodes,
                &DeclareCommunityOptions {
                    summary: "s".to_string(),
                    wiki_id: WikiId("w".to_string()),
                },
                &presented,
            )
            .await
            .unwrap_or_else(|e| panic!("§5.2 route 1 never refuses (no pre-image): {e:?}"));
        assert_eq!(
            community.authorship, presented,
            "§5.3 item 3: after an accepted call the record's authorship is exactly what the \
             caller presented (both components, §5.3 item 6)"
        );
        assert_eq!(
            community.members, nodes,
            "§3.4: the declared members are the request's nodeIds"
        );
        assert_eq!(
            community.summary, "s",
            "§3.4: the declared summary is the request's"
        );

        // Re-read through the store: the recorded value survives (the response is a rendering of
        // what the operation returned, §3.4 note 2's in-force form).
        let read_back = store
            .get_community(&community.community_id)
            .await
            .expect("get_community");
        assert_eq!(read_back.authorship, presented);
    }
}

/// **`a2g07`** — §5.2 route 2 + §5.3 items 1/2 + §13.1 `P-IM-41`: a presentation that differs from
/// the record's current value is refused (**`ValidationError`** ⇒ 400 `validation_error`) with
/// **nothing landing** — no carrier write, no journal entry, `epoch()` unmoved.
#[tokio::test]
async fn a2g07_route2_refuses_a_differing_presentation_with_nothing_landing() {
    let store = Store::new();
    let (_w, did, _ids) = seed_document(&store, &["n1"]).await;
    let human = a(AuthorshipSource::Human, Authority::HumanSenior);
    let (community, _seq) = store
        .declare_community_checked(
            &[(did.clone(), NodeId("n1".to_string()))],
            &DeclareCommunityOptions {
                summary: "s1".to_string(),
                wiki_id: WikiId("w".to_string()),
            },
            &human,
        )
        .await
        .expect("declare_community_checked");

    let epoch_before = store.committed_seq();
    let cid = community.community_id.clone();

    let refused = store
        .update_community_summary_checked(&cid, "s2", &a(AuthorshipSource::Agent, Authority::Agent))
        .await;
    let err = refused.expect_err(
        "§5.2 route 2 + §5.1's hole: a differing presentation must NOT overwrite a record's \
         recorded provenance",
    );
    assert!(
        is_validation_error(&err),
        "§5.3 item 1: the refusal is `StoreError::ValidationError` (no new variant), got {err:?}"
    );
    assert_eq!(
        store.committed_seq(),
        epoch_before,
        "§5.3 item 2: a refused call advances `epoch()` not at all"
    );

    let after = store.get_community(&cid).await.expect("get_community");
    assert_eq!(
        after.authorship, human,
        "§5.3 item 2: the pre-call record is unchanged"
    );
    assert_eq!(
        after.summary, "s1",
        "§5.3 item 2: nothing was written — the summary is unmoved"
    );
}

/// **`a2g08`** — §5.3 item 3's biconditional: presenting the record's **exact** current value is
/// accepted, and the record's `authorship` after the call **equals** what was presented.
#[tokio::test]
async fn a2g08_route2_accepts_the_exact_presentation_and_writes_it_verbatim() {
    let store = Store::new();
    let (_w, did, _ids) = seed_document(&store, &["n1"]).await;
    let human = a(AuthorshipSource::Human, Authority::HumanSenior);
    let (community, _seq) = store
        .declare_community_checked(
            &[(did, NodeId("n1".to_string()))],
            &DeclareCommunityOptions {
                summary: "s1".to_string(),
                wiki_id: WikiId("w".to_string()),
            },
            &human,
        )
        .await
        .expect("declare_community_checked");

    let (updated, seq) = store
        .update_community_summary_checked(&community.community_id, "s2", &human)
        .await
        .expect("§5.2 route 2: the exact presentation is accepted");
    assert_eq!(updated.summary, "s2", "§3.4: the summary is written");
    assert_eq!(
        updated.authorship, human,
        "§5.3 item 3: the record's authorship equals what the caller presented"
    );
    assert_eq!(
        seq,
        store.committed_seq(),
        "§3.4 note 1a(i): the returned seq"
    );
}

/// **`a2g09`** — §5.3 item 6: the **`source` component is compared too** — an equal-authority
/// presentation that differs in `source` is presenting *different* provenance and is refused.
#[tokio::test]
async fn a2g09_route2_compares_the_source_component_too() {
    let store = Store::new();
    let (_w, did, _ids) = seed_document(&store, &["n1"]).await;
    let recorded = a(AuthorshipSource::Human, Authority::HumanJunior);
    let (community, _seq) = store
        .declare_community_checked(
            &[(did, NodeId("n1".to_string()))],
            &DeclareCommunityOptions {
                summary: "s1".to_string(),
                wiki_id: WikiId("w".to_string()),
            },
            &recorded,
        )
        .await
        .expect("declare_community_checked");

    let same_authority_other_source = a(AuthorshipSource::Agent, Authority::HumanJunior);
    let err = store
        .update_community_summary_checked(
            &community.community_id,
            "s2",
            &same_authority_other_source,
        )
        .await
        .expect_err(
            "§5.3 item 6: a different `source` at the same authority is a different Authorship",
        );
    assert!(
        is_validation_error(&err),
        "§5.3 item 1's class, got {err:?}"
    );

    let after = store
        .get_community(&community.community_id)
        .await
        .expect("get_community");
    assert_eq!(after.authorship, recorded, "§5.3 item 2: nothing landed");
}

/// **`a2g10`** — §5.2 route 3's **engine-chosen** branch (`canonicalId` absent) + §5.5 item 1b:
/// the branch is **not vacuous** — the engine records `{System, System}`, so a non-`System`
/// presentation is refused (400) while `{System, System}` is accepted, and the operation returns
/// the **recorded** `Authorship` as its second tuple term.
#[tokio::test]
async fn a2g10_route3_engine_chosen_branch_records_and_requires_system() {
    let store = Store::new();
    let (w, _did, ids) = seed_document(&store, &["n1", "n2"]).await;
    let opts = ResolveEntitiesOptions {
        canonical_id: None,
        wiki_id: w.clone(),
    };

    // The refusing probe first, on untouched state.
    let epoch_before = store.committed_seq();
    let refused = store
        .resolve_entities_checked(
            &ids,
            &opts,
            &a(AuthorshipSource::Human, Authority::HumanSenior),
        )
        .await;
    let err = refused.expect_err(
        "§5.2 route 3 row 2 / §5.5 item 1b: the engine-chosen branch records {System, System}, so \
         a differing presentation is refused",
    );
    assert!(
        is_validation_error(&err),
        "§5.3 item 1's class, got {err:?}"
    );
    assert_eq!(
        store.committed_seq(),
        epoch_before,
        "§5.3 item 2: nothing landed"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&ids[0])
            .await
            .expect("entity_canonical_authorship"),
        None,
        "§5.3 item 2: the refusal recorded no provenance entry"
    );

    // The accepting probe.
    let (resolution, recorded, _seq) = store
        .resolve_entities_checked(&ids, &opts, &system())
        .await
        .expect("§9.2 (iv): presenting System on the engine-chosen branch is accepted");
    assert_eq!(
        recorded,
        system(),
        "§5.2 route 3 row 2: the recorded Authorship is exactly {{System, System}} — never the \
         presented rank"
    );
    assert_eq!(
        resolution.canonical_id, ids[0],
        "§4.1 item 2: the engine-chosen canonical is the first declared id"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&resolution.canonical_id)
            .await
            .expect("entity_canonical_authorship"),
        Some(system()),
        "§3.4 note 1a(i): the returned Authorship is what the call recorded"
    );
}

/// **`a2g11`** — §5.2 route 3's `Some(c)` branch + §12 item 11 + §13.1 note 1a (ii): a named
/// canonical is **write-once, then frozen** — call 1 records `presented`; a later call naming the
/// same canonical with a **differing** presentation is refused with the entry unmoved; a later
/// call presenting the **recorded** value is accepted.
#[tokio::test]
async fn a2g11_route3_named_canonical_is_write_once_then_frozen() {
    let store = Store::new();
    let (w, _did, ids) = seed_document(&store, &["n1", "n2"]).await;
    let canonical = ids[1].clone();
    let opts = ResolveEntitiesOptions {
        canonical_id: Some(canonical.clone()),
        wiki_id: w.clone(),
    };
    let first = a(AuthorshipSource::Agent, Authority::Agent);

    let (r1, recorded1, _s1) = store
        .resolve_entities_checked(&ids, &opts, &first)
        .await
        .expect("§5.2 route 3 row 1: the first Some(c) call records the presented value");
    assert_eq!(
        r1.canonical_id, canonical,
        "§5.2 route 3 row 1: the caller-named canonical"
    );
    assert_eq!(recorded1, first);

    let alias_before = store
        .entity_alias_canonical(&ids[0])
        .await
        .expect("entity_alias_canonical");

    let epoch_before = store.committed_seq();
    let refused = store
        .resolve_entities_checked(
            &ids,
            &opts,
            &a(AuthorshipSource::Human, Authority::HumanSenior),
        )
        .await;
    let err = refused.expect_err(
        "§12 item 11: a later call naming an already-recorded canonical cannot change the \
         recorded authorship unless it presents the recorded value",
    );
    assert!(
        is_validation_error(&err),
        "§5.3 item 1's class, got {err:?}"
    );
    assert_eq!(
        store.committed_seq(),
        epoch_before,
        "§12 item 11: nothing lands on the refusal"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&canonical)
            .await
            .expect("entity_canonical_authorship"),
        Some(first),
        "§12 item 11: the recorded entry is unmoved"
    );
    assert_eq!(
        store
            .entity_alias_canonical(&ids[0])
            .await
            .expect("entity_alias_canonical"),
        alias_before,
        "§13.1 note 1a (ii): the refused call left the canonical's alias mapping untouched"
    );

    let (_r3, recorded3, _s3) = store
        .resolve_entities_checked(&ids, &opts, &first)
        .await
        .expect("§13.1 note 1a (ii) call 3: presenting the recorded value is accepted");
    assert_eq!(recorded3, first);
}

/// **`a2g12`** — §5.2 route 4 + §5.3 item 5: the merged record's `would_record` is the **A1 R-C
/// `max`** (the whole `Authorship` of the highest-authority member), and the guard is
/// **equality, not rank** — presenting a **higher**-authority value that differs is **refused**.
#[tokio::test]
async fn a2g12_route4_records_the_rc_max_and_refuses_a_higher_presentation() {
    let store = Store::new();
    let (w, did, ids) = seed_document(&store, &["n1", "n2"]).await;
    let low = store
        .create_fact(
            &w,
            &did,
            None,
            "f1",
            "v",
            &ids[0..1],
            &a(AuthorshipSource::Agent, Authority::Agent),
        )
        .await
        .expect("create_fact f1");
    let high = store
        .create_fact(
            &w,
            &did,
            None,
            "f2",
            "v",
            &ids[1..2],
            &a(AuthorshipSource::Human, Authority::HumanJunior),
        )
        .await
        .expect("create_fact f2");
    let keys = vec![low.fact_key.clone(), high.fact_key.clone()];
    let opts = MergeFactsOptions {
        canonical_key: low.fact_key.clone(),
        wiki_id: w.clone(),
    };

    // A HIGHER-authority presentation that differs is refused (§5.3 item 5: no rank gate).
    let epoch_before = store.committed_seq();
    let refused = store
        .merge_facts_checked(
            &keys,
            &opts,
            &a(AuthorshipSource::Human, Authority::HumanSenior),
        )
        .await;
    let err = refused.expect_err(
        "§5.3 item 5: the guard refuses a DIFFERENT presentation, never a LOWER one — a higher \
         authority that differs is refused",
    );
    assert!(
        is_validation_error(&err),
        "§5.3 item 1's class, got {err:?}"
    );
    assert_eq!(
        store.committed_seq(),
        epoch_before,
        "§5.3 item 2: nothing landed"
    );

    // The exact R-C max is accepted and is what the merged record carries.
    let (merged, _seq) = store
        .merge_facts_checked(&keys, &opts, &high.authorship)
        .await
        .expect("§5.2 route 4: presenting the R-C max is accepted");
    assert_eq!(
        merged.authorship, high.authorship,
        "§5.2 route 4: the recorded value is the whole Authorship of the highest-authority member"
    );
    assert_eq!(
        merged.fact_key, low.fact_key,
        "§3.4: the canonical's row is the merged record"
    );
    assert_eq!(
        merged.value, "v",
        "§6.3: the canonical's value is kept — no member's value can be promoted"
    );
}

/// **`a2g13`** — §5.2 note 3 + §3.7's landed rows: the routes' **argument/existence refusals**
/// precede the guard, are the **landed classes**, and **nothing lands** for any of them. The two
/// `ValidationError` causes are deliberately indistinguishable on the wire (§5.2 note 3's
/// round-4/round-5 markers), so this scenario asserts the **class** and the **state**, never a
/// message or a code that would discriminate them.
#[tokio::test]
async fn a2g13_landed_argument_refusals_precede_the_guard_and_nothing_lands() {
    let store = Store::new();
    let (w, did, ids) = seed_document(&store, &["n1", "n2"]).await;
    let differing = a(AuthorshipSource::Human, Authority::HumanSenior);

    // Route 1 — an empty `nodeIds` and an empty `summary` (both §3.7 rows).
    for (nodes, summary, what) in [
        (vec![], "s", "empty nodeIds"),
        (
            vec![(did.clone(), NodeId("n1".to_string()))],
            "",
            "empty summary",
        ),
    ] {
        let e = store
            .declare_community_checked(
                &nodes,
                &DeclareCommunityOptions {
                    summary: summary.to_string(),
                    wiki_id: w.clone(),
                },
                &differing,
            )
            .await
            .expect_err(&format!("§3.7 route 1: {what} is refused"));
        assert!(is_validation_error(&e), "§3.7 route 1 ({what}), got {e:?}");
    }

    // Route 3 — an empty `entityIds` and a `canonicalId` not among them (both §3.7 rows).
    let e = store
        .resolve_entities_checked(
            &[],
            &ResolveEntitiesOptions {
                canonical_id: None,
                wiki_id: w.clone(),
            },
            &differing,
        )
        .await
        .expect_err("§3.7 route 3: empty entityIds is refused");
    assert!(
        is_validation_error(&e),
        "§3.7 route 3 (empty entityIds), got {e:?}"
    );

    let e = store
        .resolve_entities_checked(
            &ids,
            &ResolveEntitiesOptions {
                canonical_id: Some((did.clone(), NodeId("nope".to_string()))),
                wiki_id: w.clone(),
            },
            &differing,
        )
        .await
        .expect_err("§3.7 route 3: a canonicalId not among entityIds is refused");
    assert!(
        is_validation_error(&e),
        "§3.7 route 3 (canonicalId not among), got {e:?}"
    );

    // Route 4 — an empty `factKeys`, a `canonicalKey` not among them, and an unknown wiki
    // (all three §3.7 rows; §5.2 note 3 puts the argument guards before the conflict check and
    // before the guard).
    let f = store
        .create_fact(
            &w,
            &did,
            None,
            "f1",
            "v",
            &ids[0..1],
            &a(AuthorshipSource::Agent, Authority::Agent),
        )
        .await
        .expect("create_fact");
    let epoch_before = store.committed_seq();
    let e = store
        .merge_facts_checked(
            &[],
            &MergeFactsOptions {
                canonical_key: f.fact_key.clone(),
                wiki_id: w.clone(),
            },
            &differing,
        )
        .await
        .expect_err("§3.7 route 4: empty factKeys is refused");
    assert!(
        is_validation_error(&e),
        "§3.7 route 4 (empty factKeys), got {e:?}"
    );
    assert_eq!(
        store.committed_seq(),
        epoch_before,
        "§5.3 item 2: nothing lands"
    );

    let e = store
        .merge_facts_checked(
            &["f1".to_string()],
            &MergeFactsOptions {
                canonical_key: "other".to_string(),
                wiki_id: w.clone(),
            },
            &differing,
        )
        .await
        .expect_err("§3.7 route 4: a canonicalKey not among factKeys is refused");
    assert!(
        is_validation_error(&e),
        "§3.7 route 4 (canonicalKey not among), got {e:?}"
    );

    let e = store
        .merge_facts_checked(
            std::slice::from_ref(&f.fact_key),
            &MergeFactsOptions {
                canonical_key: f.fact_key.clone(),
                wiki_id: WikiId("no-such-wiki".to_string()),
            },
            &differing,
        )
        .await
        .expect_err("§3.7 route 4: an unknown wiki is refused (\"no facts exist in this wiki\")");
    assert!(
        is_validation_error(&e),
        "§3.7 note 0: the unknown-wiki row is a 400 `validation_error`, NOT `WikiNotFound`, \
         got {e:?}"
    );
    assert_eq!(
        store.committed_seq(),
        epoch_before,
        "§5.3 item 2: nothing lands, again"
    );
}

/// **`a2g14`** — §6.2/§6.3 branch 1 + §13.1 `P-IM-42` (R-E): a repeated identical merge
/// **converges element-wise**, while each call is a distinct committed mutation — `epoch()`
/// advances by exactly one, and the two calls' commit tokens differ. (U8 §20: the legacy
/// `epoch()`/`journal_len()` pair is the adapter's single committed head.)
/// `updated_at` is **not** asserted to differ (§6.3's clock caveat).
#[tokio::test]
async fn a2g14_merge_retry_converges_with_one_journal_entry_and_a_new_token_per_call() {
    let store = Store::new();
    let (w, did, ids) = seed_document(&store, &["n1", "n2"]).await;
    let f1 = store
        .create_fact(
            &w,
            &did,
            None,
            "f1",
            "v",
            &ids[0..1],
            &a(AuthorshipSource::Agent, Authority::Agent),
        )
        .await
        .expect("create_fact f1");
    let f2 = store
        .create_fact(
            &w,
            &did,
            None,
            "f2",
            "v",
            &ids[1..2],
            &a(AuthorshipSource::Human, Authority::HumanJunior),
        )
        .await
        .expect("create_fact f2");
    let keys = vec![f1.fact_key.clone(), f2.fact_key.clone()];
    let opts = MergeFactsOptions {
        canonical_key: f1.fact_key.clone(),
        wiki_id: w.clone(),
    };
    let presented = a(AuthorshipSource::Human, Authority::HumanJunior);

    let epoch_before = store.committed_seq();

    let (first, token1) = store
        .merge_facts_checked(&keys, &opts, &presented)
        .await
        .expect("§6.3: call 1 returns Ok");
    let epoch_mid = store.committed_seq();

    let (second, token2) = store
        .merge_facts_checked(&keys, &opts, &presented)
        .await
        .expect("§6.3: call 2 (the retry) is NOT an error and NOT a ConflictError");
    let epoch_after = store.committed_seq();

    assert_eq!(
        first.value, second.value,
        "§6.3: `value` is equal across the retry"
    );
    assert_eq!(
        first.citations, second.citations,
        "§6.3: `citations` are equal as a set and in order"
    );
    assert_eq!(
        first.authorship, second.authorship,
        "§6.3: `authorship` is equal"
    );
    assert_eq!(first.fact_key, second.fact_key);
    assert_eq!(first.document_id, second.document_id);
    assert_eq!(first.node_id, second.node_id);

    assert!(
        epoch_mid > epoch_before,
        "§6.3: call 1 committed (epoch advanced)"
    );
    assert!(
        epoch_after > epoch_mid,
        "§6.3: call 2 committed too (epoch advanced again)"
    );
    assert_ne!(
        token1, token2,
        "§6.3/§3.4 note 1a(i): each commit publishes its own head, so the two tokens differ — \
         and each token is its own operation's returned seq"
    );
    assert_eq!(
        token2,
        store.committed_seq(),
        "§3.4 note 1a(i): the last token is the head"
    );
}

// ---------------------------------------------------------------------------------------------
// The wire shapes (§3) and the closed sets (§3.7 note 1, §13.1 P-IM-39/P-IM-40)
// ---------------------------------------------------------------------------------------------

/// **`a2g15`** — §3.2 item 2 + §3.6 + §13.1 `P-IM-40` + MF-5: `authorship` and `caller` are
/// **required on the wire** — an absent or ill-typed `authorship`, or an absent `caller`, is a
/// **request-decode failure whose code is `invalid_envelope` (400)**, never `invalid_json`; and
/// **`invalid_json` is reserved** for a body that is not parseable JSON at all.
#[test]
fn a2g15_absent_authorship_or_caller_is_an_invalid_envelope_decode_refusal() {
    let good = serde_json::json!({
        "caller": "shell",
        "nodeIds": [["d1", "n1"]],
        "summary": "s",
        "wikiId": "w",
        "authorship": {"source": "Human", "authority": "HumanSenior"}
    });

    // The well-formed control: it decodes.
    let ok = decode_override_request(&envelope("declareCommunity", good.clone()))
        .expect("§3.2: a well-formed request decodes");
    assert_eq!(ok.0, OverrideMethod::DeclareCommunity);

    // §13.1 P-IM-40's four failure forms + the required `caller`.
    let mut without_authorship = good.clone();
    without_authorship
        .as_object_mut()
        .expect("object")
        .remove("authorship");
    let mut wrong_type = good.clone();
    wrong_type["authorship"] = serde_json::json!(5);
    let mut bad_source = good.clone();
    bad_source["authorship"] = serde_json::json!({"source": "Robot", "authority": "Agent"});
    let mut bad_authority = good.clone();
    bad_authority["authorship"] = serde_json::json!({"source": "Human", "authority": "Supreme"});
    let mut without_caller = good.clone();
    without_caller
        .as_object_mut()
        .expect("object")
        .remove("caller");

    let cases: [(&str, serde_json::Value, &str); 5] = [
        (
            "authorship absent",
            without_authorship,
            "§3.2 item 1: no default, no rename",
        ),
        (
            "authorship not an object",
            wrong_type,
            "§3.2 item 2: ill-typed authorship",
        ),
        (
            "unknown source token",
            bad_source,
            "§3.3: the token set is exact",
        ),
        (
            "unknown authority token",
            bad_authority,
            "§3.3: the token set is exact",
        ),
        (
            "caller absent",
            without_caller,
            "§3.6: all four routes are mutating, so each requires caller",
        ),
    ];
    for (label, args, clause) in cases {
        let err = decode_override_request(&envelope("declareCommunity", args))
            .expect_err(&format!("{clause} — {label} must be a decode refusal"));
        let err = match err {
            DecodeError::InvalidEnvelope(_) => err,
            other => panic!(
                "§3.2 item 2 (MUST-FIX 5): {label} must fail INSIDE `from_value` as \
                 `InvalidEnvelope`, never `InvalidJson` and never another class — got {other:?}"
            ),
        };
        assert_eq!(
            request_decode_code(&err),
            Some("invalid_envelope"),
            "§3.2 item 2: the family's decode-failure transport code, {label}"
        );
        assert_eq!(
            request_decode_status(&err),
            Some(400),
            "§3.2 item 2 / §5.5: the decode refusal is transport 400, {label}"
        );
    }

    // §3.2 item 2's retained `invalid_json` case: a body that is not parseable JSON at all.
    assert_eq!(
        request_decode_code(&DecodeError::InvalidJson("{not json".to_string())),
        Some("invalid_json"),
        "§3.2 item 2: `invalid_json` is retained for the parse-failure case"
    );
    assert_eq!(
        request_decode_status(&DecodeError::InvalidJson("{not json".to_string())),
        Some(400)
    );
}

/// **`a2g16`** — §3.1 items 2/3 + §3.2 item 1 + §3.3: all four request families decode to the
/// pinned method and the pinned args (camelCase keys, the §3.3 token spellings), and the envelope's
/// `schemaVersion`/`idFormat` are validated **in order** (`UnsupportedSchemaVersion` first, then
/// `UnknownIdFormat`), both transport 400.
#[test]
fn a2g16_the_four_request_families_decode_and_the_envelope_is_validated_in_order() {
    let human = serde_json::json!({"source": "Human", "authority": "HumanSenior"});

    let (method, args) = decode_override_request(&envelope(
        "declareCommunity",
        serde_json::json!({
            "caller": "shell",
            "nodeIds": [["d1", "n1"], ["d1", "n2"]],
            "summary": "s",
            "wikiId": "w",
            "authorship": human
        }),
    ))
    .expect("§3.1: declareCommunity decodes");
    assert_eq!(method, OverrideMethod::DeclareCommunity);
    match args {
        OverrideRequestArgs::DeclareCommunity {
            node_ids,
            summary,
            wiki_id,
            authorship,
        } => {
            assert_eq!(
                node_ids,
                vec![
                    (DocumentId("d1".to_string()), NodeId("n1".to_string())),
                    (DocumentId("d1".to_string()), NodeId("n2".to_string()))
                ],
                "§2.2/§9.2 (i): `nodeIds` are (documentId, nodeId) pairs"
            );
            assert_eq!(summary, "s");
            assert_eq!(wiki_id, WikiId("w".to_string()));
            assert_eq!(
                authorship,
                a(AuthorshipSource::Human, Authority::HumanSenior)
            );
        }
        other => panic!(
            "§3.1 item 1: the discriminator must select the declareCommunity family, got {other:?}"
        ),
    }

    let (method, args) = decode_override_request(&envelope(
        "updateCommunitySummary",
        serde_json::json!({
            "caller": "shell",
            "communityId": "c1",
            "summary": "s",
            "authorship": human
        }),
    ))
    .expect("§3.1: updateCommunitySummary decodes");
    assert_eq!(method, OverrideMethod::UpdateCommunitySummary);
    match args {
        OverrideRequestArgs::UpdateCommunitySummary {
            community_id,
            summary,
            authorship,
        } => {
            assert_eq!(community_id, CommunityId("c1".to_string()));
            assert_eq!(summary, "s");
            assert_eq!(
                authorship,
                a(AuthorshipSource::Human, Authority::HumanSenior)
            );
        }
        other => panic!("§3.1 item 1: the discriminator, got {other:?}"),
    }

    let (method, args) = decode_override_request(&envelope(
        "resolveEntities",
        serde_json::json!({
            "caller": "shell",
            "entityIds": [["d1", "n1"], ["d1", "n2"]],
            "canonicalId": ["d1", "n2"],
            "wikiId": "w",
            "authorship": {"source": "System", "authority": "System"}
        }),
    ))
    .expect("§3.1: resolveEntities decodes");
    assert_eq!(method, OverrideMethod::ResolveEntities);
    match args {
        OverrideRequestArgs::ResolveEntities {
            entity_ids,
            canonical_id,
            wiki_id,
            authorship,
        } => {
            assert_eq!(entity_ids.len(), 2);
            assert_eq!(
                canonical_id,
                Some((DocumentId("d1".to_string()), NodeId("n2".to_string()))),
                "§2.2: the optional `canonicalId` names a caller-chosen canonical"
            );
            assert_eq!(wiki_id, WikiId("w".to_string()));
            assert_eq!(authorship, system());
        }
        other => panic!("§3.1 item 1: the discriminator, got {other:?}"),
    }

    let (method, args) = decode_override_request(&envelope(
        "mergeFacts",
        serde_json::json!({
            "caller": "shell",
            "factKeys": ["f1", "f2"],
            "canonicalKey": "f1",
            "wikiId": "w",
            "authorship": human
        }),
    ))
    .expect("§3.1: mergeFacts decodes");
    assert_eq!(method, OverrideMethod::MergeFacts);
    match args {
        OverrideRequestArgs::MergeFacts {
            fact_keys,
            canonical_key,
            wiki_id,
            authorship,
        } => {
            assert_eq!(fact_keys, vec!["f1".to_string(), "f2".to_string()]);
            assert_eq!(canonical_key, "f1");
            assert_eq!(wiki_id, WikiId("w".to_string()));
            assert_eq!(
                authorship,
                a(AuthorshipSource::Human, Authority::HumanSenior)
            );
        }
        other => panic!("§3.1 item 1: the discriminator, got {other:?}"),
    }

    // §3.1 item 2: `schemaVersion` first, then `idFormat` (the §7.1/§8.5 ordering rule).
    let mut bad_version = envelope("declareCommunity", serde_json::json!({"caller": "shell"}));
    bad_version.schema_version = CURRENT_SCHEMA_VERSION + 1;
    bad_version.id_format = "bogus".to_string();
    let err = decode_override_request(&bad_version)
        .expect_err("§3.1 item 2: an unsupported schemaVersion is refused");
    match err {
        DecodeError::UnsupportedSchemaVersion(v) => {
            assert_eq!(v, CURRENT_SCHEMA_VERSION + 1);
        }
        other => {
            panic!("§3.1 item 2: `UnsupportedSchemaVersion` is validated FIRST, got {other:?}")
        }
    }

    let mut bad_format = envelope("declareCommunity", serde_json::json!({"caller": "shell"}));
    bad_format.id_format = "bogus".to_string();
    let err = decode_override_request(&bad_format)
        .expect_err("§3.1 item 2: an unknown idFormat is refused");
    assert!(
        matches!(err, DecodeError::UnknownIdFormat(_)),
        "§3.1 item 2: `UnknownIdFormat` (after the version check), got {err:?}"
    );
}

/// **`a2g17`** — §3.4 note 1a(+ii) + §13.1 `P-IM-40`: the four override responses are the
/// **token-carrying envelope** — `resultVersion == 2`, `result` exactly the route's body, and a
/// **present, non-empty decimal** `commitToken` equal to the `u64` the call returned.
#[test]
fn a2g17_the_response_envelope_carries_resultversion_2_and_a_decimal_token() {
    let body = serde_json::json!({"community_id": "c1", "authorship": {"source": "Human", "authority": "HumanSenior"}});
    let token: u64 = 42;
    let env = encode_override_response_with_token(
        OverrideMethod::DeclareCommunity,
        override_result_value(&body),
        token,
    );

    assert_eq!(
        env.schema_version, CURRENT_SCHEMA_VERSION,
        "§3.1 item 2: the F2 envelope"
    );
    assert_eq!(env.id_format, ID_FORMAT_OPAQUE_STRING_V1);

    let payload = env
        .payload
        .as_object()
        .expect("§3.4 note 1a: the payload is an object");
    let mut keys: Vec<&str> = payload.keys().map(|k| k.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec!["commitToken", "method", "result", "resultVersion"],
        "§3.4 note 1a: `{{method, resultVersion, result, commitToken}}` — and nothing else"
    );
    assert_eq!(
        payload["method"],
        serde_json::json!("declareCommunity"),
        "§3.1 item 1: the camelCase method token as written"
    );
    assert_eq!(
        payload["resultVersion"],
        serde_json::json!(2),
        "§3.4 note 1a: `resultVersion == 2` is the mutating discriminator"
    );
    assert_eq!(
        payload["result"], body,
        "§3.4 note 1a: `result` is exactly the route's body"
    );
    let token_str = payload["commitToken"].as_str().expect(
        "§3.4 note 1a: `commitToken` is the DECIMAL STRING of the mutation's committed seq",
    );
    assert!(
        !token_str.is_empty(),
        "§13.1 P-IM-40: a non-empty decimal commitToken"
    );
    assert_eq!(
        token_str
            .parse::<u64>()
            .expect("§3.4 note 1a: a decimal rendering"),
        token,
        "§3.4 note 1a: the token is the u64 the operation's own commit published"
    );
}

/// **`a2g18`** — §3.4 (+ note 1) + §2.2's response-kind column: the response bodies carry the
/// authored record, the frozen store types are **unchanged** (`Community` 5 fields, `Fact` 7,
/// `ResolutionResult` 3 — asserted by exhaustive struct literals), and the **wire-only** fourth
/// `authorship` key exists on the resolve body (`ResolutionResultWireBody` = the frozen tri-field
/// shape **plus** one).
#[test]
fn a2g18_the_wire_bodies_carry_authorship_and_the_store_types_stay_frozen() {
    let human = a(AuthorshipSource::Human, Authority::HumanSenior);

    // Exhaustive literals: each compiles iff the type's field set is exactly this (the "frozen
    // shape" claim made compile-level).
    let community = Community {
        community_id: CommunityId("c1".to_string()),
        members: vec![(DocumentId("d1".to_string()), NodeId("n1".to_string()))],
        summary: "s".to_string(),
        wiki_id: WikiId("w".to_string()),
        authorship: human,
    };
    let fact = Fact {
        fact_key: "f1".to_string(),
        value: "v".to_string(),
        document_id: DocumentId("d1".to_string()),
        node_id: NodeId("n1".to_string()),
        updated_at: "2026-09-22T00:00:00Z".to_string(),
        citations: vec![(DocumentId("d1".to_string()), NodeId("n1".to_string()))],
        authorship: human,
    };
    let resolution = ResolutionResult {
        merged: vec![],
        aliases: vec![],
        canonical_id: (DocumentId("d1".to_string()), NodeId("n1".to_string())),
    };

    // The wire bodies: same shapes + the `authorship` member.
    let wire_community = CommunityWireBody {
        community_id: community.community_id.clone(),
        members: community.members.clone(),
        summary: community.summary.clone(),
        wiki_id: community.wiki_id.clone(),
        authorship: human,
    };
    let wire_fact = FactWireBody {
        fact_key: fact.fact_key.clone(),
        value: fact.value.clone(),
        document_id: fact.document_id.clone(),
        node_id: fact.node_id.clone(),
        updated_at: fact.updated_at.clone(),
        citations: fact.citations.clone(),
        authorship: human,
    };
    let wire_resolution = ResolutionResultWireBody {
        merged: vec![],
        aliases: vec![],
        canonical_id: (DocumentId("d1".to_string()), NodeId("n1".to_string())),
        authorship: human,
    };

    let keys = |v: &serde_json::Value| -> Vec<String> {
        v.as_object()
            .expect("a serialized body is an object")
            .keys()
            .cloned()
            .collect()
    };

    let ck = keys(&serde_json::to_value(&wire_community).expect("serialize"));
    assert!(
        ck.contains(&"authorship".to_string()),
        "§3.4: the Community body carries authorship"
    );
    assert_eq!(ck.len(), 5, "§3.4: the Community body's member count");

    let fk = keys(&serde_json::to_value(&wire_fact).expect("serialize"));
    assert!(
        fk.contains(&"authorship".to_string()),
        "§3.4: the Fact body carries authorship"
    );
    assert_eq!(fk.len(), 7, "§3.4: the Fact body's member count");

    let store_keys = keys(&serde_json::to_value(&resolution).expect("serialize"));
    let wire_keys = keys(&serde_json::to_value(&wire_resolution).expect("serialize"));
    assert_eq!(
        store_keys.len(),
        3,
        "§3.4 note 1: `ResolutionResult` stays the byte-frozen tri-field shape"
    );
    assert_eq!(
        wire_keys.len(),
        store_keys.len() + 1,
        "§3.4 note 1: the wire body carries FOUR keys where the store value has three"
    );
    assert!(
        wire_keys.contains(&"authorship".to_string()),
        "§3.4 note 1: the fourth key is the recorded `authorship`"
    );
}

/// **`a2g19`** — §3.7 note 1 + §5.3 items 4/5 + §13.1 `P-IM-39`: **no closed set grows** — the §11
/// map is still **22** rows with pairwise-distinct codes and **no** code or variant name naming an
/// authority rejection (the reservation stays intact; the needle is **assembled at runtime** per the
/// `P-TP-8` needle rule, so this file cannot falsify the zero it asserts); and the guard's refusal
/// renders as the landed **400 `validation_error`**, not a new code.
#[test]
fn a2g19_no_code_names_an_authority_rejection_and_the_guard_is_equality_not_rank() {
    let table = code_table();
    assert_eq!(
        table.len(),
        24,
        "§3.7 note 1 / §13.1 P-IM-39: `code_table()` carries 24 rows at ER-01's date"
    );
    let mut codes: Vec<&str> = table.iter().map(|r| r.code).collect();
    codes.sort_unstable();
    let before = codes.len();
    codes.dedup();
    assert_eq!(
        before,
        codes.len(),
        "§13.1 P-IM-39: the 24 codes are pairwise distinct"
    );

    // The reserved token is assembled, never spelled (the `P-TP-8`/N7 needle rule).
    let needle = format!("Insufficient{}", "Authority");
    for row in table {
        assert!(
            !row.code.contains(&needle) && !row.variant_name.contains(&needle),
            "§5.4/§5.5 item 1: the authority-rejection class is RESERVED — no §11 code or variant \
             names it (found `{}`)",
            row.code
        );
    }

    // §5.3 item 1: the guard's refusal is the landed validation class, at 400.
    assert_eq!(
        server_status(&StoreError::ValidationError(
            "presented authorship does not match".to_string()
        )),
        Some((400, "validation_error")),
        "§5.3 item 1 / §3.7: the refusal renders 400 `validation_error` — an existing class"
    );
}

// ---------------------------------------------------------------------------------------------
// The typed §13 register, and the unit's own docs obligations (§13.1, §8.3, §10)
// ---------------------------------------------------------------------------------------------

/// **`a2g20`** — §13.1 + §13.2 + §13.3 (the typed register's shape): **8** rows,
/// `P-IM-38`…`P-IM-43`/`P-SM-11`/`P-TP-9`, kinds **IM 6 · SM 1 · TP 1**, caps
/// `[55,55,55,55,55,55,40,30]` with **Σ = 400 ≤ 400**, every cap ≤ 100, and **eight** pairwise
/// distinct `strat:` ids and **eight** pairwise distinct tags. This is a **doc-layer** probe (the
/// register's executable home is the property target, which is not this set's).
#[test]
fn a2g20_the_spec_register_has_eight_rows_with_the_pinned_caps_kinds_and_ids() {
    let spec = read_doc(SPEC_A2);
    let mut ids = Vec::new();
    let mut kinds = Vec::new();
    let mut caps: Vec<u64> = Vec::new();
    let mut strats = Vec::new();
    let mut tags = Vec::new();

    for line in spec.lines() {
        if !line.starts_with("| **`P-") {
            continue;
        }
        // Right-anchored parse: the row's last three non-empty cells are the cap, the tag and the
        // `strat:` id (several rows carry embedded `|` characters earlier in the line).
        let cells: Vec<&str> = line
            .split('|')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect();
        let n = cells.len();
        let strip = |s: &str| s.trim_matches(|c| c == '*' || c == '`').to_string();
        ids.push(strip(cells[0]));
        kinds.push(cells[1].to_string());
        caps.push(strip(cells[n - 1]).parse::<u64>().expect("a numeric cap"));
        tags.push(strip(cells[n - 2]));
        strats.push(strip(cells[n - 3]));
    }

    assert_eq!(
        ids,
        vec!["P-IM-38", "P-IM-39", "P-IM-40", "P-IM-41", "P-IM-42", "P-IM-43", "P-SM-11", "P-TP-9"],
        "§13.1/§13.2: the register is 8 rows with the gate-reserved ids"
    );
    assert_eq!(
        kinds,
        vec!["IM", "IM", "IM", "IM", "IM", "IM", "SM", "TP"],
        "§13.2: kinds IM 6 · SM 1 · TP 1 = 8"
    );
    assert_eq!(
        caps,
        vec![55, 55, 55, 55, 55, 55, 40, 30],
        "§13.1: the exact cap vector"
    );
    assert_eq!(
        caps.iter().sum::<u64>(),
        400,
        "§13.2: Σ = (55 × 6) + 40 + 30 = 400 ≤ 400"
    );
    assert!(caps.iter().all(|c| *c <= 100), "§13.2: every row ≤ 100");

    let mut s = strats.clone();
    s.sort();
    s.dedup();
    assert_eq!(s.len(), 8, "§13.3: eight pairwise distinct `strat:` ids");
    assert!(
        strats.iter().all(|s| s.starts_with("strat:a2-")),
        "§13.1: each row's `strat:` id is this unit's, in its own column"
    );
    let mut t = tags.clone();
    t.sort();
    t.dedup();
    assert_eq!(t.len(), 8, "§13.3: eight pairwise distinct tags");
    assert!(
        tags.iter().all(|t| t.starts_with("A2")),
        "§13.3: the `A2` prefix is this unit's alone"
    );
}

/// **`a2g21`** — §1 item 9 + §10 + §8.3 row 1: the consumer appendix is a **new §14.4** of
/// `engine-wire-contract.md`, carrying §10's five clause names. (Docs obligation of the unit.)
#[test]
fn a2g21_the_consumer_appendix_14_4_is_landed_in_the_wire_contract() {
    let wire = read_doc(SPEC_WIRE);
    let mut missing: Vec<String> = Vec::new();
    if !wire.contains("14.4") {
        missing
            .push("§10/§8.3 row 1: no `14.4` subsection exists in engine-wire-contract.md".into());
    }
    for clause in [
        "THE FOUR OVERRIDE ROUTES AND THE REQUIRED",
        "THE EQUALITY GUARD",
        "THE MERGE'S AT-LEAST-ONCE RETRY SEMANTICS",
        "WHAT THE SHELL MUST NOT ASSUME",
        "THE SHELL'S AUTHORITY",
    ] {
        if !wire.contains(clause) {
            missing.push(format!("§10's clause name `{clause}` is absent"));
        }
    }
    assert!(
        missing.is_empty(),
        "§8.3 row 1 / §10: the 5-clause consumer appendix is owed at `engine-wire-contract.md` \
         §14.4 (a same-unit docs obligation) — observed misses: {missing:?}"
    );
}

/// **`a2g22`** — §8.3 rows 2/3: `p2-gnosis-server.md` §5.2 owes a dated **`A2 AMENDMENT`** marker
/// (the four rows in form (a), the `17 ⇒ 22` arithmetic — `U5-INDEX-AVAILABILITY` §8.3 N9's
/// maintenance row is the fifth appended row — the **22**-site census), and
/// `engine-wire-contract.md`'s **§14.3 note 4** owes a dated in-place marker replacing its stale
/// *"18 count sites"* figure (and its *"`A2` is not authorized, not specced and not landed"*
/// clause). (Docs obligations of the unit.)
#[test]
fn a2g22_the_p2_amendment_and_the_14_3_note_4_figure_are_marked() {
    let p2 = read_doc(SPEC_P2);
    let wire = read_doc(SPEC_WIRE);
    let mut missing: Vec<String> = Vec::new();

    if !p2.contains("A2 AMENDMENT") {
        missing.push(
            "§8.3 row 2: no `A2 AMENDMENT` marker in p2-gnosis-server.md's §5.2 region".into(),
        );
    }
    for path in FOUR_PATHS {
        if !p2.contains(path) {
            missing.push(format!(
                "§8.3 row 2: the four override rows are enumerated in form (a) — `{path}` is absent \
                 from p2-gnosis-server.md"
            ));
        }
    }
    if wire.contains("the 18 count sites") && !wire.contains("the 22 count sites") {
        missing.push(
            "§8.3 row 3: engine-wire-contract.md §14.3 note 4 still carries the change-analysis's \
             stale `18 count sites` figure with no dated in-place marker naming the in-force `22`"
                .into(),
        );
    }
    assert!(
        missing.is_empty(),
        "§8.3 rows 2/3: the same-unit docs markers are owed — observed misses: {missing:?}"
    );
}

/// **The battery's ROW-COUNT RECONCILIATION paragraph, selected by its own content** (`a2g23`'s
/// count limb). Every occurrence of *"rows in the main table"* yields the number word printed
/// before it, the parenthesis that follows it — **the in-force table's OWN row list** — and the
/// number word printed before *"rows total"*. The occurrence whose list names `R-L11` is the
/// in-force one; a superseded `SIX`/`FIVE` record does not name it, so the selection is by
/// **content, never by position** (the file's dated records move).
///
/// **The element reader strips markdown EMPHASIS as well as backticks — the mis-parse this cell's
/// previous pass measured.** The in-force clause bolds its whole run, so its LAST element reads
/// ``**`R-L11`**``: a reader that strips backticks only (`trim_matches('`')`) leaves the `**` on
/// both ends, fails its `R-L` prefix test and therefore drops exactly the row the paragraph exists
/// to name. The in-force paragraph then looks like one that does not name `R-L11` at all, and this
/// cell reddens on a document that is not broken. Reading `R-L11` out of a paragraph whose list
/// omits it must stay impossible: only an element that IS a row id (after the emphasis and the
/// backticks are stripped) is read.
fn select_row_count_paragraph(text: &str) -> Option<(String, Vec<String>, String)> {
    let mut found: Option<(String, Vec<String>, String)> = None;
    let mut from = 0usize;
    while let Some(off) = text[from..]
        .find("rows in the main table")
        .map(|o| o + from)
    {
        let window = &text[off..(off + 400).min(text.len())];
        let stated_main = text[..off]
            .split(|c: char| c.is_whitespace() || c == '*')
            .rfind(|w| !w.is_empty())
            .unwrap_or_default()
            .to_string();
        let enumerated: Vec<String> = window
            .split_once('(')
            .and_then(|(_, r)| r.split_once(')').map(|(l, _)| l.to_string()))
            .unwrap_or_default()
            .split('/')
            .map(|s| {
                s.trim()
                    .trim_matches(|c: char| c == '`' || c == '*')
                    .trim()
                    .to_string()
            })
            .filter(|s| s.starts_with("R-L"))
            .collect();
        let stated_total = match window.find("rows total") {
            Some(t) => window[..t]
                .split(|c: char| c.is_whitespace() || c == '*')
                .rfind(|w| !w.is_empty())
                .unwrap_or_default()
                .to_string(),
            None => String::new(),
        };
        if enumerated.iter().any(|id| id == "R-L11") {
            found = Some((stated_main, enumerated, stated_total));
        }
        from = off + 1;
    }
    found
}

/// **`a2g23`** — §9.3 + §13.1 `P-IM-38`'s live half: the battery's §3.6 carries the unit's live row
/// **`R-L9`** as a table row, and its row-count reconciliation was moved **`FIVE ⇒ SIX`** at `A2`'s
/// landing, **`SIX ⇒ SEVEN`** at `AUTH`'s (row `R-L10`) and **`SEVEN ⇒ EIGHT`** by
/// **`U5-INDEX-AVAILABILITY`** (row `R-L11`, the operator repair) — **in force it reads
/// `1 + 7 = 8`**. The row's *criteria* are the live half (`R-L9`, this unit's spawn-observable
/// obligations) and are NOT executed here.
///
/// **A-6 (the `AUTH`-stage host fix), moved to the in-force `EIGHT` by this unit's row:** the count
/// limb is a **derivation**, not a tolerance — the main table's rows are read off §3.6's own row
/// starts, the reconciliation's parenthesis and both of its printed number words must agree with
/// them, and the total is pinned at **EIGHT** with `R-L11` enumerated. A battery left stale at the
/// superseded `SEVEN` (or `SIX`) now **fails** here, and the selector that reads the paragraph is
/// exercised below against doctored paragraphs, so it cannot silently select a stale one.
#[test]
fn a2g23_the_battery_carries_the_live_row_r_l9_and_the_six_row_count() {
    const BATTERY: &str = "/docs/specs/p2-gnosis-server-live-pending-battery.md";
    let text = read_doc(BATTERY);

    assert!(
        text.lines().any(|l| l.starts_with("| **`R-L9`**")),
        "§9.3 edit 1: the battery's §3.6 main table carries the `R-L9` row"
    );
    // **`AUTH` ROW-COUNT LIMB — RE-HOMED, NOT WEAKENED (A-6).** The pre-fix limb accepted *"any
    // spelled total ≥ SIX"*, so it passed on a battery left **stale at SIX** — which is exactly the
    // drift `AUTH` owes — and **no** target in the tree asserted the in-force `SEVEN`. In force the
    // obligation is a REAL assertion, re-derived from the document's own terms rather than from one
    // spelling of them:
    //   1. the main table's row count is read off the battery's OWN §3.6 row starts (`R-L4` has its
    //      own one-row table, so it is the `1` of `1 + main`);
    //   2. the reconciliation's own parenthesis must enumerate exactly those rows, and the number
    //      word it prints before *"rows in the main table"* must equal that count;
    //   3. the total it prints before *"rows total"* must equal `1 + main`, and that total must be
    //      the in-force **SEVEN** with **`R-L10`** — `AUTH`'s own live row — in the main table.
    // `A2`'s `R-L9` half above is unchanged, and no criterion of `R-L9` is touched: this is the
    // count obligation `A2`'s own §9.3 note 1 put on this test, restored to a falsifiable form.
    let section_start = text
        .find("### 3.6 ")
        .expect("§3.6 is the battery section that carries the live rows");
    let section = &text[section_start..];
    let section_end = section
        .find("\n## 4.")
        .map(|e| section_start + e)
        .unwrap_or(text.len());
    let section = &text[section_start..section_end];
    let main_rows: Vec<String> = section
        .lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let rest = t.strip_prefix("| **`R-L")?;
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                return None;
            }
            Some(format!("R-L{digits}"))
        })
        .filter(|id| id != "R-L4")
        .collect();
    let word = |n: usize| -> &'static str {
        match n {
            1 => "ONE",
            2 => "TWO",
            3 => "THREE",
            4 => "FOUR",
            5 => "FIVE",
            6 => "SIX",
            7 => "SEVEN",
            8 => "EIGHT",
            9 => "NINE",
            10 => "TEN",
            _ => "MANY",
        }
    };
    let total = 1 + main_rows.len();
    assert_eq!(
        main_rows,
        vec![
            "R-L5".to_string(),
            "R-L6".to_string(),
            "R-L7".to_string(),
            "R-L8".to_string(),
            "R-L9".to_string(),
            "R-L10".to_string(),
            "R-L11".to_string()
        ],
        "§3.6 (A-6) / §8.4 home 4 (`U5-INDEX-AVAILABILITY`): the main table's own row starts must \
         be `R-L5`…`R-L11` — seven rows, with `R-L4` in its own one-row table"
    );
    assert!(
        text.contains(&format!("{} rows total", word(total)))
            || text.contains(&format!("{} rows total", word(total).to_lowercase()))
            || text.contains(&format!("{} rows total", {
                let mut c = word(total).chars();
                let first = c.next().unwrap_or('X').to_uppercase().to_string();
                format!("{first}{}", c.as_str().to_lowercase())
            })),
        "§9.3 edit 2 / §9.3 note 1's arithmetic (`R-L4` 1 + the main table's {} = {total}): the \
         battery's row-count reconciliation must state the in-force total `{} rows total` — a \
         battery left stale at the superseded SIX must FAIL here (A-6)",
        main_rows.len(),
        word(total)
    );
    assert_eq!(
        total, 8,
        "§9.3 (`U5-INDEX-AVAILABILITY`'s `SEVEN ⇒ EIGHT`): the in-force total is EIGHT — the main \
         table's seven rows (`R-L5`…`R-L9`, `AUTH`'s `R-L10` and this unit's `R-L11`) + `R-L4`'s one"
    );
    assert!(
        main_rows.iter().any(|id| id == "R-L10"),
        "§9.3 (AUTH): the main table must carry `AUTH`'s live row `R-L10` — the row whose addition \
         is what moves the count"
    );
    // The reconciliation's OWN terms: the parenthesis that enumerates the main table must name
    // exactly the rows the table carries, and the words it prints before *"rows in the main
    // table"* and before *"rows total"* must equal the derived counts. The IN-FORCE paragraph is
    // the one that enumerates `R-L11` (a superseded `SEVEN`/`SIX`/`FIVE` record does not), so it is
    // selected by its own content — never by position, which the file's dated records move.
    //
    // **The selector is `select_row_count_paragraph`, and its element reader is the repaired one**
    // (`U5-INDEX-AVAILABILITY`, 2026-09-27): the in-force clause bolds its whole run, so its last
    // element reads ``**`R-L11`**`` and a backtick-only strip dropped it — which is what made this
    // cell red on a document that carries the enumeration in force.
    let (stated_main, enumerated, stated_total) = select_row_count_paragraph(&text).expect(
        "§9.3 (A-6): the battery must carry a ROW-COUNT RECONCILIATION paragraph that enumerates \
         the in-force main table — the one naming this unit's `R-L11`",
    );
    assert_eq!(
        enumerated, main_rows,
        "§9.3 (A-6): the in-force reconciliation's own parenthesis must enumerate exactly the main \
         table's rows"
    );
    assert_eq!(
        1 + enumerated.len(),
        total,
        "§9.3 (A-6) / §9.3 note 1's arithmetic, asserted against the SELECTED paragraph's own \
         list: `R-L4`'s ONE + the in-force main table's {} = {total} rows total (`1 + 7 = 8`)",
        enumerated.len()
    );
    assert_eq!(
        stated_main.to_ascii_uppercase(),
        word(main_rows.len()),
        "§9.3 (A-6): the in-force reconciliation must print the main table's OWN row count (`{}`) \
         before *\"rows in the main table\"*; measured {stated_main:?}",
        word(main_rows.len())
    );
    assert_eq!(
        stated_total.to_ascii_uppercase(),
        word(total),
        "§9.3 (A-6): the in-force reconciliation's total must be `{} rows total` — `R-L4` (1) + the \
         main table's {} ; measured {stated_total:?}",
        word(total),
        main_rows.len()
    );
    // ---- FALSIFIABILITY: the doctored paragraphs -------------------------------------------
    // The selector is run over two DOCTORED documents, so both of its directions are checked by
    // execution rather than by prose:
    //   (1) THE STALE BATTERY — the in-force sentence left at the superseded shape (six rows
    //       enumerated, `R-L11` named only inside the `ADDITIVE` dated marker), which is exactly
    //       the drift §9.3's `SEVEN ⇒ EIGHT` move repairs — must be **DECLINED**: no in-force
    //       paragraph is found, so a battery that never landed `R-L11`'s enumeration reddens at
    //       the `expect` above instead of passing on a marker's mention;
    //   (2) THE IN-FORCE SHAPE with its last element BOLDED (``**`R-L11`**`` — the element the
    //       pre-fix reader dropped) must be **SELECTED** with all seven rows and both number
    //       words, so a reader that regresses to backtick-only stripping reddens HERE.
    let stale_battery = "now carries **SEVEN** rows — **six rows in the main table \
                         (`R-L5`/`R-L6`/`R-L7`/`R-L8`/`R-L9`/`R-L10`) + `R-L4` in its own one-row \
                         table above it, SEVEN rows total** ***(`U5-INDEX-AVAILABILITY` ROW-COUNT \
                         NOTE, 2026-09-27 — **ADDITIVE**: this unit's red stage moves this count \
                         **SEVEN ⇒ EIGHT** for its own live row `R-L11` (the operator \
                         repair))***";
    assert!(
        select_row_count_paragraph(stale_battery).is_none(),
        "§9.3 (A-6): a battery left STALE at the superseded shape — its in-force sentence \
         enumerating six main-table rows and naming `R-L11` only inside the dated marker — must be \
         DECLINED by the selector; a selector that accepts it would let a stale battery pass"
    );
    let doctored_in_force = "now carries **EIGHT** rows — **seven rows in the main table \
                             (`R-L5`/`R-L6`/`R-L7`/`R-L8`/`R-L9`/`R-L10`/**`R-L11`**) + `R-L4` in \
                             its own one-row table above it, EIGHT rows total**";
    match select_row_count_paragraph(doctored_in_force) {
        None => panic!(
            "§9.3 (A-6): the in-force paragraph's shape — its LAST element bolded \
             (`**`R-L11`**`) — must be SELECTED: the element reader must strip the emphasis as \
             well as the backticks, which is the mis-parse this cell's repair fixes"
        ),
        Some((main_word, ids, total_word)) => {
            assert_eq!(
                ids,
                vec![
                    "R-L5".to_string(),
                    "R-L6".to_string(),
                    "R-L7".to_string(),
                    "R-L8".to_string(),
                    "R-L9".to_string(),
                    "R-L10".to_string(),
                    "R-L11".to_string()
                ],
                "§9.3 (A-6): the selected in-force paragraph must yield its OWN list, including the \
                 bolded last element"
            );
            assert_eq!(
                (
                    main_word.to_ascii_uppercase().as_str(),
                    total_word.to_ascii_uppercase().as_str()
                ),
                ("SEVEN", "EIGHT"),
                "§9.3 (A-6): the selected in-force paragraph's two number words must be read — \
                 `SEVEN rows in the main table … EIGHT rows total` (`1 + 7 = 8`)"
            );
        }
    }
    for id in [
        "R-L4", "R-L5", "R-L6", "R-L7", "R-L8", "R-L9", "R-L10", "R-L11",
    ] {
        assert!(
            text.contains(id),
            "§9.3: the pre-`AUTH` live rows are all present — `{id}` is missing"
        );
    }
}
