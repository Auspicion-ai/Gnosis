# Proposal review — Option A: rebase Gnosis onto a relate fork

- **Status:** GATE 1 RECORD — branch spike started 2026-12-07; **not approved for
  merge**, no contract change, `main` untouched.
- **Proposal:** vendor/fork the embedded Cypher engine **relate** (Apache-2.0,
  v1.5.0) and port the Gnosis domain + retrieval layers onto it, keeping the
  22-route wire contract and the existing conformance suite as the parity oracle.
- **Authorization:** the user's go-ahead, 2026-12-07 — *"Start option A (fork) in
  a branch, the ecosystem and third-party test base + performance work is worth
  investigating more."*
- **Branch:** `rebase/relate-option-a`.
- **Inputs:** `docs/research/2026-12-07-rebase-onto-oss-graph-engine-assessment.md`
  (§3–§7), `docs/specs/gnosis.md`, `docs/decisions.md`, the landed tree.
- **Format:** compile-horizon review — what the proposal asks · validity ∥
  critique → architecture → change analysis · fail-states · costs/benefits ·
  gates.
- **Scope note (honest):** the branch was started before this record was
  written, at the user's explicit instruction. This record is therefore a
  **pre-merge gate**, not a retroactive approval: the code on the branch is a
  feasibility probe confined to `crates/gnosis-relate/` and a pinned git
  dependency,
  and nothing here authorizes a change to the engine contract, the wire
  surface, or `main`.

---

## 1. What the proposal asks

1. Adopt **relate** as the storage/query substrate: WAL + snapshots, ACID
   transactions, Cypher, a vector index, a full-text index, a commit sequence.
2. Keep the **Gnosis product surface**: the document/wiki/state machine,
   reference states + publish gate, facts/citations, triples, communities,
   entity resolution, authorship, the retrieval stack, the 22 routes, the 22
   error codes, SSE, durability semantics, and transport auth.
3. Re-express (2) as Cypher statements + a thin Rust service layer running
   inside relate transactions.
4. Use the existing **1,172-test suite** and the wire contract as the parity
   oracle.
5. Treat the fork as a **long-lived dependency**: upstream is Apache-2.0 but
   accepts **issue reports only, no pull requests**, so any patch is ours.

---

## 2. Validity

The proposal is coherent and technically feasible, with four conditions that the
assessment flagged and this spike confirms or sharpens:

| # | Condition | Status |
| --- | --- | --- |
| V-1 | The retrieval legs (BM25, ANN, RRF) must be reachable without a fork patch | **Reachable, but the BM25 premise failed on measurement** — `FULLTEXT INDEX … SEARCH` runs and returns correct BM25 ranks, yet it is executed as a **live in-memory scan** (`relate/relate-executor/src/exec/fulltext/mod.rs`: *"the live BM25 scan"*), O(label cardinality). `VECTOR INDEX … SEARCH` is index-backed (sublinear). See §8. |
| V-2 | The commit sequence (change cursor / commit token) must be obtainable | **Confirmed, better than expected** — `QueryResult.bookmark` is `relate:<n>`, the store's monotonic commit sequence (ADR-0502 §7), so items 18/20 of the add-on list drop from **M** to **S** and need no patch |
| V-3 | The domain layer must be expressible in Cypher without triggers | **Open** — reference-state derivation, community staleness, fact grounding and entity resolution are propagation-heavy; they must ride the caller's transaction. This is the port's main semantic risk |
| V-4 | The fork must be maintainable | **Weak** — no upstream PRs; every security fix is a manual re-sync. The fork should live in **its own repository**, not as an in-tree vendor (see §4.1) |

---

## 3. Critique (the strongest objections)

1. **It is a port, not a storage swap.** 8.2k of 15.3k `src/` lines are the
   domain layer; none of it is provided by relate. The rebase re-earns the
   product surface.
2. **The parity oracle is the work.** ~40% of the test targets assert
   store-internal shapes (`doc-0`, private graphs) and must be rewritten; ~60%
   are wire/integration and can run unchanged against an adapter.
3. **Two contract surfaces change or disappear.** The durability format
   (`gnosis-store.json` / derived cache / M-1…M-6 mismatch matrix) is
   relate-shaped; and transactional indexes make the whole **index-freshness**
   contract (`U5-ADV-1`, U6's predicate, `POST /engine/maintenance`) moot. That
   deletes tested behaviour — which is a *contract* decision, not a cleanup.
4. **The scale ceiling is identical.** relate holds the whole graph in memory
   with one writer per store, exactly like Gnosis today. A rebase does not buy
   larger-than-memory; it buys a better engine *inside the same ceiling*. If
   scale is the driver, LadybugDB is the candidate and the port is harder.
5. **No upstream contribution path.** Fork-and-patch is permanent. Budget
   10–20% ongoing for re-sync + security.
6. **Nested-workspace friction (new, measured).** A vendored relate workspace
   cannot be a path dependency of an outer Cargo workspace without manifest
   patching: its crates inherit `workspace.package.*` from its own root, and
   Cargo resolves the outer workspace instead (`error inheriting 'edition' from
   workspace root manifest's workspace.package.edition`). The spike therefore
   runs as a **standalone package** (`cargo test --manifest-path
   crates/gnosis-relate/Cargo.toml`). This is a layout constraint on the fork,
   not a blocker — see §4.1.
7. **The lexical leg is slower than what it would replace (measured).** relate
   v1.5.0 executes full-text `SEARCH` as a live BM25 **scan**, not an inverted
   index seek: 13.5 ms at 2k nodes, 160 ms at 20k. Gnosis's own lexical leg
   scans the same corpus in 4.5 ms / 56 ms. Porting the lexical leg to relate
   as-is would be a **2–3× regression**, and the hybrid inherits it. The vector
   leg is the opposite: ANN is 1.0 ms at 2k and 5.9 ms at 20k (sublinear).

**Verdict on the critique:** none of the seven invalidates the proposal, but (5)
and (6) change *how* the fork should be packaged, (3) must be decided by the
owner before phase 2, and **(7) removes the lexical leg from the rebase's
benefit column** — it must be re-homed (keep Gnosis's BM25, add tantivy, or
patch the fork with a real inverted index) before phase 1 can claim a
performance win.

---

## 4. Architecture

### 4.1 Repository layout (the fork)

**DECIDED 2026-12-07: A1.** The owner took the recommendation. A2 and A3 are
retired; the in-tree vendor is removed from `HEAD` (it remains in the spike
branch's earlier commit history only). Setup, patch policy and re-sync:
`docs/specs/relate-fork-setup.md`.

| Shape | How | Pros | Cons |
| --- | --- | --- | --- |
| **A1. Separate fork repo, git dependency** — **CHOSEN** | Fork `relatedb/relate` → `<org>/relate`; `relate = { git = "…", rev = "<sha>" }` | Upstream history preserved; patches are commits/PRs in the fork; no nested-workspace problem; Gnosis repo stays small | The fork is a second repo to manage; builds need network unless vendored |
| A2. In-tree vendor + manifest normalisation | Keep `third_party/relate`, mechanically replace `workspace = true` with literals in ~30 manifests, then it can be a workspace member | Self-contained branch; patches visible in the same diff | A generated fork patch that must be re-applied on every re-sync; 55 MB in-tree |
| A3. In-tree vendor, standalone spike crate (status quo) | `cargo test --manifest-path crates/gnosis-relate/Cargo.toml` | Zero impact on the main trio; fastest to start | Not part of the workspace/CI; the fork is a snapshot, not a buildable member |

**Recommendation:** move to **A1** before phase 2. Keep (or drop) the in-tree
snapshot as review provenance; do not build the product on A3.

### 4.2 Target layering

```
┌─────────────────────────────────────────────────────────────┐
│ gnosis-wire   envelope · 22 routes · SSE · error map · auth │  KEEP (ported)
├─────────────────────────────────────────────────────────────┤
│ gnosis-domain docs/wikis · state machine · reference states │  PORT (Cypher + Rust tx)
│               facts/citations · triples · communities ·     │
│               entity resolution · authorship · audit        │
├─────────────────────────────────────────────────────────────┤
│ gnosis-retrieval  RRF · modes · expand · compression · eval │  KEEP (pure, tested)
├─────────────────────────────────────────────────────────────┤
│ relate        storage · WAL · tx · Cypher · VECTOR          │  VENDOR/FORK
│ tantivy       lexical BM25 sidecar (derived, rebuilt@open)  │  DEPENDENCY (D-6b)
└─────────────────────────────────────────────────────────────┘
```

### 4.3 Engine findings that shape the port (from the v1.5.0 syntax reference)

- **Prefilter placement matters.** An outer `WHERE` — before or after the
  `SEARCH` — restricts the candidate set **before** the `LIMIT` window, for both
  index kinds; `SKIP`/`OFFSET` is full-text only. The port must use the outer
  `WHERE` (not a later `WITH … WHERE`) or a page can return fewer rows than
  asked.
- **Built-in 2-way RRF.** `COMBINE (… USING WRRF WITH CONSTANT 60)` (preview
  `hybrid-search`) fuses two index searches with the same `1/(60+rank)` rule and
  id-ascending ties. It covers the vector+lexical case; the graph leg still
  needs the Rust fusion, so the port keeps one fusion implementation and may
  use `COMBINE` only where it is a pure 2-leg query.
- **A newly created index is still populating** inside the open transaction
  (`IndexStillPopulating`); schema creation and the first write must not share
  one transaction.
- **`QueryResult.effect`** reports whether a mutation reached execution and
  applied — the honest write signal the wire layer needs for the commit token.
- **`Connection::query_streaming`** delivers batches with backpressure — the SSE
  source without buffering the whole result.

### 4.4 Data-model mapping

| Gnosis | relate |
| --- | --- |
| `Wiki` | `(:Wiki {wiki_id})`, unique constraint |
| `Document` (revision, state, title, tags) | `(:Doc {doc_id, wiki_id, revision, state, …})`, unique constraint |
| `Node` (`content`/`fact`/`reference`/`community`) | `(:N {key, wiki_id, doc_id, node_id, kind, value, fact_key})`; `key = doc/node` unique |
| `Edge` (`link`/`embed`/`crosslink`/`doc-head`/`next-section`/`doc-end`/`doc-child`/`relation`/`member`) | typed relationships `(:N)-[:LINK {state}]->(:N)` etc. |
| `Fact` | `(:Fact {fact_key, value, updated_at})` + `(:Fact)-[:CITES]->(:N)` |
| `Community` | `(:Community {community_id, summary})` + `(:Community)-[:MEMBER]->(:N)` |
| Reference state | relationship property `state` (derived at write time; no triggers) |
| Change cursor / commit token | `QueryResult.bookmark` (`relate:<n>`) |
| Wiki isolation | property + index on every node; **no subgraphs** in relate |
| Durability | relate WAL/checkpoint; `durability` wire field must be re-pinned |

---

## 5. Change analysis (what actually moves)

| Artifact | Change | Gate |
| --- | --- | --- |
| `Cargo.toml` (root) | **Unchanged** by the spike (no `[workspace]`); A1 adds one dependency line | A1 |
| `crates/gnosis-relate/` | New standalone spike package (branch only) | this record |
| `relate` dependency | Fork `Auspicion-ai/relate`, pinned at the v1.5.0 base commit `2e1b4ad` (`docs/specs/relate-fork-setup.md`) | D-1 |
| `docs/research/…assessment.md` | Assessment of record | done |
| `docs/specs/gnosis.md` | **Untouched** — no contract edit on this branch | later |
| Wire contract (22 routes) | **Untouched**; the port must keep it byte-compatible | phase 3 |
| Durability contract | Re-pin or shim (owner decision) | phase 3 |
| Index-freshness contract | Deleted by transactional indexes (owner decision) | phase 2 |
| Test suite | ~60% reused, ~40% rewritten | phase 4 |

---

## 6. Fail-states and risks

| Risk | Likelihood | Impact | Mitigation |
| --- | --- | --- | --- |
| Propagation semantics drift (reference states, community staleness) | High | High | Port method-by-method behind the existing tests; property tests for each propagation rule |
| Wiki leakage (no subgraphs) | Medium | High | Query builder that cannot omit the wiki filter; a cross-wiki isolation property test |
| BM25 score/rank divergence | High | Low | Pin parity at **rank** level on the labelled eval corpus, not at score level |
| Durability contract re-pin breaks the shell | Medium | High | Keep the wire `durability` field; decide format before phase 3 |
| Fork maintenance | Certain | Medium | A1 layout; budget 10–20%; track upstream tags monthly |
| Nested-workspace dead end | Confirmed | Low | A1 (separate repo) or A2 (manifest normalisation) |
| Scale ceiling unchanged | Certain | Strategic | Explicitly out of scope for Option A; LadybugDB is the alternative |

---

## 7. Gates for the port (parity definition)

P1 = the landed, tested surface. A phase is done only when:

- [ ] the 22 routes answer with the same envelope/status/SSE frames;
- [ ] the 22 error codes are reachable with the same precedence;
- [ ] document lifecycle + optimistic concurrency;
- [ ] reference states + publish gate + propagation;
- [ ] facts/citations + grounding rejection;
- [ ] triples + direction/type filters;
- [ ] communities + staleness + re-derive + context;
- [ ] entity resolution + authorship;
- [ ] flat/graph/vector/hybrid at rank parity on the eval corpus;
- [ ] cursor + change feed + commit token across restart and trim;
- [ ] durability modes, recovery-or-refuse, loopback + token;
- [ ] no cross-wiki leak on any route.

---

## 8. The spike (branch evidence)

`crates/gnosis-relate` — a deliberately small vertical slice:

| Test | What it proves |
| --- | --- |
| `schema_bootstraps_and_crud_roundtrips` | constraints + external ids + `wiki-N`/`doc-N` allocation |
| `fulltext_leg_is_bm25_ranked_and_wiki_scoped` | real BM25 + wiki scoping |
| `vector_leg_returns_nearest_by_cosine` | ANN + in-search prefilter |
| `rrf_is_bit_identical_to_the_gnosis_rule` | RRF ordering equals `gnosis::rrf_fuse` (tie-break included) |
| `hybrid_fuses_the_two_real_legs` | the two legs fuse deterministically |
| `commit_sequence_is_monotonic_across_writes` | `relate:<n>` parses and advances |
| `lexical_top_hit_agrees_with_the_landed_engine` | the same corpus + query gives the same top hit in both engines |

Run: `cargo test --manifest-path crates/gnosis-relate/Cargo.toml`.

A performance probe rides beside the tests:
`cargo run --manifest-path crates/gnosis-relate/Cargo.toml --release --example bench -- 5000`
— same corpus, same lexical query, medians for relate's indexed BM25 / ANN /
hybrid against Gnosis's scan-and-score lexical leg and one-document ingest.

### 8.1 Measured results (2026-12-07, release build, median of 50)

| operation | 2,000 nodes | 20,000 nodes | shape |
| --- | --- | --- | --- |
| relate BM25 (`FULLTEXT … SEARCH`) | 13.5 ms | 160–176 ms | **linear** (~8.8 µs/node) |
| Gnosis lexical (`bm25_search`) | 4.5 ms | 56 ms | linear (~2.8 µs/node) |
| relate vector (`VECTOR INDEX … SEARCH`) | 1.0 ms | 5.9 ms | **sublinear** |
| relate batch ingest | 114 ms | 1,192 ms | linear |
| Gnosis one-document ingest | 2.4 ms | 35 ms | linear |
| `Database::connect()` | 1.4 µs | 1.5 µs | constant |

**Verdict.** The vector premise holds; the lexical premise does not. The source
is explicit: full-text candidate generation is *"the live BM25 scan"*
(`relate/relate-executor/src/exec/fulltext/mod.rs`), and the planner renders
`SEARCH` as `NodeByLabelScan … SEARCH, strategy: Walker` — a per-row predicate,
not an index seek. `EXPLAIN`/`PROFILE` confirm it, and the procedure form
(`db.index.fulltext.queryNodes`) measures the same, so it is the implementation,
not the query shape.

### 8.2 After D-6(b): the lexical leg on tantivy

The owner chose **(b)** — a real inverted index beside relate. The spike now
hosts the lexical leg in `tantivy` (`src/lexical.rs`: a `STRING`-keyed sidecar
with a `TEXT` field, wiki term filter, manual reader reload, deterministic
tie-break). Same corpus, same query, release, median of 50:

| operation | 2,000 nodes | 20,000 nodes | shape |
| --- | --- | --- | --- |
| **tantivy BM25 (D-6b)** | **13.4 µs** | **22.8 µs** | **~constant** |
| relate FTS (scan) | 22.9 ms | 174 ms | linear |
| Gnosis lexical (scan) | 4.6 ms | 55.8 ms | linear |
| relate ANN | 1.36 ms | 5.75 ms | sublinear |
| hybrid (tantivy + ANN + RRF) | 0.94 ms | 4.94 ms | dominated by ANN |

**Verdict.** The lexical question is closed: tantivy is ~1,000–7,600× faster than
relate's FTS and ~340–2,400× faster than Gnosis's scan, and its cost is
effectively independent of corpus size at this scale. The hybrid is now
dominated by the ANN leg (~5 ms at 20k), which is the next performance target.

Consequences for the port:

- **The lexical leg is tantivy, not relate FTS.** `bm25_relate` stays only as the
  comparison that motivated the decision; it is not on the query path.
- **The sidecar is a derived artifact.** The graph in relate is the single
  source of truth; the index is written after each graph commit and **rebuilt at
  open** for durable stores (see §11). No cross-store atomic commit is needed.
- **The hybrid is `tantivy + relate ANN + the Rust RRF`**, which the spike
  already runs (the `hybrid` test and the bench).
- **The vector leg is the remaining win to tune** (ANN at 5.75 ms / 20k; the
  prefilter, `ef`-style parameters and segment layout are the levers).

**Not in the spike:** RagStore port, wire layer, durability modes, domain
semantics (reference states, facts, communities, authorship), test port,
fork patches, performance numbers.

---

## 9. Costs / benefits

**Benefits bought:** a real **ANN** index (no frozen brute-force snapshot —
measured sublinear), transactional index freshness (deletes a defect class),
Cypher/GQL + TCK-tested semantics, WAL/checkpoint/recovery, `Database::clone`,
streaming results, statement timeouts, cancellation, read-only access mode, and
nine language bindings. **The lexical leg is bought separately** (D-6(b)):
`tantivy` at 13–23 µs, ~1,000× faster than relate's FTS and ~340× faster than
Gnosis's scan (§8.2).

**Costs paid:** 12–18 person-weeks to P1 (adapter) or 16–24 (fork-and-port), a
permanent fork tax, two contract decisions (durability format, index-freshness),
and the loss of the current suite as a *self-contained* oracle until it is fixed.

---

## 10. Open decisions (owner)

1. **D-1 — fork layout — RESOLVED (A1), 2026-12-07.** Separate fork repository,
   pinned by commit; the in-tree vendor is removed from `HEAD`. Setup, patch
   policy and re-sync: `docs/specs/relate-fork-setup.md`.
2. **D-2 — durability contract:** re-pin the wire `durability`/format to
   relate's, or keep a compatibility shim.
3. **D-3 — index-freshness contract:** accept the deletion of the M-1…M-6
   behaviour (transactional indexes) and retire `POST /engine/maintenance`.
4. **D-4 — scope — RESOLVED (adapter-first), 2026-12-07.** Build `RelateStore`
   over the spike engine, return the landed `gnosis` types, and grow the port
   one slice at a time with parity tests as the oracle (12–18 pw total). Phase 1
   status and the first parity results: §12.
5. **D-5 — parity oracle — RESOLVED, 2026-12-07.** The A1 blind set now
   generates the rustdoc it reads on first use (`ensure_rustdoc`), so a clean
   checkout is green under a plain `cargo test`; the assertions are unchanged.
   **Caveat found while landing it:** `tests/props_u5_index_availability.rs`
   pins the A1 blind file's §11-catalogue site **by line number**
   (`blind_a1…:1726`), so the fix had to be line-neutral above that point (the
   helper is appended after it). A future edit above `:1726` will redden
   `p_sm_15` for the wrong reason; the proper follow-up is to make that witness
   content-based, as the A1 markers elsewhere already require.
6. **D-6 — the lexical leg — RESOLVED (b), 2026-12-07.** Add `tantivy` as the
   lexical engine beside relate. Measured in the spike: ~13–23 µs vs relate's
   23–174 ms and Gnosis's 4.6–56 ms (§8.2). The sidecar design is §11. Phase 1
   may now port the lexical + vector legs. **Open: D-2, D-3, D-4.**

---

## 11. D-6(b) design — the tantivy lexical sidecar

**Shape.** The graph in relate stays the single source of truth. The lexical
index is a **derived artifact** beside it, exactly as Gnosis's BM25/vector
indexes are derived today (`IMMUTABLE-DERIVED-SNAPSHOT`,
`GRAPH-OWNS-RELATION-AND-MERGE`).

| Concern | Decision |
| --- | --- |
| Location | `<store>.lexical/` (a **sibling** of relate's store directory, never inside it) |
| Schema | `doc_id`/`node_id`/`wiki_id` as `STRING \| STORED` (exact match, stored for hit materialization); `text` as `TEXT` (analyzed, BM25) |
| Wiki isolation | a `TermQuery` on `wiki_id` as a `Must` clause — applied by the index, before ranking |
| Ordering | fetch a wider window, sort by `(score desc, doc_id, node_id)`, truncate — the same tie-break as `rrf_fuse` |
| Write path | graph commit first (relate bookmark), then `add_nodes` + `commit()` on the sidecar; one lexical commit per batch |
| Durability | the sidecar is rebuilt from the graph **at open** for durable stores (`rebuild_lexical`) — correct by construction, no staleness window |
| Crash | a crash between the graph commit and the lexical commit is healed by the rebuild at next open; no cross-store commit protocol |
| Failure | a lexical write error is returned to the caller; the graph write is already durable, so the next open/repair rebuilds |
| Query path | `bm25` = tantivy; `bm25_relate` kept only as the comparison that motivated D-6 |
| Hybrid | tantivy BM25 + relate ANN + the Rust RRF (no `COMBINE`, which needs a preview gate and fuses only index searches) |
| Cost | one extra dependency (`tantivy`, Apache-2.0/MIT) and a boot-time rebuild; at 20k nodes the rebuild is a sub-second pass |

**Why rebuild at open rather than persist a watermark.** relate's public API
exposes a commit **bookmark** per write but no store-head read, so a persisted
watermark cannot be compared without forcing a write (which advances the
sequence and defeats the comparison). Rebuilding the derived index at open is
the honest, single-source-of-truth choice; a `write_gen` counter written in the
same transaction as the mutation is the phase-2 optimization when boot cost
matters (it makes the watermark readable without a write).

**What the port must add.** (a) The sidecar writer on the writer actor (the
spike's `RefCell` is single-threaded); (b) the `write_gen` fast-open path;
(c) the parity test that the lexical leg returns the same top-k as the landed
`bm25_search` on the labelled eval corpus (rank parity, not score parity — the
analyzers differ); (d) a rebuild/repair path surfaced through the operator
maintenance route.

---

## 12. Phase 1 status — the adapter slice (2026-12-07)

**Landed on the branch.** `crates/gnosis-relate/src/store.rs` — `RelateStore`,
the document-shaped facade returning the **landed** `gnosis` types
(`Wiki`, `Document`, `DocumentSummary`, `RagResultItem`) so parity is asserted
field by field, not by parallel ad-hoc structs:

| Surface | Implementation |
| --- | --- |
| `create_wiki` / `create_document` / `get_document` / `list_documents` | Cypher over `(:Wiki)`, `(:Doc)`, `(:N)`; external ids, revision, Draft state, tags, author, ISO-8601 timestamps |
| `update_document(graph, vectors, base_revision)` | one transaction (delete + recreate nodes + bump revision, optimistic `base_revision` check), then the lexical sidecar replace |
| `bm25` | tantivy, wiki term filter, deterministic tie-break |
| `vector` | relate ANN, cosine, in-search wiki prefilter |
| `hybrid` | tantivy + ANN + the exact `rrf_fuse` rule |

**Parity suite** (`tests/parity.rs`, 4/4 green, plus the 9 spine tests):

- document/wiki **fields and ids** match (revision, state, title, tags, author,
  node order);
- **lexical top-1 and top-k set** match for every query, and the other wiki's
  matching node is invisible (no cross-wiki leak);
- **vector ordered ids** match the landed `vector_search` for the same vectors;
- **hybrid order** matches the landed `rag_query(mode=hybrid)` end to end.

**Findings while landing it:**

1. **One store-wide id counter.** Gnosis's `doc-N`/`wiki-N` share a single
   `AtomicU64` (first wiki `wiki-0`, first doc `doc-1`). A per-kind counter
   yields `doc-0` and silently diverges. The adapter now uses one counter.
2. **The hybrid needs the provider wired.** The landed hybrid degrades the
   vector leg to empty when no provider is set, so the parity test must wire the
   same fixed provider; a missing provider looks like "hybrid = lexical".
3. **Phase-1 gaps, named:** edges/reference states are not stored, `snippet` is
   empty, a stale `base_revision` is reported as a `Semantic` carrier rather
   than `StoreError::ConflictError`, and timestamps are ISO-8601 but not
   compared (they are wall-clock).

### Slice 2 — edges, reference states, the publish gate, the report

**Landed.** `:Edge` nodes carrying `{src,tgt,kind,state,cross_wiki,relation_type}`;
`edges_from/to/by_kind/for_document`; `doc_head_for_document`; the derived
reference-state rule for `state: None`; `publish`/`unpublish`/`archive` with the
two-layer gate; `set_reference_state`; the `DocumentInUse` delete gate; and
`get_consistency_report(wiki)`.

**Parity** (`tests/parity.rs`, 7/7 with the earlier four): edge vectors match
field by field; `r1` derives `Resolved`, `r2` `Stale` (snapshot `canonical v1`
vs canonical `canonical v2`), `r3` `Broken`; both stores refuse publish with
`UnresolvedReference`, then both publish after the re-sync + broken-edge removal
with the same state/revision; the consistency report matches row for row; the
doc head matches.

**Findings (port decisions):**

1. **Edges are nodes, not relationships.** A `Broken` link points at a target
   that does not exist; a relationship cannot have a missing endpoint. The
   adapter stores each edge as an `:Edge` node and traverses/filters on its
   properties. This is the port's edge-storage decision (relationship
   materialisation can be added later for live targets if graph traversal needs
   it).
2. **Only reference kinds are derived.** The landed rule processes
   `Link|Embed|Crosslink` only; structural `DocHead`/`DocEnd` edges keep
   `state: None`. Deriving them is a silent divergence (found by the parity test
   on the first run).
3. **The gate is two-layered.** It checks the stored `Broken`/`Stale` state
   **and** the target's liveness, so a caller-supplied `Resolved` cannot smuggle
   a dead target past publish.
4. **Cross-wiki state is preserved, never derived** — the target is not local.

### Slice 3 — facts/citations and reference resolution

**Landed.** `:Fact` nodes (`fact_key`, `value`, `document_id`, `node_id =
fact-{key}`, `updated_at`, `citations`, `authorship`); `create`/`get`/`list`/
`update_fact` with the §4.3.2 gates (non-empty key/value, ≥1 citation, citations
resolve, `factKey` unique per wiki, citations deduped by first appearance);
`propagate_fact_staleness` on update (snapshot embeds to the fact location become
`Stale`, each referencing document's revision bumps); and
`resolve_references` (topological `reference`→target walk with memo reuse,
`CycleDetected`, `HopLimitExceeded`, `maxHops` 1–5).

**Parity** (`tests/parity.rs`, 10/10 with the earlier seven): fact fields and
citation order; duplicate → `ConflictError`; no citation → `ValidationError`;
missing fact → `DocumentNotFound`; `list_facts` paging/total; an embed that is
`Fresh` before `update_fact` is `Stale` after, in both stores, with the same
referencing-document revision; `resolve_references` chain order/values and the
hop-limit fail-state match.

**Findings (port decisions):**

1. **Nested list properties are rejected** (`InvalidPropertyType`): relate
   property values are lists of scalars, so a citation is encoded as
   `"<doc>\u{1f}<node>"` in a string list. (A typed sidecar table would be the
   phase-3 alternative if citations ever grow fields.)
2. **A committed fact is a live target even without a graph node.** The landed
   `target_is_live`/`target_canonical_value` consult the fact map **before** the
   graph; the adapter mirrors that, or every embed to a fact would derive
   `Broken`/`Stale`.
3. **The fact location is `(document_id, "fact-{key}")`**, and update propagation
   targets that location, not the hosting node.

### Slice 4 — communities and entity resolution

**Landed.** `:Community` nodes (`community_id = comm-{global id}`, wiki, summary,
`state`), `declare`/`get`/`list`/`update_community_summary`/`community_state`/
`re_derive_community`/`get_community_context`; the on-member-change staleness
flip from `update_document` (all new nodes of the updated document) and from
`update_fact` (the fact location). Entity resolution: `:Alias` +
`:Canonical` nodes, `resolve_entities` with authoritative overwrite, path
compression, the engine-chosen canonical recording `System/System`, and retired
canonicals losing their authorship entry; `entity_alias_canonical` /
`entity_canonical_authorship`.

**Parity** (`tests/parity.rs`, 12/12 with the earlier ten): community fields,
state, context, summary update; a member-document update flips `Stale` in both,
`re_derive` clears it, a non-member document update leaves it `Fresh`; the error
classes match; an `update_fact` flips a community that holds the fact location
`Stale` in both; the full entity-resolution sequence (default canonical,
alias lookup, `System/System` authorship, re-canonicalisation with path
compression and the retired-author entry removed) matches exactly.

**Findings (port decisions):**

1. **`declare_community` does not validate member existence in the landed
   engine** (despite the decision text). The adapter mirrors the code: a member
   may be a fact location or a not-yet-live node id.
2. **Staleness is flipped from the updated document's *new* node set**, not from
   the diff. A member node that is **removed** therefore does not flip the
   community (the landed F4 case "member-node removal stays fresh").
3. **A summary update does not clear staleness**; only `re_derive_community`
   does.
4. **Entity resolution is an authoritative overwrite**, not a union-find: the
   canonical is dropped from the alias map, every other entity points at it,
   and aliases that pointed at a re-aliased node are path-compressed. The
   engine-chosen canonical branch records `System/System`, and a node that stops
   being canonical loses its authorship entry.

### Slice 5 — `proposeCandidateFact` and `mergeFacts`

**Landed.** `propose_candidate_fact` (schema failures → `Ok(accepted:false,
rejection)`; dangling citation / duplicate key → `Err`; accepted → a fact whose
`document_id` is the **first citation's** document) and `merge_facts` (canonical
key/value/location kept, citation union in `factKeys` order, `updated_at`
refreshed, authorship = the **highest-authority member's whole `Authorship`**,
ties by first appearance; the presented argument is required but ignored).

**Parity** (`tests/parity.rs`, 14/14 with the earlier twelve): accepted fact
fields; all three schema rejections with identical `{code, field, message}`;
dangling-citation and duplicate-key errors; merge union order, value, and
authorship; the non-canonical member is **unchanged**; conflicting values →
`ConflictError`; unknown key → `DocumentNotFound`; empty set → `ValidationError`.

**Findings (port decisions):**

1. **`merge_facts` does not delete the merged members.** Only the canonical row is
   updated with the union; the other facts remain readable with their own
   citations. A "merge" here is a canonical enrichment, not a consolidation.
2. **The presented `authorship` argument never sets the merged record.** The
   record's provenance is derived (max authority, first-appearance tie-break);
   the argument exists only because the surface requires it.
3. **The candidate gate mixes outcomes and errors**: schema failures are
   `Ok(accepted:false)`; grounding and duplicate-key failures are `Err`. The wire
   layer must preserve that split.

### Slice 6 — triples and the profile summary

**Landed.** `add_triple` (a `Relation` edge on the subject document, `relation`
= `relation_type`, cross-document flag, revision bump), `get_triples`
(out/in/both + `relation_type` filter) and `query_triples` (wildcard
subject/relation/object, optional limit), all over the `:Edge` store;
`get_profile_summary` (`"key: value; …"` over the wiki's facts + `fact_count`).

**Parity** (`tests/parity.rs`, 16/16 with the earlier fourteen): triple fields
(`created_at` excluded — wall clock), out/in/both sets, relation filter, all
three query patterns, empty-relation and unknown-node error classes; profile
`fact_count` and summary parts as a set, unknown wiki → `WikiNotFound`.

**Findings (port decisions):**

1. **A triple is a `Relation` edge**; `relation` and `relation_type` are the same
   string, and the subject document's revision bumps on every add.
2. **`query_triples` does not validate `limit`** although the contract says
   1..=100 — the landed code just truncates. The adapter mirrors the code; the
   contract/implementation gap is a tracker item, not a port bug.
3. **`get_triples` validates the node** (unknown → `ValidationError`) and rejects
   an empty `relationType`.
4. **The profile summary's order is a HashMap's**, not sorted. Parity is asserted
   on the **set** of `"key: value"` parts (the adapter uses `ORDER BY fact_key`).
5. **`Triple.created_at` lives in a sidecar `triple_store`** in the landed engine —
   a second timestamp source; the adapter keeps it on the edge.

### Slice 7 — `ragQuery`/`ragStream`, audit log, `getEngineStatus`

**Landed.** `rag_query` with `flat`/`vector`/`hybrid` (validation copied from the
landed `validate_rag_options`; HyDE's deterministic hypothetical string; the
contract trace shapes, including `HybridTrace` legs); `rag_stream` (validation
before the stream, a per-query failure as an `Error` chunk + `Done`);
`:Audit` rows + `get_query_audit_log`; `get_engine_status` with the `durability`
axis (`in-memory` / `durable`).

**Parity** (`tests/parity.rs`, 18/18 with the earlier sixteen): the three modes
return the same `(documentId, nodeId)` order and the same trace shape; the four
validation fail-states match; the audit log holds the three successful queries in
order with the same query/mode/result count/requester/filters; the stream yields
the same result ids; the adapter's status shape is asserted.

**Findings / named gaps:**

1. **Audit is appended only after a successful query** — validation failures
   leave no entry (matches the landed order).
2. **`wikiId` is required by the adapter** (the landed surface allows `None` =
   all wikis). Phase-2 gap; the shell always passes one.
3. **Graph mode is not ported** (`EngineError` until the walk lands). The hybrid
   trace still names `graph/vector/lexical` per contract; today the graph leg is
   empty (as it is in the landed engine with no reference edges), but a corpus
   with references would expose the gap.
4. **Unsupported options are accepted and ignored** except where validation
   rejects them: `multiQuery`, `expand`, `compression`, `subTaskDag`,
   `binaryFirstPass`. HyDE is implemented with the same deterministic string.
   The port must implement or explicitly refuse these before P1 sign-off.
5. **Status reports `embedding: false`** because the adapter holds no wired
   provider; `state: Ready` with that flag is a phase-2 honesty gap (the landed
   boot ties `Ready` to a reachable provider).

### Slice 8 — the CRUD wire routes over the adapter

**Landed.** `crates/gnosis-relate/src/wire.rs` — a transport-shaped `handle(store,
verb, path, body) -> {status, content_type, body}` for the **11 document/wiki
CRUD routes**, reusing the landed codecs (`Envelope`, `decode_crud_request`,
`encode_crud_response_with_token`, `encode_crud_error`, `server_status`,
`request_decode_*`). GET arguments come from the path/query; POSTs from the
request envelope. Errors render the landed error envelope with the §11 status;
decode failures render the shared `{code, message}` shape.

**Parity** (`tests/wire.rs`): a full lifecycle over the wire — createWiki,
createDocument, updateDocument (title + graph), getDocument, listDocuments,
publish/unpublish/archive, getWiki/listWikis, deleteDocument — is decoded with
`decode_crud_response_versioned` and compared field by field to the landed
store's direct results; the envelope is `schemaVersion:1`/`opaque-string-v1`; the
error map yields **404 `not_found`** (the table's spelling), **400
`invalid_json`** and **422 `unknown_method`**.

**Gaps (named, phase-2/3):**

1. **No `commitToken`** on mutating responses: the adapter has no store-level
   bookmark surface yet, so `encode_crud_response_with_token(…, None)` emits
   `resultVersion:2` without the token. The landed server always carries it.
2. **The wire `updateDocument` passes no embeddings** (`&[]`), so nodes written
   through the wire are absent from the ANN leg until the provider seam is wired
   into the handler.
3. **Not yet routed:** `POST /rag/query`, the four override routes, the paged
   reads + `GET /changes`, `POST /engine/maintenance`, and SSE.

### Slice 9 — the remaining query/status/override routes

**Landed.** `handle_async` (the bin-shaped entry) with `POST /rag/query`
(`decode_query_request` → adapter `rag_query` → `encode_result_checked`),
`GET /rag/stream` (the SSE frame stream via `encode_event`, `text/event-stream`),
`GET /engine/status` (the landed `HealthReport` from `status::health`),
`POST /engine/maintenance` (lexical sidecar rebuild), and the four override
routes (`decode_override_request` → declare/summary/resolve/merge →
`encode_override_response_with_token`). **`ragQuery` now accepts an absent
`wikiId`** (all wikis) — the slice-7 gap is closed: lexical `search_opt` and
vector `vector_opt` drop the wiki predicate when it is absent, which the pre-U4
SSE surface requires (it has no wiki parameter).

**Parity** (`tests/wire_rag.rs`): the POST query decodes through the landed
`decode_result` and matches the adapter's own BM25 order; the SSE response is
200 `text/event-stream` with `event: result` and `event: done`; the status report
carries `schemaVersion:1` and the `durability` axis; maintenance returns 200; a
`declareCommunity` override decodes with `resultVersion:2` and the community is
readable (`Fresh`) through the store.

**Gaps (named):**

1. **Override responses carry a placeholder `commitToken:"0"`** — the adapter
   still has no store-head surface (the slice-8 gap).
2. **Paged reads (`/wikis/:id/nodes`, `/wikis/:id/edges`) and `GET /changes` are
   not routed** — they need the cursor/retention surface.
3. **The wire `updateDocument` still passes no embeddings**; graph mode is still
   unported.

### Slice 10 — paged reads and the change feed

**Landed.** `GET /wikis/:id/nodes` and `/edges` with the landed page body
(`items`/`total`/`page`/`page_size`/`cursor`/`watermark`) and the landed **resume
token** shape `"<watermark>:<page>"` — a token naming the current watermark
continues at its page, any other snapshot restarts at page 1; `GET /changes`
frames a `cursor` event then one `change` event per retained row (SSE, then
closes); every successful mutating wire request records a `:Change {seq, kind}`
row (the cursor is the row's own commit sequence).

**Parity** (`tests/wire_paged.rs`): two-page node and edge reads via the resume
token; the change feed exposes a `createDocument` event after a wire mutation and
a consumed cursor yields no frames.

**Gaps (named):**

1. **The feed is not a live subscription** — it frames the retained window and
   closes; the landed route polls the tail while the response stays open.
2. **The change row is a separate commit after the mutation** — a crash between
   the two loses the invalidation event (the landed writes the journal entry in
   the same commit).
3. **No retention-floor refusal** — the landed `cursor <= floor` renders
   `resync-required`; relate's trim is not surfaced through the adapter.
4. **Change events carry only `{cursor, kind}`**, not the landed entry's
   node/edge id sets.

### Slice 11 — the provider seam on the write path and status honesty

**Landed.** `handle_async` intercepts the two document writes: `updateDocument`
embeds every node text through the request's provider **before** the graph
transaction, so a wire-written document enters the ANN leg; the rest of the CRUD
mutations delegate to the synchronous dispatcher. `get_engine_status_with(
embedding)` applies the landed honesty rule: no wired provider ⇒ `UNAVAILABLE`
with `vector`/`embedding` false; a provider ⇒ `READY` with both true. The wire
status route uses the request's provider.

**Parity** (`tests/wire_rag.rs`): a wire `updateDocument` with a provider puts the
new node in the vector leg; `GET /engine/status` reads `Ready`/`embedding:true`
with a provider and `Unavailable`/`vector:false` without. The parity suite's
status assertions now use `get_engine_status_with(true)`.

**Gaps closed:** embeddings on the wire update (gap 3) and `status.embedding`
honesty (gap 6).

### Slice 12 — graph mode and the hybrid graph leg

**Landed.** `graph_query` / `graph_walk`: roots are every `Reference` node in the
wiki (sorted by `(documentId, nodeId)`); a walk follows the node's first
`Link`/`Embed`/`Crosslink` edge (or its `target` as a synthetic `Link`/`Resolved`),
blocks on `Broken`/`Stale`, returns a `Fact`/`Content` value (citing a `Fact`),
and raises `HopLimitExceeded`/`CycleDetected`; resolved roots score 1.0 and are
truncated to `top_k`; `blockedBy` is present only on an empty result. The
**hybrid** modes now fuse three lists — graph, vector, lexical — so the
`HybridTrace`'s leg claim is true.

**Parity** (`tests/parity.rs`, 19/19 with the earlier eighteen): results, scores,
the full `GraphTraceStep` sequence, citations and `blockedBy` match the landed
`rag_query(mode=graph)` on a two-hop reference chain; a wiki whose only reference
has no target/edge matches the landed empty-result-plus-`blockedBy` shape.

**Gaps (named):** graph-root `filters` are ignored (the landed applies
`node_matches_filters`), and a reference root's snippet uses its own `value` (the
landed uses `node_snippet`).

### Slice 13 — snippets, compression, expand-parent, multiQuery refusal

**Landed.** Result **snippets** are populated from node text in every mode;
`compression: filter` keeps only query-relevant snippets (`extract`/`graph` stay
pass-through, as in the landed engine); `expand: parent` fills
`parent {documentId, title, snippet, stale}` for the first `maxParentContext`
results (staleness from `Embed`/`Crosslink` edges). **`multiQuery` is explicitly
refused** with a `ValidationError` (the close-out's "implement or refuse" choice)
rather than silently ignored; `subTaskDag` remains validated-only, matching the
landed engine.

**Parity** (`tests/parity.rs`, 20/20 with the earlier nineteen): every snippet is
non-empty; `compression: filter` returns the same ids as the landed engine;
`expand: parent` returns the same parent `{documentId, title, stale}` and only
the first result is expanded; the multiQuery refusal is asserted.

**Gap status:** snippet/compression/expand parts of gap 5 closed; `multiQuery`
refused (documented), `subTaskDag` validated-only.

### Slice 14 — retention-floor refusal and the live-feed boundary

**Landed.** The adapter exposes `retention_floor()`. At this slice it was **0**
(changes recorded without a trim policy, so nothing discarded); phase-4 unit 10
then landed the real trim (`set_change_retention`, a persisted floor), so the
floor is live. Paged reads and `GET /changes` run the landed `classify_cursor`
against it and render the pinned **400 `resync_required`** refusal when a
presented cursor falls below it.

**Boundary (by design).** `RelateStore` exposes `change_cursor()` and
`changes_since(since)` — exactly the accessors a transport needs to implement the
live tail (the landed bin polls `journal_entries_after` on a bounded interval).
The adapter's `GET /changes` frames the retained window and closes; the HTTP
transport (the shell/bin) owns the long-lived subscription loop. This keeps the
library free of a transport-shaped stream while leaving the mechanism available.

**Remaining:** the rest of the landed-suite port (phase 4), and a real retention
policy when relate exposes its WAL trim.

---

## 14. Phase 4 pilot — the landed document-store target (2026-12-07)

**Landed.** `PortStore` (a test-facing facade with the landed CRUD signatures) and
`crates/gnosis-relate/tests/port_store.rs` — the landed
`tests/store_integration.rs` target ported **by import swap only** (`use
gnosis_relate::PortStore as Store;`). **48/48 ported scenarios pass.** The two
multi-thread concurrency tests are excluded: `RelateEngine` is `!Sync` today
(`RefCell` + `Cell`), so `Arc<PortStore>` cannot cross worker threads; making
those atomics/mutexes is the prerequisite for that pair and for the multi-threaded
shell.

**The pilot earned its keep — it found seven real adapter bugs, all fixed:**

1. `create_document` on an unknown wiki surfaced `EngineError` instead of
   `WikiNotFound` (the engine's `Semantic` carrier leaked).
2. Empty/overlong **wiki names** were accepted.
3. Empty/overlong **document titles** were accepted.
4. `update_document` accepted a graph with no `doc-head`/`doc-end`.
5. `delete_document` silently succeeded on a missing id.

### Phase-4 unit 2 — the facts target, and a `Sync` adapter

**Landed.** The adapter is now **`Send + Sync`** (`Mutex<LexicalIndex>`, atomic
commit token/failure flag), so the two multi-thread concurrency tests in the
store target rejoin the port (`50/50`). The landed `tests/facts_integration.rs`
was ported by import swap over the same `PortStore` facade: **36/36 pass**.

**The oracle found three more real bugs, all fixed:**

1. **Concurrent `create_fact` for one key let every caller win** — a TOCTOU
   between the pre-check and the create. Fixed with a unique `:Fact.uid`
   (`wiki\u{1f}key`) constraint and mapping relate's constraint/write conflict
   to `ConflictError`; the two concurrency tests now assert exactly one winner.
2. **`delete_document` ignored committed facts** — a fact citing a node of the
   document did not block the delete. The gate now scans `:Fact.citations`.
3. **Timestamps were not the landed 30-char shape** (Rfc3339 drops the fraction
   at zero nanoseconds) — `now()` now emits exactly 9 fractional digits + `Z`.

### Phase-4 unit 3 — consistency and agent-memory targets

**Landed.** `get_consistency_report`, `get_profile_summary`, the community
wrappers and the missing `re_sync_embed` (one transaction + a bounded
conflict-retry) in the facade; `tests/consistency_integration.rs` **22/22** and
`tests/agent_memory_integration.rs` **6/6**.

**The oracle found five more real bugs, all fixed:**

1. **Archiving a target did not propagate** — incoming links stayed `Resolved`
   and embeds `Fresh`. The archive now flips incoming `Link`/`Crosslink` to
   `Broken` and `Embed` to `Stale`, bumping each referencing document (and the
   first implementation's unscoped update was caught by the same test: both edges
   ended `Stale`).
2. **The publish gate ignored community staleness** — a document whose node is a
   member of a `Stale` community published anyway. The gate now refuses with
   `UnresolvedReference`.
3. **`re_sync_embed` was missing** — implemented as one transaction with a
   bounded retry, so concurrent re-syncs of the same embed all succeed.
4. **`get_consistency_report` on an unknown wiki** returned an empty list instead
   of `WikiNotFound`.
5. **Under the fact/publish/re-sync stress**, `update_fact` and `publish`
   surfaced raw write-write conflicts as `EngineError`; both now retry a bounded
   number of times and resolve coherently.

### Phase-4 unit 4 — the graph target

**Landed.** The graph target (`tests/graph_integration.rs`, **66/66**) over the
facade, with the edge/triple/community/entity/resolution wrappers. The oracle
found four more real bugs, all fixed:

1. **Accessor error classes were conflated** — `edges_*`, `add_triple`,
   `get_triples` and `doc_head_for_document` returned empty/`DocumentNotFound`
   where the landed returns `DocumentNotFound` for an unknown **document** and
   `ValidationError` for an invalid **node**; `doc_head` on an unknown document
   now reports `DocumentNotFound`.
2. **`query_triples` did not validate `limit`** — the contract's 1..=100 is
   enforced (the earlier "the code does not validate" reading was wrong; the
   landed target proves it).
3. **A removed-but-once-existing node** — `get_triples` on it must return an
   empty set, not `ValidationError`. The adapter now keeps `:Known` node markers
   (never deleted by a graph replace), matching the landed `known_nodes`.
4. **Concurrent `set_reference_state` + `update_document`** — an update whose
   base differs only by state-annotation revisions now **reconciles** (recording
   the annotated revisions and preserving the stamped edge states) instead of
   returning `ConflictError`; a genuine content conflict still conflicts.

### Phase-4 unit 5 — the RAG-query target

**Landed.** `tests/rag_query_integration.rs`: **33 passed / 0 failed /
3 ignored** (the ignores carry reasons: the two `multiQuery` cases, explicitly
refused by the adapter, and the 40×48-chain determinism fixture, too slow on the
Cypher path — the determinism property is covered by `graph_query`'s sort and the
RRF parity test). The facade grew the landed engine-state/provider/snapshot
surface: `set_engine_state`, `set_embedding_provider`, `swap_snapshot` (applies
seeded vectors as node embeddings), `snapshot`, `epoch`, `rag_query`,
`rag_stream`, `get_engine_status`.

**The oracle found two more real bugs, both fixed:**

1. **Hybrid mode returned `EmbeddingUnavailable` without a provider** — the landed
   hybrid **degrades the vector leg to empty** (lexical + graph still answer). The
   adapter now degrades instead of failing.
2. **The lexical leg ignored document titles/tags** — the landed indexes
   `title/tags` into every node's text, so a document is retrievable by its
   title; the adapter indexed node text only. Fixed in the sidecar write.

### Phase-4 unit 6 — the retrieval-stack target

**Landed.** `tests/retrieval_stack_integration.rs`: **17 passed / 0 failed /
2 ignored** (the ignores carry reasons: the landed in-memory binary default-pool
case, since relate's ANN has no binary field and `binaryFirstPass` degrades to the
full search by contract; and `multiQuery`, explicitly refused). The facade's
`bm25_search` now reports `LexicalIndexUnavailable` on a document-less wiki, and
`vector_search` scores the seeded snapshot directly — wiki-scoped cosine, the
binary first-pass (Hamming) when binary codes are seeded, and the
pool-zero validation.

**Two parity corrections found by the oracle:**

1. **Compression's `filter` threshold** — the landed keeps a snippet at
   `hits / tokens >= 0.25`, not "contains any query term"; the adapter's filter
   was too permissive (a diluted snippet survived).
2. **Binary sign rule** — the coarse code is `x > 0.0` (not `>=`), matching the
   landed `binary_code`.

**Remaining:** the wire conformance/property targets (and the two documented
wire gaps: the live change tail and real retention).

### Phase-4 unit 7 — the live transport host

**Landed.** `crates/gnosis-relate/src/bin/gnosis_relate_server.rs` — the phase-1
host: an axum fallback that hands every request to `wire_handle_async` and renders
its `{status, media type, body}`. The landed codecs do all encoding; the host is
transport only. Live smoke (loopback, 2026-12-08): `POST /wikis` → 200 with
`schemaVersion:1`, `resultVersion:2` and a real `commitToken`; `POST /documents`
→ 200; `GET /engine/status` → 200 `Unavailable` with `vector:false` (no provider
wired — the honest read); `GET /rag/stream` → 200 `text/event-stream` with an
`event: result` frame.

**Boundaries (named):** loopback only; no provider wiring (vector/hybrid need
it); the SSE routes send the retained frame set — the live tail remains the
transport's polling loop. The bin is a compile-verified companion, not part of
`default-members` (the spike crate is standalone), so the main trio is untouched.

### Phase-4 unit 8 — transport auth on the host

**Landed.** The host now uses the **landed `AUTH` seam** end to end:
`generate_declared_secret` → `try_from_declared_bytes` → `wrap_with_transport_auth`
→ `write_secret_line` → bind (the pinned order). Live smoke:
`GET /engine/status` without a token → **200** (the exempt path);
`GET /wikis` without a token → **401** with the pinned
`{"code":"unauthenticated","message":"the transport token was not accepted"}`;
with the boot token → **200**; with a wrong token → **401**. Policy
authorization stays shell-side (transport auth proves possession of the spawn
channel, not identity).

### Phase-4 unit 9 — the optional local provider

**Landed.** The host reads `GNOSIS_RELATE_OLLAMA_URL` / `_MODEL` / `_TIMEOUT_MS`,
probes `/api/tags`, and wires the provider only when the probe succeeds. The
provider is the landed shape (`/api/embed`, the lib's bounded client). Verified
live on the **unreachable** path (`GNOSIS_RELATE_OLLAMA_URL=http://127.0.0.1:9`):
the boot prints one warning and the status stays honest — `state:"Unavailable"`,
`embedding:false`, `vector:false`, `durability:"in-memory"` — rather than
claiming a capability it cannot serve. With a reachable Ollama the same wiring
makes `POST /documents/:id/update` embed its nodes and `GET /engine/status` read
`Ready`/`embedding:true`.

**Note on the landed Degraded semantics:** the landed boot keeps an
unreachable-but-wired provider and reports `Degraded` with `embedding:true`. The
host here **unwires** it, which is the stricter honest read; a later unit can
adopt the Degraded-wired variant by threading a reachability flag into the status
projection.

**Superseded by unit 12:** the host now adopts the landed Degraded-wired
semantics (below), so the divergence is closed.

### Phase-4 unit 10 — durable open, real change retention, the change floor

**Landed.** The host now reads `GNOSIS_RELATE_STORE_PATH` (unset ⇒ in-memory,
the byte-identical `in-memory` axis; set ⇒ `RelateStore::open_path`, the
`durable` axis) and `GNOSIS_RELATE_DIM`. The adapter gains a real retention
window: `set_change_retention(n)` (0 ⇒ unbounded) makes `record_change` trim the
oldest `:Change` rows and advance a persisted floor (`Meta {name:'change_floor'}`
in the graph, restored on `open_path`). `GET /changes?since=<floor` now answers
the landed `400 resync_required` instead of pretending an unbounded history.

**Verified live** (`GNOSIS_RELATE_STORE_PATH=…` +
`GNOSIS_RELATE_CHANGE_RETENTION=2`): status reads `durability:"durable"`; four
mutations with a two-row window leave `GET /changes?since=0` → **400**
`resync_required`; a restart against the same path serves the wiki again
(durable writes + the lexical sidecar rebuild). New target
`wire_paged::change_retention_trims_and_refuses_stale_cursors` pins the trim, the
floor, the refusal and the two retained frames (exclusive `since`).

**Boundary (named):** the change feed is still a **retained window**, not a live
tail — the transport owns the polling loop, so the SSE route frames what is
stored and closes. The floor is persisted best-effort for the in-memory case
(the durable open reads it back).

### Operational note — the full-run test runner (build once, capped fan-out)

A full `cargo test` for this package compiles the lib, the server bin, 14
integration-test binaries and the doc-test harness. On the dev box (7 GiB RAM,
6 cores, desktop resident) cargo's default scheduling of many rustc/link jobs at
once has tripped the OOM killer and restarted the session; test *parallelism*
was never the cause (`--test-threads=1` throughout), the **build fan-out** was.

Two controls now exist:

* `.cargo/config.toml` (repo root) pins `[build] jobs = 2`, so every cargo
  invocation from the repo — including `--manifest-path` runs from the root —
  bounds concurrent compilers. `CARGO_BUILD_JOBS` overrides it for CI or a
  bigger machine.
* `scripts/test-relate.sh` builds **once** (`cargo test --no-run --locked`) and
  then runs the built binaries with `--test-threads=1`, so no target is rebuilt
  between tests. `CARGO_BUILD_JOBS=N` raises the cap; `GNOSIS_RELATE_SKIP_BUILD=1`
  runs without the build phase; a trailing argument filters tests.

Verified: one forced rebuild ran with **max 2 concurrent rustc**, one compile
phase (`Finished` in 1m11s), then 14 serial test binaries + doc tests, with the
config-only (env unset) path also capped at 2. Full result unchanged:
**263 passed / 0 failed / 5 ignored**; no leftover processes, listeners or temp
stores after the run.

### Phase-4 unit 11 — the live change feed and the landed frame shape

**The frame is the landed one.** `record_change` now carries the frame's
metadata (the journal's own snake_case op token, `wikiId`, `nodeIds`, the
six-term `EdgeIdRef` `edgeIds`, and a 30-char ISO timestamp), and both the
retained-window response and the transport emit the EXACT key order
`{type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp}`. relate rejects
nested list properties, so the two id arrays are stored as JSON text and parsed
on read. `kind` is the closed 20-token set's literal (`create_wiki`,
`create_document`, `update_document`, …), not the camelCase wire method.

**The feed is a subscription.** `GET /changes` on the host is intercepted
before the one-shot wire handler: it frames the cursor, then the retained window
from the resume point, then stays open and polls the adapter's tail every
`CHANGES_FEED_POLL` (100 ms, the landed bound). A caught-up subscription costs
one atomic epoch load per interval; the tail scan runs only when the epoch
moved. No keep-alive, no coalescing, no `done` frame. An **absent** `since`
resumes from the retention floor (the landed connect behaviour); an **explicit**
`since` below the floor is the pinned 400 `resync_required`.

**Routing defect fixed (found by this unit's own test).** The POST dispatcher
matched the literal `"/documents/:id/update"` placeholders, so a real
`POST /documents/doc-2/update` answered 404. The three-segment action routes now
match a real id and validate the action set (`update|publish|unpublish|archive`);
an unknown action stays 404.

**Verified live** (`GNOSIS_RELATE_BIND=127.0.0.1:0`): subscribe → create a wiki →
create a document; the subscription received the cursor frame, the retained
`create_wiki` frame, and the **post-connect** `create_document` frame with the
7-key body (`cursor` string, `wikiId` `"wiki-0"`, 30-char timestamp). With
`GNOSIS_RELATE_CHANGE_RETENTION=1`: `?since=0` → 400 `resync_required`, no
`since` → the retained frame served. New targets:
`wire_paged::change_frames_carry_the_landed_key_set_and_metadata` (exact key
order, kinds, metadata, six-term `edgeIds`) and `live_feed` (spawns the real
host, subscribes, then commits and receives the live frame). `graph_integration` (66),
`facts_integration` (36), `consistency_integration` (22), `rag_query_integration`
(34), `retrieval_stack` (19), `agent_memory` (6), the wire/CRUD conformance and
property targets, and the two concurrency tests after the `Sync` refactor. The
pattern is per-target: a shim method set + the file copied with its import and
`Store` alias swapped, then fix what the oracle finds.

---

## 13. Phase-1 close-out (2026-12-07)

**What the branch proves.** A document-shaped adapter over relate now runs the
**whole `RagStore` surface** the shell consumes — documents, edges + reference
states, the publish gate, facts/citations, resolution, communities, entity
resolution, propose/merge, triples, profile, the three retrieval legs,
`ragQuery`/`ragStream`, the audit log, status — plus **15 of the 22 wire routes**
(11 CRUD, rag query + SSE, status, maintenance, 4 overrides), with the landed
codecs doing all envelope/error/SSE encoding. **29 tests** (20 parity + 9 spine)
are green against the landed engine; clippy is clean; the main crate is
untouched.

**Decision D-2 — durability: ACCEPTED 2026-12-07 — re-pin to relate's model.**
- The durable format becomes relate's (WAL + manifest/Parquet or `.rl`); the
  `gnosis-store.json` / `gnosis-derived.json` pair is retired.
- The wire `durability` axis keeps its three values with relate's meaning:
  `"in-memory"` (no `store_path`), `"durable"` (a durable store open and
  healthy), `"disabled"` (a commit that failed to land — relate fences the
  handle with `Error::Storage("uncertain WAL outcome …")`; the adapter must map
  that to `disabled`, never to a silent success).
- The commit token becomes the **write's `relate:<n>` bookmark** (already the
  change sequence), which closes the placeholder-token gap in the crud and
  override responses as soon as the store methods surface the bookmark.
- **Landed on the branch:** every write now records its `relate:<n>` bookmark
  (`RelateEngine::write` / `record_bookmark`), CRUD and override responses carry
  the real `commitToken`, and a fenced handle (`Error::Storage`) flips the
  `durability` axis to `"disabled"`. The main engine's `gnosis-store.json` path
  stays until cutover; the port's format is relate's.

**Decision D-3 — index freshness: ACCEPTED 2026-12-07 — retire the contract.**
- relate's indexes are transactional, so the derived-cache mismatch matrix
  (`U5-ADV-1`, U6's predicate, `D-D1` §8A.4's M-1…M-6) has no referent.
  The `derived cache` format and its diagnostics are retired with D-2's format.
- `POST /engine/maintenance` remains as the **operator-triggered rebuild** of
  the lexical sidecar (the adapter already implements it); the ANN index needs
  no rebuild on write.
- The main engine's M-1…M-6 tests remain until cutover; the port has no derived
  cache, so the adapter simply never constructs one.

**Named gaps before P1 sign-off** (none is silently skipped):

| # | Gap | Owner |
| --- | --- | --- |
| 1 | Paged reads (`/wikis/:id/nodes`, `/wikis/:id/edges`) and `GET /changes` | next unit; needs a cursor/retention design (relate bookmark + a `:Change` log, or a `write_gen` counter) |
| 2 | ~~`commitToken` in CRUD/override responses~~ **CLOSED** — the write's bookmark is surfaced | — |
| 3 | Embeddings on the wire `updateDocument` (and on `createDocument` graphs) | provider seam in the handler |
| 4 | Graph mode (`ragQuery` walk) and the graph leg of hybrid | phase 2 |
| 5 | `multiQuery`, `expand`, `compression`, `subTaskDag` options | phase 2 (implement or refuse) |
| 6 | `status.embedding` honesty (`Ready` + `false`) | phase 2 (provider wiring) |
| 7 | The landed suite ported to run against the adapter | phase 4 |
| 8 | ~~D-2 / D-3 sign-off~~ **CLOSED** — both accepted 2026-12-07 | — |

**Effort to date on the branch:** 9 slices, ~2.5k lines of adapter + tests, all
green. The remaining phase-1 items are the cursor/paged/changes surface and the
token/embedding seams; the rest is phase 2–4.


### Phase-4 unit 12 — the landed Degraded-wired provider

**Landed.** A configured provider now stays **wired** on an unreachable probe
(the capability semantics: `subsystems.embedding` reports the wired capability,
not live reachability), and the status reads `Degraded` with the landed
`lastError` (`"a non-core subsystem (embedding/reranker) is unavailable"`) ***(U11, 2026-12-09 — the living literal moved to `"the configured embedding provider is unreachable"`; this review is the unit's dated record.)*** and
`vector:false` (no usable vector leg). Nothing configured is still
`Unavailable`; a reachable provider is `Ready`. The flag lives on the adapter
(`set_status_degraded`) and is read by `get_engine_status_with`, so the wire
status handler stays the landed one.

**Verified live** (`GNOSIS_RELATE_OLLAMA_URL=http://127.0.0.1:9`):
`state:"Degraded"`, `embedding:true`, `vector:false`, `lastError` set. New target
`wire::status_projection_distinguishes_degraded_from_unavailable` pins all three
states. This closes the unit-9 divergence note.
### Phase-4 close-out (units 7–12) — SUPERSEDED BY THE CUTOVER (U5a, 2026-12-08)

**LANDED RECORD (2026-12-08).** The cutover track this section queued **has
landed**: the gate-1 decision record is `docs/specs/relate-cutover-spec.md` §1–§9
with the Q-1…Q-5 answers in §10, and the per-unit landings are **§11–§17** — U1a
(the adapter folded in as `gnosis::relate`), U1b (`RagStore for PortStore`), U3
(the 117 retired attributes; FS-14 reserved), U2a (the legacy derived seam gone),
U2b (the adapter's durable surface), U1c (`gnosis-server` serves the adapter), U4
(C-1: the crate-root `Store` **is** the adapter) — i.e. **D-2 and D-3 realized**.
**Measured, as recorded in §17 (this pass ran no `cargo` command):** full suite
**1,343 passed / 0 failed / 5 ignored** (74 result lines),
`scripts/test-relate.sh` **282 / 0 / 5**, clippy + fmt clean. Branch
`rebase/relate-option-a` only — `main` untouched, nothing pushed.

**What remains** (named in `relate-cutover-spec.md` §17; not restated here):
(a) **legacy-store removal** — `gnosis::LegacyStore` (the doc-hidden oracle),
`src/store/durable.rs` and the legacy `VectorIndex` export retire once the **43**
remaining oracle consumers are re-homed; (b) the **named U2 gaps** —
wire-reachable change rows for plain fact/triple/reference/embed/community
mutations, the 409 `ConflictError` mapping, and per-call token behaviour under
contention.

**The four-item queue below is the dated pre-cutover record** (kept verbatim, per
the supersede-in-place convention); **none of its items is live work.** Its item 4
capability list (`multiQuery`, the binary vector field, the two slow determinism
fixtures) was **not** adjudicated by the cutover and is carried by the review
sections that own it, not by this note.

**Landed on `rebase/relate-option-a`:** the live axum host over the wire
dispatcher (unit 7), the landed transport-auth seam end to end (8), the optional
Ollama provider (9), durable open + a real change-retention window and floor
(10), the live `GET /changes` subscription with the landed 7-key frame (11), and
the landed Degraded-wired provider projection (12).

**Totals:** **266 passed / 0 failed / 5 documented ignores**;
`scripts/test-relate.sh` (build once, `CARGO_BUILD_JOBS=2`) green; clippy 0
warnings; fmt check clean. Branch only — `main` untouched, nothing pushed.

**Remaining: the cutover track (each item needs its own spec/unit gate):**
**SUPERSEDED (U5a, 2026-12-08) — the queue below is the dated record its four items were written into; the in-force state is the LANDED RECORD at the head of this section.**

1. **D-2 durability cutover** — re-pin the main engine's durability to relate's
   WAL/format; the commit token becomes the write's `relate:<n>` bookmark (the
   adapter already surfaces it).
2. **D-3 derived-cache retirement** — remove the M-1…M-6 contract and
   `gnosis-store.json` from the main engine; the graph is the single source of
   truth, indexes rebuild from it.
3. **Remaining wire goldens** — port the landed P1a/A2/AUTH/U4 blind sets against
   the adapter (their codecs are already reused), and decide whether
   `gnosis-relate` becomes a workspace member (it is standalone today).
4. **Named capability gaps** — `multiQuery` (refused with a validation error), no
   real binary vector field (`binaryFirstPass` degrades to the full search), and
   the two slow determinism fixtures parked in the `ragQuery`/`retrieval_stack`
   targets.

**Follow-up (2026-12-08, cutover spec condition 2):** the floor restore
promised in this unit was ahead of the code — `open_path` initialised the floor
to 0 unconditionally. It now restores both the persisted `change_floor` and the
change head, and `wire_paged::change_floor_and_head_survive_reopen` pins the
reopen refusal + retained-window resume.
