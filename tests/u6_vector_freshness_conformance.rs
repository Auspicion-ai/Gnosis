//! §7.2 P2 **U6 — the vector-index freshness / honesty predicate** — lib-level
//! conformance layer (`tests/u6_vector_freshness_conformance.rs`).
//!
//! TestWriter-derived **from the spec alone** (`docs/specs/p2-gnosis-server.md`
//! **§9.5.6**: the honesty predicate, the six-surface table, the per-site
//! consultation clause, the valid/fail state table; §5.8/§5.9; §10; §11; plus
//! `docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6's `R-L4`, read only
//! to know what is **not** asserted here).
//!
//! ## The pinned predicate (§9.5.6)
//!
//! ```text
//! vector_index_is_fresh(snapshot, store) ≜ snapshot.vectors.is_some()
//!                                          ∧ snapshot.epoch == store.epoch()
//! subsystems.vector == vector_index_is_fresh(&snap, store.epoch())
//! ```
//!
//! Surface #1 is **lib-visible** (`gnosis::vector_index_is_fresh`), total and
//! pure; surface #2 pins **one predicate, four consultation sites, two pinned
//! outcomes** — the status derivation and the two **explicit** legs
//! (`vector_search`, the `mode=vector` `rag_query` leg) refuse with the
//! **existing** `StoreError::VectorIndexUnavailable` (FS-14 ⇒ 503
//! `vector_index_unavailable`), while the **fusion** (`hybrid`) site consults the
//! **same** predicate with its refuse **suppressed** (empty leg, `Ok`).
//!
//! ## Coverage (the states this file owns)
//!
//! | # | state (§9.5.6's valid/fail table) | test |
//! | --- | --- | --- |
//! | 1 | valid — a fresh (epoch-aligned) index-bearing snapshot | `u6_surface_1_…` (the aligned boundary), `u6_hybrid_…` (the aligned control) |
//! | 2 | valid — a caller-built fresh snapshot whose epoch matches | `u6_surface_1_…` |
//! | 3 | fail — the index is **STALE** (the unit's primary case) | `u6_stale_index_…` (this file), `u6_state_3_…` (`tests/u5_boot_vector_index_conformance.rs`, the pinned home of the new case) |
//! | 4 | fail — READY, no index at all | `tests/u5_boot_vector_index_conformance.rs` (state 6, unchanged) |
//! | 5 | fail — stale index **and** no provider | `u6_stale_index_with_no_provider_is_still_fs14_not_fs13` |
//! | 6 | fail-adjacent — `hybrid` with a stale index ⇒ `Ok`, empty vector leg | `u6_hybrid_stale_vector_leg_is_empty_and_the_query_is_ok` |
//! | 7 | fail — a non-READY store ⇒ FS-8 (FS-14 unreachable there) | `u6_non_ready_store_with_a_stale_index_is_fs8_engine_unavailable` |
//! | 8 | fail — fresh index, provider gone at query time ⇒ FS-13 | `tests/u5_boot_vector_index_conformance.rs` (state 7, epoch-aligned) |
//! | 9 | `GET /engine/status` in every state | `u6_surface_1_…` (always 200 on the status route; the flag is the honest value) |
//!
//! ## Hermeticity
//!
//! Every provider is a deterministic in-memory `EmbeddingProvider`; no test
//! reaches a live provider, the network or the process environment
//! (§9.5.6's `(R7)`, §9.5.5's hermeticity rule).
//!
//! ## RED stage
//!
//! `gnosis::vector_index_is_fresh` (§9.5.6 surface #1) does not exist yet, so
//! this file is **compile-red** (the missing-symbol red set) until the
//! Implementer lands the predicate.

use gnosis::{
    server_status, CreateDocumentRequest, DerivedIndexes, Document, DocumentId, Edge, EdgeKind,
    EmbeddingProvider, EngineState, FieldType, FirstPassOptions, Graph, Node, NodeId, NodeKind,
    QueryMode, RagQueryOptions, RagResultItem, RagStore, Store, StoreError, UpdateDocumentRequest,
    VectorIndex, WikiId,
};
use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// The vector every `U6Mock` embed returns (a fixed, text-independent vector —
/// the rows assert the predicate, never an embedding's value).
const U6_VEC: [f32; 2] = [0.5, 0.25];

/// Deterministic in-memory provider with an `embed` call counter (the
/// "the index check precedes the provider check ⇒ `embed` calls == 0" witness).
struct U6Mock {
    calls: Arc<AtomicUsize>,
}

impl U6Mock {
    fn new() -> Self {
        U6Mock {
            calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn counter(&self) -> Arc<AtomicUsize> {
        self.calls.clone()
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl EmbeddingProvider for U6Mock {
    fn embed(
        &self,
        _text: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<f32>, StoreError>> + Send + '_>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move { Ok(U6_VEC.to_vec()) })
    }

    fn is_available(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(async move { true })
    }
}

/// Seed `texts.len()` documents (one content node each, with the pinned
/// DocHead/DocEnd edge pair) through the public `RagStore` surface and return
/// the store, its wiki and the seeded `(documentId, nodeId, text)` triples.
///
/// The store's epoch after seeding is `1` (the wiki) `+ 2` per document
/// (`create_document` + `update_document`) — the §9.5.5 corpus-seeding recipe,
/// so every seeded store is at epoch `n > 0` (the non-trivial epoch witness).
async fn u6_seed_store(texts: &[&str]) -> (Store, WikiId, Vec<(DocumentId, NodeId, String)>) {
    let store = Store::new();
    let wiki = store.create_wiki("w").await.expect("create_wiki").wiki_id;
    let mut seeded = Vec::new();
    for (idx, text) in texts.iter().enumerate() {
        let doc: Document = store
            .create_document(
                &wiki,
                CreateDocumentRequest {
                    title: "t".to_string(),
                    tags: None,
                    author: None,
                },
            )
            .await
            .expect("create_document");
        let document_id = doc.document_id.clone();
        let nid = NodeId(format!("n{idx}"));
        seeded.push((document_id.clone(), nid.clone(), (*text).to_string()));
        let nodes = vec![Node {
            document_id: document_id.clone(),
            node_id: nid.clone(),
            kind: NodeKind::Content,
            value: Some((*text).to_string()),
            fact_key: None,
            target: None,
        }];
        // `valid_provident_graph` requires exactly one DocHead and one DocEnd
        // edge (§9.5.5's corpus-seeding clause).
        let graph = Graph {
            nodes,
            edges: vec![
                Edge {
                    source: (document_id.clone(), NodeId("ROOT".to_string())),
                    target: (document_id.clone(), nid.clone()),
                    kind: EdgeKind::DocHead,
                    state: None,
                    cross_wiki: false,
                    relation_type: None,
                },
                Edge {
                    source: (document_id.clone(), nid.clone()),
                    target: (document_id.clone(), NodeId("END".to_string())),
                    kind: EdgeKind::DocEnd,
                    state: None,
                    cross_wiki: false,
                    relation_type: None,
                },
            ],
        };
        let cur = store
            .get_document(&document_id)
            .await
            .expect("get_document");
        store
            .update_document(
                &document_id,
                UpdateDocumentRequest {
                    base_revision: cur.revision,
                    graph,
                    title: None,
                    tags: None,
                },
            )
            .await
            .expect("update_document");
    }
    (store, wiki, seeded)
}

/// An index-bearing snapshot over the given keys, labelled with `epoch`
/// (`snapshot.vectors.is_some()` — a zero-length entries map included).
fn u6_index_snapshot(keys: &[(DocumentId, NodeId)], epoch: u64) -> DerivedIndexes {
    let mut vi = VectorIndex::default();
    for (d, n) in keys {
        vi.entries
            .insert((d.clone(), n.clone(), FieldType::Full), U6_VEC.to_vec());
    }
    DerivedIndexes {
        lexical: None,
        vectors: Some(vi),
        epoch,
    }
}

fn u6_vector_query() -> RagQueryOptions {
    RagQueryOptions {
        top_k: Some(5),
        mode: Some(QueryMode::Vector),
        ..Default::default()
    }
}

fn u6_hybrid_query() -> RagQueryOptions {
    RagQueryOptions {
        top_k: Some(5),
        mode: Some(QueryMode::Hybrid),
        ..Default::default()
    }
}

/// The `(documentId, nodeId)` identity set of a result — the observable this
/// file's fusion rows assert on (`snippet` is never the observable).
fn u6_hit_keys(results: &[RagResultItem]) -> HashSet<(DocumentId, NodeId)> {
    results
        .iter()
        .map(|r| (r.document_id.clone(), r.node_id.clone()))
        .collect()
}

// ---------------------------------------------------------------------------
// §9.5.6 surface #1 — the lib-visible predicate: total, pure, and the SAME
// value the derived flag carries (surface #3's one bound clone).
// ---------------------------------------------------------------------------

/// Surface #1's contract, asserted as a boundary table over the two axes the
/// predicate ranges across:
///
/// * the snapshot's `vectors`: `None` / `Some(empty VectorIndex)` /
///   `Some(populated)`;
/// * the epoch pair: `snap.epoch == store.epoch()` (fresh) / `<` (stale, behind)
///   / `>` (ahead — the row's "no `later than` reading": an equality, not a
///   comparison).
///
/// Fail-states covered: `vectors: None` at any epoch ⇒ `false` (the `is_some()`
/// term short-circuits, so the epoch term is unreachable); stale ⇒ `false`;
/// **ahead** ⇒ `false`. Valid states covered: aligned `Some(empty)` ⇒ `true` (an
/// empty index IS an index) and aligned `Some(populated)` ⇒ `true`.
///
/// The lib call is asserted **equal to the derived flag on the same one bound
/// clone** — surface #1's item and the derivation may not disagree — and the
/// call is asserted **pure**: repeated calls agree and the snapshot's `Arc`
/// identity does not move.
#[tokio::test]
async fn u6_surface_1_predicate_is_lib_visible_pure_and_total() {
    let (store, _wiki, seeded) = u6_seed_store(&["alpha", "beta"]).await;
    let keys: Vec<(DocumentId, NodeId)> = seeded
        .iter()
        .map(|(d, n, _)| (d.clone(), n.clone()))
        .collect();
    let e = store.epoch();
    assert!(e > 0, "the seeded store must be at a non-zero epoch");

    let mut cases: u32 = 0;
    for store_label in [1u64, 0] {
        let store_epoch = if store_label == 1 { e } else { 0 };
        let aligned = store_epoch;
        let behind = store_epoch.saturating_sub(1);
        let ahead = store_epoch + 1;
        let mut labels = vec![aligned, ahead];
        if store_epoch > 0 {
            labels.push(behind);
        }
        for label in labels {
            for kind in 0..3 {
                let snap = match kind {
                    0 => DerivedIndexes {
                        lexical: None,
                        vectors: None,
                        epoch: label,
                    },
                    1 => u6_index_snapshot(&[], label),
                    _ => u6_index_snapshot(&keys, label),
                };
                let expected = snap.vectors.is_some() && snap.epoch == store_epoch;

                // Totality + purity: two calls on a value input agree, and the
                // call mutates nothing this row can observe.
                let first = gnosis::vector_index_is_fresh(&snap, store_epoch);
                let second = gnosis::vector_index_is_fresh(&snap, store_epoch);
                assert_eq!(
                    first, second,
                    "`vector_index_is_fresh` is total and pure — two calls on the same inputs \
                     must agree (store epoch {store_epoch}, label {label}, kind {kind})"
                );
                assert_eq!(
                    first, expected,
                    "surface #1: `vector_index_is_fresh(&snap, store_epoch)` must be exactly \
                     `snap.vectors.is_some() && snap.epoch == store_epoch` \
                     (store epoch {store_epoch}, label {label}, kind {kind})"
                );

                // The derived flag agrees with the lib item on ONE bound clone.
                store.swap_snapshot(snap);
                let bound = store.snapshot();
                assert!(
                    Arc::ptr_eq(&bound, &store.snapshot()),
                    "the snapshot read is stable (no swap between the bind and the comparison)"
                );
                let live_expected = bound.vectors.is_some() && bound.epoch == store.epoch();
                let flag = store.get_engine_status().await.subsystems.vector;
                assert_eq!(
                    flag, live_expected,
                    "surface #2: the status derivation must equal \
                     `snap.vectors.is_some() && snap.epoch == store.epoch()` on the one bound \
                     clone (store epoch {store_epoch}, label {label}, kind {kind})"
                );
                assert_eq!(
                    gnosis::vector_index_is_fresh(&bound, store.epoch()),
                    flag,
                    "surface #1 vs the derivation: the lib item and the derived flag may not \
                     disagree (store epoch {store_epoch}, label {label}, kind {kind})"
                );
                cases += 1;
            }
        }
    }
    assert!(cases > 0);
}

// ---------------------------------------------------------------------------
// §9.5.6 fail-state 5 — a stale index AND no wired provider is STILL FS-14.
// ---------------------------------------------------------------------------

/// Fail-state 5. The freshness/index check **precedes** the provider check
/// (`vector_query`'s arm: the `None ⇒ VectorIndexUnavailable` precedes the
/// `.ok_or(EmbeddingUnavailable)`), so a stale index with **no** provider is
/// `VectorIndexUnavailable` (FS-14 ⇒ 503 `vector_index_unavailable`) and **not**
/// `EmbeddingUnavailable` (FS-13) — the order pin, asserted on the same state
/// with the provider removed.
///
/// Also the `vector_search` twin (the direct-API site, refuse **ON** under the
/// pinned clause): the same stale state refuses there with the same variant.
#[tokio::test]
async fn u6_stale_index_with_no_provider_is_still_fs14_not_fs13() {
    let (store, wiki, seeded) = u6_seed_store(&["alpha"]).await;
    let keys: Vec<(DocumentId, NodeId)> = seeded
        .iter()
        .map(|(d, n, _)| (d.clone(), n.clone()))
        .collect();
    let stale = u6_index_snapshot(&keys, store.epoch() + 1);
    store.swap_snapshot(stale);
    store.set_engine_state(EngineState::Ready);
    assert!(
        store.embedding_provider().is_none(),
        "this case pins `no provider is wired`"
    );
    assert!(
        !store.get_engine_status().await.subsystems.vector,
        "a stale index-bearing snapshot is `vector:false`"
    );

    let err = store
        .rag_query("alpha", &u6_vector_query())
        .await
        .expect_err("a stale index on a READY store is refused");
    assert_eq!(
        err,
        StoreError::VectorIndexUnavailable,
        "the freshness/index check precedes the provider check (FS-14 before FS-13)"
    );
    assert_eq!(server_status(&err), Some((503, "vector_index_unavailable")));

    let provider = U6Mock::new();
    let fp = FirstPassOptions {
        binary_first_pass: false,
        binary_candidate_pool: 0,
    };
    let err = store
        .vector_search(&wiki, "alpha", 5, &provider, &fp)
        .await
        .expect_err("`vector_search` refuses a stale index too (refuse ON at the explicit site)");
    assert_eq!(err, StoreError::VectorIndexUnavailable);
    assert_eq!(server_status(&err), Some((503, "vector_index_unavailable")));
    assert_eq!(
        provider.calls(),
        0,
        "the index check precedes the provider check ⇒ no `embed` call"
    );
}

// ---------------------------------------------------------------------------
// §9.5.6 fail-state 7 — a non-READY store answers FS-8 at every site.
// ---------------------------------------------------------------------------

/// Fail-state 7. The pre-READY gate (`rag_query`'s readiness check) fires
/// **before** any freshness or leg check, whatever the snapshot holds, so a
/// stale index on a non-READY store is `EngineUnavailable` (FS-8 ⇒ 503
/// `engine_unavailable`) — **FS-14 is unreachable on a non-READY store**, and
/// this is the pinned reading of `docs/specs/p2-gnosis-server.md` §5.9's
/// interlock and the battery's `R-L3` F1 finding.
#[tokio::test]
async fn u6_non_ready_store_with_a_stale_index_is_fs8_engine_unavailable() {
    for state in [EngineState::Unavailable, EngineState::Degraded] {
        let (store, _wiki, seeded) = u6_seed_store(&["alpha"]).await;
        let keys: Vec<(DocumentId, NodeId)> = seeded
            .iter()
            .map(|(d, n, _)| (d.clone(), n.clone()))
            .collect();
        store.swap_snapshot(u6_index_snapshot(&keys, store.epoch() + 1));
        let provider = U6Mock::new();
        store.set_embedding_provider(Arc::new(U6Mock {
            calls: provider.counter(),
        }));
        store.set_engine_state(state);

        let status = store.get_engine_status().await;
        assert_eq!(status.state, state, "the store's state is as set");
        assert!(
            !status.subsystems.vector,
            "a stale index is `vector:false` even on a non-READY store ({state:?})"
        );

        let err = store
            .rag_query("alpha", &u6_vector_query())
            .await
            .expect_err("a non-READY store refuses at the pre-READY gate");
        assert_eq!(
            err,
            StoreError::EngineUnavailable,
            "FS-8 wins on a non-READY store, whatever the snapshot holds ({state:?})"
        );
        assert_eq!(server_status(&err), Some((503, "engine_unavailable")));
        assert_eq!(
            provider.calls(),
            0,
            "the readiness gate precedes the leg ⇒ no embedding was requested ({state:?})"
        );
    }
}

// ---------------------------------------------------------------------------
// §9.5.6 fail-state 6 — `hybrid` with a stale index serves, leg empty.
// ---------------------------------------------------------------------------

/// Fail-state 6 (the fusion site, refuse **suppressed**). On a `Ready` store
/// with a wired provider and a **stale** index, `mode=hybrid` is **`Ok`**, the
/// flag is `false`, and the **stale vector leg contributes nothing** — no stale
/// hit is served through fusion either.
///
/// The oracle is the **vector leg's own contribution**, isolated from the other
/// two legs (gate-4 extra (b)): the stale results are compared against the
/// **same query on the same store with the leg absent** (`vectors: None`), so a
/// conforming variant whose *lexical* or *graph* leg matched the probe query is
/// not wrongly failed by a "any leg empty" reading, while a stale index that
/// still contributed a hit would fail here (`U5-ADV-1`'s class) because the
/// absent-leg baseline cannot contain that hit.
///
/// The three observations, all on one store so the legs and the epoch are
/// identical across them — the ONLY moving input is the `vectors` axis:
/// 1. stale (`epoch + 1`) ⇒ `Ok`, no index key in the results, results **equal**
///    the leg-absent baseline;
/// 2. leg absent (`DerivedIndexes::default()`) ⇒ the calibrated baseline;
/// 3. aligned (`epoch`) ⇒ `Ok`, the baseline is a **subset** and the indexed
///    document is served (the positive control proving the index really is the
///    leg that contributes).
#[tokio::test]
async fn u6_hybrid_stale_vector_leg_is_empty_and_the_query_is_ok() {
    // Two documents whose texts cannot match the query lexically: the ONLY leg
    // that can serve a hit is the vector leg.
    let (store, _wiki, seeded) = u6_seed_store(&["alpha alpha", "zzz"]).await;
    let keys: Vec<(DocumentId, NodeId)> = seeded
        .iter()
        .map(|(d, n, _)| (d.clone(), n.clone()))
        .collect();
    let index_keys: HashSet<(DocumentId, NodeId)> = keys.iter().cloned().collect();
    let provider = U6Mock::new();
    store.set_embedding_provider(Arc::new(U6Mock {
        calls: provider.counter(),
    }));
    store.set_engine_state(EngineState::Ready);

    // (1) the stale case: the same state, one epoch label later.
    store.swap_snapshot(u6_index_snapshot(&keys, store.epoch() + 1));
    let stale_flag = store.get_engine_status().await.subsystems.vector;
    assert!(
        !stale_flag,
        "the stale label makes the flag `false` (the flag and the leg agree)"
    );
    let stale = store.rag_query("qqxxzz", &u6_hybrid_query()).await.expect(
        "the fusion site's refuse is SUPPRESSED: a stale leg degrades to empty, never `Err`",
    );
    let stale_keys = u6_hit_keys(&stale.results);
    assert!(
        index_keys.is_disjoint(&stale_keys),
        "no key of the stale index may be served through fusion — the flag's `false` and the \
         leg's emptiness must agree (served {:?})",
        stale_keys
            .intersection(&index_keys)
            .cloned()
            .collect::<Vec<_>>()
    );

    // (2) the leg-absent CALIBRATION: the same query, the same store, no vector
    // leg at all — what the other two legs serve on their own.
    store.swap_snapshot(DerivedIndexes::default());
    assert!(
        !store.get_engine_status().await.subsystems.vector,
        "the leg-absent snapshot is `vector:false`"
    );
    let absent = store
        .rag_query("qqxxzz", &u6_hybrid_query())
        .await
        .expect("a `vectors: None` snapshot degrades the leg, it does not fail the query");
    let absent_keys = u6_hit_keys(&absent.results);
    assert_eq!(
        stale_keys, absent_keys,
        "a stale index must contribute exactly what an absent leg contributes: nothing \
         (stale {stale_keys:?} vs absent {absent_keys:?})"
    );

    // (3) the aligned positive control: the index-bearing leg really serves.
    store.swap_snapshot(u6_index_snapshot(&keys, store.epoch()));
    let aligned_flag = store.get_engine_status().await.subsystems.vector;
    assert!(
        aligned_flag,
        "the aligned control's flag is `true` (the index is fresh)"
    );
    let aligned = store
        .rag_query("qqxxzz", &u6_hybrid_query())
        .await
        .expect("a fresh index serves through fusion");
    let aligned_keys = u6_hit_keys(&aligned.results);
    assert!(
        absent_keys.is_subset(&aligned_keys),
        "adding the fresh vector leg may never shrink the result set (absent {absent_keys:?} vs \
         aligned {aligned_keys:?})"
    );
    assert!(
        aligned_keys.len() > absent_keys.len(),
        "the aligned control must serve at least one hit through the vector leg — otherwise the \
         stale emptiness probe would be vacuous (absent {absent_keys:?} vs aligned {aligned_keys:?})"
    );
}
