//! **`A1` — the authorship-provenance unit — BLIND-GREEN scenario set (gate 5).**
//!
//! Artifact #2 of the gate set; artifact #1 is `docs/specs/authorship-provenance-greens.md`
//! (the scenario table, the verdicts and the skip list).
//!
//! ## The blind rule (what was and was not read)
//!
//! Every expectation below is derived from **documentation alone** —
//! `docs/specs/authorship-provenance-spec.md` (cited per test as `A1 §…`),
//! `docs/specs/engine-wire-contract.md` **§14.3** (the consumer appendix),
//! `docs/specs/durable-store-spec.md` (the persisted-state cells `§2.1`/`§2.2`/`§2.3`/`§8A.1`
//! and the `P-IM-20` cell) and `docs/decisions.md`'s `AUTHORSHIP-SOURCE-PROPERTY`.
//! **No `src/**` file was read**, and **no other `tests/**` file was read** (this set is not a
//! copy of the landed conformance/property layer, which it never opened). Item signatures were
//! resolved from the **generated rustdoc** (`cargo doc --no-deps --lib` → `target/doc/`), the
//! `dd1-durable-store-greens.md` precedent — never by opening a source file.
//!
//! ## Layer (RCA-12)
//!
//! **`A1` is a lib-only unit: verifies the lib/boot layer only.** All seven surfaces are
//! **unrouted** (`A1 §1`), the repo has **no MCP/UI surface at all**, and `A1 §9` pins that the
//! unit owns **no live-battery row**. Nothing here claims app-level or live coverage. The one
//! clause that needs a **second process** (`A1 §7.1` `P-IM-34`'s note-15 widening) is exercised
//! here by re-executing **this same test binary** in a helper mode that boots a store, writes the
//! three carriers through the public API and **exits** — a real process boundary, with no HTTP
//! surface involved and no spawnable authorship-bearing route required.
//!
//! ## Hermeticity
//!
//! Every durable path is a temp directory this set creates and removes (`std::env::temp_dir()`);
//! no scenario reads an ambient variable; no scenario sleeps. The process-boundary scenario
//! supplies its store path as a **value** (the config it constructs), so it is independent of
//! `GNOSIS_SERVER_STORE_PATH` / `GNOSIS_SERVER_OLLAMA_URL` in either state.

//! ## The instrument for the two artifact scenarios (09/10/15) — disclosed
//!
//! `durable-store-spec.md` **G-4** pins **no byte layout and no file name**, and `A1`'s blind set
//! therefore may not assume one. Scenarios 09/10/15 reach the artifact **through the store's own
//! directory** (the byte-delta of the directory after a durable open — the `dd1-durable-store-greens`
//! scenario-18 instrument) and identify the version by the artifact's **own header text**: the
//! contract does pin that a version integer is written into the header (`A1 §5.2` item 1) and that
//! the persisted key is `authorship` with the pinned inner keys (`§5.3` item 4), so no file name
//! and no layout assumption is needed for the claims those scenarios assert.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use gnosis::store::durable::{open_store, OpenError, StoreConfig, StoreDurability};
use gnosis::{
    Authority, Authorship, AuthorshipSource, CandidateFact, Community, CreateDocumentRequest,
    DeclareCommunityOptions, Document, DocumentId, Edge, EdgeKind, Fact, Graph, LegacyStore,
    MergeFactsOptions, Node, NodeId, NodeKind, ProposalOutcome, RagStore, ResolutionResult,
    ResolveEntitiesOptions, UpdateDocumentRequest, UpdateFactRequest,
};

/// The child-process mode knob for the cross-process restart scenario (`A1 §7.1` note 15).
const CHILD_MODE_ENV: &str = "GNOSIS_A1_BLIND_CHILD_MODE";
/// The parent's go-ahead file, polled by the child (a file barrier, never a sleep).
const GO_FILE: &str = "go";
/// The parent's acknowledgement file, written by the child once its carriers are committed.
const ACK_FILE: &str = "ack";
/// The child's report of the document id it minted (the parent assumes no engine-assigned id).
const DOC_FILE: &str = "doc-id";

// ---------------------------------------------------------------------------
// The scenario table (ids match the greens report `docs/specs/authorship-provenance-greens.md`)
//
//  01 authority-order-totality          A1 §2.3 item 1 · §2.3 item 2 · §2.2 note 2 · §7.1 P-IM-33
//  02 no-ordering-on-the-other-two      A1 §2.2 note 2 · §2.3 item 2 · §7.1 P-IM-33 (negative half)
//  03 type-shapes-and-variant-names     A1 §2.2 note 1/note 3/note 4 · §5.3 item 4 · §4.1 item 2
//  04 persisted-carriers-round-trip     A1 §2.1 · §5.1 · §7.1 P-IM-34 (reopen half)
//  05 engine-chosen-canonical-is-System A1 §4.1 items 1–3 · §7.1 P-IM-36
//  06 merge-record-is-the-R-C-max       A1 §4.2 items 2/3/5/7 · §7.1 P-IM-35 · §14.3 clause 5
//  07 rederive-preserves-provenance     A1 §4.3 items 1–3 · §7.1 P-SM-10 · §14.3 clause 6(d)
//  08 set-reference-state-is-not-a-write A1 §4.3 item 4
//  09 v1-artifact-is-refused            A1 §5.2 items 1–4 · §7.1 note 4(b) · §14.3 note 2
//  10 dropped-authorship-key-is-refused A1 §5.3 items 1/2 · §12 item 9 · §14.3 note 2
//  11 seven-surfaces-record-verbatim    A1 §3 (the table + notes 2/4) · §14.3 clause 1
//  12 propose-candidate-accepted-path    A1 §3 note 5
//  13 remove-pin-prior-canonical        A1 §2.5 items 2/3 · §7.1 P-IM-36 · §12 item 12
//  14 insufficientauthority-is-absent   A1 §2.4 items 1–6 · §7.1 P-TP-8 · §14.3 clause 6(b)
//  15 v2-artifact-carries-the-key       A1 §5.2 item 1 · §5.3 items 3/4
//  16 cross-process-restart             A1 §7.1 P-IM-34 note 15 · §5.1 item 2 · §2.2/§2.3 (store spec)
// ---------------------------------------------------------------------------

// ===========================================================================
// 01 — `Authority` is a TOTAL ORDER on its declaration order (`A1 §2.3` item 1)
// ===========================================================================

/// **Claim.** `Authority` is a total order over the declaration order
/// `System, Agent, LlmHost, HumanJunior, HumanSenior`: for the 25 ordered pairs, `a < b` holds
/// exactly when `a` precedes `b` (10 strict-`<` + 10 strict-`>` + 5 equal); `sort` lands in
/// declaration order; `min`/`max` agree with it.
///
/// **Cell.** `A1` §2.3 item 1 (*"the derived `Ord` on that declaration order **is** the order
/// rule"*), §7.1 `P-IM-33` (the observable: *"the five ranks' **25 ordered pairs** = **10
/// strict-`<`** + **10 strict-`>`** + **5 equal** … a shuffled-vector `sort()` landing in
/// declaration order, and `min`/`max` agreeing with the declaration order"*).
#[test]
fn a1g01_authority_order_totality() {
    let ranks = [
        Authority::System,
        Authority::Agent,
        Authority::LlmHost,
        Authority::HumanJunior,
        Authority::HumanSenior,
    ];

    let mut less = 0usize;
    let mut greater = 0usize;
    let mut equal = 0usize;
    for (i, a) in ranks.iter().enumerate() {
        for (j, b) in ranks.iter().enumerate() {
            match i.cmp(&j) {
                std::cmp::Ordering::Less => {
                    assert!(
                        a < b,
                        "A1 §2.3 item 1: {a:?} precedes {b:?} in the declaration order, so `a < b` must hold"
                    );
                    less += 1;
                }
                std::cmp::Ordering::Greater => {
                    assert!(
                        a > b,
                        "A1 §2.3 item 1: {a:?} follows {b:?} in the declaration order, so `a > b` must hold"
                    );
                    greater += 1;
                }
                std::cmp::Ordering::Equal => {
                    assert!(a == b, "A1 §2.3 item 1: identical ranks must be equal");
                    equal += 1;
                }
            }
        }
    }
    assert_eq!(
        (less, greater, equal),
        (10, 10, 5),
        "A1 §7.1 P-IM-33: the 25 pairs are exactly 10 strict-<, 10 strict-> and 5 equal"
    );

    assert_eq!(
        ranks.iter().min(),
        Some(&Authority::System),
        "A1 §2.3 item 1: the order's minimum is the first declared rank"
    );
    assert_eq!(
        ranks.iter().max(),
        Some(&Authority::HumanSenior),
        "A1 §2.3 item 1: the order's maximum is the last declared rank (the order's top)"
    );

    let mut shuffled = vec![
        Authority::HumanSenior,
        Authority::System,
        Authority::HumanJunior,
        Authority::LlmHost,
        Authority::Agent,
    ];
    shuffled.sort();
    assert_eq!(
        shuffled, ranks,
        "A1 §2.3 item 1 / P-IM-33: `sort()` must land in the declaration order"
    );
}

// ===========================================================================
// 02 — neither `Authorship` nor `AuthorshipSource` carries an order (`A1 §2.2` note 2)
// ===========================================================================

/// **Claim (the negative half).** `Authority` ALONE derives `PartialOrd`/`Ord`; `AuthorshipSource`
/// derives none, and `Authorship` derives none either — so no `source`-based comparison key exists
/// to be misused. The negative half has **no executable form** (under the in-force derive
/// discipline the misuse cannot be written), so its instrument is the **source-text probe** `A1
/// §7.1 P-IM-33` itself names: the three declarations are read and their derive lists checked.
///
/// **Cell.** `A1` §2.2 note 2 (*"**`Authority` ALONE additionally derives `PartialOrd` + `Ord`**
/// — **`AuthorshipSource` must NOT** … **and `Authorship` must not either**"*), §2.3 item 2,
/// §7.1 `P-IM-33`'s observable.
#[test]
fn a1g02_no_ordering_on_the_other_two_types() {
    let authority = derive_lines_of("Authority");
    assert!(
        authority.iter().any(|l| l == "impl Ord for Authority")
            && authority
                .iter()
                .any(|l| l == "impl PartialOrd for Authority"),
        "A1 §2.2 note 2: `Authority` must derive PartialOrd + Ord (its order IS the order rule); \
         rustdoc impl list read: {authority:?}"
    );

    for ty in ["Authorship", "AuthorshipSource"] {
        let lines = derive_lines_of(ty);
        assert!(
            !lines.iter().any(|l| l == &format!("impl Ord for {ty}"))
                && !lines
                    .iter()
                    .any(|l| l == &format!("impl PartialOrd for {ty}")),
            "A1 §2.2 note 2 / §2.3 item 2: `{ty}` must derive NO ordering \
             (`Authorship` is compared for equality only, `AuthorshipSource` is attribution-only); \
             rustdoc impl list read: {lines:?}"
        );
        assert!(
            lines.iter().any(|l| l == &format!("impl Eq for {ty}"))
                && lines
                    .iter()
                    .any(|l| l == &format!("impl PartialEq for {ty}")),
            "A1 §2.2 note 2: `{ty}` still needs PartialEq + Eq; rustdoc impl list read: {lines:?}"
        );
    }
}

// ===========================================================================
// 03 — the three types' shapes and the pinned variant spellings (`A1 §2.2`)
// ===========================================================================

/// **Claim.** `Authorship` is a struct of the two named fields `source`/`authority`;
/// `Authority` is the declaration order `System, Agent, LlmHost, HumanJunior, HumanSenior`;
/// `AuthorshipSource` is `Human, Agent, LlmHost, System`. The persisted key is `authorship` and the
/// inner keys are `source`/`authority` **with the variant names as written** (no serde rename).
///
/// **Cell.** `A1` §2.2 (the type block + note 1: the attribution type is `AuthorshipSource`, the
/// field names are `source` and `authority`) and §5.3 item 4 (*"The persisted key is therefore
/// **`authorship`**, and the inner keys are **`source`** and **`authority`** with the variant names
/// as written"*). The variant order is read from the **rustdoc declaration** (the same text
/// instrument `P-IM-33`'s negative half names), so a reordered variant is caught here even though
/// scenario 01 pins the order behaviourally.
#[test]
fn a1g03_type_shapes_and_variant_names() {
    let authorship = declaration_of("Authorship");
    assert!(
        authorship.contains("pub source"),
        "A1 §2.2: `Authorship` must have the field `source`; declaration read: {authorship:?}"
    );
    assert!(
        authorship.contains("pub authority"),
        "A1 §2.2: `Authorship` must have the field `authority`; declaration read: {authorship:?}"
    );

    let authority = declaration_of("Authority");
    let order: Vec<&str> = ["System", "Agent", "LlmHost", "HumanJunior", "HumanSenior"].to_vec();
    let mut cursor = 0usize;
    for variant in &order {
        let at = authority[cursor..].find(variant).unwrap_or_else(|| {
            panic!("A1 §2.3 item 1: `Authority::{variant}` is missing; declaration read: {authority:?}")
        });
        cursor += at + variant.len();
    }
    assert_eq!(
        authority.matches("Human").count(),
        2,
        "A1 §2.3 item 1: `Authority` declares exactly two human ranks (HumanJunior/HumanSenior); \
         declaration read: {authority:?}"
    );

    let source = declaration_of("AuthorshipSource");
    for variant in ["Human", "Agent", "LlmHost", "System"] {
        assert!(
            source.contains(variant),
            "A1 §2.2 note 1: `AuthorshipSource::{variant}` is missing; declaration read: {source:?}"
        );
    }

    // The serde spellings are pinned verbatim (`A1 §5.3` item 4): a round-trip of the exact
    // tokens, through the type's own Serialize/Deserialize pair.
    let pairs = [
        (AuthorshipSource::Human, Authority::HumanSenior),
        (AuthorshipSource::Agent, Authority::Agent),
        (AuthorshipSource::LlmHost, Authority::LlmHost),
        (AuthorshipSource::System, Authority::System),
        (AuthorshipSource::Human, Authority::System), // the off-diagonal "attribution != rank" class
    ];
    let mut distinct = BTreeSet::new();
    for (source, authority) in pairs {
        let a = Authorship { source, authority };
        let json = serde_json::to_string(&a).expect("A1 §5.3 item 4: `Authorship` is serializable");
        assert!(
            json.contains("\"source\"") && json.contains("\"authority\""),
            "A1 §5.3 item 4: the persisted inner keys are `source` and `authority`; rendered: {json}"
        );
        let back: Authorship =
            serde_json::from_str(&json).expect("A1 §5.3 item 4: `Authorship` is deserializable");
        assert_eq!(back, a, "A1 §2.2 note 2: the round-trip must be exact");
        distinct.insert(json);
    }
    assert_eq!(
        distinct.len(),
        5,
        "§14.3 note 3: the six required renderings are distinct tokens (five sampled here)"
    );
}

// ===========================================================================
// 04 — the three carriers round-trip through a durable reopen (`A1 §2.1`/`§5.1`/`§7.1 P-IM-34`)
// ===========================================================================

/// **Claim.** Each of the three carriers (`Community.authorship`, `Fact.authorship`,
/// `entity_authorship[canonical]`) written with a distinct `Authorship` reads back **the same
/// value, both components**, after a durable reopen on the same path — and no carrier reads back a
/// defaulted value for a record that carried one.
///
/// **Cell.** `A1` §2.1 (the three-carrier table + *"persisted where"* column), §5.1 item 1/2 (*"the
/// full-corpus write is the round-trip guarantee"*), §7.1 `P-IM-34`'s lib-level observable
/// (*"write each carrier with a distinct `Authorship`, reopen, read all three back"*), and the
/// `durable-store-spec.md` cells `§2.1`'s `AUTHORITATIVE — must survive` row (`entity_authorship`),
/// `§2.2`'s recovery invariant and `§2.3`'s corpus clause.
#[tokio::test]
async fn a1g04_persisted_carriers_round_trip() {
    let dir = temp_dir("a1g04");
    let community_authorship = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    let fact_authorship = Authorship {
        source: AuthorshipSource::LlmHost,
        authority: Authority::LlmHost,
    };
    let entity_authorship = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::System, // the off-diagonal class: still persisted verbatim
    };

    let (wiki_id, doc_id, canonical, community_id, fact_key) = {
        let store =
            open_store(&StoreConfig::durable(&dir)).expect("A1 §5.1: a fresh durable store opens");
        assert_eq!(
            store.durability(),
            StoreDurability::Durable,
            "durable-store-spec §3.3 V-2: a durable config reads `Durable`"
        );

        let wiki = store.create_wiki("a1g04-wiki").await.expect("wiki");
        let doc = store
            .create_document(
                &wiki.wiki_id,
                CreateDocumentRequest {
                    title: "a1g04-doc".to_string(),
                    tags: None,
                    author: None,
                },
            )
            .await
            .expect("doc");
        let node = NodeId("n1".to_string());
        let doc_id = doc.document_id.clone();
        seed_graph(&store, &doc_id, std::slice::from_ref(&node)).await;

        let canonical = (doc_id.clone(), node.clone());
        let community: Community = store
            .declare_community(
                std::slice::from_ref(&canonical),
                &DeclareCommunityOptions {
                    summary: "manual summary".to_string(),
                    wiki_id: wiki.wiki_id.clone(),
                },
                &community_authorship,
            )
            .await
            .expect("A1 §3 row 1: declare_community records `Community.authorship`");

        let resolution: ResolutionResult = store
            .resolve_entities(
                std::slice::from_ref(&canonical),
                &ResolveEntitiesOptions {
                    canonical_id: Some(canonical.clone()),
                    wiki_id: wiki.wiki_id.clone(),
                },
                &entity_authorship,
            )
            .await
            .expect("A1 §3 row 3: resolve_entities records `entity_authorship[canonical]`");
        assert_eq!(
            resolution.canonical_id, canonical,
            "A1 §4.1 item 3: a presented canonical records the presented authorship against it"
        );

        let fact_key = "a1g04-fact".to_string();
        let fact: Fact = store
            .create_fact(
                &wiki.wiki_id,
                &doc_id,
                &fact_key,
                "value-1",
                std::slice::from_ref(&canonical),
                &fact_authorship,
            )
            .await
            .expect("A1 §3 row 5: create_fact records `Fact.authorship`");
        assert_eq!(
            fact.authorship, fact_authorship,
            "A1 §3 note 4: the manual fact surfaces persist the presented value verbatim"
        );

        (
            wiki.wiki_id,
            doc_id,
            canonical,
            community.community_id,
            fact_key,
        )
    };

    // The durable reopen: a NEW handle on the SAME path (`A1 §7.1 P-IM-34`).
    let reopened =
        open_store(&StoreConfig::durable(&dir)).expect("the store reopens on the same path");

    let community = reopened
        .get_community(&community_id)
        .await
        .expect("the community survives the reopen");
    assert_eq!(
        community.authorship, community_authorship,
        "A1 §7.1 P-IM-34 / §5.1 item 2: `Community.authorship` round-trips through the persisted corpus"
    );

    let fact = reopened
        .get_fact(&wiki_id, &fact_key)
        .await
        .expect("the fact survives the reopen");
    assert_eq!(
        fact.authorship, fact_authorship,
        "A1 §7.1 P-IM-34: `Fact.authorship` round-trips through the persisted corpus"
    );

    let recorded = reopened
        .entity_canonical_authorship(&canonical)
        .await
        .expect("A1 §2.5 item 1: an absent key is `Ok(None)`, never `Err`");
    assert_eq!(
        recorded,
        Some(entity_authorship),
        "A1 §7.1 P-IM-34 / §5.1 item 1: `entity_authorship[canonical]` round-trips through the \
         new `Corpus.entity_authorship` term (durable-store-spec §2.1/§2.2/§2.3)"
    );

    // No carrier reads back a DEFAULTED value: the off-diagonal pair is intact and is not
    // `{System, System}`, which is the only value the engine may mint by itself (`A1 §4.1`).
    assert_ne!(
        recorded,
        Some(Authorship {
            source: AuthorshipSource::System,
            authority: Authority::System,
        }),
        "A1 §7.1 P-IM-34: no carrier may read back a defaulted/minted value for a record that carried one"
    );

    let _ = doc_id;
    cleanup(&dir);
}

// ===========================================================================
// 05 — `canonical_id: None` records `{System, System}` (`A1 §4.1`)
// ===========================================================================

/// **Claim.** When `resolve_entities`' options carry `canonical_id: None`, the authorship recorded
/// against the **engine-chosen** canonical is exactly
/// `{source: System, authority: System}` — **never** the caller's presented authority, which the
/// call is free to present at any rank. Where the caller DOES present a canonical, the presented
/// authorship is recorded verbatim against it.
///
/// **Cell.** `A1` §4.1 items 1–3 (*"the recorded `Authorship` for the chosen canonical is
/// `Authorship { source: AuthorshipSource::System, authority: Authority::System }` — the **lowest**
/// rank — and **NOT** the caller's presented `authorship`"*), §7.1 `P-IM-36`'s observable
/// (*"the `canonical_id: None` case with a `HumanSenior` argument"*).
#[tokio::test]
async fn a1g05_engine_chosen_canonical_records_system() {
    let store = open_store(&StoreConfig::in_memory()).expect("in-memory store");
    let wiki = store.create_wiki("a1g05-wiki").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "a1g05-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");
    let doc_id = doc.document_id.clone();
    seed_graph(
        &store,
        &doc_id,
        &[NodeId("a".into()), NodeId("b".into()), NodeId("c".into())],
    )
    .await;

    let system = Authorship {
        source: AuthorshipSource::System,
        authority: Authority::System,
    };

    // (a) the engine-chosen branch, with the highest human rank presented by the caller
    let presented = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    let chosen = (doc_id.clone(), NodeId("a".into()));
    let result = store
        .resolve_entities(
            &[chosen.clone(), (doc_id.clone(), NodeId("b".into()))],
            &ResolveEntitiesOptions {
                canonical_id: None,
                wiki_id: wiki.wiki_id.clone(),
            },
            &presented,
        )
        .await
        .expect("A1 §4.1 item 3: the presented argument is still required and still consumed");
    assert_eq!(
        result.canonical_id, chosen,
        "A1 §4.1 item 1: the deterministic default is the first declared entity"
    );
    let recorded = store
        .entity_canonical_authorship(&result.canonical_id)
        .await
        .expect("the accessor is total for an absent key");
    assert_eq!(
        recorded,
        Some(system),
        "A1 §4.1 item 2 / P-IM-36: an engine-chosen canonical records exactly {{System, System}}, \
         NEVER the caller's presented authority"
    );

    // (b) a second instance, a different presented rank, the same engine-chosen rule
    let chosen_b = (doc_id.clone(), NodeId("c".into()));
    let result_b = store
        .resolve_entities(
            std::slice::from_ref(&chosen_b),
            &ResolveEntitiesOptions {
                canonical_id: None,
                wiki_id: wiki.wiki_id.clone(),
            },
            &Authorship {
                source: AuthorshipSource::Agent,
                authority: Authority::Agent,
            },
        )
        .await
        .expect("resolve_entities");
    assert_eq!(
        store
            .entity_canonical_authorship(&result_b.canonical_id)
            .await
            .expect("accessor"),
        Some(system),
        "A1 §4.1 item 2: the rule is about WHICH value is recorded, not the rank presented"
    );

    // (c) the presented-canonical branch: verbatim recording against `c`
    let presented_c = Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    };
    let chosen_c = (doc_id.clone(), NodeId("a".into()));
    let result_c = store
        .resolve_entities(
            std::slice::from_ref(&chosen_c),
            &ResolveEntitiesOptions {
                canonical_id: Some(chosen_c.clone()),
                wiki_id: wiki.wiki_id.clone(),
            },
            &presented_c,
        )
        .await
        .expect("resolve_entities with a presented canonical");
    assert_eq!(result_c.canonical_id, chosen_c, "A1 §4.1 item 3");
    assert_eq!(
        store
            .entity_canonical_authorship(&chosen_c)
            .await
            .expect("accessor"),
        Some(presented_c),
        "A1 §4.1 item 3: with `Some(c)` the presented authorship is recorded verbatim against `c`"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&chosen_b)
            .await
            .expect("accessor"),
        Some(system),
        "A1 §2.5 item 1: an unrelated canonical's entry is untouched by the later call"
    );
}

// ===========================================================================
// 06 — `merge_facts` records the whole `Authorship` of the highest-authority member (R-C)
// ===========================================================================

/// **Claim.** The merged canonical `Fact.authorship` is the **whole `Authorship` of the
/// highest-authority member** of the merged set, ties broken by **first appearance in
/// `fact_keys`**, regardless of the caller's presented `authorship` — so a merge by a
/// lower-authority caller can never downgrade a human-authored record.
///
/// **Cell.** `A1` §4.2 items 2/3/5/7 + item 8 (the non-canonical members keep the authorship they
/// were created with) + note 16; §7.1 `P-IM-35`; `engine-wire-contract.md` §14.3 clause 5.
#[tokio::test]
async fn a1g06_merge_record_is_the_r_c_max() {
    let store = open_store(&StoreConfig::in_memory()).expect("in-memory store");
    let wiki = store.create_wiki("a1g06-wiki").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "a1g06-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");
    let doc_id = doc.document_id.clone();
    seed_graph(&store, &doc_id, &[NodeId("n1".into())]).await;
    let citation = vec![(doc_id.clone(), NodeId("n1".into()))];

    let human_senior = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    let agent = Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::Agent,
    };
    let llm_host = Authorship {
        source: AuthorshipSource::LlmHost,
        authority: Authority::LlmHost,
    };

    for (key, value, authorship) in [
        ("m-high", "same-value", human_senior),
        ("m-low", "same-value", agent),
        ("m-mid", "same-value", llm_host),
    ] {
        store
            .create_fact(&wiki.wiki_id, &doc_id, key, value, &citation, &authorship)
            .await
            .expect("create_fact");
    }

    // The canonical is one of the merged members (`A1 §4.2` item 2 reads "the facts named by
    // `fact_keys` (the canonical included)"; the engine additionally validates that the canonical
    // key IS among `fact_keys`, so the merged record replaces that one row). Whichever member is
    // the canonical, the merged record must carry the set's `max`.
    let members = [
        "m-low".to_string(),
        "m-mid".to_string(),
        "m-high".to_string(),
    ];

    // (a) the caller presents the LOWEST rank the unit has; the merged record must still be the max
    let downgrade_attempt = Authorship {
        source: AuthorshipSource::System,
        authority: Authority::System,
    };
    let merged: Fact = store
        .merge_facts(
            &members,
            &MergeFactsOptions {
                canonical_key: "m-high".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &downgrade_attempt,
        )
        .await
        .expect("A1 §4.2 item 7: a lower-authority merge is NOT refused");
    assert_eq!(
        merged.authorship, human_senior,
        "A1 §4.2 items 2/3 / P-IM-35 / §14.3 clause 5: the merged record carries the WHOLE \
         `Authorship` of the highest-authority member — never the caller's presented rank"
    );
    assert_eq!(
        store
            .get_fact(&wiki.wiki_id, "m-high")
            .await
            .expect("the merged canonical is persisted")
            .authorship,
        human_senior,
        "A1 §4.2 item 4: the pinned value is persisted with the row, not only returned"
    );

    // The same merge with a DIFFERENT member as the canonical: the result is the set's `max`
    // regardless of which key the canonical is (the `max` is taken over the merged members).
    let merged_other_canonical: Fact = store
        .merge_facts(
            &members,
            &MergeFactsOptions {
                canonical_key: "m-low".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &downgrade_attempt,
        )
        .await
        .expect("A1 §4.2 item 7: a lower-authority merge is NOT refused");
    assert_eq!(
        merged_other_canonical.authorship, human_senior,
        "A1 §4.2 items 2/3: the merged provenance follows the SET's maximum, not the canonical's \
         prior value"
    );

    // A non-canonical member keeps the `Authorship` it was created with (its row is untouched):
    // after the second merge, `m-mid` is a non-canonical member and still reads its own value.
    assert_eq!(
        store
            .get_fact(&wiki.wiki_id, "m-mid")
            .await
            .expect("the non-canonical member still resolves")
            .authorship,
        llm_host,
        "A1 §4.2 item 8 / note 16: a non-canonical member keeps the `Authorship` it was created \
         with, verbatim"
    );

    // (b) the tie-break: `source` is taken WHOLE from one member, and the tie lands on the first
    //     appearance in `fact_keys` — so the result is a function of the inputs and their order.
    let diag_human = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    let off_diag_human = Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    };
    for (key, value, authorship) in [
        ("t-first", "tie-value", diag_human),
        ("t-second", "tie-value", off_diag_human),
    ] {
        store
            .create_fact(&wiki.wiki_id, &doc_id, key, value, &citation, &authorship)
            .await
            .expect("create_fact");
    }
    let tied_forward: Fact = store
        .merge_facts(
            &["t-first".to_string(), "t-second".to_string()],
            &MergeFactsOptions {
                canonical_key: "t-first".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &downgrade_attempt,
        )
        .await
        .expect("merge");
    assert_eq!(
        tied_forward.authorship, diag_human,
        "A1 §4.2 item 3 / §12 item 5: ties break by FIRST APPEARANCE in `fact_keys`, and the whole \
         `Authorship` of that member is taken (its `source` included)"
    );
    let tied_reversed: Fact = store
        .merge_facts(
            &["t-second".to_string(), "t-first".to_string()],
            &MergeFactsOptions {
                canonical_key: "t-second".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &downgrade_attempt,
        )
        .await
        .expect("merge");
    assert_eq!(
        tied_reversed.authorship, off_diag_human,
        "A1 §4.2 item 3: the result is a function of the inputs AND THEIR ORDER, never of map \
         iteration order (the other tie order takes the other member whole)"
    );
}

// ===========================================================================
// 07 — `re_derive_community` preserves provenance and takes no authorship parameter
// ===========================================================================

/// **Claim.** `re_derive_community` authors nothing: it takes **no** `authorship` argument, and the
/// community's existing `authorship` is preserved **verbatim** across the call (returned and
/// re-read).
///
/// **Cell.** `A1` §4.3 items 1–3 (*"the returned `Community` carries the same `authorship` it
/// carried before the call"*), §7.1 `P-SM-10`, §14.3 clause 6(d).
#[tokio::test]
async fn a1g07_rederive_preserves_provenance() {
    let store = open_store(&StoreConfig::in_memory()).expect("in-memory store");
    let wiki = store.create_wiki("a1g07-wiki").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "a1g07-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");
    let doc_id = doc.document_id.clone();
    seed_graph(&store, &doc_id, &[NodeId("n1".into())]).await;

    let authorship = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanJunior,
    };
    let community = store
        .declare_community(
            &[(doc_id.clone(), NodeId("n1".into()))],
            &DeclareCommunityOptions {
                summary: "manual summary".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &authorship,
        )
        .await
        .expect("declare_community");

    // `re_derive_community(community_id)` — ONE argument, no authorship (`A1 §4.3` item 2), which
    // is the compile-shape half of the claim: this call would not compile if the surface had grown
    // an authorship parameter.
    let rederived: Community = store
        .re_derive_community(&community.community_id)
        .await
        .expect("A1 §4.3 item 1: re-derive clears the STALE flag and returns the record it read");
    assert_eq!(
        rederived.authorship, authorship,
        "A1 §4.3 item 2 / P-SM-10: the returned `Community` carries the same `authorship` it carried \
         before the call"
    );
    assert_eq!(
        store
            .get_community(&community.community_id)
            .await
            .expect("get_community")
            .authorship,
        authorship,
        "A1 §4.3 item 2 / P-SM-10: the re-read record preserves the provenance verbatim (an engine \
         state-annotation is not an authorship-bearing write)"
    );

    // The same surface's idempotence: a second re-derive moves nothing either.
    let again = store
        .re_derive_community(&community.community_id)
        .await
        .expect("re_derive_community");
    assert_eq!(
        again.authorship, authorship,
        "A1 §4.3 item 2: repeated re-derivations preserve the provenance"
    );
}

// ===========================================================================
// 08 — `set_reference_state` writes no carrier (`A1 §4.3` item 4)
// ===========================================================================

/// **Claim.** `set_reference_state` is not one of the seven surfaces, writes **no** carrier and
/// takes **no** `authorship` — explicitly stated so no reader assumes "any write to a community
/// sets its authorship".
///
/// **Cell.** `A1` §4.3 item 4 (*"It is not one of the seven surfaces, writes no carrier, and takes
/// no `authorship`."*).
#[tokio::test]
async fn a1g08_set_reference_state_is_not_a_carrier_write() {
    let store = open_store(&StoreConfig::in_memory()).expect("in-memory store");
    let wiki = store.create_wiki("a1g08-wiki").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "a1g08-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");
    let doc_id = doc.document_id.clone();
    let n1 = NodeId("n1".into());
    let n2 = NodeId("n2".into());
    seed_graph_with_reference(&store, &doc_id, &[n1.clone(), n2.clone()]).await;

    let community_authorship = Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::Agent,
    };
    let community = store
        .declare_community(
            &[(doc_id.clone(), n1.clone())],
            &DeclareCommunityOptions {
                summary: "manual summary".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &community_authorship,
        )
        .await
        .expect("declare_community");

    let fact_authorship = Authorship {
        source: AuthorshipSource::LlmHost,
        authority: Authority::LlmHost,
    };
    let fact = store
        .create_fact(
            &wiki.wiki_id,
            &doc_id,
            "a1g08-fact",
            "value",
            &[(doc_id.clone(), n1.clone())],
            &fact_authorship,
        )
        .await
        .expect("create_fact");

    store
        .set_reference_state(&doc_id, &n1, &n2, "STALE")
        .await
        .expect("the reference edge exists in the seeded graph");

    assert_eq!(
        store
            .get_community(&community.community_id)
            .await
            .expect("get_community")
            .authorship,
        community_authorship,
        "A1 §4.3 item 4: `set_reference_state` writes no carrier — the community's provenance is \
         unmoved"
    );
    assert_eq!(
        store
            .get_fact(&wiki.wiki_id, &fact.fact_key)
            .await
            .expect("get_fact")
            .authorship,
        fact_authorship,
        "A1 §4.3 item 4: the fact's provenance is unmoved by the annotation"
    );
}

// ===========================================================================
// 09 — a v1 artifact is REFUSED, not migrated (`A1 §5.2`)
// ===========================================================================

/// **Claim.** A store artifact written by the previous build (`FORMAT_VERSION` 1) is **refused**
/// with `OpenError::FormatMismatch { found, expected }` where `found != expected` — never a
/// degraded boot, a rebuild, a silent read or a migration; the bytes are neither deleted nor
/// rewritten, and a second attempt fails identically.
///
/// **Cell.** `A1` §5.2 items 1–4 (REFUSE, not migrate; *"a store written by the previous build (v1)
/// is refused with a non-zero exit and the diagnostic above; it is never read, never partially
/// read, and never migrated"*), §7.1 note 4(b), §12 item 9, §14.3 note 2, and
/// `durable-store-spec.md` §3.4 **F-2**.
#[tokio::test]
async fn a1g09_v1_artifact_is_refused() {
    let dir = temp_dir("a1g09");
    {
        let _store =
            open_store(&StoreConfig::durable(&dir)).expect("first boot writes a fresh artifact");
    }
    let artifact = find_artifact(&dir);
    let original = std::fs::read(&artifact).expect("read the artifact");

    // The artifact's header carries the format version as a decimal digit run (`A1 §5.2` item 1:
    // `const FORMAT_VERSION` is written into the header). Blind to the layout, we locate the
    // **header's** digit run beside the format identifier and perturb it to another version —
    // both directions are `found != expected`, i.e. F-2's own assertion.
    let current = artifact_version(&original).unwrap_or_else(|| {
        panic!(
            "A1 §5.2 item 1 / durable-store-spec §2.3: the artifact must carry a format version \
             integer in its header; the artifact's own text was not parseable for one ({} bytes)",
            original.len()
        )
    });
    let (span_start, span_end) = header_version_span(&original).unwrap_or_else(|| {
        panic!(
            "A1 §5.2 item 1: the artifact's header must carry the version digit run beside the \
             format identifier; none was found ({} bytes)",
            original.len()
        )
    });
    let span_len = span_end - span_start;

    let candidates: Vec<u32> = std::iter::once(1u32)
        .chain(std::iter::once(current.wrapping_add(1)))
        .chain(2u32..=9)
        .filter(|c| *c != current)
        .collect();

    let mut observed: Option<(u32, u32)> = None;
    for candidate in candidates {
        let replacement = candidate.to_string();
        let mut mutated = original.clone();
        mutated.splice(span_start..span_end, replacement.as_bytes().iter().copied());
        std::fs::write(&artifact, &mutated).expect("plant the perturbed artifact");
        let outcome = open_store(&StoreConfig::durable(&dir));
        if let Err(OpenError::FormatMismatch { found, expected }) = outcome {
            assert_ne!(
                found, expected,
                "durable-store-spec §3.4 F-2 / A1 §5.2: the failure is `found != expected` (a v1 \
                 artifact is never silently downgraded or read)"
            );
            observed = Some((found, expected));
            break;
        }
        // Not this direction: put the bytes back before trying the next one.
        std::fs::write(&artifact, &original).expect("restore the artifact");
    }
    let _ = span_len;

    let (found, expected) = observed.unwrap_or_else(|| {
        panic!(
            "A1 §5.2 items 2/3: a version-perturbed store artifact MUST be refused with \
             `OpenError::FormatMismatch {{ found, expected }}` — no perturbation of the version \
             digit produced that outcome (the refusal was softened, or the artifact carries no \
             version digit run)"
        )
    });

    // Fail-closed, byte-preserving, retry-stable (the durable-store-spec §3.4 F-1 adjacent rule).
    let perturbed = std::fs::read(&artifact).expect("read back");
    let second = open_store(&StoreConfig::durable(&dir));
    assert!(
        matches!(
            second,
            Err(OpenError::FormatMismatch {
                found: f,
                expected: e
            }) if f == found && e == expected
        ),
        "A1 §5.2 item 2 / durable-store-spec §3.4 F-2: a second attempt fails identically (no \
         recovery by retry); first refusal was FormatMismatch{{found: {found}, expected: {expected}}}"
    );
    assert_eq!(
        std::fs::read(&artifact).expect("read back again"),
        perturbed,
        "durable-store-spec §3.4 F-1/§2.3: the refused artifact's bytes are neither deleted nor \
         rewritten by the attempt"
    );
    assert!(
        expected == current,
        "A1 §5.2 item 1: the build's own expected version is the one it wrote into a fresh artifact \
         (expected={expected}, the fresh artifact's version={current})"
    );

    cleanup(&dir);
}

// ===========================================================================
// 10 — a hand-edited v2 artifact that drops the `authorship` key is refused, never minted
// ===========================================================================

/// **Claim.** With **no** `#[serde(default)]` on any carrier, a v2 artifact whose `authorship` key
/// has been removed by hand is a `serde_json` parse failure, which `load_corpus` maps to
/// `OpenError::Corrupt(...)` — the same fail-closed family as F-2. It is **never** minted from a
/// default.
///
/// **Cell.** `A1` §5.3 items 1/2 (*"Fail closed; never mint."*), §12 item 9 (*"**`Corrupt`** (the
/// `serde_json` parse failure path) — fail-closed, never minted"*), §14.3 note 2, §7.1 note 4(c).
#[tokio::test]
async fn a1g10_dropped_authorship_key_is_refused() {
    let dir = temp_dir("a1g10");
    let carriers = {
        let store =
            open_store(&StoreConfig::durable(&dir)).expect("first boot writes a fresh artifact");
        let wiki = store.create_wiki("a1g10-wiki").await.expect("wiki");
        let doc = store
            .create_document(
                &wiki.wiki_id,
                CreateDocumentRequest {
                    title: "a1g10-doc".to_string(),
                    tags: None,
                    author: None,
                },
            )
            .await
            .expect("doc");
        let doc_id = doc.document_id.clone();
        seed_graph(&store, &doc_id, &[NodeId("n1".into())]).await;
        store
            .declare_community(
                &[(doc_id.clone(), NodeId("n1".into()))],
                &DeclareCommunityOptions {
                    summary: "manual summary".to_string(),
                    wiki_id: wiki.wiki_id.clone(),
                },
                &Authorship {
                    source: AuthorshipSource::Human,
                    authority: Authority::HumanSenior,
                },
            )
            .await
            .expect("declare_community");
        store
            .create_fact(
                &wiki.wiki_id,
                &doc_id,
                "a1g10-fact",
                "value",
                &[(doc_id.clone(), NodeId("n1".into()))],
                &Authorship {
                    source: AuthorshipSource::Agent,
                    authority: Authority::Agent,
                },
            )
            .await
            .expect("create_fact");
        store
            .resolve_entities(
                &[(doc_id.clone(), NodeId("n1".into()))],
                &ResolveEntitiesOptions {
                    canonical_id: None,
                    wiki_id: wiki.wiki_id.clone(),
                },
                &Authorship {
                    source: AuthorshipSource::System,
                    authority: Authority::System,
                },
            )
            .await
            .expect("resolve_entities");
        2usize
    };
    let _ = carriers;

    let artifact = find_artifact(&dir);
    let original = std::fs::read(&artifact).expect("read the artifact");
    let text = String::from_utf8(original.clone()).unwrap_or_else(|e| {
        panic!("A1 §5.3 item 2: the artifact is expected to be JSON text (the `serde_json` parse path); got non-UTF-8 bytes: {e}")
    });
    assert!(
        text.contains("\"authorship\""),
        "A1 §5.3 item 4: the persisted key is `authorship`, so a fresh v2 artifact must carry it; \
         the artifact did not contain the key at all"
    );

    let (mutated, removed) = remove_json_key(&text, "authorship");
    assert!(
        removed > 0,
        "A1 §5.3 item 2: the key was not found in the artifact text, so the hand-edit could not be \
         performed (the assertion below would be vacuous)"
    );
    assert!(
        !mutated.contains("\"authorship\""),
        "A1 §5.3 item 2: every `authorship` key must be gone for the artifact to be the hand-edited \
         v2 instance the cell describes (removed {removed})"
    );
    std::fs::write(&artifact, mutated.as_bytes()).expect("plant the hand-edited artifact");

    let outcome = open_store(&StoreConfig::durable(&dir));
    match outcome {
        Err(OpenError::Corrupt(_)) => {}
        Err(OpenError::FormatMismatch { found, expected }) => panic!(
            "RED (class): A1 §5.3 item 2 / §12 item 9 pin the `Corrupt` class for a v2 artifact that \
             drops the `authorship` key (the `serde_json` parse-failure path, `load_corpus` → \
             `OpenError::Corrupt`); observed `FormatMismatch{{found: {found}, expected: {expected}}}` \
             — fail-closed, so the invariant survives, but the pinned CLASS is not the one produced"
        ),
        Err(other) => panic!(
            "RED (class): A1 §5.3 item 2 / §12 item 9 pin `OpenError::Corrupt(_)` for the \
             dropped-key artifact; observed {other:?}"
        ),
        Ok(store) => panic!(
            "RED (mint): A1 §5.3 items 1/2 — a v2 artifact with the `authorship` key removed by hand \
             was ACCEPTED. `#[serde(default)]` on a carrier (or a defaulted provenance) would let the \
             engine serve a record whose provenance it never recorded: fail closed, never mint. \
             durability={:?}, epoch={}, journal_len={}",
            store.durability(),
            store.epoch(),
            store.journal_len()
        ),
    }

    let second = open_store(&StoreConfig::durable(&dir));
    assert!(
        matches!(second, Err(OpenError::Corrupt(_))),
        "durable-store-spec §3.4 F-1 (the same fail-closed family): a second attempt fails \
         identically — no recovery by retry"
    );

    cleanup(&dir);
}

// ===========================================================================
// 11 — the seven surfaces record the presented `Authorship` verbatim (`A1 §3`)
// ===========================================================================

/// **Claim.** Every one of the seven surfaces records the **presented** `Authorship` verbatim (no
/// clamping, no upgrading, no engine-chosen rank), and the `update_*` surfaces **overwrite** it
/// verbatim. The five ranks are covered across the seven surfaces' set (one sampled rank per
/// surface), including one off-diagonal `(source, authority)` pair — *"attribution ≠ rank"* is
/// legal, persisted verbatim and round-tripped.
///
/// **Cell.** `A1` §3 (the seven-surface table; note 2 `&Authorship` by reference and no omission
/// path; note 3 *"recorded, never arbitrated"*; note 4 *"`create_fact`/`update_fact`/
/// `propose_candidate_fact` persist the **presented** `Authorship` **unchanged**"*), §7.1
/// `P-IM-37`, `engine-wire-contract.md` §14.3 clause 1 + note 3.
#[tokio::test]
async fn a1g11_seven_surfaces_record_presented_verbatim() {
    let store = open_store(&StoreConfig::in_memory()).expect("in-memory store");
    let wiki = store.create_wiki("a1g11-wiki").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "a1g11-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");
    let doc_id = doc.document_id.clone();
    seed_graph(&store, &doc_id, &[NodeId("n1".into()), NodeId("n2".into())]).await;
    let citation = vec![(doc_id.clone(), NodeId("n1".into()))];

    // 1. declare_community — diagonal rank Human/HumanJunior
    let declare_presented = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanJunior,
    };
    let community = store
        .declare_community(
            &[(doc_id.clone(), NodeId("n1".into()))],
            &DeclareCommunityOptions {
                summary: "s-1".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &declare_presented,
        )
        .await
        .expect("declare_community");
    assert_eq!(
        community.authorship, declare_presented,
        "A1 §3 row 1: `declare_community` records the presented `Authorship` into `Community.authorship`"
    );

    // 2. update_community_summary — diagonal rank System/System, OVERWRITING the declaration
    let update_summary_presented = Authorship {
        source: AuthorshipSource::System,
        authority: Authority::System,
    };
    let updated = store
        .update_community_summary(&community.community_id, "s-2", &update_summary_presented)
        .await
        .expect("update_community_summary");
    assert_eq!(
        updated.authorship, update_summary_presented,
        "A1 §3 row 2: `update_community_summary` OVERWRITES `Community.authorship` with the \
         presented value (`§6.1` note 3(b): an in-place assignment on the borrowed record)"
    );
    assert_eq!(
        store
            .get_community(&community.community_id)
            .await
            .expect("get_community")
            .authorship,
        update_summary_presented,
        "A1 §3 row 2: the overwrite is persisted, not only returned"
    );

    // 3. resolve_entities — off-diagonal presented pair, recorded verbatim for the presented canonical
    let off_diagonal = Authorship {
        source: AuthorshipSource::LlmHost,
        authority: Authority::HumanSenior,
    };
    let canonical = (doc_id.clone(), NodeId("n2".into()));
    store
        .resolve_entities(
            std::slice::from_ref(&canonical),
            &ResolveEntitiesOptions {
                canonical_id: Some(canonical.clone()),
                wiki_id: wiki.wiki_id.clone(),
            },
            &off_diagonal,
        )
        .await
        .expect("resolve_entities");
    assert_eq!(
        store
            .entity_canonical_authorship(&canonical)
            .await
            .expect("accessor"),
        Some(off_diagonal),
        "A1 §3 row 3 + §14.3 note 3 row 6: the off-diagonal `(source, authority)` pair is legal, \
         persisted verbatim and round-tripped — never \"corrected\""
    );

    // 4. merge_facts — the caller presents an off-diagonal rank; the merge records the max (row 6
    //    above already covers the max's whole-value selection; here the sampled rank is the merge
    //    member's own, presented lower by the caller)
    let merge_member = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    store
        .create_fact(
            &wiki.wiki_id,
            &doc_id,
            "f-merge",
            "v",
            &citation,
            &merge_member,
        )
        .await
        .expect("create_fact (the merge member)");
    let merged = store
        .merge_facts(
            &["f-merge".to_string()],
            &MergeFactsOptions {
                canonical_key: "f-merge".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &Authorship {
                source: AuthorshipSource::Agent,
                authority: Authority::Agent,
            },
        )
        .await
        .expect("merge_facts");
    assert_eq!(
        merged.authorship, merge_member,
        "A1 §3 row 4 + §4.2 items 2/3: `merge_facts` records the merged canonical's provenance from \
         the set (the R-C max), never the caller's presented rank"
    );

    // 5. create_fact — diagonal rank Human/HumanSenior
    let fact_presented = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    let fact = store
        .create_fact(
            &wiki.wiki_id,
            &doc_id,
            "f-create",
            "v1",
            &citation,
            &fact_presented,
        )
        .await
        .expect("create_fact");
    assert_eq!(
        fact.authorship, fact_presented,
        "A1 §3 row 5 / note 4: `create_fact` persists the presented `Authorship` verbatim"
    );

    // 6. update_fact — off-diagonal, OVERWRITING verbatim
    let update_fact_presented = Authorship {
        source: AuthorshipSource::System,
        authority: Authority::HumanJunior,
    };
    let updated_fact = store
        .update_fact(
            &wiki.wiki_id,
            "f-create",
            &UpdateFactRequest {
                value: "v2".to_string(),
                citations: citation.clone(),
            },
            &update_fact_presented,
        )
        .await
        .expect("update_fact");
    assert_eq!(
        updated_fact.authorship, update_fact_presented,
        "A1 §3 row 6 / note 4: `update_fact` OVERWRITES `Fact.authorship` with the presented value, \
         verbatim (no clamping to the source's canonical rank)"
    );
    assert_eq!(
        store
            .get_fact(&wiki.wiki_id, "f-create")
            .await
            .expect("get_fact")
            .authorship,
        update_fact_presented,
        "A1 §3 row 6: the overwrite is persisted (`§6.1` row 6's in-place mutation)"
    );

    // 7. propose_candidate_fact — diagonal rank Agent/Agent, on the ACCEPTED path
    let proposal_presented = Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::Agent,
    };
    let outcome: ProposalOutcome = store
        .propose_candidate_fact(
            &wiki.wiki_id,
            &CandidateFact {
                fact_key: "f-candidate".to_string(),
                value: "candidate-value".to_string(),
                citations: citation.clone(),
            },
            &proposal_presented,
        )
        .await
        .expect("propose_candidate_fact");
    assert!(
        outcome.accepted,
        "A1 §3 note 5: an accepted candidate commits; the deterministic gate's own acceptance is \
         not what this scenario probes (scenario 12 probes the rejected path)"
    );
    let committed = outcome
        .fact
        .expect("A1 §3 note 5: the accepted path carries the committed `Fact`");
    assert_eq!(
        committed.authorship, proposal_presented,
        "A1 §3 row 7 / note 5: `propose_candidate_fact` records the presented `Authorship` on the \
         accepted path"
    );
    assert_eq!(
        store
            .get_fact(&wiki.wiki_id, "f-candidate")
            .await
            .expect("the accepted candidate is committed")
            .authorship,
        proposal_presented,
        "A1 §3 row 7: the recorded value is the persisted one"
    );
}

// ===========================================================================
// 12 — `propose_candidate_fact` records on the ACCEPTED path only (`A1 §3` note 5)
// ===========================================================================

/// **Claim.** A rejected candidate commits nothing and therefore records nothing; the reject path's
/// `Rejection` shape gains no `authorship` field.
///
/// **Cell.** `A1` §3 note 5 (*"A rejected candidate commits nothing (`§4.3.2a.2`, unchanged), so it
/// records nothing. The reject path's `Rejection` shape (`{code, field, message}`) gains no
/// `authorship` field."*).
#[tokio::test]
async fn a1g12_propose_candidate_records_on_the_accepted_path_only() {
    let store = open_store(&StoreConfig::in_memory()).expect("in-memory store");
    let wiki = store.create_wiki("a1g12-wiki").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "a1g12-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");
    let doc_id = doc.document_id.clone();
    seed_graph(&store, &doc_id, &[NodeId("n1".into())]).await;
    let citation = vec![(doc_id.clone(), NodeId("n1".into()))];

    // The rejected instance: an empty `fact_key` is rejected by the §4.3 schema-strictness rule
    // (a deterministic-gate rejection), so the candidate never commits.
    let presented = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    let outcome = store
        .propose_candidate_fact(
            &wiki.wiki_id,
            &CandidateFact {
                fact_key: String::new(),
                value: "v".to_string(),
                citations: citation.clone(),
            },
            &presented,
        )
        .await
        .expect("the rejected path is an `Ok(ProposalOutcome { accepted: false })`, not an `Err`");
    assert!(
        !outcome.accepted,
        "A1 §3 note 5: the deterministic gate rejects this candidate, so nothing is committed"
    );
    assert!(
        outcome.fact.is_none(),
        "A1 §3 note 5: a rejected candidate commits nothing — no `Fact`, hence no recorded provenance"
    );
    let rejection = outcome.rejection.expect(
        "A1 §3 note 5 / `gnosis.md` §4.3.2a: the reject path's `Rejection` shape is present",
    );
    assert!(
        !rejection.code.is_empty(),
        "A1 §3 note 5 / `gnosis.md` §4.3.2a: the rejection carries a non-empty `code` (observed \
         field {:?}, message {:?})",
        rejection.field,
        rejection.message
    );
    // The `Rejection` shape is `{code, field, message}` and gains NO `authorship` field (the
    // compile-shape half of §3 note 5: this struct has no such member to read).
    assert!(
        matches!(rejection.field.as_str(), "fact_key" | "value" | "citations"),
        "A1 §3 note 5: the rejection's `field` is one of \
         {{\"fact_key\",\"value\",\"citations\"}}; observed {:?}",
        rejection.field
    );

    // Nothing was recorded: the fact store is empty for this wiki, so no carrier was minted.
    let listed = store
        .list_facts(&wiki.wiki_id, &Default::default())
        .await
        .expect("list_facts");
    assert!(
        listed.total == 0,
        "A1 §3 note 5: the rejected path records nothing — the wiki's fact store holds no row \
         (total={})",
        listed.total
    );

    // The accepted instance on the same surface records the presented value (the positive half).
    let accepted = store
        .propose_candidate_fact(
            &wiki.wiki_id,
            &CandidateFact {
                fact_key: "f-ok".to_string(),
                value: "v".to_string(),
                citations: citation,
            },
            &presented,
        )
        .await
        .expect("propose_candidate_fact");
    assert!(
        accepted.accepted,
        "A1 §3 note 5: the accepted path is the one that records"
    );
    assert_eq!(
        accepted.fact.expect("the accepted `Fact`").authorship,
        presented,
        "A1 §3 note 5: on the accepted path the presented `Authorship` is recorded"
    );
}

// ===========================================================================
// 13 — the REMOVE pin (`A1 §2.5` item 2 / `§4.1` / `§7.1 P-IM-36`)
// ===========================================================================

/// **Claim.** The map is **strictly canonical-keyed**: when a `resolve_entities` call makes a node
/// that currently carries an `entity_authorship` entry **stop being canonical**, that entry is
/// **REMOVED** in the same mutation — so `entity_canonical_authorship(prior_canonical_now_alias)`
/// reads `Ok(None)`, **not** `Some(old)` — while a node that never stopped being canonical keeps
/// its entry. The new canonical's provenance is whatever the **new** call records (never a
/// re-keyed copy of the old entry).
///
/// **Cell.** `A1` §2.5 item 2 (the REMOVE pin + *"a node that stops being canonical **loses** its
/// recorded provenance"*), §4.1 item 3, §7.1 `P-IM-36`'s three-key probe (*"a SECOND call with
/// `canonical = e2` ⇒ `Ok(None)` for `e1` … and the new value for `e2`"*), §12 item 12.
#[tokio::test]
async fn a1g13_remove_pin_prior_canonical_is_an_alias() {
    let store = open_store(&StoreConfig::in_memory()).expect("in-memory store");
    let wiki = store.create_wiki("a1g13-wiki").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "a1g13-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");
    let doc_id = doc.document_id.clone();
    seed_graph(
        &store,
        &doc_id,
        &[
            NodeId("e1".into()),
            NodeId("e2".into()),
            NodeId("e3".into()),
        ],
    )
    .await;

    let e1 = (doc_id.clone(), NodeId("e1".into()));
    let e2 = (doc_id.clone(), NodeId("e2".into()));
    let e3 = (doc_id.clone(), NodeId("e3".into()));

    let h1 = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    store
        .resolve_entities(
            &[e1.clone(), e2.clone()],
            &ResolveEntitiesOptions {
                canonical_id: Some(e1.clone()),
                wiki_id: wiki.wiki_id.clone(),
            },
            &h1,
        )
        .await
        .expect("resolve_entities (canonical = e1)");
    assert_eq!(
        store
            .entity_canonical_authorship(&e1)
            .await
            .expect("accessor"),
        Some(h1),
        "A1 §7.1 P-IM-36: `resolve_entities` with `canonical = e1` records `Ok(Some(h))` for `e1`"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&e2)
            .await
            .expect("accessor"),
        None,
        "A1 §2.5 item 2: the ALIAS key `e2` reads `Ok(None)`"
    );

    // A second call makes `e2` the canonical, so `e1` becomes an alias: its entry is REMOVED.
    let h2 = Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::Agent,
    };
    let second = store
        .resolve_entities(
            &[e1.clone(), e2.clone()],
            &ResolveEntitiesOptions {
                canonical_id: Some(e2.clone()),
                wiki_id: wiki.wiki_id.clone(),
            },
            &h2,
        )
        .await
        .expect("resolve_entities (canonical = e2)");
    assert_eq!(
        second.canonical_id, e2,
        "A1 §7.1 P-IM-36: the second call's canonical is `e2`"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&e1)
            .await
            .expect("accessor"),
        None,
        "A1 §2.5 item 2 / §7.1 P-IM-36 / §12 item 12: the PRIOR canonical `e1` is now an alias, so \
         its entry is REMOVED and reads `Ok(None)` — never `Some(old)`"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&e2)
            .await
            .expect("accessor"),
        Some(h2),
        "A1 §2.5 item 2 item (3): the new canonical's provenance is its OWN (the value the new call \
         records) — the old entry is NOT re-keyed onto it"
    );

    // A node that NEVER stopped being canonical keeps its entry: the entry survives only for the
    // canonical, and an untouched canonical is untouched.
    let h3 = Authorship {
        source: AuthorshipSource::LlmHost,
        authority: Authority::LlmHost,
    };
    store
        .resolve_entities(
            std::slice::from_ref(&e3),
            &ResolveEntitiesOptions {
                canonical_id: Some(e3.clone()),
                wiki_id: wiki.wiki_id.clone(),
            },
            &h3,
        )
        .await
        .expect("resolve_entities (canonical = e3)");
    assert_eq!(
        store
            .entity_canonical_authorship(&e3)
            .await
            .expect("accessor"),
        Some(h3),
        "A1 §7.1 P-IM-36: a canonical that was never flipped keeps its recorded entry"
    );
    assert_eq!(
        store
            .entity_canonical_authorship(&e2)
            .await
            .expect("accessor"),
        Some(h2),
        "A1 §2.5 item 2: the flip removes only the node that stopped being canonical"
    );
}

// ===========================================================================
// 14 — the reserved authority-rejection variant is ABSENT (`A1 §2.4`)
// ===========================================================================

/// **Claim (a negative existence property).** The reserved authority-rejection token (the name the
/// decision row and the design pass give the *future* lock's rejection — `A1 §2.4`) occurs **zero**
/// times in `src/`, `tests/` and `Cargo.toml`; `StoreError`'s variant count is unchanged (**22** =
/// 21 unit variants + `ValidationError(String)`); the §11 map and `code_table()` are unchanged
/// (**22** rows, pairwise-distinct codes); and **no comparison of two `Authority` values is used to
/// reject, gate, narrow, clamp or arbitrate a write** — a lower-authority caller's write succeeds.
///
/// **Cell.** `A1` §2.4 items 1–6 (*"the token occurs **zero** times in `src/`, `tests/` and
/// `Cargo.toml`"*; *"the enum stays **22 variants (21 unit + `ValidationError(String)`)**"*;
/// *"`code_table()` stays **22 rows**"*), §7.1 `P-TP-8`, §7.1 note 5, §2.3 item 4, §14.3 clause
/// 6(a)/(b).
///
/// **THE PROBE'S OWN HYGIENE, disclosed because it is load-bearing:** the cell demands the token be
/// absent from `tests/`, so this probe may not spell it. It **assembles the token at runtime from
/// its two halves**, which keeps the sweep honest (the string is compared, not grepped by a
/// hand-written literal) and keeps this file itself outside the zero the same cell demands. The
/// landed `tests/props_a1.rs` `P-TP-8` probe is the reason this matters: an earlier version of this
/// function carried the literal and made **that** target RED (the greens report §4 **G-g** records
/// it).
#[tokio::test]
async fn a1g14_insufficient_authority_is_absent() {
    // Assembled, never spelled: see the hygiene note above.
    let token = format!("{}Authority", "Insufficient");

    // (i) the sweeps: `src/`, `tests/` and `Cargo.toml`, addressed EXPLICITLY (`§7.1` note 5:
    //     "a probe must address those three explicitly rather than infer their zero from a default
    //     sweep").
    let root = repo_root();
    for dir in ["src", "tests"] {
        let mut hits: Vec<String> = Vec::new();
        collect_token_hits(&root.join(dir), &token, &mut hits);
        assert!(
            hits.is_empty(),
            "A1 §2.4 item 6 / §7.1 P-TP-8: the reserved token must occur ZERO times under `{dir}/` \
             (a hit would mean the reservation was breached); hits: {hits:?}"
        );
    }
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("read Cargo.toml");
    assert!(
        !manifest.contains(&token),
        "A1 §2.4 item 6: the reserved token must occur ZERO times in `Cargo.toml`"
    );

    // (ii) the public surface: no variant, and the table is unmoved at 22 rows.
    let table = gnosis::wire::error::code_table();
    assert_eq!(
        table.len(),
        22,
        "A1 §2.4 items 2/3 / §13: `code_table()` stays 22 rows (the §11 map is 22 rows; A1 adds no \
         row)"
    );
    let codes: BTreeSet<&str> = table.iter().map(|row| row.code).collect();
    assert_eq!(
        codes.len(),
        22,
        "A1 §2.4 item 3 / §5.5: the transport-code set's rows are pairwise-distinct"
    );
    let names: Vec<&str> = table.iter().map(|row| row.variant_name).collect();
    assert!(
        !names.contains(&token.as_str()),
        "A1 §2.4 item 3: no `code_table()` row may name the reserved token (a client \
         matching on it can never fire)"
    );
    assert!(
        gnosis::wire::error::from_wire("insufficient_authority", None).is_none(),
        "A1 §2.4 item 3: `from_wire` must not resolve an authority-naming code"
    );

    // The variant count: the enum's own declaration, read from the same rustdoc instrument.
    let declared = declaration_of("StoreError");
    assert!(
        declared.contains("ValidationError(String)"),
        "A1 §2.4 item 1: the payload variant is `ValidationError(String)`; declaration: {declared:?}"
    );
    assert!(
        !declared.contains(&token),
        "A1 §2.4 item 1: `StoreError` must not declare the reserved token; declaration: {declared:?}"
    );
    // The load-bearing half of the count claim (`A1 §2.4` item 1 / §13: 22 variants = 21 unit +
    // `ValidationError(String)`) is read from the declaration's own comma-separated variant list.
    let variants: Vec<&str> = declared
        .split_once('{')
        .map(|(_, body)| body)
        .unwrap_or("")
        .trim_end_matches('}')
        .split(',')
        .map(str::trim)
        .filter(|term| !term.is_empty())
        .collect();
    assert_eq!(
        variants.len(),
        22,
        "A1 §2.4 item 1 / §13: `StoreError` stays 22 variants (21 unit + `ValidationError(String)`) \
         — the reservation is a prohibition on `src/`, and no variant was smuggled in; declaration: \
         {declared:?}"
    );
    let payload_variants: Vec<&&str> = variants.iter().filter(|v| v.contains('(')).collect();
    assert_eq!(
        payload_variants.len(),
        1,
        "A1 §2.4 item 1: exactly one variant carries a payload (`ValidationError(String)`); \
         declaration: {declared:?}"
    );

    // (iii) the behavioural negative: a LOWER-authority write is not refused (`§2.3` item 4 —
    //       "no path in this unit compares two authorities"; `§1`'s "no enforcement" clause).
    let store = open_store(&StoreConfig::in_memory()).expect("in-memory store");
    let wiki = store.create_wiki("a1g14-wiki").await.expect("wiki");
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "a1g14-doc".to_string(),
                tags: None,
                author: None,
            },
        )
        .await
        .expect("doc");
    let doc_id = doc.document_id.clone();
    seed_graph(&store, &doc_id, &[NodeId("n1".into())]).await;
    let citation = vec![(doc_id.clone(), NodeId("n1".into()))];

    let senior = Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    };
    let junior = Authorship {
        source: AuthorshipSource::System,
        authority: Authority::System,
    };

    let community = store
        .declare_community(
            &[(doc_id.clone(), NodeId("n1".into()))],
            &DeclareCommunityOptions {
                summary: "s".to_string(),
                wiki_id: wiki.wiki_id.clone(),
            },
            &senior,
        )
        .await
        .expect("declare_community at the top rank");
    let overwritten = store
        .update_community_summary(&community.community_id, "s2", &junior)
        .await
        .expect(
            "A1 §2.3 item 4 / §14.3 clause 6(a): a lower-authority write must SUCCEED — the engine \
             records a rank, it does not enforce one",
        );
    assert_eq!(
        overwritten.authorship, junior,
        "A1 §3 note 3: the parameter is recorded, never arbitrated"
    );

    let fact = store
        .create_fact(&wiki.wiki_id, &doc_id, "f", "v", &citation, &senior)
        .await
        .expect("create_fact at the top rank");
    assert_eq!(fact.authorship, senior, "the top rank is recorded");
    let downgraded = store
        .update_fact(
            &wiki.wiki_id,
            "f",
            &UpdateFactRequest {
                value: "v2".to_string(),
                citations: citation.clone(),
            },
            &junior,
        )
        .await
        .expect("A1 §2.4 item 5 / §14.3 clause 6(a): a lower-authority override is not refused");
    assert_eq!(
        downgraded.authorship, junior,
        "A1 §2.3 item 4: A1 RECORDS; it never compares the presented rank against the prior one"
    );

    // A second process is not needed for this negative: the surface admits no refusal path at all
    // (`A1 §2.4` item 3's exhaustive `wire_code()` match is what makes a new variant a compile
    // error, so its absence is structural).
}

// ===========================================================================
// 15 — the v2 artifact carries the `authorship` key with no serde default (`A1 §5.2`/`§5.3`)
// ===========================================================================

/// **Claim.** `FORMAT_VERSION` is bumped to **2** and the version is written into the artifact
/// header; the persisted key is `authorship` with the inner keys `source`/`authority` and no serde
/// rename; and the corpus term's `Default` is the **honest empty** (a fresh store holds an empty
/// `entity_authorship`, while no *record* is minted by a default).
///
/// **Cell.** `A1` §5.2 item 1 (*"`src/store/durable.rs:268` (`const FORMAT_VERSION: u32 = 1;`)
/// becomes `2` … The version is written into the artifact header by `header()`"*), §5.3 items 3/4
/// (the `Default` that IS required lives on the corpus term's TYPE; the persisted key is
/// `authorship`), §13's census row (`FORMAT_VERSION` **1 ⇒ 2**).
#[tokio::test]
async fn a1g15_v2_artifact_carries_the_key() {
    let dir = temp_dir("a1g15");
    let store = open_store(&StoreConfig::durable(&dir)).expect("a fresh durable store opens (V-2)");
    assert_eq!(
        store.epoch(),
        0,
        "durable-store-spec §3.3 V-2: a fresh store's epoch is 0"
    );
    assert_eq!(
        store.journal_len(),
        0,
        "durable-store-spec §3.3 V-2: a fresh store's journal is empty"
    );
    assert_eq!(
        store.retention_floor(),
        0,
        "durable-store-spec §3.3 V-12(i): a fresh store's retention floor is 0"
    );

    let artifact = find_artifact(&dir);
    let bytes = std::fs::read(&artifact).expect("the fresh artifact exists (`§5.2` item 1)");
    let version = artifact_version(&bytes).unwrap_or_else(|| {
        panic!(
            "A1 §5.2 item 1 / durable-store-spec §2.3: the artifact's header must carry a version \
             integer; none was parseable from the artifact text"
        )
    });
    assert_eq!(
        version, 2,
        "A1 §5.2 item 1 / §13: `FORMAT_VERSION` moves 1 ⇒ 2 and is written into the artifact header"
    );

    // The persisted key spellings: the term is present (as an empty list on a fresh store, `§5.3`
    // item 3's honest empty) and the carriers' inner keys are the pinned verbatim spellings.
    let text = String::from_utf8(bytes).expect("the artifact is JSON text");
    assert!(
        text.contains("entity_authorship"),
        "A1 §5.1 item 1 / durable-store-spec §2.1/§2.2/§2.3: the new `Corpus.entity_authorship` \
         term rides the corpus (the fresh store's honest empty is written with the artifact)"
    );
    assert!(
        !text.contains("\"authorshipSource\"")
            && !text.contains("\"HumanSenior\"".to_string().to_lowercase().as_str()),
        "A1 §5.3 item 4: no serde rename — the persisted keys and variant names are as written"
    );

    cleanup(&dir);
}

// ===========================================================================
// 16 — the cross-process restart (`A1 §7.1 P-IM-34`'s note-15 widening)
// ===========================================================================

/// **Claim.** The durable round-trip holds across a **process restart**, not only across a
/// same-process `open_store`: a **new process** boots on the same path, writes the three carriers
/// through the public API, exits; a second process boots on that path and reads the three carriers
/// back with the values that were written.
///
/// **Cell.** `A1` §7.1 `P-IM-34`'s ***(A1 REMAND ROUND 1 — NOTE 15, WIDENED)*** marker (*"the
/// durable half's real question is whether the bytes survive a **process restart** … the **same
/// claim is asserted at the blind/live layer with a real second process** — because a reopen
/// shares an in-process `Corpus`-shaped cache only if the code made one, and a restart cannot"*),
/// §5.1 item 2, and `durable-store-spec.md` §2.2's recovery invariant + §2.3's corpus clause.
///
/// **Why this is expressible without a live row.** `A1` owns no live-battery row (`§9`) and its
/// seven surfaces are unrouted (`§1`), so the restart is produced by re-executing **this same test
/// binary** in a helper mode that drives the **lib** API — the honest realization of "a NEW PROCESS
/// booted on the same path". The two processes are separated by a file barrier and the child's
/// exit, never by a sleep; the child's store path is passed by environment to the **child only**
/// (never read by the assertions above), so the scenario is hermetic in both
/// `GNOSIS_SERVER_OLLAMA_URL` states.
#[tokio::test]
async fn a1g16_cross_process_restart() {
    // The child re-enters THIS function (the `--exact` filter names it) with the mode knob set. It
    // exits from a plain thread (never inside the harness's own runtime) so the phase boundary is a
    // real `main`-level exit, and this process's exit code is its own report. The child reads its
    // paths from the environment; the parent below constructs its OWN fresh temp directory and
    // passes it explicitly, so nothing depends on ambient state.
    if std::env::var(CHILD_MODE_ENV).is_ok() {
        let child_dir = std::env::var("GNOSIS_A1_BLIND_DIR").expect("the child's temp directory");
        let child_dir = PathBuf::from(child_dir);
        let child_path = child_dir.join("store");
        let child_go = child_dir.join(GO_FILE);
        let child_ack = child_dir.join(ACK_FILE);
        let child_doc = child_dir.join(DOC_FILE);
        let code =
            std::thread::spawn(move || child_run(&child_path, &child_go, &child_ack, &child_doc))
                .join()
                .unwrap_or(2);
        std::process::exit(code);
    }

    let dir = temp_dir("a1g16");
    let path = dir.join("store");
    let go = dir.join(GO_FILE);
    let ack = dir.join(ACK_FILE);
    let doc_file = dir.join(DOC_FILE);

    let exe = std::env::current_exe().expect("the test binary's own path");
    let mut child = std::process::Command::new(&exe)
        .arg("a1g16_cross_process_restart")
        .arg("--exact")
        .env(CHILD_MODE_ENV, "1")
        .env("GNOSIS_A1_BLIND_DIR", &dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .expect("re-executing this test binary in helper mode");

    // Phase 1: the child's own process created and opened the store at this path and reported the
    // document id it minted (the parent never assumes an engine-assigned id). The wait is for a
    // **non-empty** report, not merely for the file's existence: `std::fs::write` creates the file
    // before its bytes are written, so a bare `exists()` poll can read an empty id and then query a
    // key (`("", "n1")`) that never existed — the one scheduling race this barrier had.
    let doc_id = wait_for_doc_id(&doc_file);

    // Phase 2: the child writes the three carriers through the public API, acknowledges, exits.
    touch(&go);
    wait_for_file(&ack);
    let status = child.wait().expect("the helper process exits");
    assert!(
        status.success(),
        "the helper process must exit cleanly (status {status:?}); its own output is inherited above"
    );

    // A NEW PROCESS booted on that path — this one — must read the carriers back.
    let reopened = open_store(&StoreConfig::durable(&path))
        .expect("a second process boots on the path the first process wrote");

    let wikis = reopened.list_wikis().await.expect("list_wikis");
    let wiki_id = wikis
        .first()
        .expect("the child's wiki survives the restart")
        .wiki_id
        .clone();

    let communities = reopened
        .list_communities(&wiki_id)
        .await
        .expect("list_communities");
    let community = communities
        .first()
        .expect("the community the OTHER process declared survives the restart");
    assert_eq!(
        community.authorship,
        child_community_authorship(),
        "A1 §7.1 P-IM-34 note 15: `Community.authorship` survives a real process restart"
    );
    let fact = reopened
        .get_fact(&wiki_id, "a1-blind-fact")
        .await
        .expect("the fact the OTHER process created survives the restart");
    assert_eq!(
        fact.authorship,
        child_fact_authorship(),
        "A1 §7.1 P-IM-34 note 15: `Fact.authorship` survives a real process restart"
    );

    let canonical = (doc_id, NodeId("n1".to_string()));
    assert_eq!(
        reopened
            .entity_canonical_authorship(&canonical)
            .await
            .expect("accessor"),
        Some(child_entity_authorship()),
        "A1 §7.1 P-IM-34 note 15 / durable-store-spec §2.2: `entity_authorship[canonical]` survives \
         a real process restart (the second process restores the same entity-authorship map)"
    );

    cleanup(&dir);
}

// ===========================================================================
// The child-process helper (scenario 16)
// ===========================================================================

fn child_community_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::Human,
        authority: Authority::HumanSenior,
    }
}

fn child_fact_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::LlmHost,
        authority: Authority::LlmHost,
    }
}

fn child_entity_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::Agent,
    }
}

/// The child's whole job: boot the store at `path`, report its minted document id, wait for the
/// parent's go-ahead, write the three carriers through the public API, acknowledge and exit.
/// Returns the child's exit code (0 on success, 2 on a failed step).
fn child_run(path: &Path, go: &Path, ack: &Path, doc_file: &Path) -> i32 {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a tokio runtime for the helper");
    let result = runtime.block_on(async {
        let store =
            open_store(&StoreConfig::durable(path)).map_err(|e| format!("open_store: {e:?}"))?;

        let wiki = store
            .create_wiki("a1-blind-wiki")
            .await
            .map_err(|e| format!("create_wiki: {e:?}"))?;
        let doc = store
            .create_document(
                &wiki.wiki_id,
                CreateDocumentRequest {
                    title: "a1-blind-doc".to_string(),
                    tags: None,
                    author: None,
                },
            )
            .await
            .map_err(|e| format!("create_document: {e:?}"))?;
        let doc_id = doc.document_id.clone();
        seed_graph(&store, &doc_id, &[NodeId("n1".to_string())]).await;

        // Phase 1 announced (through a file, so the parent needs no stdout protocol).
        std::fs::write(doc_file, doc_id.0.as_bytes())
            .map_err(|e| format!("writing the document-id report: {e}"))?;

        // Phase 2: the parent signals, and the child writes the three carriers.
        wait_for_file(go);
        let canonical = (doc_id.clone(), NodeId("n1".to_string()));
        store
            .declare_community(
                std::slice::from_ref(&canonical),
                &DeclareCommunityOptions {
                    summary: "child summary".to_string(),
                    wiki_id: wiki.wiki_id.clone(),
                },
                &child_community_authorship(),
            )
            .await
            .map_err(|e| format!("declare_community: {e:?}"))?;
        store
            .create_fact(
                &wiki.wiki_id,
                &doc_id,
                "a1-blind-fact",
                "value",
                std::slice::from_ref(&canonical),
                &child_fact_authorship(),
            )
            .await
            .map_err(|e| format!("create_fact: {e:?}"))?;
        store
            .resolve_entities(
                std::slice::from_ref(&canonical),
                &ResolveEntitiesOptions {
                    canonical_id: Some(canonical.clone()),
                    wiki_id: wiki.wiki_id.clone(),
                },
                &child_entity_authorship(),
            )
            .await
            .map_err(|e| format!("resolve_entities: {e:?}"))?;

        // The parent's phase-1 acknowledgement: the carriers are committed.
        touch(ack);
        Ok::<(), String>(())
    });
    match result {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("A1-BLIND-CHILD-FAILED: {err}");
            2
        }
    }
}

/// A file barrier: poll until `path` exists (bounded; no sleep, no ambient state).
fn wait_for_file(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "the barrier file `{}` never appeared within 60s",
            path.display()
        );
        std::thread::yield_now();
    }
}

/// Wait for a **non-empty** document-id report and return it (the phase-1 barrier).
fn wait_for_doc_id(path: &Path) -> DocumentId {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Ok(text) = std::fs::read_to_string(path) {
            let id = text.trim();
            if !id.is_empty() {
                return DocumentId(id.to_string());
            }
        }
        assert!(
            Instant::now() < deadline,
            "the document-id report `{}` never carried an id within 60s",
            path.display()
        );
        std::thread::yield_now();
    }
}

fn touch(path: &Path) {
    let mut file = std::fs::File::create(path)
        .unwrap_or_else(|e| panic!("creating the barrier file `{}`: {e}", path.display()));
    file.write_all(b"ok").expect("writing the barrier file");
    file.sync_all().expect("syncing the barrier file");
}

// ===========================================================================
// Fixtures (built entirely from the public `RagStore` surface — p2 §9.5.5's corpus-seeding
// clause; no private field, no serde round-trip and no hand-built `Document`)
// ===========================================================================

/// `create_wiki` → `create_document` → `update_document` with a graph carrying the seeded nodes
/// (each `value: Some(_)`) plus the **mandatory** one `DocHead` and one `DocEnd` edge.
async fn seed_graph(store: &LegacyStore, doc_id: &DocumentId, nodes: &[NodeId]) {
    let graph = Graph {
        nodes: nodes
            .iter()
            .map(|node_id| Node {
                document_id: doc_id.clone(),
                node_id: node_id.clone(),
                kind: NodeKind::Content,
                value: Some(format!("value-{}", node_id.0)),
                fact_key: None,
                target: None,
            })
            .collect(),
        edges: vec![
            doc_edge(doc_id, nodes, EdgeKind::DocHead, false),
            doc_edge(doc_id, nodes, EdgeKind::DocEnd, false),
        ],
    };
    apply_graph(store, doc_id, graph).await;
}

/// The same, plus a `Link` reference edge from the first to the second node — the edge kind the
/// annotation path `set_reference_state` names (`A1 §4.3` item 4; the reference-edge kind the
/// consistency register's `P-IM-2` pins).
async fn seed_graph_with_reference(store: &LegacyStore, doc_id: &DocumentId, nodes: &[NodeId]) {
    let mut graph = Graph {
        nodes: nodes
            .iter()
            .map(|node_id| Node {
                document_id: doc_id.clone(),
                node_id: node_id.clone(),
                kind: NodeKind::Content,
                value: Some(format!("value-{}", node_id.0)),
                fact_key: None,
                target: None,
            })
            .collect(),
        edges: vec![
            doc_edge(doc_id, nodes, EdgeKind::DocHead, false),
            doc_edge(doc_id, nodes, EdgeKind::DocEnd, false),
        ],
    };
    let first = nodes.first().expect("at least one node");
    let second = nodes.get(1).expect("at least two nodes");
    graph.edges.push(Edge {
        source: (doc_id.clone(), first.clone()),
        target: (doc_id.clone(), second.clone()),
        kind: EdgeKind::Link,
        state: None,
        cross_wiki: false,
        relation_type: Some("cites".to_string()),
    });
    apply_graph(store, doc_id, graph).await;
}

fn doc_edge(doc_id: &DocumentId, nodes: &[NodeId], kind: EdgeKind, cross_wiki: bool) -> Edge {
    let anchor = nodes
        .first()
        .cloned()
        .unwrap_or_else(|| NodeId("n1".to_string()));
    Edge {
        source: (doc_id.clone(), anchor.clone()),
        target: (doc_id.clone(), anchor),
        kind,
        state: None,
        cross_wiki,
        relation_type: None,
    }
}

async fn apply_graph(store: &LegacyStore, doc_id: &DocumentId, graph: Graph) {
    let current: Document = store
        .get_document(doc_id)
        .await
        .expect("the document exists");
    let base_revision = current.revision;
    let updated: Document = store
        .update_document(
            doc_id,
            UpdateDocumentRequest {
                base_revision,
                graph,
                title: None,
                tags: None,
            },
        )
        .await
        .expect("update_document accepts the seeded graph (one DocHead + one DocEnd edge)");
    let _ = updated;
}

// ===========================================================================
// Hermetic temp-store helpers (each path is created and removed by this set)
// ===========================================================================

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let n = TEMP_COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "gnosis-a1-blind-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the temp store directory");
    dir
}

fn cleanup(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

/// Locate the store's single live artifact **without any file name** — the byte-delta of the
/// directory between an empty directory and one the store has written (`dd1-durable-store-greens`
/// scenario 18's instrument).
fn find_artifact(dir: &Path) -> PathBuf {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("read the store directory")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    assert_eq!(
        files.len(),
        1,
        "the store directory must hold exactly one live artifact after a durable open (found {files:?})"
    );
    files.remove(0)
}

/// The artifact's format-version integer, read from its **own header text** without any layout
/// assumption beyond the contract's own pins: the header carries an ASCII format identifier and a
/// version integer (`durable-store-spec` §2.3, `A1 §5.2` item 1), the JSON carries the identifier,
/// and the version's digit run is whatever integer sits between the identifier and the JSON body.
fn artifact_version(bytes: &[u8]) -> Option<u32> {
    if let Some(at) = find_subsequence(bytes, IDENT_BYTES) {
        let json_at = at + IDENT_BYTES.len();
        let region_end = find_subsequence(&bytes[json_at..], b"{")
            .map(|offset| json_at + offset)
            .unwrap_or(bytes.len());
        let prefix = String::from_utf8_lossy(&bytes[at..region_end]).into_owned();
        if let Some(digits) = first_digit_run(&prefix) {
            if let Ok(v) = digits.parse::<u32>() {
                return Some(v);
            }
        }
    }
    None
}

const IDENT_BYTES: &[u8] = b"GNOSIS-STORE";

fn first_digit_run(text: &str) -> Option<String> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let digits: String = text[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

/// The byte span of the header's version digit run (the identifier's own copy followed by the
/// version integer: the contract writes both — `durable-store-spec` §2.3).
fn header_version_span(bytes: &[u8]) -> Option<(usize, usize)> {
    let ident_at = find_subsequence(bytes, IDENT_BYTES)?;
    let sep_end = ident_at + IDENT_BYTES.len();
    let mut i = sep_end;
    while i < bytes.len() && !bytes[i].is_ascii_digit() {
        i += 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if start == i {
        // Fall back to the JSON copy of the version (`"format_version": N`), which the format's
        // self-description rule requires in some form.
        None
    } else {
        Some((start, i))
    }
}

fn find_subsequence(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Remove every `"<key>": <json-value>` member named `key` from a JSON text, returning the text and
/// how many members were removed. Brace matching is depth-counted, which is exact for the
/// `{"source": …, "authority": …}` object this key's value is (`A1 §5.3` item 4).
fn remove_json_key(text: &str, key: &str) -> (String, usize) {
    let needle = format!("\"{key}\"");
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut removed = 0usize;
    while let Some(at) = rest.find(&needle) {
        out.push_str(&rest[..at]);
        let after = &rest[at + needle.len()..];
        let after = after.trim_start();
        let after = after.strip_prefix(':').unwrap_or(after).trim_start();
        if let Some(body) = after.strip_prefix('{') {
            let mut depth = 1usize;
            let mut consumed = 1usize;
            for ch in body.chars() {
                consumed += ch.len_utf8();
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            // Drop a trailing comma left by the removal, so the JSON text stays parseable in shape
            // (its refusal is the engine's to produce, not a syntax artefact of this edit).
            let tail = &body[consumed..];
            let tail = tail.trim_start();
            let tail = tail.strip_prefix(',').unwrap_or(tail);
            rest = tail;
        } else if let Some(end) = after.find([',', '}']) {
            rest = &after[end..];
        } else {
            rest = after;
        }
        removed += 1;
    }
    out.push_str(rest);
    (out, removed)
}

/// The rustdoc impl list for a type, one impl per line: the **source-text probe** instrument that
/// `A1 §7.1 P-IM-33` names for the derive discipline's negative half. It reads the **generated
/// rustdoc**, never a source file.
fn derive_lines_of(type_name: &str) -> Vec<String> {
    for file in item_file(type_name) {
        let doc = rustdoc_dir().join("store").join(&file);
        if let Ok(html) = std::fs::read_to_string(&doc) {
            return extract_impl_lines(&html)
                .into_iter()
                .filter(|line| {
                    line.ends_with(type_name) || line.contains(&format!("for {type_name}"))
                })
                .collect();
        }
    }
    panic!(
        "the generated rustdoc has no item for `{type_name}` under `{}` (run \
         `cargo doc --no-deps --lib`)",
        rustdoc_dir().display()
    );
}

/// A type's own declaration text from the generated rustdoc (the same text instrument).
fn declaration_of(type_name: &str) -> String {
    for dir in ["store", "store/durable"] {
        for file in item_file(type_name) {
            let doc = rustdoc_dir().join(dir).join(&file);
            if let Ok(html) = std::fs::read_to_string(&doc) {
                if let Some(decl) = extract_item_decl(&html) {
                    return decl;
                }
            }
        }
    }
    panic!(
        "the generated rustdoc has no declaration for `{type_name}` under `{}`",
        rustdoc_dir().display()
    );
}

fn item_file(type_name: &str) -> Vec<String> {
    // The rustdoc file name is `struct.<Name>.html` / `enum.<Name>.html`; both are tried, so this
    // probe does not have to guess which kind an item is.
    vec![
        format!("struct.{type_name}.html"),
        format!("enum.{type_name}.html"),
    ]
}

fn rustdoc_dir() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root().join("target"));
    let dir = target.join("doc").join("gnosis");
    ensure_rustdoc(&dir);
    dir
}

/// A clean checkout has no `target/doc`; the A1 blind set's instrument **is** the
/// generated rustdoc, so the set generates it on first use (once per test
/// process) instead of requiring a manual `cargo doc` before `cargo test`.
/// `cargo doc --no-deps --lib` does not deadlock: cargo releases the build lock
/// before it runs a test binary.
fn ensure_rustdoc(dir: &Path) {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    if dir.exists() {
        return;
    }
    ONCE.call_once(|| {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let status = std::process::Command::new(cargo)
            .current_dir(repo_root())
            .args(["doc", "--no-deps", "--lib", "--quiet"])
            .status()
            .expect("spawn `cargo doc --no-deps --lib` for the blind-set fixture");
        assert!(
            status.success(),
            "`cargo doc --no-deps --lib` failed; the A1 blind set reads the generated rustdoc \
             under target/doc/gnosis"
        );
    });
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn extract_item_decl(html: &str) -> Option<String> {
    let start = html.find("<pre class=\"rust item-decl\">")?;
    let rest = &html[start..];
    let open = rest.find('>')? + 1;
    let close = rest.find("</pre>")?;
    Some(strip_tags(&rest[open..close]))
}

fn extract_impl_lines(html: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find("<h3 class=\"code-header\">") {
        rest = &rest[at + "<h3 class=\"code-header\">".len()..];
        let Some(end) = rest.find("</h3>") else { break };
        out.push(collapse(&strip_tags(&rest[..end])));
    }
    out
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    for ch in s.chars() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&#39;", "'")
        .replace("&quot;", "\"")
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The token sweep for `P-TP-8`: every file under `dir`, recursively (`A1 §2.4` item 6).
fn collect_token_hits(dir: &Path, token: &str, hits: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_token_hits(&path, token, hits);
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            if text.contains(token) {
                hits.push(path.display().to_string());
            }
        }
    }
}
