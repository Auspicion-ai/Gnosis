//! **A2 residual cleanup — `R9` (2026-12-18).**
//!
//! Authority: `docs/specs/ontology-facts-adversarial-report.md` §6 (the `R8c`
//! lock note and its two named residuals) and the user's `R9` brief; contract
//! `docs/specs/ontology-surface-spec.md` §6.1/§6.3 (the record format a new
//! store is created with).
//!
//! Covered here, one assertion set per residual:
//!
//! 1. **The lock's residual members.** `R8c` left `delete_fact` and the merge
//!    paths outside `fact_home_lock` because neither can create a dangling home.
//!    That still holds — but a `delete_fact` racing a `delete_document` could
//!    make the delete's committed-fact scan refuse `DocumentInUse` over a fact
//!    that was gone by the time that scan's transaction committed: a **spurious
//!    refusal**. The cells below drive the two interleaves and pin the honest
//!    outcomes: a served `DocumentInUse` always means the fact was still
//!    committed, no row is lost, and no mutation is numbered twice.
//! 2. **The fresh/in-memory registry format.** A store created by this build is
//!    born at `REGISTRY_SCHEMA_VERSION_CURRENT` (3) — in-memory and durable —
//!    with **no** migration record; only a store recorded at an older format
//!    (1/2) is migrated, and that move is recorded `1/2 → 3`.

use std::sync::Barrier;

use gnosis::ontology::{
    OntologyEntity, OntologyMigrationKind, REGISTRY_SCHEMA_VERSION_CURRENT,
    REGISTRY_SCHEMA_VERSION_LEGACY, REGISTRY_SCHEMA_VERSION_MIGRATED,
};
use gnosis::relate::{RelateStore, SpikeError};
use gnosis::{
    Authority, Authorship, AuthorshipSource, DocumentId, Edge, EdgeKind, Graph, MergeFactsOptions,
    Node, NodeId, NodeKind, StoreError, WikiId,
};

// ---------------------------------------------------------------------------
// Fixtures (the `tests/a2_fact_hardening.rs` shapes)
// ---------------------------------------------------------------------------

fn nid(s: &str) -> NodeId {
    NodeId(s.to_string())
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

/// A wiki with one document carrying the nodes `n1`, `n2`.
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

fn agent_authorship() -> Authorship {
    Authorship {
        source: AuthorshipSource::Agent,
        authority: Authority::HumanSenior,
    }
}

/// The store's change rows from `0`, as `(seq, kind)` pairs.
fn change_rows(store: &RelateStore) -> Vec<(u64, String)> {
    store
        .changes_since(0)
        .expect("the change feed")
        .into_iter()
        .map(|row| (row.seq, row.kind))
        .collect()
}

// ---------------------------------------------------------------------------
// 1a — delete_fact × delete_document (the "delete-vs-delete" interleave)
// ---------------------------------------------------------------------------

/// **`R9` — the delete-vs-delete interleave has defined outcomes only.**
///
/// A fact homed in `home` (and citing its node `n1`) is raced against the
/// document's delete. Both paths now take `fact_home_lock` across their whole
/// transactions (`delete_fact` joined in `R9`), so the two mutations are
/// serialized: exactly two shapes exist —
///
/// * **both land** (`delete_fact` ran first; the document delete then finds no
///   committed fact and succeeds), or
/// * **the document delete refuses `DocumentInUse` and the fact delete lands**
///   (the document delete ran first, so its refusal was true when served, and
///   the remedy — delete the fact — is one call away).
///
/// `R8c` left `delete_fact` outside the lock because it cannot dangle a home;
/// the residual it recorded is that a fact delete committing *inside* the
/// document delete's window let that delete answer `DocumentInUse` about a fact
/// that was already gone. That shape is timing-only (the final states of the two
/// serial orders are identical), which is exactly why this cell pins what IS
/// observable — the defined outcome set, the refused delete's *nil* effect on
/// the document, the retry, and the row/token accounting — and
/// `the_residual_fact_paths_take_the_home_lock` pins the lock's wiring at the
/// source level.
///
/// Also pinned: no lost row (a fact never outlives its home document, and a
/// landed fact delete never leaves the fact readable), and no duplicate token
/// (one `delete_fact` change row if and only if the delete landed, distinct
/// seqs, the cursor equal to the feed's head).
#[test]
fn delete_fact_racing_delete_document_has_defined_outcomes() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut failures: Vec<String> = Vec::new();
    for i in 0..20u64 {
        let (wiki, home) = seeded_wiki(&store, &format!("race{i}"));
        let key = format!("r{i}");
        store
            .create_fact(
                &wiki,
                &home,
                None,
                &key,
                "v",
                &[(home.clone(), nid("n1"))],
                &agent_authorship(),
            )
            .expect("the fact lands");
        let revision_before = store
            .get_document(&home)
            .expect("the home read")
            .expect("the home exists")
            .revision;
        let rows_before = change_rows(&store).len();

        let barrier = Barrier::new(2);
        let store_ref = &store;
        let wiki_ref = &wiki;
        let home_ref = &home;
        let key_ref = key.as_str();
        let barrier_ref = &barrier;
        let outcomes = std::thread::scope(|s| {
            let fact_deleter = s.spawn(move || {
                barrier_ref.wait();
                store_ref.delete_fact(wiki_ref, key_ref, None)
            });
            let doc_deleter = s.spawn(move || {
                barrier_ref.wait();
                store_ref.delete_document(home_ref)
            });
            let fact = fact_deleter.join().expect("the fact delete thread");
            let doc = doc_deleter.join().expect("the document delete thread");
            (fact, doc)
        });
        let (fact_outcome, doc_outcome) = (&outcomes.0, &outcomes.1);

        let fact_deleted = fact_outcome.is_ok();
        match fact_outcome {
            Ok(_) => {}
            Err(SpikeError::Store(StoreError::DocumentNotFound)) => {}
            Err(other) => failures.push(format!("iteration {i}: the fact delete is {other:?}")),
        }
        // The outcome set is exactly two shapes: the document delete succeeds (so
        // the fact delete must have won and landed first), or it is the pinned
        // `DocumentInUse` refusal. Nothing else is a defined loser.
        match doc_outcome {
            Ok(()) => {
                if !fact_deleted {
                    failures.push(format!(
                        "iteration {i}: the document delete succeeded while the fact delete \
                         failed ({:?}) — a live fact's home cannot be deleted",
                        fact_outcome.as_ref().err()
                    ));
                }
            }
            Err(SpikeError::Store(StoreError::DocumentInUse)) => {}
            Err(other) => failures.push(format!("iteration {i}: the document delete is {other:?}")),
        }

        // No lost row: a fact never outlives its home document.
        let document = store.get_document(&home).expect("the home read");
        let fact_gone = matches!(
            store.get_fact(&wiki, &key),
            Err(SpikeError::Store(StoreError::DocumentNotFound))
        );
        if document.is_none() && !fact_gone {
            failures.push(format!(
                "iteration {i}: the home document is gone while the fact is still readable"
            ));
        }
        if fact_deleted && !fact_gone {
            failures.push(format!(
                "iteration {i}: the fact delete succeeded but the fact is still readable"
            ));
        }
        match (doc_outcome, &document) {
            // A refused delete has NO effect on the document: same revision, same
            // nodes, still deletable once the fact is gone (the refusal is not a
            // dead end, so nothing was half-deleted).
            (Err(SpikeError::Store(StoreError::DocumentInUse)), Some(doc)) => {
                if doc.revision != revision_before {
                    failures.push(format!(
                        "iteration {i}: the refused delete moved the document's revision \
                         ({} -> {})",
                        revision_before, doc.revision
                    ));
                }
                if doc.graph.nodes.len() != 2 {
                    failures.push(format!(
                        "iteration {i}: the refused delete left {} nodes, not 2",
                        doc.graph.nodes.len()
                    ));
                }
                match store.delete_document(&home) {
                    Ok(()) => {
                        // Restore the fixture shape for the next iteration is not
                        // needed: the loop builds a fresh wiki/document.
                    }
                    Err(e) => failures.push(format!(
                        "iteration {i}: the retry after the refusal is {e:?}, not a success"
                    )),
                }
            }
            (Ok(()), None) => {}
            (Ok(()), Some(_)) => {
                failures.push(format!(
                    "iteration {i}: the document delete succeeded but the document is readable"
                ));
            }
            (Err(_), None) => {
                failures.push(format!(
                    "iteration {i}: the document is gone after a refused delete"
                ));
            }
            _ => {}
        }

        // No duplicate token: exactly one `delete_fact` row iff the delete landed,
        // and the rows' seqs are distinct.
        let rows = change_rows(&store);
        let new_rows: Vec<&(u64, String)> = rows.iter().skip(rows_before).collect();
        let fact_delete_rows = new_rows.iter().filter(|(_, k)| k == "delete_fact").count();
        let expected = usize::from(fact_deleted);
        if fact_delete_rows != expected {
            failures.push(format!(
                "iteration {i}: {fact_delete_rows} delete_fact rows for {expected} landed delete(s)"
            ));
        }
        let mut seqs: Vec<u64> = rows.iter().map(|(seq, _)| *seq).collect();
        let total = seqs.len();
        seqs.sort_unstable();
        seqs.dedup();
        if seqs.len() != total {
            failures.push(format!("iteration {i}: duplicate change seqs in the feed"));
        }
        if store.change_cursor().expect("cursor") != rows.last().map(|(s, _)| *s).unwrap_or(0) {
            failures.push(format!(
                "iteration {i}: the change cursor disagrees with the feed's head"
            ));
        }
        if failures.len() >= 5 {
            break;
        }
    }
    assert!(
        failures.is_empty(),
        "the delete_fact x delete_document interleave broke {} times:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// ---------------------------------------------------------------------------
// 1b — delete_fact × merge_facts_checked (the "delete-vs-merge" interleave)
// ---------------------------------------------------------------------------

/// **`R9` — the merge's read-union-write cycle cannot straddle the delete.**
///
/// Two facts with the same value (the merge's precondition) are raced: the
/// canonical one is deleted while the pair is merged. Both paths take
/// `fact_home_lock` (the merge additionally holds `change_lock`), so the merge
/// either commits before the delete — one `merge_facts` row, then one
/// `delete_fact` row, two distinct seqs — or it loses the member read to the
/// delete's commit and answers `DocumentNotFound` with **no** row. Nothing else
/// is reachable: no lost member row (the non-canonical fact always survives — a
/// merge never deletes a member), no half-merged row, no duplicate token.
#[test]
fn delete_fact_racing_merge_keeps_one_row_per_mutation() {
    let store = RelateStore::open_memory(4).expect("adapter");
    let mut failures: Vec<String> = Vec::new();
    for i in 0..15u64 {
        let (wiki, home) = seeded_wiki(&store, &format!("merge{i}"));
        let canonical = format!("m{i}");
        let member = format!("n{i}");
        for key in [&canonical, &member] {
            store
                .create_fact(
                    &wiki,
                    &home,
                    None,
                    key,
                    "MIT",
                    &[(home.clone(), nid("n1"))],
                    &agent_authorship(),
                )
                .expect("the fact lands");
        }
        let rows_before = change_rows(&store).len();
        let keys = vec![canonical.clone(), member.clone()];
        let options = MergeFactsOptions {
            canonical_key: canonical.clone(),
            wiki_id: wiki.clone(),
        };
        let authorship = agent_authorship();

        let barrier = Barrier::new(2);
        let store_ref = &store;
        let wiki_ref = &wiki;
        let barrier_ref = &barrier;
        let keys_ref = &keys;
        let options_ref = &options;
        let authorship_ref = &authorship;
        let canonical_ref = canonical.as_str();
        let outcomes = std::thread::scope(|s| {
            let deleter = s.spawn(move || {
                barrier_ref.wait();
                store_ref.delete_fact(wiki_ref, canonical_ref, None)
            });
            let merger = s.spawn(move || {
                barrier_ref.wait();
                store_ref.merge_facts_checked(keys_ref, options_ref, authorship_ref)
            });
            [
                deleter.join().expect("the delete thread"),
                merger.join().expect("the merge thread"),
            ]
        });
        let (delete_outcome, merge_outcome) = (&outcomes[0], &outcomes[1]);

        let merged = merge_outcome.is_ok();
        let deleted = delete_outcome.is_ok();
        if let Err(e) = delete_outcome {
            failures.push(format!("iteration {i}: the delete is {e:?}"));
        }
        match merge_outcome {
            Ok((fact, _)) => {
                if fact.fact_key != canonical {
                    failures.push(format!(
                        "iteration {i}: the merge returned {:?}, not the canonical key",
                        fact.fact_key
                    ));
                }
            }
            Err(SpikeError::Store(StoreError::DocumentNotFound))
            | Err(SpikeError::Store(StoreError::FactNotFound))
            | Err(SpikeError::Store(StoreError::ConflictError)) => {}
            Err(other) => failures.push(format!("iteration {i}: the merge is {other:?}")),
        }
        if !merged && !deleted {
            failures.push(format!(
                "iteration {i}: neither mutation landed — no defined winner"
            ));
        }

        // A merge never deletes a member: the non-canonical fact always survives.
        if let Err(e) = store.get_fact(&wiki, &member) {
            failures.push(format!(
                "iteration {i}: the non-canonical member is gone after the race ({e:?})"
            ));
        }
        // A landed delete leaves no canonical row; a landed merge's row is
        // either merged-then-deleted (gone) or merged (present, same value).
        match store.get_fact(&wiki, &canonical) {
            Ok(fact) => {
                if !merged || deleted {
                    failures.push(format!(
                        "iteration {i}: the canonical fact is readable although delete={} \
                         merge={}",
                        deleted, merged
                    ));
                }
                if fact.value != "MIT" {
                    failures.push(format!(
                        "iteration {i}: the surviving canonical value is {:?}",
                        fact.value
                    ));
                }
            }
            Err(SpikeError::Store(StoreError::DocumentNotFound)) => {
                if !deleted {
                    failures.push(format!(
                        "iteration {i}: the canonical fact is gone although no delete landed"
                    ));
                }
            }
            Err(other) => failures.push(format!("iteration {i}: the canonical read is {other:?}")),
        }

        // No duplicate token: one row per landed mutation, distinct seqs.
        let rows = change_rows(&store);
        let new_rows: Vec<&(u64, String)> = rows.iter().skip(rows_before).collect();
        let count = |kind: &str| new_rows.iter().filter(|(_, k)| k == kind).count();
        if count("merge_facts") != usize::from(merged) {
            failures.push(format!(
                "iteration {i}: {} merge_facts rows for one landed merge",
                count("merge_facts")
            ));
        }
        if count("delete_fact") != usize::from(deleted) {
            failures.push(format!(
                "iteration {i}: {} delete_fact rows for one landed delete",
                count("delete_fact")
            ));
        }
        let mut seqs: Vec<u64> = rows.iter().map(|(seq, _)| *seq).collect();
        let total = seqs.len();
        seqs.sort_unstable();
        seqs.dedup();
        if seqs.len() != total {
            failures.push(format!("iteration {i}: duplicate change seqs in the feed"));
        }
        if failures.len() >= 5 {
            break;
        }
    }
    assert!(
        failures.is_empty(),
        "the delete_fact × merge_facts interleave broke {} times:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// ---------------------------------------------------------------------------
// 2a — a store this build creates is born at the CURRENT format
// ---------------------------------------------------------------------------

/// **`R9` — a fresh store reads `registrySchemaVersion: 4` with NO migration
/// record**, in-memory and durable (and across a durable reopen).
///
/// Before `R9` the in-memory store reported 1 while its labels were already
/// entity-scoped, and a fresh durable store only reached 3 by running the
/// label-scope migration over a store with nothing legacy in it — so every new
/// durable store carried a migration record for a move it had just made itself.
#[test]
fn a_fresh_store_is_born_at_the_current_format_with_no_record() {
    // In-memory.
    let memory = RelateStore::open_memory(4).expect("the in-memory store opens");
    assert_eq!(
        memory.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_CURRENT,
        "§6.1/R9: a new record is created at the current format"
    );
    assert_eq!(memory.ontology_registry().registry_schema_version, 4);
    assert!(
        memory.ontology_migrations().is_empty(),
        "§6.1/R9: a fresh in-memory store owes no migration record"
    );

    // Durable: the first open, and a reopen that must not add a record either.
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("store");
    let path = path.to_str().expect("utf8 path");
    {
        let store = RelateStore::open_path(path, 4).expect("the durable store opens");
        assert_eq!(
            store.registry_schema_version(),
            REGISTRY_SCHEMA_VERSION_CURRENT,
            "§6.1/R9: a fresh durable store is born at the current format"
        );
        assert!(
            store.ontology_migrations().is_empty(),
            "§6.1/R9: no `labelScope` record over an empty legacy set"
        );
        assert!(
            store.ontology_registry().valid,
            "§6.4: the registry is valid"
        );
    }
    let reopened = RelateStore::open_path(path, 4).expect("the durable store reopens");
    assert_eq!(
        reopened.registry_schema_version(),
        REGISTRY_SCHEMA_VERSION_CURRENT
    );
    assert_eq!(
        reopened.ontology_registry().registry_schema_version,
        REGISTRY_SCHEMA_VERSION_CURRENT
    );
    assert!(
        reopened.ontology_migrations().is_empty(),
        "§6.1/R9: a reopen of a current-format store records nothing (idempotent)"
    );
}

// ---------------------------------------------------------------------------
// 2b — an older store still migrates, with its record
// ---------------------------------------------------------------------------

/// **`R9` — a hand-built format-1/2 store migrates to the current format with
/// exactly one dated record**, keeps its declarations, and is idempotent.
///
/// The migration path is unchanged by `R9`; this cell pins that the new
/// birth-format rule did not turn the legacy path into a silent accept.
#[test]
fn a_legacy_format_store_migrates_to_the_current_format_with_one_record() {
    for from in [REGISTRY_SCHEMA_VERSION_LEGACY, 2u32] {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("store");
        let path = path.to_str().expect("utf8 path");
        {
            let store = RelateStore::open_path(path, 4).expect("the durable store opens");
            store.create_wiki("W").expect("the fixture wiki");
            store
                .declare_ontology_type(OntologyEntity::Node, "Person")
                .expect("the declaration lands");
            // Hand-build the older recorded format (the pre-R9 shapes: 1 from a
            // fresh O1–O6 store, 2 after a pre-B1 hard remove/rename).
            let mut c = store.engine().connection().expect("a connection");
            // Forge the pre-fork (format <= 3) store: move the per-wiki
            // declarations to the store-level record and delete the per-wiki
            // record (the fork input).
            let wiki = store.list_wikis().expect("wikis")[0].wiki_id.0.clone();
            let mut wp = std::collections::BTreeMap::new();
            wp.insert(
                "wiki".to_string(),
                relate::Value::String(wiki.clone().into()),
            );
            let r = c
                .query_with_params(
                    "MATCH (m:Meta {name: 'ontology_registry_wiki', wiki_id: $wiki}) \
                     RETURN m.types AS types, m.properties AS properties, \
                            m.constraints AS constraints, m.versions AS versions",
                    wp,
                )
                .expect("the per-wiki record reads");
            let types_json = r.rows[0][0].as_string().expect("types JSON").to_string();
            let properties_json = r.rows[0][1].as_string().unwrap_or("[]").to_string();
            let constraints_json = r.rows[0][2].as_string().unwrap_or("[]").to_string();
            let versions_json = r.rows[0][3].as_string().unwrap_or("[]").to_string();
            let mut params = std::collections::BTreeMap::new();
            params.insert(
                "types".to_string(),
                relate::Value::String(types_json.into()),
            );
            params.insert(
                "properties".to_string(),
                relate::Value::String(properties_json.into()),
            );
            params.insert(
                "constraints".to_string(),
                relate::Value::String(constraints_json.into()),
            );
            params.insert(
                "versions".to_string(),
                relate::Value::String(versions_json.into()),
            );
            params.insert(
                "registry_schema_version".to_string(),
                relate::Value::Int(i64::from(from)),
            );
            c.query_with_params(
                "MATCH (m:Meta {name: 'ontology_registry'}) \
                 SET m.types = $types, m.properties = $properties, \
                     m.constraints = $constraints, m.versions = $versions, \
                     m.registry_schema_version = $registry_schema_version \
                 REMOVE m.layout",
                params,
            )
            .expect("the older format is written");
            c.query("MATCH (m:Meta {name: 'ontology_registry_wiki'}) DELETE m")
                .expect("the per-wiki record is removed for the pre-fork fixture");
        }

        let migrated = RelateStore::open_path(path, 4).expect("the older store migrates at open");
        assert_eq!(
            migrated.registry_schema_version(),
            REGISTRY_SCHEMA_VERSION_MIGRATED,
            "§6.1/R9: a format-{from} store is advanced to this build's format"
        );
        let body = migrated.ontology_registry();
        assert!(body.valid, "§6.4: the migrated registry is valid");
        assert_eq!(
            body.registry_schema_version, REGISTRY_SCHEMA_VERSION_CURRENT,
            "§6.3: the served body reads the migrated format"
        );
        assert_eq!(
            body.counts.node_types, 1,
            "§6.3: the migration keeps the declarations it read"
        );
        let migrations = migrated.ontology_migrations();
        assert_eq!(
            migrations.len(),
            1,
            "§6.3: one move, one dated record (format {from} → 4)"
        );
        assert_eq!(migrations[0].kind, OntologyMigrationKind::WikiScope);
        assert_eq!(
            migrations[0].schema_version_from, from,
            "§6.3: the record states the format the store actually carried"
        );
        assert_eq!(
            migrations[0].schema_version_to,
            REGISTRY_SCHEMA_VERSION_MIGRATED
        );
        assert!(!migrations[0].at.is_empty(), "§6.3: the record is dated");
        drop(migrated);

        let again = RelateStore::open_path(path, 4).expect("the migrated store reopens");
        assert_eq!(
            again.ontology_migrations().len(),
            1,
            "§6.3: the second open is a no-op — no second record"
        );
        assert_eq!(
            again.registry_schema_version(),
            REGISTRY_SCHEMA_VERSION_CURRENT
        );
    }
}

// ---------------------------------------------------------------------------
// 1c — the lock's member set, measured at the source (the census instrument)
// ---------------------------------------------------------------------------

/// The adapter's source, so the lock's wiring is falsifiable by a sweep (the
/// repo's DDL-site / census precedent).
const ADAPTER_SRC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/relate/store.rs"));

/// **`R9` — exactly the fact-row writers and the two document fact gates hold
/// `fact_home_lock`.**
///
/// The interleave cells above can only observe the *outcome partition*, which
/// the lock does not change (both serial orders are reachable in both builds) —
/// so the wiring itself is pinned here, at the source: every function whose body
/// calls `self.lock_fact_home()` is listed, and a function that does not is not.
/// A path that silently drops the guard reddens this cell; adding a member
/// without moving the list reddens it too (the census's job).
#[test]
fn the_residual_fact_paths_take_the_home_lock() {
    // Split at line-starting `fn`/`pub fn` boundaries; a chunk is one item.
    let mut items: Vec<(String, String)> = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in ADAPTER_SRC.lines() {
        let trimmed = line.trim_start();
        let is_item = line.starts_with("    fn ") || line.starts_with("    pub fn ");
        let _ = trimmed;
        if is_item {
            if let Some(item) = current.take() {
                items.push(item);
            }
            let name = line
                .trim_start()
                .trim_start_matches("pub fn ")
                .trim_start_matches("fn ")
                .split(['(', '<'])
                .next()
                .unwrap_or_default()
                .to_string();
            current = Some((name, String::new()));
        }
        if let Some((_, body)) = current.as_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    if let Some(item) = current.take() {
        items.push(item);
    }

    let mut guarded: Vec<String> = items
        .iter()
        .filter(|(_, body)| body.contains("self.lock_fact_home()"))
        .map(|(name, _)| name.clone())
        .collect();
    guarded.sort();

    // The members, by design (see the `fact_home_lock` field's doc): the fact
    // row writers on one side, the two document paths whose fact gates scan
    // those rows on the other. R8c: create/update/delete-document/rewrite; R9:
    // `delete_fact` and both merge paths; **C1**: the batch executor takes the
    // one serialization point once, for every deferred-gate op it contains;
    // **C3**: the executor's shared body is `apply_batch_mode` (the commit and
    // `dryRun` entries delegate to it), so that is the member that holds the
    // lock — same single call, same fixed order.
    // **`WIKI-IMPORT` (2026-12-23):** the per-wiki import is the second
    // whole-transaction writer and adopts the batch's plumbing wholesale (H-4:
    // `change_lock → fact_home_lock → ontology_lock`), so it joins the member set
    // as `import_wiki` — the same single call, in the same fixed order.
    let expected = vec![
        "apply_batch_mode",
        "create_fact_inner",
        "delete_document_inner",
        "delete_fact",
        "import_wiki",
        "merge_facts",
        "merge_facts_checked",
        "try_update_document_meta",
        "try_update_fact",
        "update_fact_changed",
    ];
    assert_eq!(
        guarded, expected,
        "the fact/home serialization point's member set moved"
    );

    // The ordering rule: `change_lock` is taken BEFORE `fact_home_lock` wherever
    // both appear in one function, never after (no cycle, no nesting).
    for (name, body) in &items {
        let change = body.find("change_lock.lock()");
        let home = body.find("self.lock_fact_home()");
        if let (Some(change), Some(home)) = (change, home) {
            assert!(
                change < home,
                "{name} takes fact_home_lock before change_lock — the fixed order is \
                 change_lock -> fact_home_lock"
            );
        }
    }
    // And nothing nests the lock: one guard per member.
    for (name, body) in &items {
        let calls = body.matches("self.lock_fact_home()").count();
        assert!(
            calls <= 1,
            "{name} takes fact_home_lock {calls} times — the lock never nests"
        );
    }
}
