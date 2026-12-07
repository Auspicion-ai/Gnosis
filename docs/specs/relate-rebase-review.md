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
  feasibility probe confined to `crates/gnosis-relate/` + `third_party/relate/`,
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

Three viable shapes; the spike's finding favours the first.

| Shape | How | Pros | Cons |
| --- | --- | --- | --- |
| **A1. Separate fork repo, git dependency** (recommended) | Fork `relatedb/relate` → `<org>/relate`; `relate = { git = "…", rev = "<sha>" }` | Upstream history preserved; patches are commits/PRs in the fork; no nested-workspace problem; Gnosis repo stays small | The fork is a second repo to manage; builds need network unless vendored |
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
│ relate        storage · WAL · tx · Cypher · FTS · VECTOR    │  VENDOR/FORK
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
| `third_party/relate/` | Vendored v1.5.0 snapshot + `FORK.md` | this record |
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

Consequences for the port:

- **Do not move the lexical leg onto relate's FTS in phase 1.** Keep Gnosis's
  BM25 (2–3× faster), or add a real inverted index (`tantivy`) beside relate,
  or make a postings-list implementation the fork's first substantial patch.
  The last option turns "no patches" into a main-subsystem fork and should be
  costed as such (≈4–8 weeks).
- **The hybrid leg must not be `relate FTS + relate ANN`** until the lexical
  half is fixed; a hybrid at 20k would be ~180 ms, dominated by the scan.
- **The vector leg is the rebase's real win** (sublinear, and Gnosis has no ANN
  at all), together with storage/transactions/Cypher.

**Not in the spike:** RagStore port, wire layer, durability modes, domain
semantics (reference states, facts, communities, authorship), test port,
fork patches, performance numbers.

---

## 9. Costs / benefits

**Benefits bought:** a real **ANN** index (no frozen brute-force snapshot —
measured sublinear), transactional index freshness (deletes a defect class),
Cypher/GQL + TCK-tested semantics, WAL/checkpoint/recovery, `Database::clone`,
streaming results, statement timeouts, cancellation, read-only access mode, and
nine language bindings. **Not bought (measured):** a faster lexical leg —
relate's FTS is a scan and is slower than Gnosis's; see §8.1.

**Costs paid:** 12–18 person-weeks to P1 (adapter) or 16–24 (fork-and-port), a
permanent fork tax, two contract decisions (durability format, index-freshness),
and the loss of the current suite as a *self-contained* oracle until it is fixed.

---

## 10. Open decisions (owner)

1. **D-1 — fork layout:** A1 (separate repo, recommended) vs A2 (in-tree +
   normalised manifests).
2. **D-2 — durability contract:** re-pin the wire `durability`/format to
   relate's, or keep a compatibility shim.
3. **D-3 — index-freshness contract:** accept the deletion of the M-1…M-6
   behaviour (transactional indexes) and retire `POST /engine/maintenance`.
4. **D-4 — scope:** read path first (adapter, 12–18 pw) or the full fork-and-port
   (16–24 pw) in one go.
5. **D-5 — parity oracle:** fix the three rustdoc-dependent A1 blind tests before
   the port starts (a clean checkout must be green).
6. **D-6 — the lexical leg (new, from the performance probe):** relate's FTS is a
   scan and slower than Gnosis's. Choose: (a) keep Gnosis's BM25 beside relate
   (dual-write, consistency burden), (b) add `tantivy` as the lexical engine
   (real inverted index, extra dependency), or (c) make a postings-list
   implementation the fork's first substantial patch (≈4–8 weeks). Until D-6 is
   settled, phase 1 can port the **vector** leg and the **storage/transaction**
   layer, but not the lexical/hybrid legs.
