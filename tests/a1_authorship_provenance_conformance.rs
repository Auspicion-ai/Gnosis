//! **`A1` — the authorship-provenance unit — lib-level conformance layer**
//! (`tests/a1_authorship_provenance_conformance.rs`).
//!
//! **U8 (`relate-cutover-spec.md` §20).** The legacy oracle is gone. The eleven
//! retained rows run on the relate adapter (`gnosis::Store`). The ten rows that
//! asserted the retired D-D1 durable artifact and its `commit_seam`/journal
//! internals (F-3, F-3b, F-3 CAS, F-4b, F-5, S-16, F-1, F-2, F-2b, S-17) retired
//! with the engine; the authorship-carrier claims they shared are re-proven on
//! the adapter by `tests/relate_ragstore.rs`.
//!
//! TestWriter-derived **from the contract alone**:
//! `docs/specs/authorship-provenance-spec.md` (§2 the shapes + the order rule +
//! the reservation, §3 the seven surfaces, §4 the three automatic-path rules,
//! §5 the durability half, §2.5 the accessor) — plus the consumer appendix the
//! contract landed as `engine-wire-contract.md` §14.3 (asserted here as
//! **lib-level facts**; the clauses that are wire-level are named as OUT OF
//! SCOPE at the bottom of this header).
//!
//! ## RED stage — the compile-error set this target carried, and its in-force state
//!
//! At the red stage no `A1` symbol existed in the tree, so this whole target failed
//! to compile: `Authorship`, `Authority`, `AuthorshipSource` (absent types),
//! `entity_canonical_authorship` (absent accessor), `Community.authorship` /
//! `Fact.authorship` (absent fields) and the **seventh positional argument** on
//! all seven surfaces (§3). That was §8.1's honest shape: *"compile-red from the
//! new types/params is the honest red set"*.
//!
//! **The unit's code has since landed, this target compiles, and every cell is
//! GREEN.** The two cells that were RED against the landed `src/` — the per-key
//! REMOVE pin (§2.5 item 2) and the second sidecar's compare-and-set (§4.1 item 4)
//! — were fixed by the host-fix pass
//! (`a1_s19_s20_remove_pin_is_per_key_and_spares_unrelated_canonicals`,
//! `a1_f3_cas_isolated_failed_rollback_skips_a_key_a_concurrent_commit_replaced`).
//!
//! **A TEST-SIDE REMEDIATION (dated 2026-09-22, this pass — an honesty finding on
//! this file's own regression coverage).** The Implementer's probe measured that
//! the cell then named `a1_f3_cas_a_failed_commit_never_clobbers_a_concurrently_committed_authorship`
//! **still passed with only the authorship rollback's comparison disabled**
//! (`src/store/mod.rs`'s `if authorship_map.get(&key) != installed.as_ref()`): its
//! scenario installs the concurrent value on a **disjoint** canonical, and the
//! failing commit's own key is REMOVEd by that call's per-key REMOVE pin before the
//! rollback runs — so the CAS branch was never entered and the cell's red had in
//! fact been driven by **FIX 1** (the whole-map → per-key REMOVE pin). A regression
//! test that cannot fail when the defect it names is present is not coverage.
//! **In force:** that cell is re-scoped and renamed to
//! `a1_f3b_per_key_remove_x_rollback_keeps_a_disjoint_concurrent_commit` (its
//! assertions intact, its doc comment now stating what it actually witnesses), and
//! the **isolated CAS witness** is the new cell
//! `a1_f3_cas_isolated_failed_rollback_skips_a_key_a_concurrent_commit_replaced` —
//! it parks a failing committer on the **same** canonical it will roll back, has a
//! third resolution commit a different value on that same key inside the parked
//! window, and asserts the pre-image is **not** restored. **Its red is measured, not
//! claimed:** with `if false && …` at the authorship rollback's compare-and-set
//! guard in `resolve_entities` (the store's `RagStore` impl; the comparison inside
//! the `if let Err(failure) = self.commit_locked("resolve_entities", …)` block —
//! `src/store/mod.rs:4922` at this writing, a **pass-time** anchor: the construct,
//! resolved by content never by position, is the target) it fails
//! (`Some(Human/HumanSenior) != Some(Agent/Agent)` — the pre-image clobbering the
//! concurrent commit) while the re-scoped cell stays green; restored, 22/22 pass.
//!
//! ## States covered (enumerated from the contract before any assertion)
//!
//! **Valid / happy-path states (§2.1, §2.2, §2.5, §3, §4, §5.1, §14.3):**
//! S-1 `Community.authorship` round-trips through `get_community` /
//! `list_communities` · S-2 `Fact.authorship` round-trips through `get_fact` /
//! `list_facts` · S-3 the three carrier records are constructible with both
//! components of an `Authorship` and compare equal on both · S-4 all **seven**
//! surfaces accept the required `authorship` argument and record it **verbatim**
//! (the presented value is the recorded value: no clamp, no upgrade, no
//! engine-chosen rank, §3 note 4) · S-5 the overwrite surfaces
//! (`update_community_summary`, `update_fact`) replace the prior provenance
//! verbatim · S-6 an accepted `propose_candidate_fact` records the presented
//! value · S-7 `entity_canonical_authorship` reads `Ok(Some(a))` for a recorded
//! canonical · S-8 an **alias** key reads `Ok(None)` (§2.5 item 2, in force
//! after the REMOVE pin), and the **prior** canonical that a later call turns
//! into an alias also reads `Ok(None)` · S-9 `resolve_entities` with
//! `canonical_id: None` records exactly `{System, System}` **whatever** rank the
//! caller presented (§4.1 item 2) · S-10 `resolve_entities` with `Some(c)`
//! records the presented `authorship` verbatim · S-11 `merge_facts`' merged
//! record carries the **whole `Authorship` of the highest-authority member**
//! (§4.2 items 2/3) · S-12 equal-authority ties resolve by **first appearance in
//! `fact_keys`** · S-13 the **non-canonical** members' `authorship` is unchanged
//! by a merge (§4.2 item 8) · S-14 a lower-authority caller cannot downgrade
//! (§4.2 item 5) · S-15 `re_derive_community` preserves provenance verbatim and
//! takes **no** authorship parameter (§4.3 item 2) · S-16 the three carriers
//! round-trip through a durable **reopen** (§5.1) · S-17 a fresh v2 artifact
//! carries an empty `corpus.entity_authorship` and no `#[serde(default)]`-minted
//! provenance · S-18 the derived cache is **not a carrier** (its payload carries no
//! `authorship` key) and a corrupted derived artifact costs a **rebuild**, never a
//! boot refusal (§5.1 item 3's two obligations) · S-19 a `resolve_entities` call
//! leaves an **unrelated** canonical's entry intact — the REMOVE pin is **per-key**
//! and conditioned on a node of **this call's** resolved set stopping being
//! canonical (§2.5 item 2) · S-20 neither canonical became an alias, and both keep
//! reading their own recorded value · S-21 (`C-1`…`C-5` of the isolated CAS cell)
//! the canonical `K` carries a committed `A`, a parked failing committer installs
//! `B` on that **same** `K` and parks after its write, a **third** resolution of
//! `K` commits `C` inside the window, the parked commit fails, and the pre-image
//! `A` is **not** restored over `C` (§4.1 item 4's comparison — the clause the
//! re-scoped disjoint cell above provably cannot reach).
//!
//! **Documented fail-states (§3 note 5, §4.1 item 4, §4.2 item 6, §5.2, §5.3):**
//! F-1 a **v1 artifact is REFUSED** — the `FormatMismatch { found, expected }`
//! chain, never `Ok` (§5.2 items 2/3) · F-2 a hand-edited v2 artifact that
//! **drops the `authorship` key** is refused in the fail-closed `Corrupt` class,
//! **never minted** (§5.3 item 2) · **F-2b** a v2 artifact whose `authorship` key is
//! **PRESENT but `null`** is likewise `Corrupt` — absence and null are different
//! serde paths and both must fail closed (§5.3 item 2: *"Fail closed; never
//! mint"*) · F-3 a failed durable commit leaves **no new** `entity_authorship`
//! entry on a first-ever resolution and leaves the **prior** value otherwise
//! (§4.1 item 4 (a)), without disturbing the `entity_resolution` pre-image
//! (item 4 (b)) · **F-3b** (the per-key REMOVE pin × rollback interplay) a failed
//! commit's rollback leaves a **disjoint** canonical's concurrently committed entry
//! intact and restores its own key, under the per-key REMOVE pin — **named F-3b,
//! not F-3 CAS: this scenario never enters the compare-and-set branch** (§2.5 item
//! 2 + §4.1 item 4) · **F-3 CAS (isolated)** the failed commit's rollback is a
//! **per-key compare-and-set** on the `entity_authorship` sidecar: a key whose
//! current value is **not** the value the failed mutation installed is **skipped**,
//! so a concurrently committed resolution's provenance survives (§4.1 item 4) ·
//! F-4 a `ConflictError`
//! merge refuses **before any write** — the pre-write-refusal case, which cannot
//! witness the `authorship`-joins-the-record clause · **F-4b** a **real** failed
//! `merge_facts` commit returns the canonical row's **value and `authorship`** to
//! the pre-image (§4.2 item 6) · F-5 a
//! failed `update_fact` commit leaves the row's provenance unchanged (§6.1 note
//! 3(b): the pre-image clone covers the authored field) · F-6 a **rejected**
//! candidate records nothing and mints no fact (§3 note 5) · F-7 an empty
//! citation set is still `ValidationError`, and records nothing (§4.2 item 6).
//!
//! ## Hermeticity
//!
//! Every durable test uses a **test-owned temp directory** (§6.5/§8A.2's
//! discipline) and **no test reads an environment variable**; the suite behaves
//! identically with and without `GNOSIS_SERVER_OLLAMA_URL` /
//! `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` / `GNOSIS_SERVER_STORE_PATH`, and the unset
//! store path keeps today's in-memory behaviour (`Store::new()`).
//!
//! ## The consumer appendix, as asserted here (`engine-wire-contract.md` §14.3)
//!
//! Asserted **as lib-level facts** in this target: clause 2's order (the
//! `Authority` total order, pinned by an order test — `props_a1.rs`'s
//! `P-IM-33`), clause 3's **six renderings**' existence (the five diagonals +
//! the off-diagonal class, persisted verbatim), clause 4's canonical key + the
//! `Ok(None)`-for-an-alias read, clause 5's merge rule, clause 6(b)'s
//! the RESERVED rejection variant's **absence** (`props_a1.rs`'s `P-TP-8`, which spells
//! the token by construction so this file carries no occurrence of it), and clause 6(d)'s
//! `re_derive_community` preservation.
//!
//! **OUT OF SCOPE FOR `A1` (wire-level clauses of the appendix, named so their
//! absence here is not read as a gap):** clause 1's *wire* presence of the
//! parameter, clause 6(e)'s refusal *as seen by a client* (no listener, no HTTP
//! status, no port), clause 7's shell-side caller mapping, and §14.3 note 4's
//! whole routing/wire-parameter half (`route_bijection()` stays unmoved; the
//! `17 ⇒ 21` arithmetic, the `R-L9` live row and the request/response shapes
//! belong to **`A2`**). Nothing here asserts a route, a wire shape, a golden, a
//! `code_table()` row or an enumerator move (§1, §8 item 4).
//!
//! ## Skips (reported, never silent)
//!
//! - **A true v1 artifact cannot be constructed in this build.** §5.2's
//!   F-2 analogue therefore mutates a **genuine v2 artifact's own header
//!   version field** to `1` (the exact byte shape `header()` writes: magic, NUL,
//!   decimal, `\n`) and asserts the refusal — version-agnostic in the same way
//!   the landed F-2 row is (`found != expected`). The **presence** of a v2
//!   artifact is asserted separately by the version-cell probe below.
//! - §5.3 item 2's *hand-edited artifact* is produced by rewriting the real
//!   artifact's JSON, so its instance **is** executable and nothing is skipped.

use gnosis::{
    Authority, Authorship, AuthorshipSource, CandidateFact, CreateDocumentRequest,
    DeclareCommunityOptions, DocumentId, Edge, EdgeKind, Graph, ListFactsFilter, MergeFactsOptions,
    Node, NodeId, NodeKind, RagStore, ResolveEntitiesOptions, Store, StoreError, UpdateFactRequest,
    WikiId,
};
use std::sync::Arc;

// ===========================================================================
// The `Authorship` constructors (the §2.2 shapes, spelled once).
// ===========================================================================

/// §2.2 — the three types' shape: `Authorship { source, authority }`, both
/// explicit and both required (§2.1 note 1: never `Option`, never defaulted).
fn au(source: AuthorshipSource, authority: Authority) -> Authorship {
    Authorship { source, authority }
}

/// §4.1 item 2's pinned value: the engine-chosen canonical's provenance.
fn system() -> Authorship {
    au(AuthorshipSource::System, Authority::System)
}

fn human_senior() -> Authorship {
    au(AuthorshipSource::Human, Authority::HumanSenior)
}

fn human_junior() -> Authorship {
    au(AuthorshipSource::Human, Authority::HumanJunior)
}

fn agent_agent() -> Authorship {
    au(AuthorshipSource::Agent, Authority::Agent)
}

fn llm_host() -> Authorship {
    au(AuthorshipSource::LlmHost, Authority::LlmHost)
}

/// §14.3 clause 3 + §5.3 item 4 — the **off-diagonal** rendering: a `source`
/// whose `authority` is not that source's canonical rank. Legal, persisted
/// **verbatim**, never "corrected".
fn off_diagonal() -> Authorship {
    au(AuthorshipSource::Human, Authority::System)
}

// ===========================================================================
// Fixtures (the §4.2 suite's community/fact seeding pattern, replicated).
// ===========================================================================

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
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

fn edge(kind: EdgeKind, from: (DocumentId, NodeId), to: (DocumentId, NodeId)) -> Edge {
    Edge {
        source: from,
        target: to,
        kind,
        state: None,
        cross_wiki: false,
        relation_type: None,
    }
}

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

async fn apply_graph(store: &Store, doc: &DocumentId, graph: Graph) {
    let cur = store.get_document(doc).await.unwrap();
    store
        .update_document(
            doc,
            gnosis::UpdateDocumentRequest {
                base_revision: cur.revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .unwrap();
}

/// A wiki + a document + `nodes` content nodes; returns `(wiki, doc, members)`.
async fn fixture(
    store: &Store,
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
    apply_graph(store, &doc, content_only_graph(&doc, nodes)).await;
    let members = nodes
        .iter()
        .map(|n| (doc.clone(), nid(n)))
        .collect::<Vec<_>>();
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

fn list_facts_opts() -> ListFactsFilter {
    ListFactsFilter {
        state: None,
        page: None,
        page_size: None,
        ..Default::default()
    }
}

// ===========================================================================
// §2 / §3 — the shapes and the seven-surface parameter set.
// ===========================================================================

/// **S-1/S-2/S-3** — §2.1/§2.2: the three carriers exist, take both components,
/// and are read back through the surfaces §2.1's table names.
#[tokio::test]
async fn a1_s1_carrier_shapes_round_trip_in_process() {
    let store = Arc::new(Store::new());
    let (w, _doc, members) = fixture(&store, "shape", &["n1", "n2"]).await;

    // S-1 — `Community.authorship`.
    let c = store
        .declare_community(&members, &declare_opts(&w, "summary"), &human_senior())
        .await
        .unwrap();
    assert_eq!(
        c.authorship,
        human_senior(),
        "S-1: declare_community records the presented Authorship (both components)"
    );
    let read = store.get_community(&c.community_id).await.unwrap();
    assert_eq!(
        read.authorship,
        human_senior(),
        "S-1: get_community reads it back"
    );
    let listed = store.list_communities(&w).await.unwrap();
    let row = listed
        .iter()
        .find(|x| x.community_id == c.community_id)
        .expect("the declared community is listed");
    assert_eq!(
        row.authorship,
        human_senior(),
        "S-1: list_communities carries the same provenance"
    );

    // S-2 — `Fact.authorship`.
    let f = store
        .create_fact(
            &w,
            &members[0].0,
            None,
            "license",
            "MIT",
            &[members[0].clone()],
            &agent_agent(),
        )
        .await
        .unwrap();
    assert_eq!(f.authorship, agent_agent(), "S-2: create_fact records it");
    assert_eq!(
        store.get_fact(&w, "license").await.unwrap().authorship,
        agent_agent(),
        "S-2: get_fact reads it back"
    );
    let facts = store.list_facts(&w, &list_facts_opts()).await.unwrap();
    let frow = facts
        .items
        .iter()
        .find(|x| x.fact_key == "license")
        .expect("the created fact is listed");
    assert_eq!(frow.authorship, agent_agent(), "S-2: list_facts carries it");

    // S-3 — the off-diagonal pair is legal and verbatim (§14.3 clause 3 row 6).
    let off = store
        .create_fact(
            &w,
            &members[0].0,
            None,
            "off",
            "v",
            &[members[0].clone()],
            &off_diagonal(),
        )
        .await
        .unwrap();
    assert_eq!(
        off.authorship,
        off_diagonal(),
        "S-3: the off-diagonal rendering is persisted verbatim, never corrected"
    );
    assert_eq!(off.authorship.source, AuthorshipSource::Human);
    assert_eq!(off.authorship.authority, Authority::System);
}

/// **S-4** — §3's rule once: every one of the **seven** surfaces takes the
/// required positional `authorship` and records the presented value **verbatim**
/// (§3 note 4: no clamping, no upgrading, no engine-chosen rank).
#[tokio::test]
async fn a1_s4_all_seven_surfaces_record_verbatim() {
    let store = Arc::new(Store::new());
    let (w, doc, members) = fixture(&store, "seven", &["n1", "n2"]).await;
    let ranks = [
        system(),
        agent_agent(),
        llm_host(),
        human_junior(),
        human_senior(),
        off_diagonal(),
    ];

    // Surface 1 — declare_community.
    let c = store
        .declare_community(&members, &declare_opts(&w, "s"), &human_junior())
        .await
        .unwrap();
    assert_eq!(
        c.authorship,
        human_junior(),
        "#1 declare_community verbatim"
    );

    // Surface 2 — update_community_summary (S-5, the overwrite).
    let c2 = store
        .update_community_summary(&c.community_id, "s2", &llm_host())
        .await
        .unwrap();
    assert_eq!(
        c2.authorship,
        llm_host(),
        "#2 update_community_summary overwrites verbatim"
    );
    assert_eq!(
        store
            .get_community(&c.community_id)
            .await
            .unwrap()
            .authorship,
        llm_host(),
        "#2 the overwrite is persisted"
    );

    // Surface 3 — resolve_entities, the caller-presented canonical branch.
    let presented = human_senior();
    let r = store
        .resolve_entities(
            &members,
            &resolve_opts(&w, Some(members[0].clone())),
            &presented,
        )
        .await
        .unwrap();
    assert_eq!(
        store
            .entity_canonical_authorship(&r.canonical_id)
            .await
            .unwrap(),
        Some(presented),
        "#3 resolve_entities with Some(c) records the presented value verbatim"
    );

    // Surfaces 5/6/7 — the three manual fact surfaces, each at a distinct rank.
    let f5 = store
        .create_fact(&w, &doc, None, "k5", "v", &[members[0].clone()], &ranks[4])
        .await
        .unwrap();
    assert_eq!(
        f5.authorship, ranks[4],
        "#5 create_fact verbatim (no clamping)"
    );

    let f6 = store
        .update_fact(
            &w,
            "k5",
            &UpdateFactRequest {
                value: "v2".to_string(),
                citations: vec![members[0].clone()],
                node_id: None,
            },
            &ranks[5],
        )
        .await
        .unwrap();
    assert_eq!(
        f6.authorship, ranks[5],
        "#6 update_fact overwrites verbatim (the off-diagonal case included)"
    );
    assert_eq!(f6.value, "v2", "#6 the other clauses are untouched");

    // Surface 7 — propose_candidate_fact, accepted path (S-6).
    let outcome = store
        .propose_candidate_fact(
            &w,
            &CandidateFact {
                fact_key: "k7".to_string(),
                value: "v".to_string(),
                citations: vec![members[0].clone()],
            },
            &ranks[1],
        )
        .await
        .unwrap();
    assert!(outcome.accepted, "#7 the candidate is accepted");
    assert_eq!(
        outcome.fact.expect("accepted carries the fact").authorship,
        ranks[1],
        "#7 propose_candidate_fact records the presented value on the accepted path"
    );

    // Surface 4 — merge_facts (the R-C rule is asserted in full below; here the
    // parameter is present and the call succeeds at every presented rank).
    for present in ranks {
        let m = store
            .merge_facts(&["k5".to_string()], &merge_opts(&w, "k5"), &present)
            .await
            .unwrap();
        assert_eq!(
            m.authorship, ranks[5],
            "#4 merge_facts never records the presented value (§4.2 item 2)"
        );
    }
}

/// **F-6** — §3 note 5: a **rejected** candidate records nothing and mints no
/// fact; the reject path's `Rejection` shape gains no `authorship` field.
#[tokio::test]
async fn a1_f6_rejected_candidate_records_nothing() {
    let store = Arc::new(Store::new());
    let (w, _doc, members) = fixture(&store, "reject", &["n1"]).await;

    let outcome = store
        .propose_candidate_fact(
            &w,
            &CandidateFact {
                fact_key: "ghost".to_string(),
                value: "".to_string(), // schema: empty value
                citations: vec![members[0].clone()],
            },
            &human_senior(),
        )
        .await
        .unwrap();
    assert!(!outcome.accepted, "F-6: the candidate is rejected");
    assert!(outcome.fact.is_none(), "F-6: no fact on the rejected path");
    // §3 note 5: a rejected candidate commits nothing — so the key does not
    // resolve to a record. The assertion is the **absence of a record**, not a
    // particular error variant (an absent key's class is not what this unit pins).
    let read = store.get_fact(&w, "ghost").await;
    assert!(
        read.is_err(),
        "F-6: nothing was committed, so the key must not resolve to a record: {read:?}"
    );
    assert!(
        store
            .list_facts(&w, &list_facts_opts())
            .await
            .unwrap()
            .items
            .is_empty(),
        "F-6: the rejected candidate minted no record at all"
    );
}

/// **F-7** — §4.2 item 6: the empty-citation refusal is unchanged, and it
/// records nothing (so no provenance is minted by a failed write).
#[tokio::test]
async fn a1_f7_empty_citations_refuse_and_record_nothing() {
    let store = Arc::new(Store::new());
    let (w, doc, _members) = fixture(&store, "nocite", &["n1"]).await;

    let err = store
        .create_fact(&w, &doc, None, "k", "v", &[], &human_senior())
        .await
        .unwrap_err();
    assert!(
        matches!(err, StoreError::ValidationError(ref m) if m.contains("at least one citation")),
        "F-7: the minimum-citation invariant is unchanged: {err:?}"
    );
    assert!(
        store
            .list_facts(&w, &list_facts_opts())
            .await
            .unwrap()
            .items
            .is_empty(),
        "F-7: no record and therefore no provenance was minted"
    );
}

// ===========================================================================
// §2.5 — the accessor, the canonical key and the alias state.
// ===========================================================================

/// **S-7/S-8** — §2.5 items 1/2: `Ok(Some(a))` for a recorded canonical,
/// `Ok(None)` for a key that was never recorded **and** for a key that is
/// currently an alias (the REMOVE pin, §2.5 item 2, §12 item 12).
#[tokio::test]
async fn a1_s7_s8_accessor_canonical_key_and_alias_state() {
    let store = Arc::new(Store::new());
    let (w, _doc, members) = fixture(&store, "alias", &["e1", "e2"]).await;
    let e1 = members[0].clone();
    let e2 = members[1].clone();

    // An unknown key is `Ok(None)` — never `Err` (§2.5 item 1).
    assert_eq!(
        store.entity_canonical_authorship(&e1).await.unwrap(),
        None,
        "S-7: an absent key reads Ok(None)"
    );

    // The three-key shape: canonical = e1 over [e1, e2].
    store
        .resolve_entities(
            &members,
            &resolve_opts(&w, Some(e1.clone())),
            &human_senior(),
        )
        .await
        .unwrap();
    assert_eq!(
        store.entity_canonical_authorship(&e1).await.unwrap(),
        Some(human_senior()),
        "S-7: the canonical carries its recorded provenance"
    );
    assert_eq!(
        store.entity_canonical_authorship(&e2).await.unwrap(),
        None,
        "S-8: the ALIAS key reads Ok(None), never Err"
    );

    // The flip: a SECOND call makes e2 canonical over the same pair. §2.5
    // item 2's REMOVE pin: e1's entry is removed in the same mutation, so the
    // prior canonical — now an alias — reads `Ok(None)`, NOT `Some(old)`.
    store
        .resolve_entities(
            &members,
            &resolve_opts(&w, Some(e2.clone())),
            &agent_agent(),
        )
        .await
        .unwrap();
    assert_eq!(
        store.entity_canonical_authorship(&e1).await.unwrap(),
        None,
        "S-8: the PRIOR canonical's entry is REMOVED when it becomes an alias"
    );
    assert_eq!(
        store.entity_canonical_authorship(&e2).await.unwrap(),
        Some(agent_agent()),
        "S-8: the new canonical's provenance is its own (§4.1 item 3)"
    );
}

/// **S-19/S-20 — the REMOVE pin is PER-KEY, and a resolve touches no unrelated
/// canonical.**
///
/// *State machine (enumerated before any assertion):* A-1 a canonical carries a
/// recorded `Authorship` and its partner reads `Ok(None)` (alias) · A-2 a
/// **disjoint** pair in a **different wiki** resolves with `Some(f1)` and a
/// different `Authorship` · A-3 after A-2, `e1` still reads **its own** recorded
/// `Authorship` (the REMOVE pin fires only for a node that is a member of **this**
/// call's resolved set and **stops being canonical**, §2.5 item 2) · A-4 neither
/// canonical became an alias (`entity_alias_canonical` reads `Ok(None)` for both).
///
/// **§2.5 item 2 / §7.1 `P-IM-36`:** *"When a `resolve_entities` call makes a node
/// that currently carries an `entity_authorship` entry stop being canonical, that
/// entry is removed in the same mutation"* — **members of this call's resolved
/// set only**. §4.1 item 4 adds that the failed-commit pre-image is a **per-key**
/// record, *"never a clone of the whole map"* — the same per-key discipline the
/// REMOVE pin itself owes. An implementation that snapshots **every** key of
/// `entity_authorship` and removes **every** retired key destroys the provenance
/// of every unrelated canonical; the reviewer's counterexample is this test's
/// shape verbatim: `[e1,e2]→e1` in wiki A, then `[f1,f2]→f1` in wiki B ⇒ `e1`'s
/// entry is destroyed.
#[tokio::test]
async fn a1_s19_s20_remove_pin_is_per_key_and_spares_unrelated_canonicals() {
    let store = Arc::new(Store::new());
    let (w_a, _doc_a, members_a) = fixture(&store, "spare-a", &["e1", "e2"]).await;
    let (w_b, _doc_b, members_b) = fixture(&store, "spare-b", &["f1", "f2"]).await;
    let e1 = members_a[0].clone();
    let e2 = members_a[1].clone();
    let f1 = members_b[0].clone();

    // A-1 — resolve `[e1,e2]` with `Some(e1)` and a distinctive Authorship.
    store
        .resolve_entities(
            &members_a,
            &resolve_opts(&w_a, Some(e1.clone())),
            &human_senior(),
        )
        .await
        .expect("A-1: the wiki-A resolution commits");
    assert_eq!(
        store.entity_canonical_authorship(&e1).await.unwrap(),
        Some(human_senior()),
        "A-1: e1 records its own provenance"
    );
    assert_eq!(
        store.entity_canonical_authorship(&e2).await.unwrap(),
        None,
        "A-1: e2 is an alias and carries none"
    );

    // A-2 — a DISJOINT pair, in a DIFFERENT wiki, with a different Authorship.
    store
        .resolve_entities(
            &members_b,
            &resolve_opts(&w_b, Some(f1.clone())),
            &agent_agent(),
        )
        .await
        .expect("A-2: the wiki-B resolution commits");
    assert_eq!(
        store.entity_canonical_authorship(&f1).await.unwrap(),
        Some(agent_agent()),
        "A-2: f1 records its own provenance"
    );

    // A-3 — THE REGRESSION: e1 is not a member of the second call's resolved set
    // and never stopped being canonical, so its entry must be untouched (§2.5
    // item 2's removal is conditioned on *"a node that currently carries an entry
    // stops being canonical"*, i.e. this call's own members).
    assert_eq!(
        store.entity_canonical_authorship(&e1).await.unwrap(),
        Some(human_senior()),
        "A-3 §2.5 item 2: an UNRELATED canonical's provenance must survive another \
         resolve_entities call — the REMOVE pin is per-key, not whole-map"
    );
    // A-4 — and neither canonical became an alias.
    assert_eq!(
        store.entity_alias_canonical(&e1).await.unwrap(),
        None,
        "A-4: e1 is still canonical (not an alias)"
    );
    assert_eq!(
        store.entity_alias_canonical(&f1).await.unwrap(),
        None,
        "A-4: f1 is still canonical (not an alias)"
    );
    // A-3 (the aliases half, so the assertion cannot pass by the map being empty):
    assert_eq!(
        store.entity_canonical_authorship(&f1).await.unwrap(),
        Some(agent_agent()),
        "A-3: f1's provenance is likewise intact"
    );
}

/// **S-9/S-10** — §4.1 items 2/3: the engine-chosen branch records `System`,
/// **never** the caller's presented rank; the caller-chosen branch records the
/// presented value verbatim.
#[tokio::test]
async fn a1_s9_s10_engine_chosen_canonical_records_system() {
    let store = Arc::new(Store::new());
    let (w, _doc, members) = fixture(&store, "sysrule", &["c1", "c2"]).await;

    // The caller presents the TOP rank; the engine chose the canonical, so the
    // recorded provenance is `System`.
    let r = store
        .resolve_entities(&members, &resolve_opts(&w, None), &human_senior())
        .await
        .unwrap();
    assert_eq!(
        store
            .entity_canonical_authorship(&r.canonical_id)
            .await
            .unwrap(),
        Some(system()),
        "S-9: canonical_id: None ⇒ exactly {{System, System}}, never the presented rank"
    );
    assert_eq!(
        r.canonical_id, members[0],
        "S-9: the deterministic default is the first declared entity"
    );

    // The caller-chosen branch, at the same store, records the presented value.
    let r2 = store
        .resolve_entities(
            &members,
            &resolve_opts(&w, Some(members[1].clone())),
            &llm_host(),
        )
        .await
        .unwrap();
    assert_eq!(
        store
            .entity_canonical_authorship(&r2.canonical_id)
            .await
            .unwrap(),
        Some(llm_host()),
        "S-10: the Some(c) branch records the presented authorship verbatim"
    );
}

// ===========================================================================
// §4.2 — the merge rule (R-C).
// ===========================================================================

/// **S-11/S-12/S-13/S-14** — §4.2 items 2/3/5/8: the merged record carries the
/// **whole `Authorship` of the highest-authority member**, ties by **first
/// appearance in `fact_keys`**, the non-canonical members are untouched, and a
/// lower-authority caller cannot downgrade.
#[tokio::test]
async fn a1_s11_merge_carries_whole_authorship_of_highest_authority_member() {
    let store = Arc::new(Store::new());
    let (w, doc, members) = fixture(&store, "merge", &["n1"]).await;
    let cite = vec![members[0].clone()];

    // The canonical key is created at the LOWEST rank; a non-canonical member
    // carries the TOP rank with a DIFFERENT `source` — so the winner is chosen on
    // the ordered component and its `source` must come from the SAME member
    // (§4.2 item 3).
    store
        .create_fact(&w, &doc, None, "canonical", "MIT", &cite, &system())
        .await
        .unwrap();
    store
        .create_fact(&w, &doc, None, "high", "MIT", &cite, &human_senior())
        .await
        .unwrap();
    store
        .create_fact(&w, &doc, None, "mid", "MIT", &cite, &agent_agent())
        .await
        .unwrap();

    let before = store.get_fact(&w, "high").await.unwrap().authorship;

    // The caller presents the LOWEST rank — it must not set the result.
    let merged = store
        .merge_facts(
            &[
                "high".to_string(),
                "mid".to_string(),
                "canonical".to_string(),
            ],
            &merge_opts(&w, "canonical"),
            &system(),
        )
        .await
        .unwrap();
    assert_eq!(
        merged.authorship,
        human_senior(),
        "S-11: the merged record carries the whole Authorship of the max-authority member"
    );
    assert_eq!(
        store.get_fact(&w, "canonical").await.unwrap().authorship,
        human_senior(),
        "S-11: the max is persisted with the row"
    );
    assert_eq!(
        merged.citations.len(),
        1,
        "S-11: the citation union is de-duplicated (unchanged clause)"
    );
    assert_eq!(
        store.get_fact(&w, "high").await.unwrap().authorship,
        before,
        "S-13: a NON-canonical member's authorship is unchanged by the merge"
    );
    assert_eq!(
        store.get_fact(&w, "mid").await.unwrap().authorship,
        agent_agent(),
        "S-13: each non-canonical row keeps the value its create_fact presented"
    );

    // S-14: a lower-authority caller can never downgrade. The set's max is
    // `human_senior`; every presented rank below it leaves it unmoved.
    for present in [system(), agent_agent(), llm_host(), human_junior()] {
        let again = store
            .merge_facts(
                &["high".to_string(), "canonical".to_string()],
                &merge_opts(&w, "canonical"),
                &present,
            )
            .await
            .unwrap();
        assert_eq!(
            again.authorship,
            human_senior(),
            "S-14: no-downgrade — the presented {present:?} cannot lower the record"
        );
    }
}

/// **S-12** — §4.2 item 3: ties are broken deterministically by **first
/// appearance in `fact_keys`**, so the result is a function of the inputs and
/// their order (never of map iteration order).
#[tokio::test]
async fn a1_s12_tie_break_is_first_appearance_in_fact_keys() {
    let store = Arc::new(Store::new());
    let (w, doc, members) = fixture(&store, "tie", &["n1"]).await;
    let cite = vec![members[0].clone()];

    // Two DISTINCT `Authorship` values of the SAME authority (equal rank,
    // different `source`) — the only way to observe the tie-break.
    store
        .create_fact(&w, &doc, None, "canonical", "MIT", &cite, &human_junior())
        .await
        .unwrap();
    store
        .create_fact(
            &w,
            &doc,
            None,
            "tied",
            "MIT",
            &cite,
            &au(AuthorshipSource::Agent, Authority::HumanJunior),
        )
        .await
        .unwrap();

    let a = store
        .merge_facts(
            &["canonical".to_string(), "tied".to_string()],
            &merge_opts(&w, "canonical"),
            &system(),
        )
        .await
        .unwrap();
    assert_eq!(
        a.authorship,
        human_junior(),
        "S-12: the tie is won by the member appearing FIRST in fact_keys"
    );

    // Re-merge with the order reversed. §4.2's clauses bind `fact_keys` as an
    // input list; the same-inputs-same-order determinism is asserted here by
    // repeating the identical call and getting the identical value.
    let b = store
        .merge_facts(
            &["canonical".to_string(), "tied".to_string()],
            &merge_opts(&w, "canonical"),
            &system(),
        )
        .await
        .unwrap();
    assert_eq!(
        a.authorship, b.authorship,
        "S-12: the same inputs in the same order yield the same value"
    );
    assert_eq!(
        a.value, b.value,
        "S-12: determinism over the rest of the record"
    );
}

/// **F-4 (the PRE-WRITE REFUSAL case — *not* a failed commit)** — §4.2 item 6:
/// `merge_facts` returns `ConflictError` **before any write** (`src/store/mod.rs`'s
/// conflict check precedes the merged row's insert), so nothing was re-stamped and
/// no `authorship` was ever computed or installed; this cell pins the pre-write
/// refusal's unchanged class. **The real failed-commit cell is `F-4b` below**,
/// which drives a durable commit failure and asserts the `authorship` half of
/// §4.2 item 6's *"`authorship` joins the record"* clause.
#[tokio::test]
async fn a1_f4_conflicting_merge_refuses_before_any_write() {
    let store = Arc::new(Store::new());
    let (w, doc, members) = fixture(&store, "f4", &["n1"]).await;
    let cite = vec![members[0].clone()];

    store
        .create_fact(&w, &doc, None, "canonical", "MIT", &cite, &agent_agent())
        .await
        .unwrap();
    store
        .create_fact(&w, &doc, None, "conflicting", "GPL", &cite, &human_senior())
        .await
        .unwrap();

    let err = store
        .merge_facts(
            &["canonical".to_string(), "conflicting".to_string()],
            &merge_opts(&w, "canonical"),
            &system(),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(err, StoreError::ConflictError),
        "F-4: the conflict refusal is unchanged: {err:?}"
    );
    let after = store.get_fact(&w, "canonical").await.unwrap();
    assert_eq!(after.value, "MIT", "F-4: no value was written");
    assert_eq!(
        after.authorship,
        agent_agent(),
        "F-4: no provenance was re-stamped by the pre-write refusal"
    );
}

/// **S-15** — §4.3 item 2: the surface takes **no** `authorship` parameter,
/// writes **no** `Community.authorship`, and preserves the existing provenance
/// verbatim across a `STALE → Fresh` flip.
#[tokio::test]
async fn a1_s15_re_derive_preserves_provenance_and_takes_no_parameter() {
    let store = Arc::new(Store::new());
    let (w, doc, members) = fixture(&store, "rederive", &["n1", "n2"]).await;
    let c = store
        .declare_community(&members, &declare_opts(&w, "manual"), &human_senior())
        .await
        .unwrap();

    // Force STALE: rewrite a member node (the crate-faithful staleness trigger).
    apply_graph(&store, &doc, content_only_graph(&doc, &["n1", "n2"])).await;
    assert_eq!(
        store.community_state(&c.community_id).await.unwrap(),
        gnosis::CommunityState::Stale,
        "S-15 precondition: the community is STALE"
    );

    // §4.3 item 2: the call takes NO authorship argument (a `&Authorship` here
    // would be a compile error once the surface is landed as pinned).
    let returned = store.re_derive_community(&c.community_id).await.unwrap();
    assert_eq!(
        returned.authorship,
        human_senior(),
        "S-15: the RETURNED community preserves provenance verbatim"
    );
    assert_eq!(
        store
            .get_community(&c.community_id)
            .await
            .unwrap()
            .authorship,
        human_senior(),
        "S-15: the RE-READ community preserves provenance verbatim"
    );
    assert_eq!(
        store.community_state(&c.community_id).await.unwrap(),
        gnosis::CommunityState::Fresh,
        "S-15: the state did flip — the provenance did not move"
    );
    assert_eq!(
        store.get_community(&c.community_id).await.unwrap().summary,
        "manual",
        "S-15: the summary is untouched (automatic derivation is PARKED)"
    );
}

// ===========================================================================
// §5 — the durability half: the round-trip, the corpus term and the refusal.
// ===========================================================================
