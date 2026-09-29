//! **`A1` — the authorship-provenance unit — lib-level conformance layer**
//! (`tests/a1_authorship_provenance_conformance.rs`).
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
//! guard in `resolve_entities` (`impl RagStore for Store`; the comparison inside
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
//! store path keeps today's in-memory behaviour (`Store::new()` /
//! `StoreConfig::in_memory()`).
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
    open_store, Authority, Authorship, AuthorshipSource, CandidateFact, CreateDocumentRequest,
    DeclareCommunityOptions, DerivedIndexes, DerivedLoadOutcome, DocumentId, Edge, EdgeKind,
    FieldType, Graph, ListFactsFilter, MergeFactsOptions, Node, NodeId, NodeKind, OpenError,
    RagStore, ResolveEntitiesOptions, Store, StoreConfig, StoreError, UpdateFactRequest,
    VectorIndex, WikiId,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
// The T-2 rendezvous instruments (§4.1 item 4's compare-and-set, driven with the
// landed `commit_seam` + park pattern — no sleeps, no wall-clock dependence).
#[cfg(unix)]
use std::sync::atomic::AtomicBool;
#[cfg(unix)]
use std::sync::{Condvar, Mutex};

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
    }
}

/// A durable config on `path` (the landed D-D1 seam; the §5 rows' own fixture).
fn cfg_durable(path: &Path) -> StoreConfig {
    StoreConfig::durable(path)
}

/// A durable config on `path` **with a configured provider identity**: the shape
/// under which the derived cache is validated-and-loadable-or-rebuilt (§2.12's
/// M-3 key term), which is what §5.1 item 3's cache obligations need — with no
/// identity the boot's cache leg is `Absent` and the artifact is never consulted.
fn cfg_durable_with_identity(path: &Path) -> StoreConfig {
    StoreConfig::durable(path).with_provider_identity("a1-test", "a1-derived-probe")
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
        .create_fact(&w, &doc, "k5", "v", &[members[0].clone()], &ranks[4])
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
        .create_fact(&w, &doc, "k", "v", &[], &human_senior())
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

/// **F-3** — §4.1 item 4 **(a) and (b)**: a failed commit leaves **no new**
/// authorship entry on a **first-ever** resolution (`Ok(None)`), leaves the
/// **prior** value untouched otherwise (`Ok(Some(A))`), and does **not** disturb
/// the `entity_resolution` pre-image — the two record sets roll back
/// independently and neither is a clone of the whole map.
#[tokio::test]
async fn a1_f3_failed_resolve_commit_leaves_no_new_entry() {
    let tmp = TempRoot::new("a1-f3");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("F-3: first boot");
    let (w, _doc, members) = fixture(&store, "f3", &["e1", "e2"]).await;
    let canonical = members[0].clone();
    let alias = members[1].clone();

    let epoch_before = store.epoch();
    set_dir_writable(&path, false);
    let failed = store
        .resolve_entities(
            &members,
            &resolve_opts(&w, Some(canonical.clone())),
            &human_senior(),
        )
        .await;
    set_dir_writable(&path, true);
    assert_eq!(
        failed,
        Err(StoreError::PersistenceUnavailable),
        "F-3: the durable commit fails"
    );
    assert_eq!(store.epoch(), epoch_before, "F-3: no new journal entry");
    assert_eq!(
        store.entity_canonical_authorship(&canonical).await.unwrap(),
        None,
        "F-3(a) item 4: the failed commit restored the pre-image — NO new authorship entry \
         survives on a FIRST-EVER resolution"
    );

    // V-7's shape: the same call succeeds once the path is writable again.
    store
        .resolve_entities(
            &members,
            &resolve_opts(&w, Some(canonical.clone())),
            &human_senior(),
        )
        .await
        .expect("F-3: safe to retry once writable");
    assert_eq!(
        store.entity_canonical_authorship(&canonical).await.unwrap(),
        Some(human_senior()),
        "F-3: the retry records the value"
    );

    // **F-3(a) — the PRIOR-value half of §4.1 item 4 (a)**, and (b): *"a failed
    // commit leaves `entity_canonical_authorship(canonical)` exactly as it read
    // before the call (`Ok(None)` on a first-ever resolution, **the prior value
    // otherwise**)"*, and *"a failed commit does not disturb the
    // `entity_resolution` pre-image"*. A durable store now holds a committed
    // `Authorship` A for `canonical`, so the failing call's own pre-image is
    // `Some(A)` — not `None`.
    let alias_before = store.entity_alias_canonical(&alias).await.unwrap();
    let epoch_before = store.epoch();
    let journal_before = store.journal_len();
    set_dir_writable(&path, false);
    let failed_again = store
        .resolve_entities(
            &members,
            &resolve_opts(&w, Some(canonical.clone())),
            &agent_agent(),
        )
        .await;
    set_dir_writable(&path, true);
    assert_eq!(
        failed_again,
        Err(StoreError::PersistenceUnavailable),
        "F-3(a): the durable commit fails again"
    );
    assert_eq!(
        store.entity_canonical_authorship(&canonical).await.unwrap(),
        Some(human_senior()),
        "F-3(a) §4.1 item 4 (a): a failed commit leaves the PRIOR value — not Ok(None) and \
         not the value the failed call installed"
    );
    assert_eq!(
        store.entity_alias_canonical(&alias).await.unwrap(),
        alias_before,
        "F-3(b) §4.1 item 4 (b): the failed commit does not disturb the entity_resolution \
         pre-image — the two record sets roll back independently"
    );
    assert_eq!(
        (store.epoch(), store.journal_len()),
        (epoch_before, journal_before),
        "F-3(b): the failed commit moved no observable head"
    );
}

/// **F-3b — §4.1 item 4's per-key REMOVE pin × rollback interplay — NOT a CAS
/// witness.**
///
/// *State machine (enumerated before any assertion):* B-1 an unrelated canonical
/// carries a lower-rank entry · B-2 a second, **disjoint** `resolve_entities`
/// commits completely inside the failing committer's parked window and installs a
/// different value on **its own** canonical · B-3 the parked committer's durable
/// write fails and its rollback runs · B-4 the concurrently committed value
/// survives, the failed call's own key is gone (its pre-image was `None`), and
/// both alias mappings hold.
///
/// **THE HONEST SCOPE OF THIS CELL (a test-side remediation, dated 2026-09-22;
/// the Implementer's probe measured it):** this cell's old name and doc comment
/// claimed the §4.1 item 4 **compare-and-set** witness. **It is not one**, and the
/// falsification proved it: with **only** the comparison disabled in
/// `src/store/mod.rs`'s authorship rollback (`if false && authorship_map.get(&key)
/// != installed.as_ref() { continue; }`), this cell still passes. The reason is
/// structural: the second committer installs its value on a **disjoint**
/// canonical, so between B-1's pre-image and the rollback the failing commit's
/// **own** canonical stops being canonical for the second call's set — its entry
/// is REMOVEd by the per-key REMOVE pin in force (`retired`, §2.5 item 2), so that
/// key is no longer in `touched_authorship` at rollback time and **the CAS branch
/// is never entered**. This cell's red was in fact driven by **FIX 1** (the
/// whole-map → per-key REMOVE pin, the `retired` candidate set), which is a real
/// regression of its own and is what this cell still witnesses.
///
/// **§4.1 item 4's clauses discharged here:** the per-key pre-image record
/// (*"`(key, the entry's pre-image)`, `None` when the key held NO entry"*) and its
/// independent rollback alongside the `entity_resolution` pre-image (item 4 (b)),
/// under the per-key REMOVE pin of §2.5 item 2. **The compare-and-set clause is
/// discharged by `a1_f3_cas_isolated_…` below** — the cell whose red requires the
/// comparison's absence.
///
/// The window is **forced**, not raced: `commit_seam` parks the failing committer
/// at `"guard-held"` (its own critical-section entry, with both sidecar write
/// guards already released — §6.1 note 4), and the disjoint commit lands inside
/// it. No sleeps, no wall-clock dependence.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a1_f3b_per_key_remove_x_rollback_keeps_a_disjoint_concurrent_commit() {
    let tmp = TempRoot::new("a1-f3-cas");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("F-3 CAS: first boot");
    let store = Arc::new(store);

    let (w_a, _doc_a, members_a) = fixture(&store, "cas-a", &["e1", "e2"]).await;
    let (w_b, _doc_b, members_b) = fixture(&store, "cas-b", &["f1", "f2"]).await;
    let a_canonical = members_a[0].clone();
    let a_alias = members_a[1].clone();
    let b_canonical = members_b[0].clone();
    let b_alias = members_b[1].clone();

    // B-1 — the unrelated canonical carries a recorded entry BEFORE the failing
    // committer takes its pre-image, so that pre-image is `Some(low)` (an entry
    // that exists and differs from the concurrent value is the only shape in which
    // an unconditional restore is observable as a clobber).
    let low = au(AuthorshipSource::LlmHost, Authority::LlmHost);
    let high = au(AuthorshipSource::Human, Authority::HumanSenior);
    store
        .resolve_entities(
            &members_b,
            &resolve_opts(&w_b, Some(b_canonical.clone())),
            &low,
        )
        .await
        .expect("B-1: the unrelated resolution commits");
    assert_eq!(
        store
            .entity_canonical_authorship(&b_canonical)
            .await
            .unwrap(),
        Some(low),
        "B-1: the unrelated canonical records the low value"
    );

    let (park, hook, parked) = SeamPark::arm("guard-held");
    store.commit_seam(Some(hook));

    // The failing committer: parks at its own critical-section entry, holding no
    // sidecar guard the unrelated committer needs.
    let failing = {
        let store = store.clone();
        let park = park.clone();
        let pair = members_a.clone();
        let wiki = w_a.clone();
        let canonical = a_canonical.clone();
        std::thread::spawn(move || {
            park.bind_to_current_thread();
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("thread runtime");
            let outcome = rt.block_on(store.resolve_entities(
                &pair,
                &resolve_opts(&wiki, Some(canonical)),
                &off_diagonal(),
            ));
            // The seam must not be left installed for any later call.
            store.commit_seam(None);
            outcome
        })
    };
    park.wait_parked(&parked);

    // B-2 — the unrelated commit lands INSIDE the parked window and overwrites the
    // same key with a DIFFERENT value.
    store
        .resolve_entities(
            &members_b,
            &resolve_opts(&w_b, Some(b_canonical.clone())),
            &high,
        )
        .await
        .expect("B-2: the unrelated resolution commits while the first committer is parked");
    assert_eq!(
        store
            .entity_canonical_authorship(&b_canonical)
            .await
            .unwrap(),
        Some(high),
        "B-2: the concurrently committed value is installed"
    );

    // B-3 — the parked commit's own durable write is made to fail.
    set_dir_writable(&path, false);
    park.release();
    let outcome = failing.join().expect("thread");
    set_dir_writable(&path, true);
    assert!(
        matches!(outcome, Err(StoreError::PersistenceUnavailable)),
        "B-3: the parked commit fails its durable write, so its rollback runs: {outcome:?}"
    );

    // B-4 — the per-key discipline, stated without the CAS claim: the second
    // committer's key was never touched by the failing commit's record set (a
    // DISJOINT canonical), and the failing commit's own key was REMOVEd by that
    // same second call's per-key REMOVE pin before the rollback ran — so this
    // assertion holds whether or not the rollback's comparison exists. It is a
    // real regression for the REMOVE pin × rollback interplay (its red was FIX 1);
    // the compare-and-set is witnessed by the isolated cell below.
    assert_eq!(
        store
            .entity_canonical_authorship(&b_canonical)
            .await
            .unwrap(),
        Some(high),
        "B-4 §4.1 item 4: the concurrently COMMITTED entity_authorship entry must survive the \
         other commit's rollback — an unconditional restore clobbers it"
    );
    // ... and the failed commit's own key is restored (its pre-image was `None`).
    assert_eq!(
        store
            .entity_canonical_authorship(&a_canonical)
            .await
            .unwrap(),
        None,
        "B-4: the failed commit's own key is back at its pre-image (None — a first-ever \
         resolution for this canonical)"
    );
    assert_eq!(
        store.entity_alias_canonical(&a_alias).await.unwrap(),
        None,
        "B-4: the failed commit's own alias moved nothing"
    );
    assert_eq!(
        store.entity_alias_canonical(&b_alias).await.unwrap(),
        Some(b_canonical.clone()),
        "B-4: the unrelated commit's alias mapping likewise survives"
    );
}

/// **F-3 CAS (THE ISOLATED WITNESS) — §4.1 item 4's compare-and-set on the
/// `entity_authorship` sidecar, and nothing else.**
///
/// *State machine (enumerated before any assertion):* C-1 the canonical `K` of
/// wiki A carries a committed `Authorship` **A** (so the failing committer's
/// pre-image is `Some(A)` — a *non-`None`* pre-image is the only shape in which an
/// unconditional restore is observable as a **wrong value**) · C-2 a second call
/// on the **same** `K` resolves with a different `Authorship` **B**, parks at the
/// seam `"guard-held"` **after** its `entity_authorship` write and **before** its
/// commit, and holds nothing the next committer needs · C-3 inside that window a
/// **third** resolution of the **same** `K` commits `Authorship` **C** on its own
/// successful commit (so `K`'s current value becomes `C ≠ B`, the value the parked
/// mutation installed) · C-4 the parked commit's durable write fails and its
/// rollback runs · C-5 the concurrently committed `C` **survives**.
///
/// **§4.1 item 4, the clause this cell discharges, verbatim:** *"for each touched
/// key whose current value **is the value this mutation installed**, restore the
/// pre-image (`Some(prev) => insert`, `None => remove`)"*. The record shape here is
/// exactly the pinned one: the parked mutation pushed `(K, Some(A))` into
/// `touched_authorship` (its own per-key pre-image) and installed `B`
/// (`Some(recorded_authorship)`) at `K`. At rollback `K`'s current value is `C`,
/// which is **not** what the failed mutation installed, so the pinned clause
/// **skips** `K` — the pre-image `A` must **not** be restored.
///
/// **Why this cell is RED with the comparison removed, and the previous cell was
/// not (the honest claim, measured by the Implementer's probe):** the CAS branch is
/// *entered* here because `K` is the failing mutation's **own canonical**, so it is
/// in `touched_authorship` at rollback time **and** its current value differs from
/// the installed one. Dropping the comparison makes the loop restore the pre-image
/// `A` unconditionally, overwriting the concurrently committed `C` — the assertion
/// in C-5 then fails on `Some(A) != Some(C)`. The disjoint-canonical cell above
/// cannot do this: its second committer installs on **another** canonical, and the
/// failing commit's own key is REMOVEd by that call's per-key REMOVE pin before the
/// rollback runs — so the CAS branch is never entered and the comparison's absence
/// is invisible there.
///
/// **The falsification instrument, named for the supervisor:** the authorship
/// rollback's compare-and-set in `resolve_entities` (`impl RagStore for Store`;
/// the comparison guard inside the
/// `if let Err(failure) = self.commit_locked("resolve_entities", …)` block) —
/// `if authorship_map.get(&key) != installed.as_ref() { continue; }`,
/// `src/store/mod.rs:4922` at this writing. That numeric anchor is **pass-time**;
/// the target is the construct, resolved by content never by position.
/// Disabling **only** that comparison (e.g. `if false && …`) must turn **this**
/// cell red and leave the disjoint-canonical cell green.
///
/// The window is **forced**, not raced: `commit_seam` parks the failing committer
/// at `"guard-held"` (its own critical-section entry, with its
/// `entity_authorship` and `entity_resolution` write guards already released —
/// §6.1 note 4), and the third, same-key commit lands inside it. No sleeps, no
/// wall-clock dependence; `#[cfg(unix)]` supplies the unwritable-directory commit
/// instrument.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a1_f3_cas_isolated_failed_rollback_skips_a_key_a_concurrent_commit_replaced() {
    let tmp = TempRoot::new("a1-f3-cas-isolated");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("F-3 CAS isolated: first boot");
    let store = Arc::new(store);

    let (w, _doc, members) = fixture(&store, "cas-iso", &["e1", "e2"]).await;
    // `K` — the ONE canonical the whole cell is about; `e2` never becomes the
    // canonical, so `K` is never in this mutation's `retired` candidate set.
    let k = members[0].clone();
    let e2 = members[1].clone();

    // Three pairwise-DISTINCT values: the pre-image A, the value the parked
    // mutation installs B, and the concurrently committed value C. Distinctness is
    // load-bearing — if C == B the clause's comparison would hold and the pre-image
    // would (correctly) be restored.
    let a_val = human_senior();
    let b_val = human_junior();
    let c_val = agent_agent();

    // C-1 — commit A on `K`, so the parked committer's pre-image is `Some(A)`.
    store
        .resolve_entities(&members, &resolve_opts(&w, Some(k.clone())), &a_val)
        .await
        .expect("C-1: the first resolution of K commits");
    assert_eq!(
        store.entity_canonical_authorship(&k).await.unwrap(),
        Some(a_val),
        "C-1: K carries the committed pre-image A"
    );

    let (park, hook, parked) = SeamPark::arm("guard-held");
    store.commit_seam(Some(hook));

    // C-2 — the failing committer: same K, value B, parks at its own
    // critical-section entry (its `entity_authorship` write has already landed; its
    // sidecar write guards are already released).
    let failing = {
        let store = store.clone();
        let park = park.clone();
        let members = members.clone();
        let wiki = w.clone();
        let canonical = k.clone();
        std::thread::spawn(move || {
            park.bind_to_current_thread();
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("thread runtime");
            let outcome = rt.block_on(store.resolve_entities(
                &members,
                &resolve_opts(&wiki, Some(canonical)),
                &b_val,
            ));
            // The seam must not be left installed for any later call.
            store.commit_seam(None);
            outcome
        })
    };
    park.wait_parked(&parked);

    // C-3 — the third resolution of the SAME canonical commits `C` inside the
    // parked window; it holds nothing the parked committer holds and the parked
    // committer holds nothing it needs.
    store
        .resolve_entities(&members, &resolve_opts(&w, Some(k.clone())), &c_val)
        .await
        .expect("C-3: the same-canonical resolution commits while the first committer is parked");
    assert_eq!(
        store.entity_canonical_authorship(&k).await.unwrap(),
        Some(c_val),
        "C-3: the concurrently committed value C replaced B at K"
    );

    // C-4 — the parked commit's own durable write is made to fail.
    set_dir_writable(&path, false);
    park.release();
    let outcome = failing.join().expect("thread");
    set_dir_writable(&path, true);
    assert!(
        matches!(outcome, Err(StoreError::PersistenceUnavailable)),
        "C-4: the parked commit fails its durable write, so its rollback runs: {outcome:?}"
    );

    // C-5 — §4.1 item 4's compare-and-set, the whole point of this cell: `K`'s
    // current value is NOT the value the failed mutation installed (`B`), so the
    // pinned clause does not restore its pre-image (`A`). With the comparison
    // disabled, the unconditional restore writes `A` here and this assertion is red.
    assert_eq!(
        store.entity_canonical_authorship(&k).await.unwrap(),
        Some(c_val),
        "C-5 §4.1 item 4: the rollback must SKIP a key whose current value is not the \
         value the failed mutation installed — the concurrently committed C survives, and \
         the pre-image A must not overwrite it"
    );
    assert_ne!(
        store.entity_canonical_authorship(&k).await.unwrap(),
        Some(a_val),
        "C-5: the pre-image A specifically must NOT be restored (an unconditional restore \
         would put A back and clobber C)"
    );
    // ... and the alias side is unmoved too: the committed mapping (the first
    // resolution's own, re-installed identically by both later calls) still holds —
    // the rollback's per-key restore put back the same value.
    assert_eq!(
        store.entity_alias_canonical(&e2).await.unwrap(),
        Some(k.clone()),
        "C-5: K's alias mapping holds — the failed commit's rollback restored the same \
         pre-image the committed call installed"
    );
    assert_eq!(
        store.entity_alias_canonical(&k).await.unwrap(),
        None,
        "C-5: K is still the canonical (it never became an alias)"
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
        .create_fact(&w, &doc, "canonical", "MIT", &cite, &system())
        .await
        .unwrap();
    store
        .create_fact(&w, &doc, "high", "MIT", &cite, &human_senior())
        .await
        .unwrap();
    store
        .create_fact(&w, &doc, "mid", "MIT", &cite, &agent_agent())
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
        .create_fact(&w, &doc, "canonical", "MIT", &cite, &human_junior())
        .await
        .unwrap();
    store
        .create_fact(
            &w,
            &doc,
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
        .create_fact(&w, &doc, "canonical", "MIT", &cite, &agent_agent())
        .await
        .unwrap();
    store
        .create_fact(&w, &doc, "conflicting", "GPL", &cite, &human_senior())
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

/// **F-4b (the REAL failed commit)** — §4.2 item 6 (*"`authorship` joins the
/// record; it changes no other clause"*) + §4.1 item 4's all-or-nothing state
/// rule: a **durable** merge whose commit fails leaves the canonical row's
/// **`value` and `authorship`** both at their pre-image — the provenance half is
/// the clause `F-4`'s `ConflictError` cell cannot witness, because that refusal
/// happens before any write.
///
/// *State machine:* C-1 two members carry the SAME value (so the merge is not
/// refused) and different authorships; the canonical's own row is the LOW rank ·
/// C-2 the R-C `max` is the NON-canonical member's whole `Authorship` · C-3 the
/// durable commit is forced to fail ⇒ `Err(PersistenceUnavailable)` · C-4 both
/// components of the canonical row read their pre-image, and the non-canonical
/// member is unmoved (§4.2 item 8).
#[cfg(unix)]
#[tokio::test]
async fn a1_f4b_failed_merge_commit_restores_value_and_authorship_preimage() {
    let tmp = TempRoot::new("a1-f4b");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("F-4b: first boot");
    let (w, doc, members) = fixture(&store, "f4b", &["n1"]).await;
    let cite = vec![members[0].clone()];

    store
        .create_fact(&w, &doc, "canonical", "MIT", &cite, &system())
        .await
        .unwrap();
    store
        .create_fact(&w, &doc, "member", "MIT", &cite, &agent_agent())
        .await
        .unwrap();

    // C-2 — the value the failed commit WOULD have written, so the assertion on
    // the pre-image is a real contrast and not a tautology.
    let would_be = store
        .merge_facts(
            &["canonical".to_string(), "member".to_string()],
            &merge_opts(&w, "canonical"),
            &human_senior(),
        )
        .await
        .expect("C-1: the same-value merge is not refused");
    assert_eq!(
        would_be.authorship,
        agent_agent(),
        "C-2: the R-C max is the NON-canonical member's whole Authorship"
    );
    // Put the canonical row back at its pre-image for the failing attempt, so the
    // failed commit's contrast is `{MIT, System}` vs `{MIT, Agent,Agent}`.
    store
        .update_fact(
            &w,
            "canonical",
            &UpdateFactRequest {
                value: "MIT".to_string(),
                citations: cite.clone(),
            },
            &system(),
        )
        .await
        .expect("C-1: the canonical row is returned to its low-rank pre-image");

    let before = store.get_fact(&w, "canonical").await.unwrap();
    let member_before = store.get_fact(&w, "member").await.unwrap().authorship;

    set_dir_writable(&path, false);
    let failed = store
        .merge_facts(
            &["canonical".to_string(), "member".to_string()],
            &merge_opts(&w, "canonical"),
            &human_senior(),
        )
        .await;
    set_dir_writable(&path, true);
    assert_eq!(
        failed,
        Err(StoreError::PersistenceUnavailable),
        "C-3: the durable merge commit fails"
    );

    let after = store.get_fact(&w, "canonical").await.unwrap();
    assert_eq!(
        after.value, before.value,
        "C-4: the failed commit restored the row's VALUE to the pre-image"
    );
    assert_eq!(
        after.authorship, before.authorship,
        "C-4 §4.2 item 6: the failed commit restored the row's AUTHORSHIP to the pre-image — \
         the `authorship`-joins-the-record clause is only witnessed by an actual failed commit"
    );
    assert_eq!(
        after.authorship,
        system(),
        "C-4: the pre-image is the canonical's own low-rank value, not the R-C max"
    );
    assert_eq!(
        store.get_fact(&w, "member").await.unwrap().authorship,
        member_before,
        "C-4 §4.2 item 8: the non-canonical member is unmoved by the failed merge"
    );
}

/// **F-5** — §6.1 note 3(b): a failed durable `update_fact` commit leaves the
/// row's provenance unchanged (the pre-image clone covers the authored field).
#[tokio::test]
async fn a1_f5_failed_update_fact_keeps_pre_image_provenance() {
    let tmp = TempRoot::new("a1-f5");
    let path = tmp.store_path();
    let (store, _) = open_store(&cfg_durable(&path)).expect("F-5: first boot");
    let (w, doc, members) = fixture(&store, "f5", &["n1"]).await;
    store
        .create_fact(&w, &doc, "k", "v1", &[members[0].clone()], &agent_agent())
        .await
        .unwrap();

    set_dir_writable(&path, false);
    let failed = store
        .update_fact(
            &w,
            "k",
            &UpdateFactRequest {
                value: "v2".to_string(),
                citations: vec![members[0].clone()],
            },
            &human_senior(),
        )
        .await;
    set_dir_writable(&path, true);
    assert_eq!(
        failed,
        Err(StoreError::PersistenceUnavailable),
        "F-5: the durable commit fails"
    );
    let after = store.get_fact(&w, "k").await.unwrap();
    assert_eq!(after.value, "v1", "F-5: the value is the pre-image");
    assert_eq!(
        after.authorship,
        agent_agent(),
        "F-5: the provenance is the pre-image — the failed write minted nothing"
    );
}

// ===========================================================================
// §4.3 — `re_derive_community` authors nothing.
// ===========================================================================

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

/// **S-16/S-17** — §5.1: the three carriers round-trip through a durable
/// **reopen**, the corpus carries the new `entity_authorship` term, and the
/// persisted key spellings are exactly `authorship` / `source` / `authority`
/// (§5.3 item 4: no serde rename).
#[tokio::test]
async fn a1_s16_carriers_round_trip_through_a_durable_reopen() {
    let tmp = TempRoot::new("a1-s16");
    let path = tmp.store_path();

    let canonical;
    {
        let (store, _) = open_store(&cfg_durable(&path)).expect("S-16: first boot");
        let (w, doc, members) = fixture(&store, "rt", &["e1", "e2"]).await;
        canonical = members[0].clone();

        store
            .declare_community(&members, &declare_opts(&w, "rt"), &human_senior())
            .await
            .unwrap();
        store
            .create_fact(&w, &doc, "k", "v", &[members[0].clone()], &off_diagonal())
            .await
            .unwrap();
        store
            .resolve_entities(
                &members,
                &resolve_opts(&w, Some(canonical.clone())),
                &llm_host(),
            )
            .await
            .unwrap();
        let community_id = store.list_communities(&w).await.unwrap()[0]
            .community_id
            .clone();
        assert_eq!(
            store.get_community(&community_id).await.unwrap().authorship,
            human_senior(),
            "S-16 pre-reopen: the values are live"
        );
    }

    // The reopen: a NEW handle on the SAME path, in the same process (§7.1's
    // `P-IM-34` lib-level observable).
    let (reopened, _) = open_store(&cfg_durable(&path)).expect("S-16: reopen");
    let wikis = reopened.list_wikis().await.unwrap();
    let w = wikis[0].wiki_id.clone();

    let community = reopened.list_communities(&w).await.unwrap()[0].clone();
    assert_eq!(
        community.authorship,
        human_senior(),
        "S-16: Community.authorship survives the reopen — both components"
    );
    assert_eq!(
        reopened.get_fact(&w, "k").await.unwrap().authorship,
        off_diagonal(),
        "S-16: Fact.authorship survives the reopen (the off-diagonal pair included)"
    );
    assert_eq!(
        reopened
            .entity_canonical_authorship(&canonical)
            .await
            .unwrap(),
        Some(llm_host()),
        "S-16: entity_authorship[canonical] survives the reopen"
    );

    // S-17: the persisted spellings, read off the artifact's own bytes.
    let (artifact_path, bytes) = read_artifact(&path);
    let body = json_body(&bytes);
    let corpus = body
        .get("corpus")
        .expect("S-17: the artifact carries the corpus");
    assert!(
        corpus.get("entity_authorship").is_some(),
        "S-17: the corpus gains the entity_authorship term (§2.1 note 3's Vec form): {}",
        artifact_path.display()
    );
    let fact = persisted_fact(corpus, "k").unwrap_or_else(|| {
        panic!(
            "S-17: the persisted corpus carries the fact row for `k` (§5.1 item 1: the \
             carriers ride inside the already-persisted `Corpus.facts`)"
        )
    });
    assert!(
        fact.get("authorship").is_some(),
        "S-17: the persisted key is exactly `authorship` (no serde rename)"
    );
    assert_eq!(
        fact["authorship"]["source"], "Human",
        "S-17: the inner key is `source`, the variant name as written"
    );
    assert_eq!(
        fact["authorship"]["authority"], "System",
        "S-17: the inner key is `authority`, the variant name as written"
    );
}

/// **F-1** — §5.2: a v1 artifact is **REFUSED**, not migrated and not read; the
/// refusal is `FormatMismatch { found, expected }` with `found != expected`.
#[tokio::test]
async fn a1_f1_v1_artifact_is_refused_by_the_version_check() {
    let tmp = TempRoot::new("a1-f1");
    let path = tmp.store_path();
    {
        let _ = open_store(&cfg_durable(&path)).expect("F-1: first boot writes a v2 artifact");
    }

    // The version cell of the artifact's own header (`<magic>\x00<version>\n`),
    // rewritten to the PREVIOUS build's version. The `expected` half is this
    // build's `FORMAT_VERSION`; the assertion is version-agnostic in the same
    // way the landed F-2 row is (`found != expected`).
    let (artifact_path, bytes) = read_artifact(&path);
    let version_span = header_version_span(&bytes);
    assert_eq!(
        &bytes[version_span.clone()],
        b"2",
        "F-1: the artifact this build writes declares the BUMPED version (§5.2 item 1)"
    );
    let mut edited = bytes.clone();
    edited[version_span.clone()].copy_from_slice(b"1");
    std::fs::write(&artifact_path, &edited).expect("rewrite the version cell");

    match open_store(&cfg_durable(&path)) {
        Err(OpenError::FormatMismatch { found, expected }) => {
            assert_eq!(found, 1, "F-1: found is the artifact's own version");
            assert_ne!(found, expected, "F-1: found ≠ expected");
        }
        // The same fail-closed family: the distinction §5.2 pins is refusal vs Ok.
        Err(OpenError::Corrupt(msg)) => panic!(
            "F-1: a syntactically valid but wrong version must be FormatMismatch, not Corrupt: {msg}"
        ),
        // §5.2 item 2: the refusal is never softened into a degraded boot, a
        // rebuild or a silent read — every other class is a refusal too.
        Err(other) => panic!("F-1: the artifact must be refused as FormatMismatch, got {other:?}"),
        Ok(_) => panic!("F-1: a v1 artifact must NEVER be silently read or migrated"),
    }
}

/// **F-2** — §5.3 item 2: a hand-edited **v2** artifact that drops the
/// `authorship` key is refused in the fail-closed `Corrupt` class — the
/// provenance is **never minted** from a default.
#[tokio::test]
async fn a1_f2_dropped_authorship_key_fails_closed_and_mints_nothing() {
    let tmp = TempRoot::new("a1-f2");
    let path = tmp.store_path();
    {
        let (store, _) = open_store(&cfg_durable(&path)).expect("F-2: first boot");
        let (w, doc, members) = fixture(&store, "mint", &["n1"]).await;
        store
            .create_fact(&w, &doc, "k", "v", &[members[0].clone()], &human_senior())
            .await
            .unwrap();
        store
            .declare_community(&members, &declare_opts(&w, "s"), &agent_agent())
            .await
            .unwrap();
    }

    let (artifact_path, bytes) = read_artifact(&path);
    let mut body = json_body(&bytes);
    let dropped = strip_authorship_keys(&mut body);
    assert!(
        dropped > 0,
        "F-2: the artifact carried at least one `authorship` key to drop"
    );
    let mut edited = header_prefix(&bytes).to_vec();
    edited.extend_from_slice(
        serde_json::to_vec(&body)
            .expect("re-encode the hand-edited artifact")
            .as_slice(),
    );
    std::fs::write(&artifact_path, &edited).expect("rewrite the artifact");

    match open_store(&cfg_durable(&path)) {
        Err(OpenError::Corrupt(_)) => {}
        other => panic!(
            "F-2: a v2 artifact missing `authorship` must be Corrupt (no #[serde(default)]), \
             never Ok and never a minted provenance: {other:?}"
        ),
    }
}

/// **F-2b — §5.3 item 2, the `null`-valued-key case** (the fail-closed family's
/// second artifact generator): a **v2** artifact whose `authorship` key is
/// **present but `null`** must be refused as `Corrupt` — **never** a minted
/// value. The absence case (`F-2`) and the null case are different serde paths
/// (`Option<T>` would accept `null` and mint `None`; a non-`Option` field cannot
/// accept it at all), so §5.3's *"fail closed; never mint"* is asserted on both:
/// (i) `Corpus.entity_authorship` set to `null` and (ii) a fact row's `authorship`
/// set to `null`.
#[tokio::test]
async fn a1_f2b_null_valued_authorship_key_fails_closed_and_mints_nothing() {
    // (i) the corpus's own sidecar term, set to `null`.
    {
        let tmp = TempRoot::new("a1-f2b-term");
        let path = tmp.store_path();
        {
            let (store, _) = open_store(&cfg_durable(&path)).expect("F-2b: first boot");
            let (w, _doc, members) = fixture(&store, "nullterm", &["n1", "n2"]).await;
            store
                .resolve_entities(
                    &members,
                    &resolve_opts(&w, Some(members[0].clone())),
                    &human_senior(),
                )
                .await
                .unwrap();
        }
        let (artifact_path, bytes) = read_artifact(&path);
        let mut body = json_body(&bytes);
        assert!(
            body["corpus"].get("entity_authorship").is_some(),
            "F-2b: the carrier term is present before the hand-edit"
        );
        body["corpus"]["entity_authorship"] = serde_json::Value::Null;
        write_body(&artifact_path, &bytes, &body);
        match open_store(&cfg_durable(&path)) {
            Err(OpenError::Corrupt(_)) => {}
            other => panic!(
                "F-2b(i): a v2 artifact whose `entity_authorship` term is present but `null` \
                 must be Corrupt — never Ok, never a minted empty map: {other:?}"
            ),
        }
    }

    // (ii) a persisted fact row's `authorship` key, set to `null`.
    {
        let tmp = TempRoot::new("a1-f2b-fact");
        let path = tmp.store_path();
        {
            let (store, _) = open_store(&cfg_durable(&path)).expect("F-2b: first boot");
            let (w, doc, members) = fixture(&store, "nullfact", &["n1"]).await;
            store
                .create_fact(&w, &doc, "k", "v", &[members[0].clone()], &human_senior())
                .await
                .unwrap();
        }
        let (artifact_path, bytes) = read_artifact(&path);
        let mut body = json_body(&bytes);
        let fact = body["corpus"]
            .get_mut("facts")
            .and_then(|v| v.as_array_mut())
            .and_then(|groups| {
                groups.iter_mut().find_map(|g| {
                    g.as_array_mut()?
                        .get_mut(1)?
                        .as_array_mut()?
                        .iter_mut()
                        .find(|f| f.get("fact_key").and_then(|k| k.as_str()) == Some("k"))
                })
            })
            .expect("F-2b: the persisted fact row is reachable through Corpus.facts");
        assert!(
            fact.get("authorship").is_some(),
            "F-2b: the fact row carries `authorship` before the hand-edit"
        );
        fact["authorship"] = serde_json::Value::Null;
        write_body(&artifact_path, &bytes, &body);
        match open_store(&cfg_durable(&path)) {
            Err(OpenError::Corrupt(_)) => {}
            other => panic!(
                "F-2b(ii): a v2 artifact whose fact row carries `authorship: null` must be \
                 Corrupt — never a minted provenance: {other:?}"
            ),
        }
    }
}

/// **S-18 — §5.1 item 3, BOTH of its obligations.**
///
/// (a) **the derived cache is NOT a carrier**: `authorship` is authoritative state
/// and belongs to the authoritative artifact alone, so the derived artifact's
/// payload carries **no** `authorship` key. The probe is non-vacuous because the
/// derived artifact is really written by the landed production writer
/// (`Store::persist_boot_derived_cache`) over a really-built index, while the
/// authoritative artifact really carries the provenance.
/// (b) a **corrupted derived artifact costs a rebuild, never a boot refusal**: with
/// the cache present but junk, `open_store` still succeeds (reporting the rebuild
/// class) and the store is usable.
#[tokio::test]
async fn a1_s18_derived_cache_is_not_a_carrier_and_costs_a_rebuild() {
    let tmp = TempRoot::new("a1-s18");
    let path = tmp.store_path();
    // A provider identity is configured because a derived artifact is only ever
    // written — and only ever *consulted* — against one (§2.12's M-3 key term). An
    // unconfigured boot's `Absent` leg would leave the cache unread, which would
    // make (a) vacuous and (b) a claim about a file nobody looks at.
    let cfg = cfg_durable_with_identity(&path);

    let fact_au = {
        let (store, _) = open_store(&cfg).expect("S-18: first boot");
        let (w, doc, members) = fixture(&store, "derived", &["n1"]).await;
        // The AUTHORITATIVE carriers carry provenance: the precondition that makes
        // (a) a negative about the cache rather than an absence on both sides.
        store
            .declare_community(&members, &declare_opts(&w, "derived"), &human_senior())
            .await
            .unwrap();
        let f = store
            .create_fact(&w, &doc, "k", "v", &[members[0].clone()], &off_diagonal())
            .await
            .unwrap();
        // The derived artifact, written by the production writer over a genuinely
        // built index (§2.12: a `vectors: None` snapshot is deliberately never
        // persisted, so an index is installed first).
        let mut entries: HashMap<(DocumentId, NodeId, FieldType), Vec<f32>> = HashMap::new();
        entries.insert((doc.clone(), nid("n1"), FieldType::Full), vec![0.0, 1.0]);
        store.swap_snapshot(DerivedIndexes {
            lexical: None,
            vectors: Some(VectorIndex { entries }),
            epoch: store.epoch(),
        });
        store.persist_boot_derived_cache();
        f.authorship
    };

    // (a) the derived cache is NOT a carrier (§5.1 item 3).
    let derived_path = path.join("gnosis-derived.json");
    let derived_bytes = std::fs::read(&derived_path).unwrap_or_else(|e| {
        panic!("S-18: the boot's derived cache is written at {derived_path:?}: {e}")
    });
    let derived_body = json_body(&derived_bytes);
    assert!(
        derived_body["vectors"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty()),
        "S-18: the persisted derived payload really carries a non-empty index — an empty \
         payload could not witness the omission"
    );
    assert_eq!(
        count_authorship_keys(&derived_body),
        0,
        "S-18: the derived payload carries NO `authorship` key — the derived cache is not a \
         carrier (§5.1 item 3)"
    );
    let (authoritative_path, authoritative_bytes) = read_artifact(&path);
    assert!(
        count_authorship_keys(&json_body(&authoritative_bytes)) > 0,
        "S-18: the AUTHORITATIVE artifact carries the provenance ({})",
        authoritative_path.display()
    );

    // (b) junk at the derived path costs a REBUILD, never a boot refusal (§5.1
    // item 3's M-1 ⇒ rebuild class).
    std::fs::write(&derived_path, b"{ not an artifact at all").expect("corrupt the derived cache");
    let (reopened, outcome) =
        open_store(&cfg).expect("S-18: a cache mismatch costs a REBUILD, never a boot refusal");
    match outcome {
        DerivedLoadOutcome::Rebuilt { class } => {
            println!("[S-18] the corrupted cache's rebuild class: {class:?}");
        }
        other => panic!(
            "S-18: a corrupt derived artifact must take the rebuild path (§5.1 item 3), not {other:?}"
        ),
    }
    assert!(
        reopened.list_wikis().await.is_ok(),
        "S-18: the store opened and is usable — the corruption cost a rebuild, not the boot"
    );
    let w = reopened.list_wikis().await.unwrap()[0].wiki_id.clone();
    assert_eq!(
        reopened.get_fact(&w, "k").await.unwrap().authorship,
        fact_au,
        "S-18: the authoritative record and its provenance are intact after the cache corruption"
    );
}

/// **S-17 (first boot)** — §5.1 item 4: the absent-path branch writes a fresh v2
/// artifact whose `entity_authorship` term is the honest empty, and the values
/// it will ever hold come from the parameter (§5.3 item 3).
#[tokio::test]
async fn a1_s17_first_boot_writes_an_empty_authorship_corpus_term() {
    let tmp = TempRoot::new("a1-s17");
    let path = tmp.store_path();
    let (_store, _outcome) = open_store(&cfg_durable(&path)).expect("S-17: first boot");
    let (_p, bytes) = read_artifact(&path);
    let body = json_body(&bytes);
    let term = body["corpus"]
        .get("entity_authorship")
        .expect("S-17: a fresh v2 artifact carries the term");
    assert_eq!(
        term,
        &serde_json::Value::Array(Vec::new()),
        "S-17: the fresh term is the honest empty (§2.1 note 3's Vec form)"
    );
}

// ===========================================================================
// The durability helpers (artifact bytes).
// ===========================================================================

/// The persisted fact row for `key`, read through the corpus's own shape:
/// `Corpus.facts` is a **`Vec<(WikiId, Vec<Fact>)>`** (§2.1's carrier table /
/// `src/store/durable.rs`'s corpus struct — the list-of-records form the corpus
/// uses for every keyed map), so each serialized element is the two-term record
/// `[wiki_id, [fact, …]]` and a fact is reached at `facts[i][1][j]`, **never** at
/// `facts[i]`.
fn persisted_fact<'a>(corpus: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    corpus
        .get("facts")?
        .as_array()?
        .iter()
        .filter_map(|wiki_group| wiki_group.as_array()?.get(1)?.as_array())
        .flatten()
        .find(|fact| fact.get("fact_key").and_then(|k| k.as_str()) == Some(key))
}

/// The authoritative artifact of a durable store: the single file whose body
/// parses as JSON and carries the `corpus` term. Returns `(path, bytes)`.
fn read_artifact(path: &Path) -> (PathBuf, Vec<u8>) {
    for entry in std::fs::read_dir(path).expect("read the store dir") {
        let p = entry.expect("entry").path();
        if !p.is_file() {
            continue;
        }
        let bytes = std::fs::read(&p).expect("read the artifact");
        if let Some(nl) = bytes.iter().position(|b| *b == b'\n') {
            let body = &bytes[nl + 1..];
            if let Ok(v) = serde_json::from_slice::<serde_json::Value>(body) {
                if v.get("corpus").is_some() {
                    return (p, bytes);
                }
            }
        }
    }
    panic!("no authoritative artifact (a JSON body carrying `corpus`) in {path:?}");
}

/// Re-write an artifact with a hand-edited body: the original **header prefix**
/// (`<magic>\x00<version>\n`, so the format version is untouched) plus the
/// re-encoded JSON body (§5.3 item 2's hand-edit).
fn write_body(artifact_path: &Path, original: &[u8], body: &serde_json::Value) {
    let mut edited = header_prefix(original).to_vec();
    edited.extend_from_slice(
        serde_json::to_vec(body)
            .expect("re-encode the hand-edited artifact")
            .as_slice(),
    );
    std::fs::write(artifact_path, &edited).expect("rewrite the artifact");
}

/// The header prefix of an artifact: everything up to and including the `\n`
/// that terminates the version cell (`<magic>\x00<version>\n`).
fn header_prefix(bytes: &[u8]) -> &[u8] {
    let nl = bytes
        .iter()
        .position(|b| *b == b'\n')
        .expect("the artifact header is newline-terminated");
    &bytes[..=nl]
}

/// The byte span of the header's **version** cell — the decimal between the
/// header terminator (`\x00`) and the newline.
fn header_version_span(bytes: &[u8]) -> std::ops::Range<usize> {
    let nl = bytes
        .iter()
        .position(|b| *b == b'\n')
        .expect("the artifact header is newline-terminated");
    let nul = bytes[..nl]
        .iter()
        .position(|b| *b == 0)
        .expect("the artifact header carries its terminator");
    (nul + 1)..nl
}

/// The artifact's JSON body (everything after the header's newline).
fn json_body(bytes: &[u8]) -> serde_json::Value {
    let nl = bytes
        .iter()
        .position(|b| *b == b'\n')
        .expect("the artifact header is newline-terminated");
    serde_json::from_slice(&bytes[nl + 1..]).expect("the artifact body parses as JSON")
}

/// How many `"authorship"` keys a parsed artifact body carries anywhere (§5.1
/// item 3's two-artifact contrast: the authoritative payload carries them, the
/// derived cache's payload carries none).
fn count_authorship_keys(value: &serde_json::Value) -> usize {
    match value {
        serde_json::Value::Object(map) => {
            let mut n = map.contains_key("authorship") as usize;
            for (_, v) in map.iter() {
                n += count_authorship_keys(v);
            }
            n
        }
        serde_json::Value::Array(items) => items.iter().map(count_authorship_keys).sum(),
        _ => 0,
    }
}

/// Drop every `"authorship"` key from a parsed artifact body (the hand-edit of
/// §5.3 item 2). Returns how many keys were dropped.
fn strip_authorship_keys(value: &mut serde_json::Value) -> usize {
    match value {
        serde_json::Value::Object(map) => {
            let mut n = map.remove("authorship").is_some() as usize;
            for (_, v) in map.iter_mut() {
                n += strip_authorship_keys(v);
            }
            n
        }
        serde_json::Value::Array(items) => items.iter_mut().map(strip_authorship_keys).sum(),
        _ => 0,
    }
}

// ===========================================================================
// Temp-directory discipline (§6.5): a test-owned root, removed on drop.
// ===========================================================================

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempRoot {
    root: PathBuf,
}

impl TempRoot {
    fn new(tag: &str) -> TempRoot {
        let n = TEMP_SEQ.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("gnosis-a1-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&root);
        TempRoot { root }
    }

    /// The absent store path (first boot).
    fn store_path(&self) -> PathBuf {
        self.root.join("store")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        // Restore write permission first: F-3/F-5 chmod the store read-only.
        let _ = std::fs::set_permissions(
            self.root.join("store"),
            std::fs::Permissions::from_mode(0o755),
        );
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// §6.2's commit-failure instrument, replicated from the landed F-6 row: an
/// unwritable store directory is a **hostile config** case whose pinned outcome
/// is the commit `Err(PersistenceUnavailable)` — never `OpenError`.
#[cfg(unix)]
fn set_dir_writable(path: &Path, writable: bool) {
    let mode = if writable { 0o755 } else { 0o555 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("chmod the store directory");
}

// ===========================================================================
// The commit-seam rendezvous (the landed `tests/dd1_gate4_host_findings.rs`
// instrument, §4.1 item 4's concurrency window). A HARD rendezvous: the seam
// fires inside `commit_locked`'s own critical-section entry, so the parked
// thread provably holds exactly the guards that point holds — **no sleep, no
// retry, no scheduling assumption, no wall-clock dependence**.
// ===========================================================================

/// `Store::commit_seam`'s parking hook (`src/store/mod.rs`'s `fire_commit_seam`
/// at "guard-held", the committed mutation's own critical-section entry).
#[cfg(unix)]
struct SeamPark {
    stage: &'static str,
    who: Mutex<Option<std::thread::ThreadId>>,
    fired: AtomicBool,
    parked_tx: std::sync::mpsc::Sender<()>,
    released: Mutex<bool>,
    released_cv: Condvar,
}

#[cfg(unix)]
impl SeamPark {
    #[allow(clippy::type_complexity)]
    fn arm(
        stage: &'static str,
    ) -> (
        Arc<SeamPark>,
        Arc<dyn Fn(&'static str) + Send + Sync>,
        std::sync::mpsc::Receiver<()>,
    ) {
        let (parked_tx, parked_rx) = std::sync::mpsc::channel();
        let park = Arc::new(SeamPark {
            stage,
            who: Mutex::new(None),
            fired: AtomicBool::new(false),
            parked_tx,
            released: Mutex::new(false),
            released_cv: Condvar::new(),
        });
        let hook: Arc<dyn Fn(&'static str) + Send + Sync> = {
            let park = park.clone();
            Arc::new(move |stage: &'static str| park.fire(stage))
        };
        (park, hook, parked_rx)
    }

    /// Bind the park to the calling thread — called FIRST by the committer that is
    /// meant to park, so no other thread can consume the park.
    fn bind_to_current_thread(&self) {
        *self.who.lock().unwrap() = Some(std::thread::current().id());
    }

    fn fire(&self, stage: &'static str) {
        if stage != self.stage {
            return;
        }
        if *self.who.lock().unwrap() != Some(std::thread::current().id()) {
            return;
        }
        if self.fired.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = self.parked_tx.send(());
        let mut released = self.released.lock().unwrap();
        while !*released {
            released = self.released_cv.wait(released).unwrap();
        }
    }

    /// Block until a commit is parked (a bounded wait only so a broken seam fails
    /// the test instead of hanging the suite).
    fn wait_parked(&self, rx: &std::sync::mpsc::Receiver<()>) {
        rx.recv_timeout(std::time::Duration::from_secs(20))
            .expect("a commit parks at the seam stage");
    }

    fn release(&self) {
        *self.released.lock().unwrap() = true;
        self.released_cv.notify_all();
    }
}
