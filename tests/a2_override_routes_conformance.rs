//! §8.2 row 4 — **`A2`, the override / traversal-routes unit** — the conformance
//! target (`tests/a2_override_routes_conformance.rs`).
//!
//! **The RED stage this target was authored in — the dated record (N-6).** The
//! target was derived from `docs/specs/a2-override-routes-spec.md` ALONE, when the
//! four `*_checked` store operations (§5.2 note 2), the four handlers/route rows
//! (§2.2, §8.1 rows 1–3), the override wire module (`src/wire/graph.rs`), its
//! `OverrideMethod`-class discriminator and its `OVERRIDE_ENDPOINTS` constant
//! (§3.1) **did not exist in the tree** — so the target did not compile, which was
//! the honest red shape §14 item 1 pins (*"the three new targets will not compile
//! against the landed tree"*). **That was the authoring pass's state and is
//! superseded by the landing:** this target now compiles and every cell below
//! executes, all of them green.
//!
//! **The in-force state: this target is GREEN — `28 passed / 0 failed / 0
//! ignored` (all 28 cells).**
//!
//! **The §1 regressions the target once ran RED against — the dated record
//! (gate-4 F-1 and F-2).** The gate-4 pass recorded three failing cells here and
//! the Implementer's next pass flipped them green. They are kept as the dated
//! record of what they measured, not as a statement about the landed tree:
//!
//! * **F-1** — a REFUSED `resolve_entities_checked` then still mutated the
//!   `entity_resolution` alias sidecar (the body's mutation block preceded its
//!   guard's early return, and the pre-image rollback was reached only on a failed
//!   commit): [`refused_resolve_leaves_every_alias_mapping_unmoved`] and
//!   [`refused_resolve_does_not_repoint_a_never_resolved_member`]. **Fixed** by
//!   the guard's refusal arm re-acquiring the alias sidecar and applying that very
//!   pre-image (`roll_back_alias_touches`, `src/store/mod.rs`) before its early
//!   return, so the refusal is side-effect-free;
//! * **F-2** — the four bodies returned a **predicted** `seq`
//!   (`self.committed_seq() + 1`, derived after the carrier guard was released and
//!   outside the journal lock) instead of the `seq` their own commit published:
//!   [`concurrent_checked_calls_return_the_seq_their_own_commit_published`].
//!   **Fixed** by each body returning the `seq` its own commit published (the
//!   commit's `_seq` sibling, `commit_locked_seq`), never a handler-side head read.
//!
//! All three cells now PASS, and every other cell here is green too.
//!
//! **One expectation is under a spec-side resolution and is deliberately NOT
//! re-spelled here (F-5).** The four response bodies' snake_case→camelCase
//! re-keying (`communityId`, `wikiId`, `factKey`, `updatedAt`, `canonicalId`, …)
//! is asserted here as the landed codec renders it, while the §3.4 table spells
//! the store's **snake_case** field names. The supervisor is resolving the
//! divergence by a **spec note**, so the fix lands on ONE side — these
//! expectations stay exactly as they are until that note lands and are not to be
//! adjusted unilaterally from this side.
//!
//! ## What this target asserts (§8.2 row 4's own list, expanded clause-first)
//!
//! | § | claim |
//! | --- | --- |
//! | §2.2 / §2.3 | the four rows are **appended** to `route_bijection()`; **`17 ⇒ 22`** (the four `A2` rows **plus** `U5-INDEX-AVAILABILITY`'s `POST /engine/maintenance`); `ENGINE_ENDPOINTS` stays **11**; the 11 CRUD rows keep positions 0–10; the U4 rows keep 14–16 |
//! | §13.1 `P-IM-38` | the four pinned `(path, handler)` rows; paths+handlers pairwise distinct; the wrong-verb expectation **per row** as a **three-way split** (`405` on the four new POST-only rows, `400` on the 11 verb-agnostic CRUD paths, `405` on the retrieval trio + U4 rows); an unpinned path is `404` |
//! | §3.1 item 1 (**F-4**) | the family's own `OVERRIDE_ENDPOINTS` is **set-equal** to the router's four `/graph/*` rows, with the path↔method↔handler pairing pinned exhaustively |
//! | §3.1–§3.3 | the four request shapes: the F2 envelope, `caller` **and** `authorship` required inside `args`, the `authorship` argument the per-call value (§3.2 item 5 — never an options field), the exact §3.3 token spellings |
//! | §3.2 item 2 / §3.6 (**F-3**) | the five decode-failure forms (`authorship` absent / not an object / unknown `source` / unknown `authority` / absent `caller`) are refusals **driven through the REAL decoder** (`Envelope::from_json` → `decode_override_request`) ⇒ 400 `invalid_envelope` (never `invalid_json`), with no store effect; a non-parseable body ⇒ `InvalidJson` |
//! | §3.4 note 1a | the four responses are **envelopes** (`{"method", "resultVersion": 2, "result", "commitToken"}`), the `result` body is exactly the §3.4 body for the route, and `commitToken` is a **non-empty decimal string** |
//! | §3.4 note 1a(i) | the token's PRODUCER: the `u64` the route's checked operation **returned** (2nd tuple term on routes 1/2/4, 3rd on route 3) — never a handler-side `store.committed_seq()` read; forced under concurrency by **F-2**'s cell |
//! | §5.2 / §5.3 / §13.1 `P-IM-41` | the equality guard's **per-route** `would_record`, its refusal, the four no-move observables, route 3's write-once sequence, route 1's pass-through, and **F-1**'s "the refusal leaves the alias sidecar unmoved" |
//! | §5.2 note 3 | the guard's ORDER: it runs last among the refusals and first among the writes |
//! | §5.3 item 5 / §5.4 | **no ordering** anywhere: a **higher**-authority differing presentation is refused and an exact match is accepted whatever its rank |
//! | §5.2 note 2 / §8.1 note 4 item 5 | the body-level **atomicity** requirement, asserted by the §5.2 note 2b source-text probe (before the `commit_locked` needle; no read acquisition; the write-guard **binding's live scope** — the enclosing block the binding belongs to, or an **unconditional top-level** `drop(<binding>)` inside that block (**F-6**) — does not contain the commit; the **R-C `max` reduce** rides inside that same guard on route 4 (**F-7**); no `committed_seq()` in the four handlers) |
//! | §6.3 | the merge retry's convergence **and** non-suppression observables (`updated_at` is **not** a discriminator) |
//! | §7.1 / §13.1 `P-IM-43` | the traversal exclusion: the route surface is closed at the 22 pinned rows, and the excluded families are absent by a **named negative** |
//!
//! ## What this target deliberately does NOT claim (§7.1 item 5's live halves)
//!
//! The **spawn** halves — `POST /graph/nope ⇒ 404` under `R-L9` (vii)'s two-state
//! AUTH conditioning, and the wrong-verb probes **over HTTP** — are the live
//! battery's row `R-L9` (§9.2) and are NOT executed here; see `A2_SKIPPED_*`
//! below. `router()` is private to the `gnosis-server` bin
//! (`src/bin/gnosis_server.rs`), so an integration target cannot reach it; this
//! target asserts the **lib-level** half (the table's row classes and the pinned
//! path set) and names the live half where it belongs.
//!
//! ## Skips (reported, never silent — §13.4 item 5)
//!
//! * [`A2_SKIPPED_LIVE_HTTP`] — the wrong-verb/404 probes over a spawned bin are
//!   `R-L9` (vii)'s live criteria. `router()` is private and `R-L9` is a live
//!   (not `cargo test`) row, so no integration target can execute them.
//! * [`A2_SKIPPED_LIVE_AUTH_ORDER`] — `R-L9` (vii)'s `401`-then-`404` pair needs
//!   the `AUTH` unit's transport layer, which is not this unit's.
//! * [`A2_SKIPPED_ROUTE_LAYER_READ`] — §14 item 5 excludes **any** assertion that
//!   a route layer reads the record (pre- or post-invocation): the guard's one
//!   home is the checked operation, and the recorded value arrives in its return.
//!   The corresponding *positive* assertion is the return-shape one, asserted here.
//! * [`A2_SKIPPED_DURABLE_MERGE`] — a **durable** merge instance needs a durable
//!   store path; it is counted and named rather than dropped (§6.3's journal
//!   caveat), and the in-memory instance is the one this layer executes.
//!
//! ## The layer the atomicity probe covers, stated so it is not over-read
//!
//! The §5.2 note 2b probe is a **source-text** instrument over
//! `src/store/mod.rs` — it measures the BODIES, so it covers the hazard for
//! every store mode at once, but it has **not** executed the four checked
//! operations against a **durable** store. The deadlock limb (3) exists to
//! prevent is a **durable-path** hazard: `gather_snapshot` reads
//! `communities` / `entity_authorship` / `entity_resolution` with `.read()`
//! (`src/store/durable.rs:739`, `:767`, `:779`), so a carrier write guard held
//! across the commit blocks this thread forever on a **non-reentrant** `RwLock`.
//! **The durable instance is deliberately NOT added here:** a durable store is
//! cheaply constructible (`StoreConfig::durable(path)` + `open_store`), but the
//! failure mode it would witness is a **HANG**, not a failing assertion — a
//! wedged test binary with no timeout is strictly worse evidence than a
//! deterministic red assertion, and this unit's in-memory instances never reach
//! `gather_snapshot`. The source-text assertion is therefore the PRIMARY
//! instrument for this limb, and the durable half stays the live battery's
//! (§9.2) — this is the same split `A2_SKIPPED_DURABLE_MERGE` names above.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use gnosis::wire::crud::ENGINE_ENDPOINTS;
use gnosis::{
    decode_override_request, encode_override_response_with_token, override_result_value,
    route_bijection, server_status, Authority, Authorship, AuthorshipSource, CreateDocumentRequest,
    DeclareCommunityOptions, DecodeError, DocumentId, Edge, EdgeKind, Graph, LegacyStore,
    MergeFactsOptions, Node, NodeId, NodeKind, OverrideMethod, OverrideRequestArgs, RagStore,
    ResolveEntitiesOptions, StoreError, UpdateDocumentRequest, WikiId, OVERRIDE_ENDPOINTS,
};

// ---------------------------------------------------------------------------
// Counted, never silently dropped (§13.4 item 5) — **and reconciled (N-6)**:
// each counter is the LENGTH of its own named bucket, and the four buckets' total
// is pinned to a literal, so a counter cannot drift from the set it prices.
// ---------------------------------------------------------------------------

/// The live probes `R-L9` (vii) owns: the wrong-verb probes **over a spawned bin**
/// (private `router()`, so no integration target can execute them) and the
/// `/graph/nope ⇒ 404` control under `R-L9`'s two-state AUTH conditioning.
const A2_SKIPPED_LIVE_HTTP_NAMES: [(&str, &str); 2] = [
    (
        "wrong-verb probes over a spawned bin",
        "R-L9 (vii) / §13.1 P-IM-38's live half",
    ),
    (
        "POST /graph/nope => 404 (with the token when AUTH is on)",
        "R-L9 (vii) / §13.1 P-IM-43's live half",
    ),
];
/// `R-L9` (vii)'s `401`-then-`404` pair under `AUTH` ON: the `AUTH` unit's half.
const A2_SKIPPED_LIVE_AUTH_ORDER_NAMES: [(&str, &str); 1] = [(
    "token-less probe => 401 then 404 while AUTH is on",
    "R-L9 (vii) / gr8-enrich-and-shell-auth-review.md:21-22",
)];
/// §14 item 5's excluded assertions — a route-layer PRE-read and a POST-read: the
/// contract says there is none, so there is nothing executable to assert.
const A2_SKIPPED_ROUTE_LAYER_READ_NAMES: [(&str, &str); 2] = [
    (
        "a route-layer PRE-read of the record before the operation",
        "§14 item 5 (i)",
    ),
    (
        "a route-layer POST-read of the record after the call",
        "§14 item 5 (ii)",
    ),
];
/// §6.3's durable-store journal instance (§13.4 item 5's named example).
const A2_SKIPPED_DURABLE_MERGE_NAMES: [(&str, &str); 1] = [(
    "a DURABLE merge instance (the journal caveat of §6.3)",
    "§6.3 / §13.4 item 5",
)];

const A2_SKIPPED_LIVE_HTTP: u32 = A2_SKIPPED_LIVE_HTTP_NAMES.len() as u32;
const A2_SKIPPED_LIVE_AUTH_ORDER: u32 = A2_SKIPPED_LIVE_AUTH_ORDER_NAMES.len() as u32;
const A2_SKIPPED_ROUTE_LAYER_READ: u32 = A2_SKIPPED_ROUTE_LAYER_READ_NAMES.len() as u32;
const A2_SKIPPED_DURABLE_MERGE: u32 = A2_SKIPPED_DURABLE_MERGE_NAMES.len() as u32;

/// The four buckets' total, PINNED as a literal so a bucket that gains or loses a
/// named instance cannot pass by agreeing with itself (N-6 — the counter set is
/// reconciled against this figure, not only against `total > 0`).
const A2_SKIPPED_TOTAL: u32 = 6;

// ---------------------------------------------------------------------------
// §2.2 — the four rows, and the §2.3 arithmetic, spelled once.
// ---------------------------------------------------------------------------

/// §2.2's table, `(verb + path, handler)` in the table's own `route_bijection()`
/// spelling (the landed table spells each row `"<VERB> <path>"`).
const A2_ROWS: [(&str, &str); 4] = [
    ("POST /graph/communities", "declare_community_handler"),
    (
        "POST /graph/communities/:id/summary",
        "update_community_summary_handler",
    ),
    ("POST /graph/entities/resolve", "resolve_entities_handler"),
    ("POST /graph/facts/merge", "merge_facts_handler"),
];

/// §2.3's arithmetic: the landed 17 rows, `+ 4`, `= 21`.
const LANDED_ROWS: usize = 17;
const A2_ROW_GROWTH: usize = 4;

/// **`U5-INDEX-AVAILABILITY` §8.3 N9 (2026-09-27).** The unit appends its own
/// POST-only route row — `POST /engine/maintenance`, handler
/// `engine_maintenance_handler` — after `A2`'s four, so the in-force row count
/// moves `21 ⇒ 22` and with it the pinned **path roster** below. The growth is
/// spelled as its own constant (superseding the bare `LANDED_ROWS +
/// A2_ROW_GROWTH` reading, kept as the dated record above) so a moved neighbour
/// cannot leave this target asserting the pre-unit count.
const MAINTENANCE_ROW_GROWTH: usize = 1;
const IN_FORCE_ROWS: usize = LANDED_ROWS + A2_ROW_GROWTH + MAINTENANCE_ROW_GROWTH; // 22

/// The unit's appended row, in the table's own `(verb + path, handler)` spelling.
const MAINTENANCE_ROWS: [(&str, &str); 1] =
    [("POST /engine/maintenance", "engine_maintenance_handler")];

/// §2.3 / §3.1: `ENGINE_ENDPOINTS` stays **11** (A2 adds no `CrudMethod`).
const ENGINE_ENDPOINT_ROWS: usize = 11;

/// §13.1 `P-IM-38`'s three-way wrong-verb split, pinned as three expected statuses.
const WRONG_VERB_OVERRIDE: u16 = 405;
const WRONG_VERB_CRUD: u16 = 400;
const WRONG_VERB_RETRIEVAL_OR_U4: u16 = 405;
/// §13.1 `P-IM-38` / §9.2 (vii): an unpinned path is `404` (the route surface is
/// closed at the 21 rows).
const UNPINNED_PATH_STATUS: u16 = 404;

/// §2.2 note 3 / §4.2's positional half: the **14** pre-growth rows keep their
/// exact positions, and the **3** U4 rows keep theirs.
const PRE_GROWTH_ROWS: usize = 14;
const U4_ROWS: [&str; 3] = [
    "GET /changes",
    "GET /wikis/:id/nodes",
    "GET /wikis/:id/edges",
];

/// §3.4 — the `resultVersion` discriminator of the token-carrying mutating shape,
/// taken from the **landed** crate constant (`src/wire/crud.rs:430`) rather than
/// re-spelled here, so a moved discriminator cannot leave this target asserting a
/// stale `2`.
use gnosis::wire::crud::RESULT_VERSION_TOKENED;

/// §5.3 item 1 — the guard's refusal class and its wire rendering.
///
/// **The message string is NOT the contract.** §5.3 item 1 pins the **class** and
/// the **timing** — *"The message string is the Implementer's to spell; the class
/// and the timing are the contract"* — and §5.2 note 3, §12 item 13 and §13.1
/// note 1a all repeat that no red-set assertion may discriminate the guard's
/// `validation_error` from any other by message. The spec-pinned sentence is kept
/// here for reference only; the assertions ride `assert_guard_refusal` (the class,
/// the 400 `validation_error` rendering, and nothing landing).
#[allow(dead_code)]
const GUARD_REFUSAL_MESSAGE: &str = "presented authorship does not match the record's authorship";

// ---------------------------------------------------------------------------
// Fixtures (the `props_a1.rs` shapes).
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
}

fn au(source: AuthorshipSource, authority: Authority) -> Authorship {
    Authorship { source, authority }
}

fn human_senior() -> Authorship {
    au(AuthorshipSource::Human, Authority::HumanSenior)
}

fn agent_agent() -> Authorship {
    au(AuthorshipSource::Agent, Authority::Agent)
}

fn system_au() -> Authorship {
    au(AuthorshipSource::System, Authority::System)
}

fn content_node(doc: &DocumentId, node: &str, value: &str) -> Node {
    Node {
        document_id: doc.clone(),
        node_id: nid(node),
        kind: NodeKind::Content,
        value: Some(value.to_string()),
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

/// A **valid Provident graph**: the store's `update_document` requires **exactly
/// one** `DocHead` **and** one `DocEnd` (the landed `valid_provident_graph` rule,
/// `src/store/mod.rs:7898-7910`, refused as
/// `ValidationError("graph must be a valid Provident graph (exactly one doc-head and one doc-end)")`
/// and asserted by `tests/store_integration.rs::update_document_invalid_graph_is_validation_error`)
/// — so a nodes-only graph is a `ValidationError`, not a fixture. Mirrors
/// `tests/a1_authorship_provenance_conformance.rs:247-268`.
fn content_only_graph(doc: &DocumentId, names: &[&str]) -> Graph {
    let nodes: Vec<Node> = names.iter().map(|n| content_node(doc, n, "v")).collect();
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

async fn fixture(
    store: &LegacyStore,
    tag: &str,
    nodes: &[&str],
) -> (WikiId, DocumentId, Vec<(DocumentId, NodeId)>) {
    let w = store.create_wiki(tag).await.unwrap().wiki_id;
    let doc = store
        .create_document(
            &w,
            CreateDocumentRequest {
                title: tag.to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .unwrap()
        .document_id;
    let cur = store.get_document(&doc).await.unwrap();
    store
        .update_document(
            &doc,
            UpdateDocumentRequest {
                base_revision: cur.revision,
                graph: content_only_graph(&doc, nodes),
                title: None,
                tags: None,
            },
        )
        .await
        .unwrap();
    let members = nodes.iter().map(|n| (doc.clone(), nid(n))).collect();
    (w, doc, members)
}

fn declare_opts(w: &WikiId, summary: &str) -> DeclareCommunityOptions {
    DeclareCommunityOptions {
        summary: summary.to_string(),
        wiki_id: w.clone(),
    }
}

fn resolve_opts(w: &WikiId, canonical: Option<(DocumentId, NodeId)>) -> ResolveEntitiesOptions {
    ResolveEntitiesOptions {
        canonical_id: canonical,
        wiki_id: w.clone(),
    }
}

fn merge_opts(w: &WikiId, canonical_key: &str) -> MergeFactsOptions {
    MergeFactsOptions {
        canonical_key: canonical_key.to_string(),
        wiki_id: w.clone(),
    }
}

/// §3.4 — the wire's re-keying rule, applied to a **store record's** own snake_case
/// JSON: the record type's field names are the store's (`community_id`), the wire's
/// are the CRUD-family camelCase (`communityId`) — the rename is made explicit per
/// field here so the expectation is derived rather than copied from the codec.
///
/// **Under resolution (F-5) — do NOT move this side alone.** §3.4's table spells
/// the four `result` bodies in the **store's snake_case** (`{community_id,
/// members, summary, wiki_id, authorship}`), while the landed codec renders
/// camelCase; no clause licenses the re-keying. The supervisor is resolving the
/// divergence with a **spec note**, so exactly one side moves: these expectations
/// stay as they are until that note lands.
fn to_wire_object(value: &serde_json::Value, renames: &[(&str, &str)]) -> serde_json::Value {
    let mut obj = value
        .as_object()
        .expect("a record serializes to an object")
        .clone();
    for (from, to) in renames {
        if let Some(v) = obj.remove(*from) {
            obj.insert((*to).to_string(), v);
        }
    }
    serde_json::Value::Object(obj)
}

/// §3.4 row 1 — the `Community` wire body rendered through the **landed codec
/// type** (`CommunityWireBody`, `src/wire/graph.rs:330`): `{communityId, members,
/// summary, wikiId, authorship}` with the camelCase spelling of the two id fields.
fn community_wire_body(c: &gnosis::Community) -> serde_json::Value {
    override_result_value(&gnosis::wire::graph::CommunityWireBody::from(c))
}

/// §3.4 row 4 — the `Fact` wire body through the landed codec type
/// (`FactWireBody`, `src/wire/graph.rs:355`): `{factKey, value, documentId,
/// nodeId, updatedAt, citations, authorship}`.
fn fact_wire_body(f: &gnosis::Fact) -> serde_json::Value {
    override_result_value(&gnosis::wire::graph::FactWireBody::from(f))
}

/// §3.4 row 3 / §3.4 note 1 — the `ResolutionResult` wire body through the landed
/// codec type (`ResolutionResultWireBody`, `src/wire/graph.rs:386`): the frozen
/// tri-field **store** shape **plus** the one required `authorship` key, which
/// arrives from the checked operation's return — never from a route-layer read.
fn resolution_wire_body(r: &gnosis::ResolutionResult, recorded: &Authorship) -> serde_json::Value {
    override_result_value(&gnosis::wire::graph::ResolutionResultWireBody::from((
        r, recorded,
    )))
}

/// §3.4 note 1a — the response envelope's four keys, checked in one place:
/// `method`, `resultVersion == 2`, `result` present, `commitToken` a non-empty
/// decimal string. Returns the token's `u64`.
fn assert_token_envelope(envelope: &gnosis::Envelope, route: &str) -> u64 {
    let payload = &envelope.payload;
    assert!(
        payload.get("method").and_then(|m| m.as_str()).is_some(),
        "[{route}] §3.4 note 1a: the payload carries the family's own `method` token"
    );
    assert_eq!(
        payload.get("resultVersion").and_then(|v| v.as_u64()),
        Some(RESULT_VERSION_TOKENED),
        "[{route}] §3.4 note 1a(2): `resultVersion == 2` is the mutating discriminator"
    );
    assert!(
        payload.get("result").is_some_and(|r| !r.is_null()),
        "[{route}] §3.4 note 1a(3): `result` is exactly the §3.4 body"
    );
    let token = payload
        .get("commitToken")
        .and_then(|t| t.as_str())
        .unwrap_or_else(|| {
            panic!("[{route}] §3.4 note 1a(4): `commitToken` is present and required on all four")
        });
    assert!(
        !token.is_empty()
            && token.chars().all(|c| c.is_ascii_digit())
            && (token == "0" || !token.starts_with('0')),
        "[{route}] §3.4 note 1a(4): `commitToken` is the decimal string of the committed `seq`, \
         got {token:?}"
    );
    token
        .parse::<u64>()
        .unwrap_or_else(|e| panic!("[{route}] §3.4 note 1a(4): `commitToken` parses as u64: {e}"))
}

/// §5.3 item 2 — the four no-move observables around a refusal, returned as the
/// pre-call state so a caller can compare it after.
fn store_state(store: &LegacyStore) -> (u64, u64, u64) {
    (store.epoch(), store.journal_len(), store.committed_seq())
}

fn assert_nothing_landed(store: &LegacyStore, before: (u64, u64, u64), what: &str) {
    assert_eq!(
        store_state(store),
        before,
        "[{what}] §5.3 item 2: a refused call records no provenance, moves no revision, \
         appends no journal entry, advances `epoch()` not at all and moves no `updated_at`"
    );
}

/// The guard's refusal, asserted as the class + timing the contract pins (§5.3
/// item 1 fixes the class and the timing; the message is the Implementer's, so it
/// is asserted only where the spec spells it).
fn assert_guard_refusal(err: &StoreError, route: &str) {
    match err {
        StoreError::ValidationError(msg) => assert!(
            !msg.is_empty(),
            "[{route}] §5.3 item 1: the refusal rides `ValidationError(String)`"
        ),
        other => panic!(
            "[{route}] §5.3 item 1: the equality guard's refusal is `ValidationError`, got {other:?}"
        ),
    }
    let mapped = server_status(err).expect("[§11] ValidationError has a §11 row");
    assert_eq!(
        mapped,
        (400u16, "validation_error"),
        "[{route}] §5.3 item 1: 400 `validation_error` over the wire"
    );
}

// ===========================================================================
// §2.2 / §2.3 / §13.1 P-IM-38 — the table, the growth and the wrong-verb split.
// ===========================================================================

/// §2.3 — `route_bijection()` carries **22** rows (`17 + 4 + 1`) and the four §2.2
/// rows are **appended** after row 17, the unit's maintenance row after them.
#[test]
fn route_bijection_grows_to_21_rows_with_the_four_appended() {
    let table = route_bijection();
    assert_eq!(
        table.len(),
        IN_FORCE_ROWS,
        "§2.3: `22 = 17 + 4 + 1` — the table carries the four override rows and the \
         unit's maintenance row"
    );
    let paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();
    // §2.2 note 3's append rule: rows 17..20 are the four new ones, in §2.2's order
    // (`U5-INDEX-AVAILABILITY`'s maintenance row is appended after them).
    for (i, (verb_path, handler)) in A2_ROWS.iter().enumerate() {
        let at = LANDED_ROWS + i;
        assert_eq!(
            (paths[at], table[at].1),
            (*verb_path, *handler),
            "§2.2/§2.2 note 3: the four rows are APPENDED — row {at} is {verb_path}"
        );
    }
    // The four are the ONLY additions: no pre-growth row was removed.
    for row in &paths[..LANDED_ROWS] {
        assert!(
            !A2_ROWS.iter().any(|(vp, _)| vp == row),
            "§2.2 note 3: the override rows are appended, never interleaved — {row} moved"
        );
    }
}

/// §4.2 / §2.2 note 3 / **N-13** — the **pre-growth rows' own distinctness**, the
/// **U4 window** (rows 14–16, in the landed order), and the append rule.
///
/// **What this body does NOT assert, stated so the prose does not over-claim
/// (N-13).** It does **not** assert the 14 pre-growth rows' exact `(verb, path)`
/// values by index: this target carries no pre-growth table to compare them
/// against, so an index-wise equality claim would be an assertion with no operand.
/// The **positional** half of §2.2 note 3 — `paths[i] == pre_growth[i]` for the 14
/// rows — is asserted where the pre-growth table exists:
/// `tests/u4_cursor_paged_reads_conformance.rs:2445-2466`. What is asserted here
/// is (a) that rows 0–13 are **pairwise distinct** (so no row was duplicated into
/// the pre-growth window), (b) that rows 14–16 are exactly U4's three rows **in
/// order** (the second growth unit's window), and (c) that no override row sits
/// before row 17 — i.e. the append rule §2.2 note 3 carries, which is the claim
/// this body can make on its own evidence.
#[test]
fn route_bijection_pregrowth_rows_keep_their_positions() {
    let table = route_bijection();
    let paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();
    assert!(
        paths.len() >= IN_FORCE_ROWS,
        "§2.3: the table carries 22 rows before this guard is meaningful"
    );
    // Rows 0..14: pairwise distinct, so no pre-growth row was duplicated into the
    // window (the index-wise equality against the landed 14 is U4's own loop,
    // `tests/u4_cursor_paged_reads_conformance.rs:2445-2466` — see the docstring).
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (i, row) in paths[..PRE_GROWTH_ROWS].iter().enumerate() {
        assert!(
            seen.insert(row),
            "§2.2: row {i} ({row}) duplicates an earlier pre-growth row"
        );
    }
    // Rows 14..17: U4's three rows, in the landed order.
    assert_eq!(
        &paths[PRE_GROWTH_ROWS..LANDED_ROWS],
        &U4_ROWS[..],
        "§2.2 note 3: the 3 U4 rows keep their positions (14–16)"
    );
    // §13.1 P-IM-38: the four override rows are NOT in the pre-growth positions.
    for (verb_path, _) in A2_ROWS {
        assert!(
            !paths[..LANDED_ROWS].contains(&verb_path),
            "§2.2 note 3: {verb_path} must sit after row 17, not before it"
        );
    }
}

/// §13.1 `P-IM-38` — paths and handlers stay pairwise distinct across all 22 rows
/// (§2.2 note 2: one handler per route, so the handler bijection holds).
#[test]
fn route_bijection_paths_and_handlers_stay_bijective() {
    let table = route_bijection();
    let mut paths: Vec<&str> = Vec::new();
    let mut handlers: Vec<&str> = Vec::new();
    for (path, handler) in table {
        assert!(!path.is_empty(), "§5.2: a row's path is non-empty");
        assert!(!handler.is_empty(), "§5.2: a row's handler is non-empty");
        assert!(
            !paths.contains(path),
            "§5.2: path {path} is duplicated — the table is a bijection"
        );
        assert!(
            !handlers.contains(handler),
            "§2.2 note 2: handler {handler} is duplicated — the four rows may NOT share \
             one generic handler"
        );
        paths.push(path);
        handlers.push(handler);
    }
    assert_eq!(
        paths.len(),
        IN_FORCE_ROWS,
        "§2.3: the bijection holds over all 22 rows"
    );
}

/// §2.3 / §3.1 — the `ENGINE_ENDPOINTS` half of the arithmetic: still **11**, and
/// every CRUD path of the table is one of its paths (§4.4's verbatim-equality
/// guard's membership half, re-asserted here for A2's own file — §8.2 note 2(i)).
#[test]
fn engine_endpoints_stays_11_and_the_table_adds_no_crud_path() {
    assert_eq!(
        ENGINE_ENDPOINTS.len(),
        ENGINE_ENDPOINT_ROWS,
        "§2.3: `ENGINE_ENDPOINTS` stays 11 — A2 adds no `CrudMethod` variant"
    );
    let engine_paths: Vec<&str> = ENGINE_ENDPOINTS.iter().map(|(p, _)| *p).collect();
    let table = route_bijection();
    let crud_paths: Vec<&str> = table
        .iter()
        .map(|(p, _)| *p)
        .filter(|p| engine_paths.contains(p))
        .collect();
    assert_eq!(
        crud_paths.len(),
        ENGINE_ENDPOINT_ROWS,
        "§4.4: the table's CRUD-path subset is exactly the 11 `ENGINE_ENDPOINTS` paths"
    );
    // §2.2 note 1: the four new paths are NOT CRUD paths.
    for (verb_path, _) in A2_ROWS {
        let path = verb_path.split_once(' ').expect("verb + path").1;
        assert!(
            !engine_paths.contains(&path),
            "§2.2 note 1 / §3.1: {path} must not be an `ENGINE_ENDPOINTS` path"
        );
    }
}

/// **F-4 (§3.1 item 1) — the family's own endpoint table cannot drift from the
/// router.** `OVERRIDE_ENDPOINTS` (`src/wire/graph.rs:102-113`) is the four-row
/// `(path, method)` constant §3.1 item 1 pins beside the CRUD family's
/// `ENGINE_ENDPOINTS`. **No test referenced it**, so nothing connected the
/// constant a handler (or a future client) might consult to the four rows
/// `route_bijection()` actually dispatches.
///
/// This cell asserts **set equality both ways** between its four paths and the
/// table's four `/graph/*` rows — an added, removed or re-spelled path on either
/// side is a failure — and that each row's `OverrideMethod` is the one its
/// `(verb, path)` names (§2.2's table).
#[test]
fn override_endpoints_equal_the_route_bijections_graph_rows() {
    assert_eq!(
        OVERRIDE_ENDPOINTS.len(),
        A2_ROW_GROWTH,
        "§3.1 item 1: `OVERRIDE_ENDPOINTS` carries the four §2.2 rows"
    );
    let declared: BTreeSet<&str> = OVERRIDE_ENDPOINTS.iter().map(|(p, _)| *p).collect();
    assert_eq!(
        declared.len(),
        A2_ROW_GROWTH,
        "§3.1 item 1: the constant's four paths are pairwise distinct"
    );

    let routed: BTreeSet<&str> = route_bijection()
        .iter()
        .map(|(p, _)| *p)
        .filter(|p| {
            p.split_once(' ')
                .expect("verb + path")
                .1
                .starts_with("/graph/")
        })
        .collect();
    assert_eq!(
        routed.len(),
        A2_ROW_GROWTH,
        "§2.2: exactly four `/graph/*` rows are routed — got {routed:?}"
    );
    assert_eq!(
        declared, routed,
        "§3.1 item 1 / §2.2: the family's own `OVERRIDE_ENDPOINTS` must be SET-EQUAL to the \
         router's four `/graph/*` rows (no extra, no missing, no re-spelling on either side)"
    );

    for (path, method) in OVERRIDE_ENDPOINTS {
        assert!(
            A2_ROWS.iter().any(|(vp, _)| vp == path),
            "§2.2: {path} is one of the four pinned rows"
        );
        assert!(
            path.starts_with("POST "),
            "§13.1 `P-IM-38`(a): each override row is POST-only, got {path}"
        );
        // §2.2's table, exhaustively: the path each variant names.
        let expected = match method {
            OverrideMethod::DeclareCommunity => "POST /graph/communities",
            OverrideMethod::UpdateCommunitySummary => "POST /graph/communities/:id/summary",
            OverrideMethod::ResolveEntities => "POST /graph/entities/resolve",
            OverrideMethod::MergeFacts => "POST /graph/facts/merge",
        };
        assert_eq!(
            *path, expected,
            "§2.2/§3.1 item 1: the constant's `{:?}` row carries its own path — the method token \
             and the path cannot disagree",
            method
        );
        assert_eq!(
            A2_ROWS
                .iter()
                .find(|(vp, _)| vp == path)
                .map(|(_, handler)| *handler),
            Some(match method {
                OverrideMethod::DeclareCommunity => "declare_community_handler",
                OverrideMethod::UpdateCommunitySummary => "update_community_summary_handler",
                OverrideMethod::ResolveEntities => "resolve_entities_handler",
                OverrideMethod::MergeFacts => "merge_facts_handler",
            }),
            "§2.2 note 2: {path} maps to its own handler in the table"
        );
    }
}

/// §13.1 `P-IM-38` — the **three-way** wrong-verb split, pinned per row: the four
/// override rows answer `405` (POST-only, their own handlers), the 11
/// verb-agnostic CRUD paths answer `400`, the retrieval trio + U4 rows answer
/// `405`, and no row ever answers `404`.
#[test]
fn wrong_verb_expectation_is_the_three_way_split() {
    let table = route_bijection();
    let engine_paths: Vec<&str> = ENGINE_ENDPOINTS.iter().map(|(p, _)| *p).collect();
    let mut override_rows = 0usize;
    let mut crud_rows = 0usize;
    let mut other_rows = 0usize;
    for (verb_path, _) in table {
        // §13.1 `P-IM-38`: the wrong-verb expectation is **per row class**, and the
        // override rows are the POST-only class — so the POST-only check belongs
        // HERE, inside the membership branch. `WRONG_VERB_OVERRIDE` and
        // `WRONG_VERB_RETRIEVAL_OR_U4` are **both** `405` (the retrieval trio's
        // `GET /rag/stream` and the U4 rows' `GET /…` are not POST), so a
        // status-equality test alone would fire on those rows too.
        let is_override_row = A2_ROWS.iter().any(|(vp, _)| vp == verb_path);
        let expected = if is_override_row {
            override_rows += 1;
            assert!(
                verb_path.starts_with("POST "),
                "§8.1 row 2: each override row is registered `.post(<its own handler>)` — the \
                 four §2.2 rows are POST-only, got {verb_path}"
            );
            WRONG_VERB_OVERRIDE
        } else if engine_paths.contains(verb_path) {
            crud_rows += 1;
            WRONG_VERB_CRUD
        } else {
            other_rows += 1;
            WRONG_VERB_RETRIEVAL_OR_U4
        };
        assert_ne!(
            expected, UNPINNED_PATH_STATUS,
            "§13.1 P-IM-38: no pinned row answers 404 on a wrong verb — {verb_path}"
        );
    }
    assert_eq!(
        override_rows, A2_ROW_GROWTH,
        "§2.2: exactly four override rows"
    );
    assert_eq!(
        crud_rows, ENGINE_ENDPOINT_ROWS,
        "§13.1 P-IM-38(b): exactly the 11 CRUD paths answer 400 on a wrong verb"
    );
    assert_eq!(
        other_rows,
        IN_FORCE_ROWS - A2_ROW_GROWTH - ENGINE_ENDPOINT_ROWS,
        "§13.1 P-IM-38(c): the retrieval trio + the 3 U4 rows + the unit's one \
         POST-only maintenance row (22 − 4 − 11 = 7) answer 405"
    );
    assert_eq!(
        override_rows + crud_rows + other_rows,
        IN_FORCE_ROWS,
        "§2.3: the three-way split partitions all 22 rows"
    );
}

/// §7.1 / §7.2 / §7.3 / §13.1 `P-IM-43` — the route surface is CLOSED at the 22
/// pinned rows: the table's path set equals the pinned set exactly, and the
/// **named negatives** hold for every excluded family.
#[test]
fn route_surface_is_closed_at_the_21_pinned_rows() {
    let table = route_bijection();
    let paths: Vec<&str> = table.iter().map(|(p, _)| *p).collect();

    // The pinned 22: the landed 14 pre-growth + U4's 3 + the four §2.2 rows + the
    // unit's maintenance row.
    let mut pinned: Vec<&str> = vec![
        "POST /documents",
        "GET /documents/:id",
        "POST /documents/:id/update",
        "DELETE /documents/:id",
        "POST /documents/:id/publish",
        "POST /documents/:id/unpublish",
        "POST /documents/:id/archive",
        "GET /documents",
        "POST /wikis",
        "GET /wikis/:id",
        "GET /wikis",
        "POST /rag/query",
        "GET /rag/stream",
        "GET /engine/status",
    ];
    pinned.extend_from_slice(&U4_ROWS);
    pinned.extend(A2_ROWS.iter().map(|(vp, _)| *vp));
    // **`U5-INDEX-AVAILABILITY` §8.3 N9 (2026-09-27):** the unit's own row joins the
    // pinned roster, so the set-equality below stays exact (`21 ⇒ 22` paths) rather
    // than reddening on the landed extra.
    pinned.extend(MAINTENANCE_ROWS.iter().map(|(vp, _)| *vp));
    assert_eq!(
        pinned.len(),
        IN_FORCE_ROWS,
        "§2.3's arithmetic, element-wise"
    );
    let mut pinned_sorted: Vec<&str> = pinned.clone();
    pinned_sorted.sort_unstable();
    let mut actual_sorted: Vec<&str> = paths.clone();
    actual_sorted.sort_unstable();
    assert_eq!(
        actual_sorted, pinned_sorted,
        "§13.1 P-IM-43: the table's path set equals the pinned 22-path set exactly \
         (no extra, no missing)"
    );

    // §13.1 P-IM-43's named negatives, family by family.
    let excluded_reads = [
        "get_community",
        "list_communities",
        "get_community_context",
        "community_state",
        "re_derive_community",
        "entity_alias_canonical",
        "entity_canonical_authorship",
    ];
    let excluded_overrides = ["set_reference_state", "declare_segment", "add_triple"];
    let excluded_fact_writes = ["create_fact", "update_fact", "propose_candidate_fact"];
    for (verb_path, handler) in table {
        for name in excluded_reads
            .iter()
            .chain(excluded_overrides.iter())
            .chain(excluded_fact_writes.iter())
        {
            assert_ne!(
                handler, name,
                "§7.1/§7.2/§7.3: no row resolves to the excluded surface {name}"
            );
        }
        for token in ["snapshot", "since=", "revision="] {
            assert!(
                !verb_path.contains(token),
                "§13.1 P-IM-43: no row's path contains {token} — got {verb_path}"
            );
        }
        // §7.1: no `/communities`- or `/graph/`-prefixed READ route. The only
        // `/graph/*` rows are §2.2's four, and every one of them is a POST.
        let path = verb_path.split_once(' ').expect("verb + path").1;
        if path.starts_with("/graph/") {
            assert!(
                verb_path.starts_with("POST "),
                "§7.1: the route surface is closed — the only /graph/* rows are §2.2's four \
                 POSTs, got {verb_path}"
            );
            assert!(
                A2_ROWS.iter().any(|(vp, _)| vp == verb_path),
                "§7.1: {verb_path} is not one of the four pinned override rows"
            );
        }
        // The traversal/community READ spellings never appear as a route path.
        for seg in ["/communities", "/entities", "/facts"] {
            if path.contains(seg) {
                assert!(
                    A2_ROWS.iter().any(|(vp, _)| vp == verb_path),
                    "§7.1: a read-ish path {verb_path} is not one of §2.2's four rows"
                );
            }
        }
    }
    // §13.1 P-IM-43: an unpinned path is 404 (the lib-level half; the spawn half
    // is `R-L9` (vii) — see A2_SKIPPED_LIVE_HTTP).
    assert!(
        !paths.contains(&"POST /graph/nope"),
        "§7.1: the surface is closed — `POST /graph/nope` is not a row"
    );
}

// ===========================================================================
// §3.1–§3.3 — the request family, the required `authorship`, the token spellings.
// ===========================================================================

/// §3.3 — the wire token spellings, pinned verbatim: the two `rename_all =
/// "camelCase"` sites in the crate are `src/wire/status.rs` and
/// `src/wire/envelope.rs` only, so the persisted corpus's spellings ARE the wire's.
#[test]
fn authorship_token_spellings_are_the_pinned_ones() {
    let sources = [
        (AuthorshipSource::Human, "Human"),
        (AuthorshipSource::Agent, "Agent"),
        (AuthorshipSource::LlmHost, "LlmHost"),
        (AuthorshipSource::System, "System"),
    ];
    for (value, token) in sources {
        assert_eq!(
            serde_json::to_value(value).unwrap(),
            serde_json::json!(token),
            "§3.3: `source` spells {token} exactly (no rename_all)"
        );
        assert_eq!(
            serde_json::from_value::<AuthorshipSource>(serde_json::json!(token)).unwrap(),
            value,
            "§3.3: {token} round-trips"
        );
    }
    let authorities = [
        (Authority::System, "System"),
        (Authority::Agent, "Agent"),
        (Authority::LlmHost, "LlmHost"),
        (Authority::HumanJunior, "HumanJunior"),
        (Authority::HumanSenior, "HumanSenior"),
    ];
    for (value, token) in authorities {
        assert_eq!(
            serde_json::to_value(value).unwrap(),
            serde_json::json!(token),
            "§3.3: `authority` spells {token} exactly (no rename_all)"
        );
        assert_eq!(
            serde_json::from_value::<Authority>(serde_json::json!(token)).unwrap(),
            value,
            "§3.3: {token} round-trips"
        );
    }
    // §3.3: the pair is persisted verbatim, so the off-diagonal renderings are legal.
    let off_diagonal = au(AuthorshipSource::Human, Authority::Agent);
    assert_eq!(
        serde_json::to_value(off_diagonal).unwrap(),
        serde_json::json!({"source": "Human", "authority": "Agent"}),
        "§3.3: `{{source, authority}}` is persisted verbatim — the off-diagonal renderings \
         are legal values"
    );
}

/// §3.1 items 2/3 — the F2 envelope TEXT of an override request, in the landed
/// spelling the bin's handlers parse (`Envelope::from_json` then
/// `decode_override_request`, `src/bin/gnosis_server.rs:259-266`): the versioned
/// envelope with the family's camelCase `method` token and its `args` inside
/// `payload`.
fn override_envelope_json(method: OverrideMethod, args: serde_json::Value) -> String {
    serde_json::json!({
        "schemaVersion": gnosis::wire::envelope::CURRENT_SCHEMA_VERSION,
        "idFormat": gnosis::wire::envelope::ID_FORMAT_OPAQUE_STRING_V1,
        "payload": { "method": method.method_str(), "args": args },
    })
    .to_string()
}

/// §2.2's `(DocumentId, NodeId)` pairs, in their own serde shape (the landed
/// wire form the crate's args structs deserialize).
fn pair_json(doc: &str, node: &str) -> serde_json::Value {
    serde_json::to_value((DocumentId(doc.to_string()), NodeId(node.to_string())))
        .expect("an id pair serializes")
}

/// §2.2's table / §3.1 item 3 — each route's **well-formed** `args`, keyed exactly
/// as the table spells them (`nodeIds`/`entityIds`/`factKeys`/`wikiId`/`caller`/
/// `authorship`), with the two required arguments present (§3.2 item 1, §3.6).
fn well_formed_args(method: OverrideMethod) -> serde_json::Value {
    let authorship = serde_json::to_value(human_senior()).expect("an authorship serializes");
    match method {
        OverrideMethod::DeclareCommunity => serde_json::json!({
            "caller": "shell-1",
            "authorship": authorship,
            "nodeIds": [pair_json("doc-1", "n1")],
            "summary": "s",
            "wikiId": "w-1",
        }),
        OverrideMethod::UpdateCommunitySummary => serde_json::json!({
            "caller": "shell-1",
            "authorship": authorship,
            "communityId": "comm-1",
            "summary": "s",
        }),
        OverrideMethod::ResolveEntities => serde_json::json!({
            "caller": "shell-1",
            "authorship": authorship,
            "entityIds": [pair_json("doc-1", "n1"), pair_json("doc-1", "n2")],
            "canonicalId": pair_json("doc-1", "n1"),
            "wikiId": "w-1",
        }),
        OverrideMethod::MergeFacts => serde_json::json!({
            "caller": "shell-1",
            "authorship": authorship,
            "factKeys": ["k1", "k2"],
            "canonicalKey": "k1",
            "wikiId": "w-1",
        }),
    }
}

/// §3.2 item 2 / §3.6 — the **five** refusal forms, each applied to a route's own
/// well-formed `args`, so the failing term is the ONLY malformed one and a refusal
/// cannot be attributed to a second cause.
fn refusal_forms(args: &serde_json::Value) -> Vec<(&'static str, serde_json::Value)> {
    let mut forms: Vec<(&'static str, serde_json::Value)> = Vec::new();
    let without =
        |key: &str, what: &'static str, forms: &mut Vec<(&'static str, serde_json::Value)>| {
            let mut bad = args.clone();
            bad.as_object_mut().expect("args is an object").remove(key);
            forms.push((what, bad));
        };
    let with = |value: serde_json::Value,
                what: &'static str,
                forms: &mut Vec<(&'static str, serde_json::Value)>| {
        let mut bad = args.clone();
        bad.as_object_mut()
            .expect("args is an object")
            .insert("authorship".to_string(), value);
        forms.push((what, bad));
    };
    without("authorship", "`authorship` absent", &mut forms);
    with(
        serde_json::json!("Human"),
        "`authorship` not an object",
        &mut forms,
    );
    with(
        serde_json::json!({"source": "Robot", "authority": "Agent"}),
        "unknown `source` token",
        &mut forms,
    );
    with(
        serde_json::json!({"source": "Human", "authority": "HumanKing"}),
        "unknown `authority` token",
        &mut forms,
    );
    without("caller", "`caller` absent", &mut forms);
    forms
}

/// The `Authorship` a decoded request carries — the value the engine will be
/// handed (§3.2 item 5: the decoded argument, never an options field).
fn decoded_authorship(args: &OverrideRequestArgs) -> Authorship {
    match args {
        OverrideRequestArgs::DeclareCommunity { authorship, .. }
        | OverrideRequestArgs::UpdateCommunitySummary { authorship, .. }
        | OverrideRequestArgs::ResolveEntities { authorship, .. }
        | OverrideRequestArgs::MergeFacts { authorship, .. } => *authorship,
    }
}

/// §3.2 item 2 / §3.6 / §13.1 `P-IM-40` — the four decode-failure forms (plus an
/// absent `caller`) are **request-decode failures**, asserted **against the REAL
/// decoder** the bin calls: `Envelope::from_json` → `decode_override_request`
/// (`src/wire/graph.rs:249-320`).
///
/// **The instrument (F-3).** The superseded cell asserted serde behaviour on a
/// private mirror struct and hand-built its own `DecodeError`, so no test ever
/// drove `decode_override_request`/`decode_override_args` and the family's
/// mapping could have changed silently. This cell drives the landed decoder for
/// **4 routes × (accept + the five refusal forms)** and asserts, for each refusal:
///
/// * the error is `DecodeError::InvalidEnvelope` with a non-empty message;
/// * `request_decode_status` ⇒ **400** and `request_decode_code` ⇒
///   **`invalid_envelope`** — **never** `invalid_json`, which §3.2 item 2 reserves
///   for a body that is **not parseable JSON at all** (asserted separately below);
/// * the engine is never reached with a defaulted provenance — the accept half
///   asserts the decoded argument IS the presented value.
#[tokio::test]
async fn override_request_decode_refusals_are_invalid_envelope_at_400() {
    // The decode layer holds no store handle at all (§3.2 item 2: "the engine
    // never sees a defaulted provenance"), so the no-store-effect half is
    // asserted against a live store that no refusal may touch.
    let store = LegacyStore::new();
    let before = store_state(&store);

    for method in [
        OverrideMethod::DeclareCommunity,
        OverrideMethod::UpdateCommunitySummary,
        OverrideMethod::ResolveEntities,
        OverrideMethod::MergeFacts,
    ] {
        let route = method.method_str();
        let args = well_formed_args(method);

        // --- the ACCEPT half: the well-formed envelope decodes and the decoded
        // value is the presented one.
        let text = override_envelope_json(method, args.clone());
        let env = gnosis::Envelope::from_json(&text)
            .unwrap_or_else(|e| panic!("[{route}] §3.1 item 2: the F2 envelope parses, got {e:?}"));
        match decode_override_request(&env) {
            Ok((decoded_method, decoded_args)) => {
                assert_eq!(
                    decoded_method, method,
                    "[{route}] §3.1 item 1: the `method` token round-trips"
                );
                assert_eq!(
                    decoded_authorship(&decoded_args),
                    human_senior(),
                    "[{route}] §3.2 item 1/§3.2 item 5: the decoded argument IS the presented \
                     `authorship` — the engine is never handed a default"
                );
            }
            Err(e) => panic!("[{route}] §3.2 item 1: a well-formed request decodes, got {e:?}"),
        }

        // --- the five REFUSALS.
        for (label, bad_args) in refusal_forms(&args) {
            let env = gnosis::Envelope::from_json(&override_envelope_json(method, bad_args))
                .unwrap_or_else(|e| {
                    panic!(
                        "[{route}] the ENVELOPE must stay well-formed for {label} — the failure \
                         under test is the args decode, got {e:?}"
                    )
                });
            let err = match decode_override_request(&env) {
                Err(e) => e,
                Ok(ok) => panic!(
                    "[{route}] §3.2 item 2: {label} must be a REQUEST-DECODE failure — a silently \
                     defaulted provenance is exactly what this clause forbids, got {ok:?}"
                ),
            };
            match err {
                DecodeError::InvalidEnvelope(ref msg) => assert!(
                    !msg.is_empty(),
                    "[{route}] §3.2 item 2: {label} carries a non-empty `InvalidEnvelope` message"
                ),
                ref other => panic!(
                    "[{route}] §3.2 item 2: {label} ⇒ `DecodeError::InvalidEnvelope`, got {other:?}"
                ),
            }
            assert_eq!(
                gnosis::request_decode_status(&err),
                Some(400),
                "[{route}] §3.2 item 2 / §5.5: {label} ⇒ transport 400"
            );
            assert_eq!(
                gnosis::request_decode_code(&err),
                Some("invalid_envelope"),
                "[{route}] §3.2 item 2 (MUST-FIX 5): {label} ⇒ `invalid_envelope` — NEVER \
                 `invalid_json`, which is reserved for a body that is not parseable JSON"
            );
        }
    }

    // --- the ONE `invalid_json` case §3.2 item 2 reserves: a body that does not
    // parse as JSON at all.
    match gnosis::Envelope::from_json("{not json at all") {
        Err(DecodeError::InvalidJson(ref msg)) => assert!(
            !msg.is_empty(),
            "§3.2 item 2: a non-parseable body carries a non-empty `InvalidJson` message"
        ),
        other => panic!(
            "§3.2 item 2: a body that is not parseable JSON ⇒ `DecodeError::InvalidJson`, got \
             {other:?}"
        ),
    }
    let invalid_json = DecodeError::InvalidJson("body".to_string());
    assert_eq!(
        gnosis::request_decode_status(&invalid_json),
        Some(400),
        "§5.5: `invalid_json` is a transport 400"
    );
    assert_eq!(
        gnosis::request_decode_code(&invalid_json),
        Some("invalid_json"),
        "§5.5: the non-parseable body's code is `invalid_json` — the narrower case"
    );

    // --- the refusals' no-store-effect half.
    assert_nothing_landed(
        &store,
        before,
        "§3.2 item 2's no-store-effect half (the decode layer is reached before the engine, and \
         no refusal may touch the store)",
    );
}

/// §3.2 item 5 / §8.1 note 4 item 4 — the `*_checked` operations take the
/// **per-call positional `authorship` argument**, never a field of a frozen
/// options struct: the three frozen structs carry two fields and no `authorship`,
/// and the fourth surface has no options struct at all.
#[test]
fn checked_operations_take_authorship_positionally() {
    let w = WikiId("w1".to_string());
    let declare = serde_json::to_value(declare_opts(&w, "s")).unwrap();
    let resolve = serde_json::to_value(resolve_opts(&w, None)).unwrap();
    let merge = serde_json::to_value(merge_opts(&w, "k")).unwrap();
    for (name, value, fields) in [
        (
            "DeclareCommunityOptions",
            declare,
            vec!["summary", "wikiId"],
        ),
        (
            "ResolveEntitiesOptions",
            resolve,
            vec!["canonicalId", "wikiId"],
        ),
        ("MergeFactsOptions", merge, vec!["canonicalKey", "wikiId"]),
    ] {
        let obj = value.as_object().expect("an options struct is an object");
        assert!(
            !obj.contains_key("authorship"),
            "§3.2 item 4 / §3.2 item 5: {name} carries NO `authorship` field — the provenance \
             rides the positional argument"
        );
        assert_eq!(
            obj.len(),
            fields.len(),
            "§3.2 item 5: {name}'s frozen field list is exactly {fields:?} (measured: \
             `A1` froze the three structs with two fields each)"
        );
    }
}

// ===========================================================================
// §3.2 item 5 + §3.4 note 1a(i) — the four checked operations: names, params,
// return shapes, and the token's PRODUCER.
// ===========================================================================

/// §3.4 note 1a(i) — routes 1 and 2: `Result<(Community, u64), StoreError>`, the
/// record carrying the **presented** authorship verbatim and the `seq` the
/// operation's own commit published.
#[tokio::test]
async fn checked_declare_and_summary_return_record_and_own_seq() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-checked-12", &["n1", "n2"]).await;

    let before = store.committed_seq();
    let (community, seq) = store
        .declare_community_checked(&members, &declare_opts(&w, "s"), &human_senior())
        .await
        .expect("§5.2 route 1's row: a declaration cannot overwrite anything");
    // §3.2 item 5(i): route 1's pass-through is assertable AS a pass-through —
    // `would_record` IS the argument handed in, so the returned record's
    // authorship is the argument value with no branch that could produce another.
    assert_eq!(
        community.authorship,
        human_senior(),
        "§5.2 route 1: `declare_community_checked` records the presented value verbatim"
    );
    assert!(
        seq > before,
        "§3.4 note 1a(i): the returned `seq` is the one this call's commit published \
         (before {before}, after {seq})"
    );
    assert_eq!(
        seq,
        store.committed_seq(),
        "§3.4 note 1a(i): the operation's own commit is the head when nothing else is in flight"
    );

    let (updated, seq2) = store
        .update_community_summary_checked(&community.community_id, "s2", &human_senior())
        .await
        .expect("§5.2 route 2: an exact match is accepted");
    assert_eq!(
        updated.authorship,
        human_senior(),
        "§5.3 item 3: the record's authorship after an accepted call equals the presentation"
    );
    assert_eq!(
        updated.summary, "s2",
        "§3.4 route 2: the summary is written"
    );
    assert!(
        seq2 > seq,
        "§3.4 note 1a(i): route 2's `seq` is the 2nd tuple term and each commit publishes \
         its own head ({seq} ⇒ {seq2})"
    );

    // §3.4 note 1a — the WIRE half of those two returns: the landed codec renders
    // each record as the route's §3.4 body, and the handler's envelope carries it
    // under the token-carrying four-key payload whose `commitToken` IS the `seq`
    // this operation returned (never a handler-side `store.committed_seq()` read).
    for (method, body, record_json, renames, token) in [
        (
            OverrideMethod::DeclareCommunity,
            community_wire_body(&community),
            serde_json::to_value(&community).unwrap(),
            &[("community_id", "communityId"), ("wiki_id", "wikiId")][..],
            seq,
        ),
        (
            OverrideMethod::UpdateCommunitySummary,
            community_wire_body(&updated),
            serde_json::to_value(&updated).unwrap(),
            &[("community_id", "communityId"), ("wiki_id", "wikiId")][..],
            seq2,
        ),
    ] {
        let route = method.method_str();
        assert_eq!(
            body,
            to_wire_object(&record_json, renames),
            "[{route}] §3.4: the record's body is the store value with the pinned camelCase \
             renames applied — no field added, dropped or re-spelled"
        );
        let envelope = encode_override_response_with_token(method, body, token);
        assert_eq!(
            assert_token_envelope(&envelope, route),
            token,
            "[{route}] §3.4 note 1a(i): the envelope's `commitToken` is the decimal rendering of \
             the `u64` the checked operation RETURNED"
        );
    }
}

/// §3.4 note 1a(i) — route 3: `Result<(ResolutionResult, Authorship, u64),
/// StoreError>`. The `Authorship` is the **2nd** tuple term, so no route-layer
/// read of `entity_canonical_authorship` exists at all (§3.4 note 2's in-force
/// form), and the store type stays byte-frozen (tri-field).
#[tokio::test]
async fn checked_resolve_returns_result_authorship_and_own_seq() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-checked-3", &["a", "b", "c"]).await;
    let canonical = members[0].clone();

    let (result, recorded, seq) = store
        .resolve_entities_checked(
            &members,
            &resolve_opts(&w, Some(canonical.clone())),
            &human_senior(),
        )
        .await
        .expect("§5.2 route 3, `Some(c)`, no existing entry: `None ⇒ presented`");
    assert_eq!(
        recorded,
        human_senior(),
        "§3.4 note 1a(i): route 3's 2nd term is the `Authorship` THIS call recorded"
    );
    assert_eq!(
        result.canonical_id, canonical,
        "§5.2 route 3: `Some(c)` records the caller-named canonical"
    );
    assert!(
        seq > 0,
        "§3.4 note 1a(i): route 3's committed `seq` is the 3rd tuple term"
    );
    // §3.4 note 1: the store value type gains NO field — the fourth key is wire-only.
    let resolved_json = serde_json::to_value(&result).unwrap();
    assert_eq!(
        resolved_json.as_object().unwrap().len(),
        3,
        "§3.4 note 1: `ResolutionResult` stays the frozen tri-field store shape"
    );
    assert!(
        !resolved_json
            .as_object()
            .unwrap()
            .contains_key("authorship"),
        "§3.4 note 1: the store type gains no `authorship` field — the wire does"
    );
    // §3.4 note 1 / note 1a — the wire body is the frozen tri-field store shape
    // **plus** the one required `authorship` key, whose value is the checked
    // operation's 2nd tuple term (`recorded`), never a route-layer read.
    let resolve_body = resolution_wire_body(&result, &recorded);
    assert_eq!(
        resolve_body.as_object().unwrap().len(),
        4,
        "§3.4 note 1: the wire body carries the tri-field shape PLUS `authorship`"
    );
    assert_eq!(
        resolve_body.get("authorship"),
        Some(&serde_json::to_value(recorded).unwrap()),
        "§3.4 note 1a(i): the body's `authorship` is the operation's returned 2nd term"
    );
    assert_eq!(
        resolve_body.get("canonicalId"),
        Some(&serde_json::to_value(&canonical).unwrap()),
        "§3.4: `canonicalId` keeps the tuple spelling of the frozen store shape"
    );
    assert_eq!(
        resolve_body,
        {
            let mut expected = to_wire_object(&resolved_json, &[("canonical_id", "canonicalId")]);
            expected.as_object_mut().unwrap().insert(
                "authorship".to_string(),
                serde_json::to_value(recorded).unwrap(),
            );
            expected
        },
        "§3.4 note 1: the wire body is the store shape re-keyed, plus `authorship` — \
         nothing else moves"
    );
    let resolve_envelope =
        encode_override_response_with_token(OverrideMethod::ResolveEntities, resolve_body, seq);
    assert_eq!(
        assert_token_envelope(
            &resolve_envelope,
            OverrideMethod::ResolveEntities.method_str()
        ),
        seq,
        "§3.4 note 1a(i): route 3's `commitToken` is the 3rd tuple term"
    );

    // The engine-chosen branch returns the pinned constant as the 2nd term.
    let (_, engine_chosen, _) = store
        .resolve_entities_checked(&members, &resolve_opts(&w, None), &system_au())
        .await
        .expect("§5.5 item 1(b): `{System, System}` is exactly what the call must present");
    assert_eq!(
        engine_chosen,
        system_au(),
        "§3.4 note 1a(i) / A1 §4.1 item 2: the `None` branch's 2nd term is `{{System, System}}`"
    );
}

/// §3.4 note 1a(i) — route 4: `Result<(Fact, u64), StoreError>`, whose
/// `authorship` is the R-C `max` (whole `Authorship` of the highest-authority
/// member, ties by first appearance).
#[tokio::test]
async fn checked_merge_returns_fact_with_rc_max_and_own_seq() {
    let store = LegacyStore::new();
    let (w, doc, members) = fixture(&store, "a2-checked-4", &["f1", "f2"]).await;
    let k1 = "fact-one".to_string();
    let k2 = "fact-two".to_string();
    let keys = vec![k1.clone(), k2.clone()];

    // `merge_facts` needs `fact` nodes; the R-C `max` is over the named members.
    store
        .create_fact(
            &w,
            &doc,
            &k1,
            "shared-value",
            &[members[0].clone()],
            &agent_agent(),
        )
        .await
        .expect("create_fact with a required `authorship`");
    store
        .create_fact(
            &w,
            &doc,
            &k2,
            "shared-value",
            &[members[1].clone()],
            &human_senior(),
        )
        .await
        .expect("create_fact with a required `authorship`");

    let (fact, seq) = store
        .merge_facts_checked(
            &keys,
            &merge_opts(&w, &k1),
            // §5.2 route 4: the client must present the `max` of the named members.
            &human_senior(),
        )
        .await
        .expect("§5.2 route 4: `presented == max(members)` is accepted");
    assert_eq!(
        fact.authorship,
        human_senior(),
        "§5.2 route 4 / A1 §4.2 items 2–3: the merged record's authorship is the R-C `max`"
    );
    assert_eq!(
        fact.fact_key, k1,
        "§6.3: the canonical's `fact_key` is kept"
    );
    assert!(
        seq > 0,
        "§3.4 note 1a(i): route 4's committed `seq` is the 2nd tuple term"
    );

    // §3.4 note 1a — route 4's WIRE half: the landed codec renders the merged
    // `Fact` as §3.4 row 4's body, and the envelope's `commitToken` is the `seq`
    // this operation returned.
    let merge_body = fact_wire_body(&fact);
    assert_eq!(
        merge_body,
        to_wire_object(
            &serde_json::to_value(&fact).unwrap(),
            &[
                ("fact_key", "factKey"),
                ("document_id", "documentId"),
                ("node_id", "nodeId"),
                ("updated_at", "updatedAt"),
            ],
        ),
        "§3.4 row 4: the `Fact` body is the store value with its four pinned camelCase renames"
    );
    assert_eq!(
        merge_body.get("authorship"),
        Some(&serde_json::to_value(human_senior()).unwrap()),
        "§3.4 row 4 / §5.2 route 4: the body carries the R-C `max` as its `authorship`"
    );
    let merge_envelope =
        encode_override_response_with_token(OverrideMethod::MergeFacts, merge_body, seq);
    assert_eq!(
        assert_token_envelope(&merge_envelope, OverrideMethod::MergeFacts.method_str()),
        seq,
        "§3.4 note 1a(i): route 4's `commitToken` is the `seq` its own operation published"
    );

    // §5.2 route 4's refusal: a presentation that is not the computed `max`.
    let before = store_state(&store);
    let err = store
        .merge_facts_checked(&keys, &merge_opts(&w, &k1), &agent_agent())
        .await
        .expect_err("§5.2 route 4: `presented != max(members)` ⇒ refused");
    assert_guard_refusal(&err, "POST /graph/facts/merge");
    assert_nothing_landed(&store, before, "§5.2 route 4's refusal");
}

// ===========================================================================
// §5 — the equality guard, per route.
// ===========================================================================

/// §5.2 route 1 / §5.5 item 1(a) / §13.1 `P-IM-41`(i) — route 1 is vacuous by
/// **absence of a pre-image**: a declaration cannot refuse, and the returned
/// record carries the argument verbatim (pass-through asserted at both ends).
#[tokio::test]
async fn guard_route_1_is_vacuous_and_passes_through() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-guard-1", &["n1"]).await;

    // Every rank is accepted, because there is no prior record to compare against
    // (a rank gate would have nothing to compare and would refuse a junior one).
    for presented in [
        human_senior(),
        agent_agent(),
        au(AuthorshipSource::Human, Authority::HumanJunior),
        au(AuthorshipSource::LlmHost, Authority::LlmHost),
    ] {
        let (community, _) = store
            .declare_community_checked(&members, &declare_opts(&w, "s"), &presented)
            .await
            .unwrap_or_else(|e| {
                panic!("§5.5 item 1(a): route 1 never refuses — it has no pre-image ({e:?})")
            });
        assert_eq!(
            community.authorship, presented,
            "§3.2 item 5(i): route 1's pass-through — the returned record IS the argument value"
        );
        // §5.5 item 1(a): each declaration is a NEW record (the id is store-generated).
        assert!(
            !community.community_id.0.is_empty(),
            "§5.2 route 1: the community id is store-generated"
        );
    }
}

/// §5.2 route 2 / §5.1 / §13.1 `P-IM-41` — the hole this unit closes, exercised on
/// its own carrier route: a differing presentation is refused with **nothing
/// landing**, and the pre-call record is byte-identical afterwards.
#[tokio::test]
async fn guard_route_2_refuses_a_differing_presentation_with_nothing_landing() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-guard-2", &["n1", "n2"]).await;
    let (community, _) = store
        .declare_community_checked(&members, &declare_opts(&w, "first"), &human_senior())
        .await
        .expect("route 1's declaration");
    let pre = store
        .get_community(&community.community_id)
        .await
        .expect("get_community returns the declared community");

    // §5.1's exact example: a `{Agent, Agent}` presentation for a
    // `{Human, HumanSenior}` record ⇒ 400, and nothing lands.
    let before = store_state(&store);
    let err = store
        .update_community_summary_checked(&community.community_id, "second", &agent_agent())
        .await
        .expect_err("§5.1: presented `{Agent, Agent}` vs record `{Human, HumanSenior}` ⇒ 400");
    assert_guard_refusal(&err, "POST /graph/communities/:id/summary");
    assert_nothing_landed(&store, before, "§5.3 item 2's timing");
    let post = store
        .get_community(&community.community_id)
        .await
        .expect("get_community still returns it after the refusal");
    assert_eq!(
        serde_json::to_value(&post).unwrap(),
        serde_json::to_value(&pre).unwrap(),
        "§5.3 item 2: the pre-call record is byte-identical after the refused call"
    );

    // §5.2 route 2's `would_record` is the record's CURRENT authorship: the same
    // presentation is now accepted, and it is a legal write either way.
    let (updated, _) = store
        .update_community_summary_checked(&community.community_id, "second", &human_senior())
        .await
        .expect("§5.3 item 3: `presented == would_record` ⇒ the call proceeds");
    assert_eq!(
        updated.authorship,
        human_senior(),
        "§5.3 item 3's biconditional, route 2"
    );

    // §5.3 item 6: the `source` dimension is compared too — an equal-authority,
    // different-source presentation on an EXISTING record is refused.
    let before = store_state(&store);
    let same_rank_other_source = au(AuthorshipSource::Agent, Authority::HumanSenior);
    let err = store
        .update_community_summary_checked(&community.community_id, "third", &same_rank_other_source)
        .await
        .expect_err(
            "§5.3 item 6: a different `source` at the same authority is DIFFERENT provenance",
        );
    assert_guard_refusal(&err, "§5.3 item 6");
    assert_nothing_landed(&store, before, "§5.3 item 6's refusal");
}

/// §5.2 route 3 / §13.1 note 1a(ii) / §12 item 11 — route 3's WRITE-ONCE sequence:
/// call 1 accepts and records; call 2 with a differing presentation is refused with
/// the entry unmoved **and the alias mapping untouched**; call 3 with the recorded
/// value accepts.
#[tokio::test]
async fn guard_route_3_write_once_sequence_and_untouched_aliases() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-guard-3", &["a", "b", "c", "d"]).await;
    let canonical = members[0].clone();
    let aliases: Vec<(DocumentId, NodeId)> = members[1..].to_vec();

    let (first, recorded, _) = store
        .resolve_entities_checked(
            &members,
            &resolve_opts(&w, Some(canonical.clone())),
            &human_senior(),
        )
        .await
        .expect("call 1 accepts: no existing entry ⇒ `None ⇒ presented`");
    assert_eq!(
        recorded,
        human_senior(),
        "§5.2 route 3's acceptance-side term"
    );

    // The recorded accessor reflects call 1 (and is NOT the comparison's source).
    assert_eq!(
        store
            .entity_canonical_authorship(&canonical)
            .await
            .expect("the accessor is pure"),
        Some(human_senior()),
        "A1 §2.5: the accessor reads what call 1 recorded"
    );

    // Call 2: a differing presentation ⇒ refused, entry unmoved, aliases unmoved.
    let before = store_state(&store);
    let alias_before: Vec<Option<(DocumentId, NodeId)>> = {
        let mut v = Vec::new();
        for a in &aliases {
            v.push(
                store
                    .entity_alias_canonical(a)
                    .await
                    .expect("entity_alias_canonical"),
            );
        }
        v
    };
    let err = store
        .resolve_entities_checked(
            &members,
            &resolve_opts(&w, Some(canonical.clone())),
            &agent_agent(),
        )
        .await
        .expect_err("§5.2 route 3's refusal side: `Some(a) ⇒ a` — the key's entry governs");
    assert_guard_refusal(&err, "§5.2 route 3's `Some(a) ⇒ a` operand");
    assert_nothing_landed(&store, before, "§5.2 route 3's write-once refusal");
    assert_eq!(
        store
            .entity_canonical_authorship(&canonical)
            .await
            .expect("the accessor is pure"),
        Some(human_senior()),
        "§12 item 11: a refused call leaves the canonical's recorded authorship unmoved"
    );
    for (a, was) in aliases.iter().zip(alias_before.iter()) {
        assert_eq!(
            &store
                .entity_alias_canonical(a)
                .await
                .expect("entity_alias_canonical"),
            was,
            "§13.1 note 1a(ii): call 2's refusal left the canonical's alias mapping untouched"
        );
    }

    // Call 3: the RECORDED value ⇒ accepted.
    let (_, recorded3, _) = store
        .resolve_entities_checked(
            &members,
            &resolve_opts(&w, Some(canonical.clone())),
            &human_senior(),
        )
        .await
        .expect("call 3 accepts: its presentation equals the entry already recorded");
    assert_eq!(
        recorded3,
        human_senior(),
        "§13.1 note 1a(ii): call 3's recorded value is the write-once entry"
    );
    let _ = first;
}

// ===========================================================================
// §1's two RED REGRESSIONS (gate-4 F-1 / F-2) — the dated record. These cells
// were written FIRST, from the contract, as failing cells; both production fixes
// have since landed (F-1's side-effect-free refusal arm, F-2's published-seq
// return), so they now PASS. They were never weakened to match the landed code.
// ===========================================================================

/// **F-1 / §5.3 item 2 + §13.1 `P-IM-41` ("nothing lands") + §13.1 note 1a(ii) —
/// a REFUSED `resolve_entities_checked` must have NO state effect, and the
/// `entity_resolution` alias sidecar is part of "state".**
///
/// **What the contract says.** §5.3 item 2: the check runs *"before the
/// mutation's `commit_locked` call and before any carrier write, so a refused
/// call records no provenance, moves no revision, appends no journal entry,
/// advances `epoch()` not at all and moves no `updated_at`"*; §13.1 `P-IM-41`'s
/// invariant adds *"nothing lands"* and §13.1 note 1a(ii) names the alias
/// mapping: *"call 2's refusal left the canonical's alias mapping untouched"*.
/// The alias sidecar is a **provenance carrier on this route** (§5.2 note 2's
/// route-3 row: the capture, the comparison and the insert share one guard), so
/// a refused call whose alias pre-image was already applied has landed a
/// mutation the contract forbids.
///
/// **The defect this cell was written against, and measured (F-1 — the dated
/// record; now FIXED and GREEN).** The body then mutated the
/// `entity_resolution` sidecar (`map.remove` / `map.insert`, the block
/// `src/store/mod.rs:6403-6439`) **before** its guard's `return Err`
/// (`:6473-6477`), and the collected pre-image vector `touched` was consumed only
/// by the **post-commit** failure arm (`:6525-6537`) — the early return skipped
/// it, so the aliases the refused call installed stayed installed. The landed
/// cells pass only because their re-insert is **value-idempotent** (the same
/// member set maps to the same canonical twice); this cell moves a
/// **never-resolved** member through the refused call's member set, where the
/// mutation is observable. The fix has landed: the refusal arm re-acquires the
/// alias sidecar and applies that very pre-image (`roll_back_alias_touches`)
/// before its early return, so the refusal is side-effect-free and this cell is
/// green.
///
/// **Why the refused call's member set carries the canonical** (§3.7 row 3's
/// landed argument guard `canonicalId must be among entityIds`,
/// `src/store/mod.rs:6385-6390`): the guard's `Some(c)` operand is the **entry**
/// the canonical key carries, so a call that reaches the comparison must name a
/// canonical that is both a member and already resolved. `c` is therefore the
/// never-resolved member beside the established canonical `a`.
#[tokio::test]
async fn refused_resolve_leaves_every_alias_mapping_unmoved() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-r1a", &["a", "b", "c"]).await;
    let (a, b, c) = (members[0].clone(), members[1].clone(), members[2].clone());

    // (1) The baseline: `[a, b]` with `Some(a)`, presenting the value the call
    // records (`None ⇒ presented` — there is no entry yet). The member set is the
    // pair, so the baseline's own alias mapping exists to be asserted against.
    let (_, recorded, _) = store
        .resolve_entities_checked(
            &[a.clone(), b.clone()],
            &resolve_opts(&w, Some(a.clone())),
            &human_senior(),
        )
        .await
        .expect("§5.2 route 3, `Some(a)` with no existing entry: `None ⇒ presented`");
    assert_eq!(
        recorded,
        human_senior(),
        "§5.2 route 3: the baseline records the presented value"
    );
    // The baseline's own alias state, MEASURED before it is used as an
    // expectation: `a` is the canonical, so `A1` §2.5 item 2's REMOVE pin leaves
    // its own key absent; `b` is the alias and maps to `a`.
    assert_eq!(
        store
            .entity_alias_canonical(&a)
            .await
            .expect("entity_alias_canonical"),
        None,
        "A1 §2.5 item 2: a canonical's own key is removed, so `alias(a) == None`"
    );
    assert_eq!(
        store
            .entity_alias_canonical(&b)
            .await
            .expect("entity_alias_canonical"),
        Some(a.clone()),
        "the baseline's own alias mapping: `b ⇒ a`"
    );

    // (2) The REFUSED call: `a`'s entry governs (`Some(a) ⇒ a`), and the
    // presentation differs, so the equality guard refuses — and `c` has never
    // been resolved by any accepted call.
    let before = store_state(&store);
    let err = store
        .resolve_entities_checked(
            &[a.clone(), c.clone()],
            &resolve_opts(&w, Some(a.clone())),
            &agent_agent(),
        )
        .await
        .expect_err(
            "§5.2 route 3's `Some(a) ⇒ a`: the key's entry governs, so a differing presentation \
             is REFUSED",
        );
    assert_guard_refusal(&err, "§5.2 route 3's `Some(a) ⇒ a` operand");
    assert_nothing_landed(&store, before, "§5.3 item 2's four observables");

    // (3) THE REGRESSION: every member's alias mapping is the one the baseline
    // left — `None` for the never-resolved `c`, the prior value for the
    // established members.
    for (member, was, why) in [
        (
            a.clone(),
            None,
            "the canonical `a` after the baseline (REMOVE pin: its own key is absent)",
        ),
        (
            b.clone(),
            Some(a.clone()),
            "`b` was resolved to `a` by the accepted baseline",
        ),
        (
            c.clone(),
            None,
            "`c` has never been resolved by an accepted call — the refused call's member set \
             must leave no alias mapping behind",
        ),
    ] {
        let now = store
            .entity_alias_canonical(&member)
            .await
            .expect("entity_alias_canonical");
        assert_eq!(
            now, was,
            "§5.3 item 2 / §13.1 `P-IM-41` (\"nothing lands\") / §13.1 note 1a(ii): a REFUSED \
             `resolve_entities_checked` must leave EVERY alias mapping unmoved — {why}; member \
             {member:?} reads {now:?} after the refusal"
        );
    }
}

/// **F-1 / the reviewer's exact recipe — §5.3 item 2 + §13.1 note 1a(ii): a
/// refusal that would otherwise re-point a NEVER-RESOLVED member must leave that
/// member's alias entry absent.**
///
/// The sequence, verbatim from the finding: resolve `[b, c]` with `Some(b)` under
/// one `Authorship`; declare a community (a second commit — on a durable store
/// the next commit's `gather_snapshot` would carry the alias mutation into the
/// artifact); then call `resolve_entities_checked([a, b], Some(b), <a different
/// Authorship>)`, which `b`'s entry refuses, and assert `entity_alias_canonical(&a)
/// == Ok(None)`.
#[tokio::test]
async fn refused_resolve_does_not_repoint_a_never_resolved_member() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-r1b", &["a", "b", "c"]).await;
    let (a, b, c) = (members[0].clone(), members[1].clone(), members[2].clone());

    // (1) `[b, c]` with `Some(b)` — `b`'s entry is established.
    let (_, recorded, _) = store
        .resolve_entities_checked(
            &[b.clone(), c.clone()],
            &resolve_opts(&w, Some(b.clone())),
            &human_senior(),
        )
        .await
        .expect("§5.2 route 3, `Some(b)` with no existing entry: `None ⇒ presented`");
    assert_eq!(recorded, human_senior(), "§5.2 route 3's accept half");
    assert_eq!(
        store
            .entity_alias_canonical(&c)
            .await
            .expect("entity_alias_canonical"),
        Some(b.clone()),
        "the accepted call's own mapping: `c ⇒ b`"
    );
    assert_eq!(
        store
            .entity_alias_canonical(&a)
            .await
            .expect("entity_alias_canonical"),
        None,
        "`a` is untouched by the first call — the pre-refusal baseline this cell asserts against"
    );

    // (2) A second, later commit exists (the durable-carry hazard the finding
    // names): a declaration on the same store.
    store
        .declare_community_checked(
            std::slice::from_ref(&a),
            &declare_opts(&w, "a2-r1b-declare"),
            &human_senior(),
        )
        .await
        .expect("route 1's declaration");

    // (3) The refused call: `[a, b]` with `Some(b)` and a DIFFERENT
    // presentation — `b`'s entry governs, so the call is refused and `a` must
    // stay unresolved.
    let before = store_state(&store);
    let err = store
        .resolve_entities_checked(
            &[a.clone(), b.clone()],
            &resolve_opts(&w, Some(b.clone())),
            &agent_agent(),
        )
        .await
        .expect_err("§5.2 route 3's `Some(a) ⇒ a`: `b`'s entry governs and differs ⇒ refused");
    assert_guard_refusal(
        &err,
        "§5.2 route 3's `Some(a) ⇒ a` operand (the reviewer's recipe)",
    );
    assert_nothing_landed(&store, before, "§5.3 item 2's four observables");

    // (4) THE REGRESSION, in the finding's own words: `Ok(None)` for `a`.
    assert_eq!(
        store
            .entity_alias_canonical(&a)
            .await
            .expect("entity_alias_canonical"),
        None,
        "§13.1 note 1a(ii) / §5.3 item 2: the refused call must NOT leave `a` mapped to `b` — a \
         refused call has no state effect at all, and `a` was never resolved by an accepted call"
    );
    // The accepted call's mapping is unmoved too (`c ⇒ b`).
    assert_eq!(
        store
            .entity_alias_canonical(&c)
            .await
            .expect("entity_alias_canonical"),
        Some(b.clone()),
        "§13.1 note 1a(ii): the refusal left the established alias mapping untouched"
    );
    // And the recorded provenance of the canonical is still the accepted value.
    assert_eq!(
        store
            .entity_canonical_authorship(&b)
            .await
            .expect("the accessor is pure"),
        Some(human_senior()),
        "§12 item 11: a refused call leaves the canonical's recorded authorship unmoved"
    );
}

/// **F-2 / §3.4 note 1a(i) + §13.1 `P-IM-40`'s token clause — the returned
/// `commitToken` is the `seq` THIS call's commit published, never a prediction of
/// the head.**
///
/// **The contract, one sentence (§3.4 note 1a(i)):** *"the commit token MUST be
/// produced by the operation that committed — it is the `seq` THAT OPERATION's
/// own `commit_locked` published — and it MUST NOT be obtained afterwards by a
/// handler-side read of `store.committed_seq()`."* The reason the clause gives is
/// exactly the hazard this cell forces: `commit_locked` publishes the head
/// **inside the commit's own critical section** (`publish_commit_head`,
/// `src/store/mod.rs:2567-2571`), so a value derived **outside** that section can
/// be another commit's head.
///
/// **The defect this cell was written against, and measured (F-2 — the dated
/// record; now FIXED and GREEN).** All four bodies then derived
/// `let seq = self.committed_seq() + 1;` **after** releasing the carrier
/// guard and **outside** the journal lock (`src/store/mod.rs:6235`, `:6335`,
/// `:6507`, `:6697`) — a **prediction**, not the published head — so two
/// concurrent calls both predicted the same `seq` and the second returned the
/// first's token. The fix has landed: each body returns the `seq` its own commit
/// published (`commit_locked_seq`), never a handler-side head read, so this cell
/// is green. The rendezvous instrument below is kept unchanged, so the cell still
/// FORCES the concurrency the clause is about.
///
/// **The instrument: a hard rendezvous, no sleeps.** One store; **N = 4**
/// concurrent checked calls, one per route; and a `LegacyStore::commit_seam` hook on
/// the `"guard-held"` stage (`src/store/mod.rs:2540-2560`, the landed
/// `tests/dd1_gate4_host_findings.rs:1799` precedent) that **parks every caller
/// at its own commit's entry point** — i.e. after it has derived the `seq` it will
/// return and before the journal lock. Each worker runs on its **own**
/// `current_thread` runtime inside a real OS thread (the same precedent), so the
/// rendezvous cannot be starved by the async scheduler. The gate is bounded: if a
/// park never arrives the test reports the shortfall instead of hanging.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_checked_calls_return_the_seq_their_own_commit_published() {
    /// The rendezvous at the `"guard-held"` seam stage: the first `parties`
    /// arrivals release together; every later fire passes straight through.
    struct CommitGate {
        parties: usize,
        arrived: Mutex<usize>,
        released: Mutex<bool>,
        cv: Condvar,
        timed_out: AtomicBool,
    }

    impl CommitGate {
        fn new(parties: usize) -> Self {
            CommitGate {
                parties,
                arrived: Mutex::new(0),
                released: Mutex::new(false),
                cv: Condvar::new(),
                timed_out: AtomicBool::new(false),
            }
        }

        fn enter(&self) {
            {
                let mut arrived = self.arrived.lock().unwrap();
                *arrived += 1;
                if *arrived >= self.parties {
                    *self.released.lock().unwrap() = true;
                    self.cv.notify_all();
                    return;
                }
            }
            let mut released = self.released.lock().unwrap();
            while !*released {
                let (guard, timeout) = self
                    .cv
                    .wait_timeout(released, Duration::from_secs(20))
                    .unwrap();
                released = guard;
                if timeout.timed_out() {
                    // Bounded, so a broken seam fails the cell instead of
                    // hanging the suite. The shortfall is asserted below.
                    self.timed_out.store(true, Ordering::SeqCst);
                    break;
                }
            }
        }
    }

    const ROUTES: [&str; 4] = [
        "POST /graph/communities",
        "POST /graph/communities/:id/summary",
        "POST /graph/entities/resolve",
        "POST /graph/facts/merge",
    ];
    let parties = ROUTES.len();

    let store = Arc::new(LegacyStore::new());
    let (w, doc, members) = fixture(&store, "a2-r2", &["n0", "n1", "n2", "n3", "n4", "n5"]).await;
    let (m0, m1, m2, m3, m4, m5) = (
        members[0].clone(),
        members[1].clone(),
        members[2].clone(),
        members[3].clone(),
        members[4].clone(),
        members[5].clone(),
    );

    // --- the per-route setup, all of it BEFORE the seam is armed, so the only
    // commits inside the window are the four calls under test.
    // Route 2's target record: a community whose recorded authorship is the value
    // route 2 will present (an accepted call is an exact match).
    let (route2_community, _) = store
        .declare_community_checked(
            std::slice::from_ref(&m1),
            &declare_opts(&w, "r2-summary-target"),
            &human_senior(),
        )
        .await
        .expect("route 1's declaration, for route 2's target record");
    // Route 4's members: two fact nodes with the SAME value (no `ConflictError`)
    // and non-empty citations; the R-C `max` is `human_senior`.
    for (key, member, presented) in [
        ("r2-k1", m4.clone(), agent_agent()),
        ("r2-k2", m5.clone(), human_senior()),
    ] {
        store
            .create_fact(&w, &doc, key, "r2-shared-value", &[member], &presented)
            .await
            .expect("create_fact with its required `authorship`");
    }
    let merge_keys = vec!["r2-k1".to_string(), "r2-k2".to_string()];

    let gate = Arc::new(CommitGate::new(parties));
    {
        let gate = gate.clone();
        let hook: Arc<dyn Fn(&'static str) + Send + Sync> = Arc::new(move |stage: &'static str| {
            // Only the committed mutation's own critical-section entry parks:
            // `"head-published"` (the in-section head publication) must pass
            // through, or a released caller could not publish its own head.
            if stage == "guard-held" {
                gate.enter();
            }
        });
        store.commit_seam(Some(hook));
    }

    let before = store.committed_seq();
    let before_epoch = store.epoch();
    let before_journal = store.journal_len();

    let mut workers = Vec::new();
    for (i, route) in ROUTES.iter().enumerate() {
        let store = store.clone();
        let w = w.clone();
        let route = *route;
        let (m0, m2, m3) = (m0.clone(), m2.clone(), m3.clone());
        let route2_community = route2_community.community_id.clone();
        let merge_keys = merge_keys.clone();
        workers.push(std::thread::spawn(
            move || -> Result<(String, u64), String> {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| format!("[{route}] thread runtime: {e}"))?;
                let token = rt.block_on(async {
                    match i {
                        0 => store
                            .declare_community_checked(
                                std::slice::from_ref(&m0),
                                &declare_opts(&w, "r2-declare"),
                                &human_senior(),
                            )
                            .await
                            .map(|(_, seq)| seq),
                        1 => store
                            .update_community_summary_checked(
                                &route2_community,
                                "r2-summary",
                                &human_senior(),
                            )
                            .await
                            .map(|(_, seq)| seq),
                        2 => store
                            .resolve_entities_checked(
                                &[m2.clone(), m3.clone()],
                                &resolve_opts(&w, Some(m2.clone())),
                                &human_senior(),
                            )
                            .await
                            .map(|(_, _, seq)| seq),
                        _ => store
                            .merge_facts_checked(
                                &merge_keys,
                                &merge_opts(&w, "r2-k1"),
                                &human_senior(),
                            )
                            .await
                            .map(|(_, seq)| seq),
                    }
                });
                token
                    .map(|seq| (route.to_string(), seq))
                    .map_err(|e| format!("[{route}] the concurrent checked call failed: {e:?}"))
            },
        ));
    }

    let mut returned: Vec<(String, u64)> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for worker in workers {
        match worker.join() {
            Ok(Ok(pair)) => returned.push(pair),
            Ok(Err(e)) => failures.push(e),
            Err(_) => failures.push("a worker thread panicked".to_string()),
        }
    }
    assert!(
        !gate.timed_out.load(Ordering::SeqCst),
        "the `commit_seam` rendezvous did not gather all {parties} callers inside the window, so \
         the interleave this cell forces was not established (the gate is bounded so a broken seam \
         fails here rather than hanging): returned {returned:?}"
    );
    assert!(
        failures.is_empty(),
        "all {parties} concurrent checked calls must return `Ok` — the cell's subject is the token, \
         not a refusal: {failures:?}"
    );
    assert_eq!(
        returned.len(),
        parties,
        "every concurrent caller returns a token: {returned:?}"
    );

    let final_epoch = store.epoch();
    let final_journal = store.journal_len();

    // (1) Pairwise distinct — the predicate the defect falsifies: the calls are
    // concurrent, so a predicted head is shared by all of them.
    let mut tokens: Vec<u64> = returned.iter().map(|(_, seq)| *seq).collect();
    tokens.sort_unstable();
    let mut sorted_returned = returned.clone();
    sorted_returned.sort_by_key(|(_, seq)| *seq);
    let distinct: BTreeSet<u64> = tokens.iter().copied().collect();
    assert_eq!(
        distinct.len(),
        parties,
        "§3.4 note 1a(i): the {parties} concurrent calls' `commitToken`s must be PAIRWISE \
         DISTINCT — the token is the `seq` THIS call's own commit published, and no other call's \
         commit can publish it twice. Measured tokens: {sorted_returned:?}"
    );

    // (2) The window's commits are exactly the four calls: `epoch()` advances by
    // `N`, and the journal too (an in-memory store is never trimmed).
    assert_eq!(
        final_epoch,
        before + parties as u64,
        "§6.3/§13.1 `P-IM-42`: one committed mutation per call — `epoch()` must advance by exactly \
         {parties} across the window ({before_epoch} ⇒ {final_epoch})"
    );
    assert_eq!(
        final_journal,
        before_journal + parties as u64,
        "§6.3: one journal entry per call on an in-memory store ({before_journal} ⇒ \
         {final_journal})"
    );

    // (3) EVERY returned token is a head this window published: `before + 1` …
    // `final_epoch`. Together with (1), the multiset of returned tokens IS the set
    // of published heads.
    let published: BTreeSet<u64> = (before + 1..=final_epoch).collect();
    for (route, seq) in &returned {
        assert!(
            *seq > before && *seq <= final_epoch,
            "[{route}] §3.4 note 1a(i): every returned token names a head this window published \
             ({before} ⇒ {final_epoch}), got {seq}"
        );
    }
    assert_eq!(
        distinct, published,
        "§3.4 note 1a(i): the set of returned tokens must EQUAL the set of heads this window \
         published ({before} + 1 ⇒ {final_epoch}) — each call returns its own commit's `seq`, so \
         the tokens are a permutation of the published heads. Returned: {sorted_returned:?}"
    );
}

/// §5.2 route 3's engine-chosen branch / §5.5 item 1(b) / §9.2 (iv) — the `None`
/// branch is **NOT vacuous**: it is a pinned constant, and any presentation other
/// than exactly `{System, System}` is refused.
#[tokio::test]
async fn guard_route_3_engine_chosen_branch_requires_system_exactly() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-guard-3n", &["a", "b"]).await;

    for differing in [
        human_senior(),
        agent_agent(),
        au(AuthorshipSource::Human, Authority::System),
    ] {
        let before = store_state(&store);
        let err = store
            .resolve_entities_checked(&members, &resolve_opts(&w, None), &differing)
            .await
            .expect_err("§5.2 route 3's second row: only `{System, System}` proceeds");
        assert_guard_refusal(&err, "§5.2 route 3, engine-chosen branch");
        assert_nothing_landed(&store, before, "§5.5 item 1(b)'s refusal");
    }

    let (_, recorded, _) = store
        .resolve_entities_checked(&members, &resolve_opts(&w, None), &system_au())
        .await
        .expect("§5.5 item 1(b): a `None`-branch call presenting `{System, System}` is accepted");
    assert_eq!(
        recorded,
        system_au(),
        "§3.4: the returned `authorship` key is exactly `{{System, System}}` — never the \
         presented rank, never silently accepted"
    );
    let canonical = {
        let r = store
            .resolve_entities(&members, &resolve_opts(&w, None), &system_au())
            .await
            .expect("(plain surface, for the canonical id)");
        r.canonical_id
    };
    assert_eq!(
        store
            .entity_canonical_authorship(&canonical)
            .await
            .expect("the accessor is pure"),
        Some(system_au()),
        "§5.2 route 3 `None` branch: the map holds `{{System, System}}`"
    );
}

/// §5.3 item 5 / §5.4 / §13.1 `P-IM-41` — the guard consults **no ordering**: a
/// HIGHER-authority differing presentation is refused, and an exact match is
/// accepted whatever its rank (including a "downgrade"-free equal case). The lock
/// stays RESERVED.
#[tokio::test]
async fn guard_consults_no_ordering() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-guard-order", &["n1"]).await;
    let (community, _) = store
        .declare_community_checked(&members, &declare_opts(&w, "s"), &agent_agent())
        .await
        .expect("route 1's declaration records `{Agent, Agent}`");

    // A HIGHER-authority presentation that DIFFERS is refused (a rank gate would
    // have accepted it) — the predicate is equality, not `>=`.
    let before = store_state(&store);
    let err = store
        .update_community_summary_checked(&community.community_id, "s2", &human_senior())
        .await
        .expect_err("§5.3 item 5: a higher-authority write that DIFFERS is refused");
    assert_guard_refusal(&err, "§5.3 item 5's higher-rank probe");
    assert_nothing_landed(&store, before, "§5.3 item 5's higher-rank refusal");

    // An exact match is accepted at that same (lower) rank: no rank is privileged.
    let (updated, _) = store
        .update_community_summary_checked(&community.community_id, "s2", &agent_agent())
        .await
        .expect("§5.3 item 5: an exact match is accepted WHATEVER its rank");
    assert_eq!(
        updated.authorship,
        agent_agent(),
        "§5.3 item 5: the guard refuses a DIFFERENT presentation, never a LOWER one"
    );
}

/// §5.2 note 3 / §13.1 `P-IM-41`(e) — the guard's ORDER: it runs **last among the
/// refusals and first among the writes**. A merge carrying two causes at once
/// answers the landed refusal, not the guard's 400.
#[tokio::test]
async fn guard_order_refusals_precede_the_guard() {
    let store = LegacyStore::new();
    let (w, doc, members) = fixture(&store, "a2-guard-order2", &["f1", "f2"]).await;
    let k1 = "conflict-one".to_string();
    let k2 = "conflict-two".to_string();

    // Two facts with CONFLICTING values and no resolution.
    store
        .create_fact(
            &w,
            &doc,
            &k1,
            "value-a",
            &[members[0].clone()],
            &agent_agent(),
        )
        .await
        .expect("create_fact");
    store
        .create_fact(
            &w,
            &doc,
            &k2,
            "value-b",
            &[members[1].clone()],
            &human_senior(),
        )
        .await
        .expect("create_fact");

    let keys = vec![k1.clone(), k2.clone()];
    let before = store_state(&store);
    let err = store
        .merge_facts_checked(
            &keys,
            &merge_opts(&w, &k1),
            // A presentation that ALSO does not match the (unresolvable) max.
            &agent_agent(),
        )
        .await
        .expect_err("§5.2 note 3: conflicting values with no resolution ⇒ `ConflictError`");
    assert!(
        matches!(err, StoreError::ConflictError),
        "§5.2 note 3: the merge's conflict check is the older, landed refusal and stays \
         first — expected `ConflictError`, got {err:?}"
    );
    assert_eq!(
        server_status(&err),
        Some((409, "conflict")),
        "§5.2 note 3 / §6.3: 409 `conflict`, NOT the guard's 400"
    );
    assert_nothing_landed(&store, before, "§5.2 note 3's conflict refusal");

    // An empty `factKeys` with any presentation answers the argument guard's 400.
    let empty: Vec<String> = Vec::new();
    let err = store
        .merge_facts_checked(&empty, &merge_opts(&w, &k1), &agent_agent())
        .await
        .expect_err("§5.2 note 3: `factKeys must be non-empty`");
    assert_guard_refusal(
        &err,
        "§3.7 row 4's argument guard (same class, earlier cause)",
    );

    // An unknown key answers `DocumentNotFound` (404), never the guard's 400.
    let unknown = vec!["nope-not-a-fact".to_string()];
    let err = store
        .merge_facts_checked(&unknown, &merge_opts(&w, "nope-not-a-fact"), &agent_agent())
        .await
        .expect_err("§3.7 row 4: unknown keys ⇒ `DocumentNotFound`");
    assert!(
        matches!(err, StoreError::DocumentNotFound),
        "§5.2 note 3: an unknown key answers `DocumentNotFound` 404 — got {err:?}"
    );

    // An unknown wiki answers the landed `no facts exist in this wiki` 400.
    let other_wiki = WikiId("a2-guard-order2-other".to_string());
    let err = store
        .merge_facts_checked(&keys, &merge_opts(&other_wiki, &k1), &agent_agent())
        .await
        .expect_err("§3.7 row 4: an unknown wiki ⇒ 400 `validation_error`");
    assert_guard_refusal(&err, "§3.7 row 4's unknown-wiki arm");

    // The refusal left the store untouched throughout.
    assert_nothing_landed(&store, before, "§5.2 note 3's whole probe set");
}

// ===========================================================================
// §6.3 — the merge retry: convergence + non-suppression observables.
// ===========================================================================

/// §6.2/§6.3 / §13.1 `P-IM-42` — a repeated identical merge **converges** and is
/// **not suppressed**: element-wise equality on the record, `epoch()` advances,
/// `journal_len()` grows by exactly **one** per call, the commit tokens differ,
/// and `updated_at` is **NOT** a discriminator.
#[tokio::test]
async fn merge_retry_converges_and_is_not_suppressed() {
    let store = LegacyStore::new();
    let (w, doc, members) = fixture(&store, "a2-retry", &["f1", "f2", "f3"]).await;
    let k1 = "retry-one".to_string();
    let k2 = "retry-two".to_string();
    let keys = vec![k1.clone(), k2.clone()];

    store
        .create_fact(
            &w,
            &doc,
            &k1,
            "same-value",
            &[members[0].clone()],
            &agent_agent(),
        )
        .await
        .expect("create_fact");
    store
        .create_fact(
            &w,
            &doc,
            &k2,
            "same-value",
            &[members[1].clone()],
            &human_senior(),
        )
        .await
        .expect("create_fact");

    let epoch_before_1 = store.epoch();
    let journal_before_1 = store.journal_len();
    let (first, seq1) = store
        .merge_facts_checked(&keys, &merge_opts(&w, &k1), &human_senior())
        .await
        .expect("call 1 returns Ok");
    let epoch_after_1 = store.epoch();
    let journal_after_1 = store.journal_len();
    assert_eq!(
        journal_after_1 - journal_before_1,
        1,
        "§6.3: `journal_len()` increases by exactly ONE per call on an in-memory store"
    );
    assert!(
        epoch_after_1 > epoch_before_1,
        "§6.3: `epoch()` advances — one committed mutation per call"
    );

    // Call 2: the SAME request (same `factKeys`, `canonicalKey`, `wikiId`,
    // `authorship`), issued after call 1 returned `Ok`.
    let (second, seq2) = store
        .merge_facts_checked(&keys, &merge_opts(&w, &k1), &human_senior())
        .await
        .expect("§6.3 branch 1: a repeat merge is NOT an error and NOT a `ConflictError`");
    let epoch_after_2 = store.epoch();
    let journal_after_2 = store.journal_len();
    assert_eq!(
        journal_after_2 - journal_after_1,
        1,
        "§6.3: one further journal entry per call (the retry landed again)"
    );
    assert!(
        epoch_after_2 > epoch_after_1,
        "§6.3: `epoch` after call 2 is strictly greater than after call 1"
    );

    // Element-wise convergence.
    assert_eq!(second.value, first.value, "§6.3: `value` is equal");
    assert_eq!(
        second.citations, first.citations,
        "§6.3: `citations` is equal as a set AND in order (deduped by first appearance)"
    );
    assert_eq!(
        second.authorship, first.authorship,
        "§6.3: `authorship` is equal"
    );
    assert_eq!(second.fact_key, first.fact_key, "§6.3: `fact_key` is equal");
    assert_eq!(
        second.document_id, first.document_id,
        "§6.3: `document_id` is equal"
    );
    assert_eq!(second.node_id, first.node_id, "§6.3: `node_id` is equal");
    assert_eq!(
        second.authorship,
        human_senior(),
        "§6.3: the R-C `max` is over the same members"
    );

    // The retry is a DISTINCT committed mutation, and the token is how the caller
    // tells: the two calls' returned `seq` values differ by construction.
    assert_ne!(
        seq1, seq2,
        "§6.3 / §13.1 P-IM-42: the two calls' commit tokens differ"
    );
    // §6.3: `updated_at` is NOT the discriminator (equal only if the clock's
    // resolution hides the interval) — so this target asserts nothing about it.
    let _ = (&first.updated_at, &second.updated_at);
}

// ===========================================================================
// §5.2 note 2b / §8.1 note 4 item 5 — the atomicity source-text probe.
// ===========================================================================

const STORE_SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/store/mod.rs"));
const BIN_SRC: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/bin/gnosis_server.rs"
));

/// The needle literals are **built at runtime** (the N7 rule, §5.2 note 2b), so a
/// probe that scans for its own needles cannot match its own source text.
fn needle(parts: &[&str]) -> String {
    parts.concat()
}

/// The 1-based line number of an offset **relative to the start of a body** in
/// `src`, so a measured body offset can be reported as the `file:line` anchor a
/// reviewer opens. The offsets are evidence for the reader, never the
/// mechanism (§13.1 note 1a(iii): *"not the assertion's mechanism"*).
fn src_line(src: &str, at: usize) -> usize {
    1 + src[..at.min(src.len())].matches('\n').count()
}

/// §5.2 note 2b — the byte span `(start, end_inclusive)` of an `async fn <name>`
/// item in `src`, found by a **brace balance** from its opening brace (never by
/// a `"\n}"` search, which would run into the next item).
fn fn_body_span(src: &str, name: &str) -> Option<(usize, usize)> {
    let header = needle(&["async fn ", name]);
    let at = src.find(&header)?;
    let bytes = src.as_bytes();
    let mut i = at;
    let mut depth = 0i32;
    let mut seen_open = false;
    while i < bytes.len() {
        if bytes[i] == b'\'' && i + 2 < bytes.len() && bytes[i + 2] == b'\'' {
            i += 3;
            continue;
        }
        if bytes[i] == b'{' {
            depth += 1;
            seen_open = true;
        } else if bytes[i] == b'}' {
            depth -= 1;
            if seen_open && depth == 0 {
                return Some((at, i));
            }
        }
        i += 1;
    }
    None
}

/// §5.2 note 2b — the body of an `async fn <name>` item in `src`, found by a
/// **brace balance** from its opening brace (never by a `"\n}"` search, which
/// would run into the next item).
fn fn_body(src: &str, name: &str) -> Option<String> {
    let (at, end) = fn_body_span(src, name)?;
    Some(src[at..=end].to_string())
}

/// §5.2 note 2b(3) / §13.1 note 1a(iii) — resolve a `let` **statement's own span**,
/// returning `(offset of its statement terminator, whether that terminator is a
/// block)`.
///
/// Starting at the `let` token at `let_at`, scan forward tracking **parenthesis and
/// bracket nesting** so a `(`/`[`-nested closure body cannot be mistaken for the
/// statement's own block, and stop at the FIRST delimiter at that nesting level:
///
/// * `{` — the statement is a block form (`let g = { … };` / `let g = match … { … };`),
///   and this offset is the opening brace whose scope `matching_brace` must close;
/// * `;` — the statement is block-less (`let g = self.map.write().unwrap();`), so its
///   span ends at that semicolon and it holds **no** scope at all.
///
/// This is the instrument the round-5 needle form names (*"the write-guard
/// binding's brace-matched scope does not contain the `commit_locked` needle"*): the
/// earlier "first `{` after the last `let `" shape instead landed on a **later**
/// statement's block, which is a false positive, not a wider scope.
fn let_statement_span(body: &str, let_at: usize) -> Option<(usize, bool)> {
    let bytes = body.as_bytes();
    let eq = body[let_at..].find('=').map(|o| let_at + o)?;
    let mut i = eq + 1;
    let mut depth = 0i32;
    while i < bytes.len() {
        match bytes[i] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'{' if depth == 0 => return Some((i, true)),
            b'}' if depth == 0 => return None, // malformed: left the enclosing block
            b';' if depth == 0 => return Some((i, false)),
            _ => {}
        }
        i += 1;
    }
    None
}

/// The offset (within `body`) of the closing brace that matches the brace opened
/// at the first `{` at or after `from`.
fn matching_brace(body: &str, from: usize) -> Option<usize> {
    let bytes = body.as_bytes();
    let mut depth = 0i32;
    let mut i = from;
    while i < bytes.len() {
        if bytes[i] == b'\'' && i + 2 < bytes.len() && bytes[i + 2] == b'\'' {
            i += 3;
            continue;
        }
        if bytes[i] == b'{' {
            depth += 1;
        } else if bytes[i] == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// The offset (within `body`) of the **innermost unmatched `{` before `at`** —
/// i.e. the brace that opens the block `at` sits in. This is the block a
/// block-less `let <binding> = self.<map>.write().unwrap();` belongs to, and so
/// the block whose closing brace is the end of that binding's (and its
/// **guard's**) scope, unless an explicit release comes earlier.
///
/// Scanned **backwards**, so the `'x'` char-literal form is skipped from its
/// closing quote (`'` at `p` with the char at `p - 1` and the opening quote at
/// `p - 2`) the same way the forward scans skip it from its opening quote.
fn enclosing_block_open(body: &str, at: usize) -> Option<usize> {
    let bytes = body.as_bytes();
    let mut depth = 0i32;
    let mut i = at.min(bytes.len());
    while i > 0 {
        i -= 1;
        if bytes[i] == b'\''
            && i >= 2
            && bytes[i - 2] == b'\''
            && matches!(bytes[i - 1], b'{' | b'}' | b'"')
        {
            i -= 2;
            continue;
        }
        if bytes[i] == b'}' {
            depth += 1;
        } else if bytes[i] == b'{' {
            if depth == 0 {
                return Some(i);
            }
            depth -= 1;
        }
    }
    None
}

/// The offset (within `body`) of the **end of the statement** that begins at (or
/// contains) `from`, and how it was terminated.
///
/// `from` is the statement's **start** where the caller knows it (the `let` token
/// when the acquisition is that binding's initializer, so a `let g = { … };`
/// block *expression* is stepped over as part of its own statement) and the
/// acquisition itself otherwise.
///
/// Scanned forward with **brace and parenthesis awareness**: a `;` counts only at
/// the statement's own brace depth and at parenthesis depth **0** (so a `;` inside
/// a nested `match`/`if`/closure arm is skipped), and a `}` at that same depth is
/// the statement's enclosing block close — the terminator of an expression-
/// position statement.
///
/// This is what makes a **temporary** guard's lifetime mechanical: a guard that
/// is only a *receiver* (`let prev = self.map.write().unwrap().insert(k, v);`)
/// is dropped at this offset, never later (§5.2 note 2b(3)'s block-less limb).
fn statement_terminator(body: &str, from: usize) -> Option<(usize, &'static str)> {
    let bytes = body.as_bytes();
    let mut i = from;
    let mut paren = 0i32;
    let mut brace = 0i32;
    while i < bytes.len() {
        if bytes[i] == b'\'' && i + 2 < bytes.len() && bytes[i + 2] == b'\'' {
            i += 3;
            continue;
        }
        match bytes[i] {
            b'(' | b'[' => paren += 1,
            b')' | b']' => paren -= 1,
            b'{' => brace += 1,
            b'}' => {
                brace -= 1;
                if brace < 0 && paren == 0 {
                    return Some((i, "the enclosing block's `}`"));
                }
            }
            b';' if paren == 0 && brace == 0 => return Some((i, "the acquire statement's `;`")),
            _ => {}
        }
        i += 1;
    }
    None
}

/// The names of the calls **chained after the acquisition** inside its own
/// statement, in order — `().unwrap().insert(…)` yields `["unwrap", "insert"]`,
/// `().unwrap()` yields `["unwrap"]`.
///
/// This is the discriminator between the needle's two guard shapes:
///
/// * every chained name is guard-*preserving* (`unwrap` / `expect`) → the guard
///   VALUE is the binding's value (`let mut facts = self.fact_store.write()
///   .unwrap();`), so the guard lives in the **binding**;
/// * any other name is chained → the guard is the **receiver** of a further map
///   call and is a **temporary**, dropped at the statement's terminator.
fn chained_call_names(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'.'
            && i + 1 < bytes.len()
            && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_')
        {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let mut k = j;
            while k < bytes.len() && bytes[k] == b' ' {
                k += 1;
            }
            if k < bytes.len() && bytes[k] == b'(' {
                out.push(&text[start..j]);
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// Whether the occurrence at `at` is **code** rather than text inside a `//`
/// comment, so a body whose COMMENT spells a release form cannot be read as one.
/// (`src/store/mod.rs` uses line comments throughout; a block-comment spelling
/// of a release is not recognised, which is the conservative direction — it
/// leaves the guard reading as held.)
fn is_code_at(body: &str, at: usize) -> bool {
    let line_start = body[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
    !body[line_start..at].contains(needle(&["/", "/"]).as_str())
}

/// The **live scope** of one carrier write guard, as limb (3) measures it.
struct GuardScope {
    /// The binding's identifier (`facts`, `communities`, `authorship_map`), or
    /// `None` when the acquisition is not a `let` initializer at all.
    binding: Option<String>,
    /// The offset of the `.write()` acquisition inside the body.
    acquisition_at: usize,
    /// `true` when the guard value IS the binding's value; `false` when the
    /// acquisition is a receiver and the guard is a temporary.
    bound: bool,
    /// The offset of the acquire statement's terminator.
    statement_end: usize,
    /// The last offset at which the guard is still ALIVE.
    live_until: usize,
    /// How `live_until` was derived, for the assertion message.
    basis: String,
    /// The binding's enclosing block `(open, close)`, when it has one — the
    /// scope the spec's needle form names.
    block: Option<(usize, usize)>,
}

/// §5.2 note 2b(3) / §13.1 note 1a(iii) / §8.1 note 4 item 5 — resolve the
/// write guard's **live scope** from the body text, so limb (3) measures a
/// lifetime rather than a statement's span.
///
/// **The resolution rule, stated once (this is the instrument, not an anchor):**
///
/// 1. **Ownership.** The acquisition belongs to the **last** `let ` before it,
///    provided nothing but the binding's name, `=`, and the receiver expression
///    sits between them. A `;` in between means a *different* statement owns the
///    acquisition; braces in between are allowed but must stay balanced (so
///    `let g = { self.map.write().unwrap() };` is recognised as that binding's
///    initializer, while a stale `let` from an earlier statement is not).
/// 2. **Shape.** The guard VALUE is the binding's value when every call chained
///    after `.write()` inside the statement is guard-preserving (`unwrap` /
///    `expect`); otherwise the guard is a **temporary** receiver.
/// 3. **Lifetime.**
///    * *temporary* → the guard is dropped at the **statement's terminator**
///      (`;`, or the enclosing `}` for an expression statement);
///    * *binding* → the guard lives to the **end of the block the binding
///      belongs to** (`enclosing_block_open` + `matching_brace`), or to an
///      **earlier UNCONDITIONAL release** `drop(<binding>)` at that block's own
///      top level when the body carries one (the landed route-4 shape,
///      `drop(facts);` before its commit). **F-6:** a release nested inside an
///      `if`/`match`/other block is **conditional**, so it does NOT shorten the
///      scope — the release's own enclosing block must BE the binding's block.
///      A
///      block-*expression* initializer (`let g = { … };`) does **not** release
///      the guard at the block expression's close — the value escapes into the
///      binding — so the enclosing block governs; that reading is strictly
///      stronger than the pinned needle form and never turns a held guard into
///      a PASS.
/// 4. **The assertion.** The `commit_locked` needle must lie **outside** that
///    live scope: `commit_at > live_until`.
///
/// **What this instrument deliberately does not do:** it recognises the
/// `drop(<binding>)` release form and the block-close release, and nothing else.
/// A guard **moved** into another owner, or released by an exotic expression, is
/// not recognised and reads as *held* — the conservative direction (§5.2 note 2b
/// pins the `drop` shape and every landed carrier body uses it), and the
/// direction that cannot manufacture a false PASS.
fn resolve_guard_scope(
    body: &str,
    acquisition_at: usize,
    acquisition_len: usize,
) -> Option<GuardScope> {
    let let_token = needle(&["let", " "]);
    let owner = body[..acquisition_at]
        .rfind(let_token.as_str())
        .filter(|at| {
            // The `let` owns the acquisition unless a statement boundary sits
            // between them. Braces are allowed (a block-expression initializer,
            // `let g = { self.map.write().unwrap() };`) but must stay balanced, so
            // a stale `let` from an earlier statement is rejected.
            let mut depth = 0i32;
            for byte in body[at + let_token.len()..acquisition_at].bytes() {
                match byte {
                    b'{' => depth += 1,
                    b'}' => {
                        depth -= 1;
                        if depth < 0 {
                            return false;
                        }
                    }
                    b';' => return false,
                    _ => {}
                }
            }
            true
        });

    let (binding, let_at, statement_end, terminator) = match owner {
        Some(at) => {
            let (span_end, has_block) = let_statement_span(body, at)?;
            let rest = body[at + let_token.len()..]
                .strip_prefix(needle(&["mut", " "]).as_str())
                .unwrap_or(&body[at + let_token.len()..]);
            let binding: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if has_block {
                // `let g = { … };` / `let g = match … { … };`: the statement runs
                // past the block expression, so scan from the `let` itself for the
                // real terminator (`let_statement_span` stops at the block's `{`).
                let (end, kind) = statement_terminator(body, at)?;
                (Some(binding), Some(at), end, kind)
            } else {
                (
                    Some(binding),
                    Some(at),
                    span_end,
                    "the acquire statement's `;`",
                )
            }
        }
        None => {
            let (end, kind) = statement_terminator(body, acquisition_at)?;
            (None, None, end, kind)
        }
    };

    let acquisition_end = acquisition_at + acquisition_len;
    let guarded_calls = if statement_end > acquisition_end {
        &body[acquisition_end..statement_end]
    } else {
        ""
    };
    let bound = binding.is_some()
        && chained_call_names(guarded_calls)
            .iter()
            .all(|name| *name == "unwrap" || *name == "expect");

    let mut scope = GuardScope {
        binding,
        acquisition_at,
        bound,
        statement_end,
        live_until: statement_end,
        basis: terminator.to_string(),
        block: None,
    };

    if bound {
        let open = enclosing_block_open(body, let_at.expect("a bound guard has a binding"))?;
        let close = matching_brace(body, open)?;
        scope.block = Some((open, close));
        let binding = scope.binding.clone().unwrap_or_default();
        let release_needle = needle(&["drop", "(", binding.as_str(), ")"]);
        let region = &body[statement_end..close];
        // **F-6:** a release shortens the guard's live scope only when it is
        // **UNCONDITIONAL** — i.e. when its own enclosing block IS the guard
        // binding's block, so it is a statement at that block's top level and runs
        // on every path through it. A `drop(<binding>)` inside an `if`, a `match`
        // arm or any other nested block is a **conditional** release: it must NOT
        // be read as releasing the guard, or a body that holds the guard across
        // the commit on one path would pass this limb.
        let mut accepted: Option<usize> = None;
        let mut nested: Option<usize> = None;
        let mut from = 0usize;
        while let Some(rel) = region[from..].find(&release_needle) {
            let at = statement_end + from + rel;
            from += rel + release_needle.len();
            if !is_code_at(body, at) {
                continue;
            }
            match enclosing_block_open(body, at) {
                Some(release_block) if release_block == open => {
                    accepted = Some(at);
                    break;
                }
                _ => {
                    if nested.is_none() {
                        nested = Some(at);
                    }
                }
            }
        }
        match accepted {
            Some(at) => {
                scope.live_until = at + release_needle.len();
                scope.basis = format!("the explicit release `{release_needle}`");
            }
            None => {
                scope.live_until = close;
                scope.basis = match nested {
                    Some(at) => format!(
                        "the binding's enclosing block `}}` — the `{release_needle}` at body \
                         offset {at} is NOT unconditional (its own enclosing block is nested), so \
                         it does not release the guard (F-6)"
                    ),
                    None => "the binding's enclosing block `}`".to_string(),
                };
            }
        }
    }

    Some(scope)
}

/// One route's carrier map, as §5.2 note 2's table names it.
struct CarrierProbe {
    route: &'static str,
    operation: &'static str,
    carrier: &'static str,
    /// The comparison operand's needle (§5.2 note 2's row for this route).
    comparison: &'static str,
    /// The **R-C reduce**'s own method name (§5.2 note 2's route-4 row: the `max`
    /// must be RECOMPUTED inside the guard, not merely compared there) — empty for
    /// the routes that carry no reduce. **F-7.**
    reduce: &'static str,
}

const CARRIERS: [CarrierProbe; 4] = [
    CarrierProbe {
        route: "POST /graph/communities",
        operation: "declare_community_checked",
        carrier: "communities",
        // Route 1 is vacuous by absence of a pre-image (no `.write()` requirement
        // is asserted for it beyond the carrier insert it surely performs).
        comparison: "",
        reduce: "",
    },
    CarrierProbe {
        route: "POST /graph/communities/:id/summary",
        operation: "update_community_summary_checked",
        carrier: "communities",
        comparison: "authorship",
        reduce: "",
    },
    CarrierProbe {
        route: "POST /graph/entities/resolve",
        operation: "resolve_entities_checked",
        carrier: "entity_authorship",
        comparison: "authorship",
        reduce: "",
    },
    CarrierProbe {
        route: "POST /graph/facts/merge",
        operation: "merge_facts_checked",
        carrier: "fact_store",
        comparison: "authorship",
        reduce: "reduce",
    },
];

/// §5.2 note 2b / §8.1 note 4 item 5 / §13.1 note 1a(iii) — the **body-level
/// atomicity** requirement, asserted as a source-text probe over the FOUR NEW
/// operation bodies:
///
/// 1. **exactly one** `<carrier>.write()` acquisition **BEFORE** the body's
///    `commit_locked` needle — the failure arm's guarded **re-acquisition** of the
///    SAME guard is EXPECTED AND REQUIRED (MF-2 (R4)) and is not a violation;
/// 2. **no** `<carrier>.read()` acquisition of that same map at all;
/// 3. the write-guard **binding's live scope does NOT contain** the
///    `commit_locked` needle (the guard is not held across the commit) — the
///    scope is resolved as a **lifetime** by [`resolve_guard_scope`]: the
///    enclosing block the binding belongs to, or the earlier explicit
///    `drop(<binding>)`, or (for a guard that is only a temporary receiver) the
///    acquire statement's terminator. **All four routes carry this limb**, and
///    the shape that satisfies it is the landed one: release before the commit
///    and re-acquire the guard inside the failure arm (`merge_facts_checked`'s
///    `drop(facts)` is that shape in this set; `declare_community`'s landed
///    predecessor takes its guard as a *temporary* and re-acquires at `:4511`,
///    so no body here is excused by needing its guard after the commit);
/// 4. the comparison appears **after** that `write()` needle and **before** the
///    `commit_locked` needle — i.e. the recompute, the comparison and the insert
///    are inside one critical section.
///
/// **Layer:** source text over `src/store/mod.rs` (**lib**), not a live durable
/// run — see the header's *"layer the atomicity probe covers"* note. The failure
/// this limb prevents is a **hang** (a self-held `RwLock` at `gather_snapshot`),
/// so no durable instance is added: a wedged binary is worse evidence than this
/// deterministic red assertion.
#[test]
fn checked_operation_bodies_are_atomic_over_one_write_guard() {
    let write_needle = needle(&[".", "write", "()"]);
    let read_needle = needle(&[".", "read", "()"]);
    let commit_needle = needle(&["commit", "_locked"]);
    let mut missing: Vec<&str> = Vec::new();
    // Limb (3) is accumulated rather than asserted per body, so ONE run reports
    // EVERY body that holds its guard across its commit (the red set, named).
    let mut held_across: Vec<String> = Vec::new();
    let mut measured: Vec<String> = Vec::new();
    for probe in &CARRIERS {
        let (body_at, body_end) = fn_body_span(STORE_SRC, probe.operation).unwrap_or_else(|| {
            panic!(
                "§8.1 row 5: `src/store/mod.rs` carries the new checked operation `{}` — the \
                 guard's ONE home (§5.2 note 2)",
                probe.operation
            )
        });
        let body = STORE_SRC[body_at..=body_end].to_string();
        let write_needle_for_carrier = needle(&[".", probe.carrier, write_needle.as_str()]);
        let read_needle_for_carrier = needle(&[".", probe.carrier, read_needle.as_str()]);
        let commits: Vec<usize> = body.match_indices(&commit_needle).map(|(i, _)| i).collect();
        assert_eq!(
            commits.len(),
            1,
            "§5.2 note 2b: each mutating body carries exactly one `commit_locked` needle \
             ({} carries {})",
            probe.operation,
            commits.len()
        );
        let commit_at = commits[0];

        let writes: Vec<usize> = body
            .match_indices(&write_needle_for_carrier)
            .map(|(i, _)| i)
            .collect();
        let before: Vec<usize> = writes.iter().copied().filter(|i| *i < commit_at).collect();
        assert_eq!(
            before.len(),
            1,
            "[{}] §5.2 note 2b(1): exactly ONE `{}` acquisition BEFORE the `commit_locked` \
             needle (the failure arm's re-acquisition of the SAME guard is expected and \
             required) — found {} of {} acquisitions before it",
            probe.route,
            write_needle_for_carrier,
            before.len(),
            writes.len()
        );

        assert_eq!(
            body.match_indices(&read_needle_for_carrier).count(),
            0,
            "[{}] §5.2 note 2b(1): NO `{}` acquisition of the carrier map — a body that reads \
             under one lock and writes under another is NON-CONFORMING",
            probe.route,
            read_needle_for_carrier
        );

        // (3) THE GUARD'S LIVE SCOPE. §5.2 note 2b's third limb, in force as
        // *"the write-guard binding's brace-matched scope does not contain the
        // `commit_locked` needle"* (§13.1 note 1a(iii), §8.1 note 4 item 5,
        // R5-SF-5) — measured here as a **lifetime**, not as a statement's span: a
        // block-less `let mut communities = self.communities.write().unwrap();`
        // holds its guard to the end of the BLOCK the binding belongs to, so the
        // earlier "the acquire statement's own span" reading let a body that held
        // the guard ACROSS the commit pass. `resolve_guard_scope` resolves the
        // binding, its shape and its live scope (its doc carries the rule).
        //
        // WHY THIS IS NOT COSMETIC (§6.1 note 4's hazard, on the durable path):
        // `commit_locked`'s durable arm calls `gather_snapshot`, which **reads**
        // `communities` (`src/store/durable.rs:739`), `entity_resolution` (`:767`)
        // and `entity_authorship` (`:779`). `std`'s `RwLock` is not reentrant, so
        // a carrier write guard still alive at that read blocks THIS thread
        // forever. The in-memory instances this target executes never reach
        // `gather_snapshot` — which is exactly why an in-memory run cannot catch
        // this and why the assertion is a source-text one over the bodies.
        let scope = resolve_guard_scope(&body, before[0], write_needle_for_carrier.len())
            .unwrap_or_else(|| {
                panic!(
                    "[{}] §5.2 note 2b(3): the acquisition of `{}` at body offset {} resolves to a \
                     `let` binding whose live scope is computable",
                    probe.route, write_needle_for_carrier, before[0]
                )
            });
        let at_line = |offset: usize| src_line(STORE_SRC, body_at + offset);
        let shape = if scope.bound {
            "bound: the guard VALUE is the binding's value"
        } else {
            "temporary: the acquisition is the receiver of a chained call"
        };
        let name = scope
            .binding
            .clone()
            .unwrap_or_else(|| "unbound".to_string());
        let block = match scope.block {
            Some((open, close)) => format!(
                "enclosing block :{}..:{} (offsets {open}..{close})",
                at_line(open),
                at_line(close)
            ),
            None => "no enclosing block resolved".to_string(),
        };
        let measured_entry = format!(
            "route `{}` / `{}`: binding `{name}` ({shape}); acquired :{} (offset {}); statement \
             ends :{} (offset {}); {block}; live until :{} (offset {}) — {}; commit :{} (offset \
             {})",
            probe.route,
            probe.operation,
            at_line(scope.acquisition_at),
            scope.acquisition_at,
            at_line(scope.statement_end),
            scope.statement_end,
            at_line(scope.live_until),
            scope.live_until,
            scope.basis,
            at_line(commit_at),
            commit_at
        );
        println!("[A2][strat:a2-conformance] §5.2 note 2b(3) guard scope — {measured_entry}");
        measured.push(measured_entry);
        if commit_at <= scope.live_until {
            held_across.push(format!(
                "route `{}` / `{}`: binding `{name}` ({shape}) acquired at :{} (body offset {}), \
                 live until :{} (body offset {}) — {}; the `commit_locked` needle at :{} (body \
                 offset {}) lies {} byte(s) BEFORE that scope end, so the guard IS held across the \
                 commit",
                probe.route,
                probe.operation,
                at_line(scope.acquisition_at),
                scope.acquisition_at,
                at_line(scope.live_until),
                scope.live_until,
                scope.basis,
                at_line(commit_at),
                commit_at,
                scope.live_until - commit_at
            ));
        }

        // (4) The comparison rides BETWEEN the write needle and the commit needle.
        if !probe.comparison.is_empty() {
            let window = &body[before[0]..commit_at];
            assert!(
                window.contains(probe.comparison),
                "[{}] §5.2 note 2b(4): the comparison (`{}`) appears AFTER the `write()` needle \
                 and BEFORE the `commit_locked` needle — the recompute, the comparison and the \
                 insert are inside one critical section",
                probe.route,
                probe.comparison
            );
        }
        // (4b) **F-7:** the comparison needle alone cannot tell an IN-GUARD R-C
        // reduce from a pre-guard one — a body could compute the `max` before the
        // guard and merely compare inside it, and limb (4) would pass. The reduce
        // carries its OWN needle and ITS position is asserted too: the
        // recomputation must sit inside the same guard span as the comparison.
        if !probe.reduce.is_empty() {
            let reduce_needle = needle(&[".", probe.reduce, "("]);
            let window = &body[before[0]..commit_at];
            assert!(
                window.contains(&reduce_needle),
                "[{}] §5.2 note 2b(4) (F-7): the R-C reduce (`{}`) must be RECOMPUTED inside the \
                 same `{}` write guard as the comparison — inside body span [{}, {}), i.e. after \
                 the `write()` acquisition at offset {} and before the `commit_locked` needle at \
                 {}; a pre-guard reduce that is merely compared in-guard is NON-CONFORMING \
                 (§5.2 note 2's route-4 row)",
                probe.route,
                reduce_needle,
                probe.carrier,
                before[0],
                commit_at,
                before[0],
                commit_at
            );
        }
        if body.contains(&read_needle_for_carrier) {
            missing.push(probe.route);
        }
    }
    assert!(
        missing.is_empty(),
        "§5.2 note 2b: these routes read under a different lock than they write under: {missing:?}"
    );
    assert!(
        held_across.is_empty(),
        "§5.2 note 2b(3) / §13.1 note 1a(iii) / §8.1 note 4 item 5: the write-guard binding's \
         live scope does NOT contain the `commit_locked` needle — the guard is released (or its \
         scope has closed) BEFORE the commit, so the commit's own durable `gather_snapshot` read \
         of that same map (the read sites are `src/store/durable.rs:739`, `:767`, `:779`) cannot \
         self-deadlock this thread (§6.1 note 4's uniform lock order). Measured today: {} of {} \
         checked bodies hold their carrier guard ACROSS the commit:\n  - {}\n\nall {} \
         measurements:\n  - {}",
        held_across.len(),
        CARRIERS.len(),
        held_across.join("\n  - "),
        measured.len(),
        measured.join("\n  - ")
    );
}

/// **The atomicity probe's own instruments, driven on synthetic bodies (F-6 /
/// F-7) — the probe must be able to FAIL.**
///
/// An instrument that cannot discriminate the shapes it exists to catch is worse
/// than no instrument: it reads as evidence while being unfalsifiable. This cell
/// drives [`resolve_guard_scope`] and the limb-(4) predicate on **synthetic**
/// bodies whose only difference is the property under test, and pins the
/// discrimination:
///
/// * **F-6** — a release nested in an `if` is **conditional**, so the guard's live
///   scope must NOT be shortened to it (the guard reads as held across the
///   commit); an unconditional `drop(<binding>)` at the binding's block top level
///   must still be recognised.
/// * **F-7** — a body that computes the R-C `max` **before** the write guard and
///   merely compares inside it satisfies the **comparison** needle but not the
///   **reduce** needle, so the pre-F-7 limb would pass it and the in-force limb
///   fails it. The landed `merge_facts_checked` body must satisfy **both**.
#[test]
fn atomicity_probe_instruments_discriminate_conditional_release_and_pre_guard_reduce() {
    let write_needle = needle(&[".", "write", "()"]);
    let commit_needle = needle(&["commit", "_locked"]);
    let carrier_write = needle(&[".", "fact_store", write_needle.as_str()]);

    // --- F-6. Two synthetic bodies, identical but for the release's nesting.
    let conditional = {
        let open = needle(&["async fn ", "synthetic_cond"]);
        format!(
            "{open}() {{\n    let _pre = 0;\n    {{\n        let mut g = \
             self.fact_store.write().unwrap();\n        g.insert(1, 2);\n        if \
             self.flag() {{\n            drop(g);\n        }}\n        let seq = \
             self.committed_seq() + 1;\n        self.{commit_needle}(\"k\", 0, s, None);\n    \
             }}\n}}\n"
        )
    };
    // The unconditional shape is built by hand rather than by text surgery, so the
    // two bodies differ ONLY in the release's own enclosing block.
    let unconditional = {
        let open = needle(&["async fn ", "synthetic_uncond"]);
        format!(
            "{open}() {{\n    let _pre = 0;\n    {{\n        let mut g = \
             self.fact_store.write().unwrap();\n        g.insert(1, 2);\n        drop(g);\n        \
             let seq = self.committed_seq() + 1;\n        self.{commit_needle}(\"k\", 0, s, \
             None);\n    }}\n}}\n"
        )
    };
    let measure = |src: &str, name: &str| {
        let (at, end) = fn_body_span(src, name)
            .unwrap_or_else(|| panic!("the synthetic body `{name}` brace-matches"));
        let body = &src[at..=end];
        let acq = body
            .find(&carrier_write)
            .unwrap_or_else(|| panic!("the synthetic body `{name}` carries `{carrier_write}`"));
        let scope = resolve_guard_scope(body, acq, carrier_write.len())
            .unwrap_or_else(|| panic!("the synthetic body `{name}` resolves a guard scope"));
        let commit = body
            .find(&commit_needle)
            .unwrap_or_else(|| panic!("the synthetic body `{name}` carries `{commit_needle}`"));
        (scope, commit)
    };

    let (scope, commit) = measure(&conditional, "synthetic_cond");
    assert!(
        commit <= scope.live_until,
        "F-6: a `drop(<binding>)` nested inside an `if` is CONDITIONAL, so it must not shorten the \
         guard's live scope — the guard reads as held across the commit (live until body offset {}, \
         commit at {}; basis: {})",
        scope.live_until,
        commit,
        scope.basis
    );
    let (scope, commit) = measure(&unconditional, "synthetic_uncond");
    assert!(
        commit > scope.live_until,
        "F-6: the UNCONDITIONAL release at the binding's block top level must still be recognised \
         (live until body offset {}, commit at {}; basis: {})",
        scope.live_until,
        commit,
        scope.basis
    );

    // --- F-7. A pre-guard reduce: the `max` is computed BEFORE the write guard and
    // only the comparison rides inside it.
    let pre_reduce = {
        let open = needle(&["async fn ", "synthetic_pre_reduce"]);
        let reduce = needle(&[".", "reduce", "("]);
        let authorship = needle(&["author", "ship"]);
        format!(
            "{open}() {{\n    let would_record = members.iter().map(|f| f.{authorship}){reduce}|\
             best, cand| best);\n    let committed = {{\n        let mut facts = \
             self.fact_store.write().unwrap();\n        let by_key = facts.get(&w);\n        if \
             would_record != *{authorship} {{\n            return Err(e);\n        }}\n        \
             by_key.insert(k, merged);\n        drop(facts);\n        self.{commit_needle}(\"k\", \
             0, s, None)\n    }};\n}}\n"
        )
    };
    let (at, end) = fn_body_span(&pre_reduce, "synthetic_pre_reduce").expect("brace-matched");
    let body = &pre_reduce[at..=end];
    let write_at = body.find(&carrier_write).expect("the carrier write");
    let commit_at = body.find(&commit_needle).expect("the commit needle");
    let window = &body[write_at..commit_at];
    assert!(
        window.contains(&needle(&["author", "ship"])),
        "F-7: the PRE-F-7 limb (the comparison needle alone) passes this body — which is exactly \
         why the reduce needs its own needle"
    );
    assert!(
        !window.contains(&needle(&[".", "reduce", "("])),
        "F-7: the in-force limb FAILS this body — the R-C reduce sits BEFORE the write guard, so \
         the recompute is not inside the critical section that compares it"
    );
    // And the landed body satisfies BOTH limbs (the positive control).
    let (at, end) = fn_body_span(STORE_SRC, "merge_facts_checked").expect("the landed body");
    let landed = &STORE_SRC[at..=end];
    let write_at = landed
        .find(&needle(&[".", "fact_store", write_needle.as_str()]))
        .expect("the landed carrier write");
    let commit_at = landed
        .find(&commit_needle)
        .expect("the landed commit needle");
    let window = &landed[write_at..commit_at];
    assert!(
        window.contains(&needle(&["author", "ship"]))
            && window.contains(&needle(&[".", "reduce", "("])),
        "F-7's positive control: `merge_facts_checked` recomputes the R-C `max` INSIDE its \
         `fact_store.write()` guard and compares it there"
    );
}

/// §3.4 note 1a(i)(4) / §8.1 note 4 item 5 / §13.1 `P-IM-40` — the **negative**
/// half of the token's producer: the four NEW handlers contain **no**
/// `store.committed_seq()` call, because the token is the `seq` their own checked
/// operation returned. §8.1 row 3 places the four handlers beside `crud_handler`
/// in `src/bin/gnosis_server.rs`.
#[test]
fn override_handlers_do_not_read_committed_seq() {
    let needle = needle(&["committed", "_seq", "()"]);
    let handlers = [
        "declare_community_handler",
        "update_community_summary_handler",
        "resolve_entities_handler",
        "merge_facts_handler",
    ];
    for handler in handlers {
        let body = fn_body(BIN_SRC, handler).unwrap_or_else(|| {
            panic!(
                "§8.1 row 3: `src/bin/gnosis_server.rs` carries the four override handlers — \
                 `{handler}` is missing"
            )
        });
        assert!(
            !body.contains(&needle),
            "§3.4 note 1a(i) / §8.1 note 4 item 5: `{handler}` must NOT read `{needle}` — the \
             commit token is the value its own checked operation RETURNED (the landed CRUD \
             precedent at `:181` races once more than one mutation can be in flight)"
        );
    }
}

// ===========================================================================
// §5.3 item 1 — the guard's refusal CLASS and TIMING (the message is not the contract)
// ===========================================================================

/// §5.3 item 1 — *"The message string is the Implementer's to spell; **the class and
/// the timing are the contract**"*. This test pins exactly those two, and drops the
/// verbatim spelling it previously pinned:
///
/// * **class** — `StoreError::ValidationError` rendering `400 validation_error` over
///   the wire (the §11 map's own row, no new variant: §1's "no `StoreError`
///   variant" rule), asserted through [`assert_guard_refusal`];
/// * **timing** — the refusal precedes every write: no carrier write, no revision
///   move, no journal entry, `epoch()` unmoved (§5.3 item 2).
///
/// It deliberately does **not** assert the message string. §5.3 item 1 leaves the
/// spelling to the Implementer, and §5.2 note 3 / §12 item 13 / §13.1 note 1a each
/// add that **no red-set assertion may discriminate** this `validation_error` from
/// any other by message — so a verbatim pin would be an unlicensed over-pin that
/// also contradicts a stated test-design rule. The route-4 zero-citation refusal
/// shares the class, which is why (per the same clause) the discriminating
/// assertion is the **state** one.
#[tokio::test]
async fn guard_refusal_is_validation_error_class_and_leaves_nothing_landed() {
    let store = LegacyStore::new();
    let (w, _doc, members) = fixture(&store, "a2-guard-msg", &["n1"]).await;
    let (community, _) = store
        .declare_community_checked(&members, &declare_opts(&w, "s"), &human_senior())
        .await
        .expect("route 1 never refuses");

    let before = store_state(&store);
    let err = store
        .update_community_summary_checked(&community.community_id, "s2", &agent_agent())
        .await
        .expect_err("§5.2 route 2: a differing presentation is refused");
    // The class, and the 400 `validation_error` rendering.
    assert_guard_refusal(&err, "POST /graph/communities/:id/summary");
    // The message is the Implementer's — only its non-emptiness is contract-bearing.
    match &err {
        StoreError::ValidationError(msg) => assert!(
            !msg.is_empty(),
            "§5.3 item 1: the refusal rides a non-empty `ValidationError(String)`; the \
             spelling is the Implementer's, so `{GUARD_REFUSAL_MESSAGE:?}` is NOT asserted"
        ),
        other => panic!("§5.3 item 1: `ValidationError`, got {other:?}"),
    }
    // The timing: nothing landed.
    assert_nothing_landed(&store, before, "§5.3 item 2's route-2 refusal timing");
}

/// §13.4 item 5 / §9.2 — the skip counters, printed so nothing is silently
/// dropped, **and reconciled (N-6)**.
///
/// Before this pass the only assertion was `total > 0`: the four counters were bare
/// literals nothing checked. In force:
///
/// * every counter IS the length of its own named bucket (so a bucket cannot
///   disagree with the figure it prices);
/// * the buckets are pairwise distinct and each is non-empty for its clause;
/// * their total equals the pinned literal [`A2_SKIPPED_TOTAL`];
/// * the **durable** bucket is a genuine skip, checked rather than claimed: this
///   target opens **no** durable store (its cells construct `LegacyStore::new()` only),
///   which is why the durable merge instance is counted here and executed by no
///   cell (§13.4 item 5's own worked example).
#[test]
fn a2_skips_are_reported() {
    /// One skipped-instance bucket: its label, its named instances and the counter
    /// that must equal the bucket's length.
    struct SkipBucket {
        label: &'static str,
        names: &'static [(&'static str, &'static str)],
        counter: u32,
    }
    let buckets: [SkipBucket; 4] = [
        SkipBucket {
            label: "live HTTP probes (R-L9 (vii))",
            names: &A2_SKIPPED_LIVE_HTTP_NAMES,
            counter: A2_SKIPPED_LIVE_HTTP,
        },
        SkipBucket {
            label: "AUTH-order pair (R-L9 (vii))",
            names: &A2_SKIPPED_LIVE_AUTH_ORDER_NAMES,
            counter: A2_SKIPPED_LIVE_AUTH_ORDER,
        },
        SkipBucket {
            label: "route-layer reads (§14 item 5: there is none)",
            names: &A2_SKIPPED_ROUTE_LAYER_READ_NAMES,
            counter: A2_SKIPPED_ROUTE_LAYER_READ,
        },
        SkipBucket {
            label: "durable merge (§6.3)",
            names: &A2_SKIPPED_DURABLE_MERGE_NAMES,
            counter: A2_SKIPPED_DURABLE_MERGE,
        },
    ];
    for bucket in &buckets {
        assert_eq!(
            bucket.counter as usize,
            bucket.names.len(),
            "[{}] §13.4 item 5 / N-6: the counter must BE its named bucket's length — a counter \
             that no set prices is a claim nothing checks",
            bucket.label
        );
        assert!(
            !bucket.names.is_empty(),
            "[{}] §13.4 item 5: a declared skip bucket is named",
            bucket.label
        );
    }
    // Pairwise distinct bucket names: two buckets pricing one instance would
    // double-count it.
    for (i, bucket) in buckets.iter().enumerate() {
        for other in buckets.iter().skip(i + 1) {
            assert_ne!(
                bucket.label, other.label,
                "§13.4 item 5: one bucket per skipped instance class"
            );
        }
    }
    let total: u32 = buckets.iter().map(|b| b.counter).sum();
    let expected = buckets.iter().map(|b| b.names.len() as u32).sum::<u32>();
    assert_eq!(
        total, expected,
        "§13.4 item 5 / N-6: the total is the buckets' own lengths, not a second claim"
    );
    assert_eq!(
        total, A2_SKIPPED_TOTAL,
        "§13.4 item 5 / N-6: the skipped-instance total is PINNED — a bucket that gains or loses a \
         named instance must move this literal, not pass by agreement"
    );
    // The durable bucket is a genuine skip: no cell in this target opens a durable
    // store, so no in-memory cell could have executed that instance. The needles
    // are built at runtime (the N7 rule) and the probe reads this file's **code**
    // only — comment lines are stripped, so the header's own prose about the
    // durable layer cannot be mistaken for a constructor call.
    let this_file_code: String = include_str!("a2_override_routes_conformance.rs")
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<&str>>()
        .join("\n");
    for parts in [
        ["open", "_store"],
        ["configure", "_durable"],
        ["Store", "Config"],
    ] {
        let ctor = needle(&parts);
        assert!(
            !this_file_code.contains(&ctor),
            "§6.3 / §13.4 item 5: this target opens no durable store, so `{ctor}` must not appear \
             in its code — the durable merge instance is counted here and executed by no cell"
        );
    }
    println!(
        "[A2][strat:a2-conformance] skipped instances (not executable in this target): {total} \
         — live HTTP probes {A2_SKIPPED_LIVE_HTTP} (`R-L9` (vii)), AUTH-order pair \
         {A2_SKIPPED_LIVE_AUTH_ORDER}, route-layer reads {A2_SKIPPED_ROUTE_LAYER_READ} (§14 item \
         5: there is none), durable merge {A2_SKIPPED_DURABLE_MERGE} (§6.3)"
    );
}
