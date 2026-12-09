# Rebase assessment — porting Gnosis onto an OSS embedded graph engine

**Status:** research / decision input, 2026-12-07.
**Question:** review the current Gnosis feature set and state, compare it with
in-production, open-source, local graph databases (relate/relatedb.ai and peers),
and specify what would have to be *added on top of a fork* to reach feature
parity with the current set.
**Method:** read the landed tree (`src/`, `Cargo.toml`, `tests/`), the canonical
contract (`docs/specs/gnosis.md`) and the trackers; then read each candidate
engine's own documentation and licence. No code was changed by this assessment.

---

## 0. Bottom line

1. **Gnosis is not a graph database.** It is a document/fact/consistency engine
   with a hybrid retrieval stack and a 22-route wire contract. The graph is a
   *data model* inside one document, not a queryable graph store. Roughly
   **8.2k of the 15.3k `src/` lines** are the domain layer (documents, facts,
   reference state, communities, entity resolution, authorship) — none of which
   any candidate engine provides.
2. **What a rebase buys is infrastructure, not semantics.** The candidates give
   you storage, WAL/recovery, transactions, Cypher, an ANN index, BM25, and a
   server surface. Gnosis already has working versions of most of that (a 1.9k-line
   durable store, a 22-route axum host, per-boot transport auth). The genuinely
   missing pieces are **a persistent BM25 index, a real ANN index, and a
   reranker** — all three can be bought as libraries without a fork.
3. **relate is the best fork candidate** (Apache-2.0, Rust, Cypher 25, vector +
   full-text + RRF, WAL + Parquet, Bolt/HTTP/MCP, same whole-graph-in-memory +
   single-writer model as Gnosis). But it accepts **issue reports only, no pull
   requests** — a fork is permanently self-maintained, and every patch is yours.
4. **A "rebase" is a port of the 8.2k-line domain layer onto Cypher**, not a
   storage swap. Effort to parity: **16–24 person-weeks** for a fork-and-port,
   **12–18** for an adapter over relate used as a library, **6–10** to instead
   add the three missing retrieval components to the current engine.
5. **Recommendation:** run a 2-week spine on the retrieval read path against
   relate as a *library* (no fork). If that clears the parity gates, decide
   fork-vs-adapter on strategic grounds (Cypher/GQL ecosystem and multi-language
   clients vs. keeping the tested Rust contract). Do not fork-and-port first.

---

## 1. Where Gnosis stands today (verified against the tree, 2026-12-07)

### 1.1 Shape

| Measure | Value |
| --- | --- |
| Language / licence | Rust 2021, AGPL-3.0, single crate `gnosis` (v0.1.0) |
| `src/` | **15,327 lines** across 24 files |
| Largest module | `src/store/mod.rs` **8,205 lines** (types + `Store` + all `RagStore` impls) |
| Re-export-only modules | `graph/mod.rs` (4), `facts/mod.rs` (2), `consistency/mod.rs` (3) — the domain is *one file* |
| Other substantial | `store/durable.rs` 1,894 · `bin/gnosis_server.rs` 1,378 · `wire/` 2,339 · `auth.rs` 276 · `server.rs` 131 |
| Binaries | `gnosis` (13-line stub), `gnosis-server` (live HTTP/SSE), `gnosis-eval` (412) |
| Runtime deps | `serde`, `serde_json`, `tokio`, `sha2`, `reqwest`, `futures`, `axum` (bin only), `getrandom` |
| Tests | 58 `.rs` targets in `tests/`; **re-run 2026-12-07: 1,172 passed / 0 failed / 0 ignored** across 63 suites (`--test-threads=1`). A clean checkout was red until D-5 (3 A1 blind tests needed `target/doc`); **fixed** — the set now generates the rustdoc itself (see §1.4) |

### 1.2 Public surface

- **`RagStore` trait: ~50 methods** — 11 document/wiki CRUD, 6 graph adjacency,
  3 triple, 5 community, 4 entity-resolution, 5 fact, 4 consistency/derived,
  4 retrieval/status, 4 checked override routes.
- **Wire: 22 routes** (`route_bijection()`): 11 CRUD, 3 retrieval trio, 3 paged
  reads + change feed, 4 override routes, 1 operator maintenance.
- **22 `StoreError` variants**, each with a wire code and an HTTP status
  (`server_status`, 503 for the durability arm).
- **Envelope:** `schemaVersion: 1`, `idFormat: "opaque-string-v1"`; single-event
  SSE (`result|done|error`); camelCase method discriminator.
- **Durability:** `GNOSIS_SERVER_STORE_PATH` selects a durable store;
  `gnosis-store.json` (authoritative) + `gnosis-derived.json` (validated cache);
  atomic temp→fsync→rename commit inside the mutation's critical section;
  journal `seq` as the change cursor and commit token; retention floor with
  `cursor <= floor ⇒ resync-required`.
- **Auth:** per-boot 32-byte transport token printed once on the child's stdout;
  every route except `GET /engine/status` requires it. RBAC stays shell-side.

### 1.3 Feature inventory, with an honest maturity label

| Capability | Landed behaviour | Maturity |
| --- | --- | --- |
| Wiki / Document / revision / Draft→Published→Archived state machine | Full, optimistic concurrency on `revision` | **Solid** |
| Provident graph (typed nodes/edges, doc-head/end/child/next-section, cross-wiki) | Full; edges are the single source of truth | **Solid** |
| Reference integrity (Fresh/Stale/Resolved/Broken) + publish gate + propagation | Full, with a uniform lock order; deadlock-tested | **Solid** |
| Facts + citations (min-1 citation, grounding, unique `factKey`, merge, proposal gate) | Full | **Solid** |
| Triples (subject/relation/object over relation edges, direction + type filters) | Full | **Solid** |
| Manual communities + member edges + staleness + re-derive + context | Full | **Solid** |
| Entity resolution (durable alias map, path compression, canonical authorship) | Full | **Solid** |
| Authorship provenance `{source, authority}` | Full on 7 surfaces; the authority *lock* is reserved | **Solid / lock reserved** |
| BM25 lexical leg | Real BM25, but **computed by scanning every document on every query**; no persistent index | **Works, not scalable** |
| Vector leg | Real cosine over an in-memory index built at boot; **brute force, no ANN** | **Works, not scalable** |
| Binary first pass | Implemented as a candidate pool over `FieldType::Binary` | Present |
| Hybrid RRF | Real 3-leg RRF with deterministic tie-break | **Solid** |
| Graph walk mode | Hop-limited, cycle-detecting, `blockedBy` trace | **Solid** |
| Multi-query fan-out | Deterministic term expansion (not an LLM) | **Stand-in** |
| HyDE | `format!("{query} relevant passage")` then embed | **Stand-in** |
| Contextual compression | `filter` is real; `extract`/`graph` are pass-through | **Partial** |
| Reranker | No implementation; flag permanently `false` | **Absent** |
| Sub-task DAG | Parsed/validated only; never decomposes | **Absent (parked)** |
| Adaptive RAG routing / Zodiac handoff | Parked | **Absent (parked)** |
| LLM-generated community summaries | Parked; manual summaries only | **Absent (parked)** |
| Query audit log | Append-only in memory; not durable | **Partial** |
| Engine status + capability flags | Derived at read time from real state | **Solid** |
| Durable store (atomic commit, recovery, retention, derived cache) | Landed and live-tested (`kill -9` bursts) | **Solid (young)** |
| Transport auth | Landed, live-tested (53 scenarios) | **Solid** |
| Eval harness (P/R/NDCG/MRR) | Landed, deterministic, with a live-provider bin | **Solid** |

Two consequences matter for a rebase:

- **The spec is wider than the code.** Reranker, sub-task DAG, adaptive RAG,
  LLM summaries, and `CompressionFailed`/`HyDEGenerationFailed`/`SubTaskDagFailed`
  are reserved or parked. Parity should be measured against the **landed,
  tested** surface (call it **P1**), not the full contract (P2).
- **The retrieval "stack" is a good contract with a thin engine.** BM25 rescans
  the corpus; vectors are brute-force and frozen between rebuilds; the
  lexical/vector behaviour that scales is exactly what a real engine provides.

### 1.4 Open gaps that a rebase would inherit or erase

**Hermeticity finding from the 2026-12-07 re-run — FIXED (D-5).** A clean
checkout + `cargo test` was **red**: the A1 blind set
(`tests/blind_a1_authorship_provenance_greens.rs`, `a1g02`/`a1g03`/`a1g14`) greps
the generated rustdoc HTML under `target/doc/gnosis` and panicked when it was
absent. **Fix:** the set's `rustdoc_dir()` now calls `ensure_rustdoc()`, which
runs `cargo doc --no-deps --lib --quiet` once per process when the directory is
missing; the assertions are unchanged, so the blind set still reads the built
artifact, never a source file. Verified with `target/doc` deleted: the set is
16/16 and the full suite is **1,172 / 0 / 0** under a plain `cargo test`.

From `docs/defects.md` (OPEN): unbounded request bodies on every route (`P-1`);
`validate_rag_result` under-validates (`P-3`); `/engine/status` is a boot-time
snapshot (`P-8`); a non-finite score reaches an `expect` (`P-9`); the boot vector
index is frozen — after any write the flag flips and `mode=vector` returns 503
until an operator rebuild (`U5-ADV-1…6`, partially mitigated by U6's freshness
predicate and `POST /engine/maintenance`). A real engine **erases** the index
freshness class (indexes are transactional) but **inherits** the transport and
validation classes.

### 1.5 Documentation state

The trackers are the real long pole for a rebase: `next-steps.md` is **1,183
lines**, `HANDOFF.md` 374, with dated supersession markers nested three deep in
single table cells. A rebase is the natural point to reset the contract to a
single spec + a conformance suite, and archive the process record.

---

## 2. What "feature parity" should mean

Parity is **contract conformance, not code shape**:

1. **Wire parity** — all 22 routes, the envelope, the 22-code error map with its
   HTTP statuses, SSE framing, cursor paging, change feed, commit token.
2. **Behavioural parity** — every state and fail-state the 58 test targets
   assert, including the ordering rules (RRF ties, `(documentId, nodeId)`
   ascending) and the fail-state *precedence* (e.g. stale index ⇒ FS-14 before
   provider ⇒ FS-13).
3. **Operational parity** — durable modes, recovery-or-refuse, retention floor,
   loopback bind, per-boot token.
4. **Not parity** — parked features (reranker, sub-task DAG, adaptive RAG, LLM
   summaries) unless P2 is the target.

The existing test suite is the cheapest parity oracle: ~60% of the targets are
wire/integration and can run unchanged against an adapter; ~40% are
store-internal (they assert `doc-0`-style ids and private shapes) and must be
rewritten against the new substrate.

---

## 3. Candidate engines

Screened for: local/embedded, OSI open source, transactional writes, a graph
model, and either Rust-native or cheap FFI.

| Engine | Licence | Lang | Model / query | Vector | Full-text | Transactions | Server surface | Maturity (2026-12) | Fork fit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **relate** (relatedb.ai) | **Apache-2.0** | Rust | Property graph, **Cypher 25 / openCypher TCK** | `VECTOR INDEX` + `SEARCH`, prefilter, cosine/euclidean | `FULLTEXT INDEX`, BM25, analyzers, fuzzy/boost | ACID, single-writer, write-write conflict | Bolt + HTTP + MCP + CLI + 9 language bindings + WASM | v1.5.0, 758★, 1.2k commits, TCK harness | **Strong** (but no PRs) |
| **LadybugDB** (Kuzu successor) | **MIT** | C++ | Property graph, Cypher, columnar CSR | Native vector index | Native FTS | Serializable ACID | Embedded, Wasm, many bindings | v0.22/0.23, ~2k★, active | Medium (C++ core, 0.x) |
| **CozoDB** | **MPL-2.0** | Rust | Relational + Datalog, time travel | HNSW | FTS, MinHash-LSH | MVCC, multi-statement | Embedded + HTTP + many bindings | v0.7, 4.2k★, slow cadence | Medium (Datalog rewrite) |
| **HelixDB** | **Apache-2.0** | Rust | Property graph + typed SDK DSL; partial Cypher | Native ANN, traversal-prefiltered | BM25 | ACID SSI | Embedded + HTTP + object storage + Cloud | v4.x, young; HelixQL archived after ~1y | Medium (API churn) |
| SurrealDB | **BSL 1.1** | Rust | Multi-model, SurrealQL | Yes | ? | Yes | Embedded + server | v3.x | **Disqualified** (not OSI) |
| Memgraph / FalkorDB | source-available (BSL / SSPL — verify per version) | C++/C | Cypher / RedisGraph | partial | partial | Yes | Server | mature | **Disqualified** (not OSI) |
| Neo4j embedded | GPLv3 | Java | Property graph, Cypher | Yes | Yes | Yes | JVM embedded | mature | **Disqualified** (JVM) |
| Oxigraph | Apache/MIT | Rust | RDF / SPARQL | No | No | Yes | Embedded + HTTP | mature | **Disqualified** (RDF model) |
| Apache AGE | Apache-2.0 | C (PG ext) | Postgres + Cypher | via pgvector | via tsvector | Postgres ACID | Postgres server | mature | Medium (heavy local server) |
| DuckDB + duckpgq | MIT | C++ | SQL + property-graph extension | via extension | via FTS ext | ACID | Embedded | mature | Weak (OLAP-shaped writes) |

**Shortlist: relate, LadybugDB, CozoDB, HelixDB.** relate wins the
infrastructure comparison and is the only one whose process model is identical
to Gnosis's (whole graph in memory, one writer per store, loopback server with
one token). HelixDB is the closest *retrieval* model (traversal-scoped vector +
BM25 in one transaction) but is the least stable API. LadybugDB is the most
battle-tested storage but its C++ core makes domain extensions expensive.
CozoDB's time travel is interesting for the `as-of-N` question Gnosis
explicitly refused, but Datalog is a bigger rewrite than Cypher.

---

## 4. Capability matrix — Gnosis vs the shortlist

`●` native, `◐` partial / needs config, `○` must build, `—` not applicable.

| Gnosis capability | relate | Ladybug | Cozo | Helix |
| --- | --- | --- | --- | --- |
| Durable storage + WAL + recovery | ● | ● | ● | ● |
| ACID multi-statement transactions | ● | ● | ● | ● |
| Graph traversal query language | ● Cypher | ● Cypher | ● Datalog | ◐ DSL |
| Vector index (ANN) | ● | ● | ● HNSW | ● |
| Vector prefiltering by graph/property | ● | ◐ | ● | ● |
| BM25 full-text index | ● | ● | ● | ● |
| Hybrid RRF | ◐ in Cypher | ◐ | ○ | ○ (app-side) |
| Multi-vector-field per node | ● multiple props/indexes | ● | ● | ● |
| Binary/quantized first pass | ○ | ○ | ○ | ○ |
| Change feed / commit seq | ○ | ○ | ◐ time travel | ○ |
| SSE | ○ (keep Gnosis) | ○ | ○ | ○ |
| Per-boot token auth | ● | ○ | ◐ | ◐ |
| Multi-tenant namespaces (wikis) | ◐ property+index | ● subgraphs | ● relations | ◐ |
| Document/wiki/state-machine semantics | ○ | ○ | ○ | ○ |
| Reference states + publish gate | ○ | ○ | ○ | ○ |
| Facts/citations/grounding gate | ○ | ○ | ○ | ○ |
| Communities + staleness propagation | ○ | ○ | ○ | ○ |
| Entity resolution + alias map | ○ | ○ | ○ | ○ |
| Authorship provenance | ○ | ○ | ○ | ○ |
| Query audit log | ○ | ○ | ○ | ○ |
| Eval harness | — (keep) | — | — | — |

The pattern is unambiguous: **the top half is commodity, the bottom half is the
product.** A fork replaces the commodity half and keeps the product half.

---

## 5. What must be added on a fork (relate as the worked example)

### 5.1 What relate gives you for free

- Storage layouts (memory / directory / single `.rl` / markdown vault), WAL with
  `full|everysecond|snapshot` durability, checkpoints, crash recovery, backup via
  `clone`, read-only + live-WAL-follow opens.
- Cypher 25 with the openCypher TCK as the floor; `EXPLAIN`/`PROFILE`; schema
  DDL (indexes, constraints); 80+ functions; pattern matching.
- `CREATE VECTOR INDEX` + `SEARCH … SCORE AS` with in-search prefiltering
  (`WITH [props]` + `WHERE`) and cosine/euclidean; `CREATE FULLTEXT INDEX` with
  BM25, analyzers, wildcards/fuzzy/boost; RRF demonstrated in one statement.
- Transactions, cancellation, one writer, write-write conflict detection.
- A server (`relate serve`) with Bolt/HTTP/MCP on one store, loopback by default,
  one generated Basic-auth token — the same posture as Gnosis's AUTH unit.
- Bindings for Rust/Python/JS/WASM/C/Java/Go/Swift/.NET, Arrow output.

### 5.2 What must be built — the add-on list

Effort: **S** ≤ 1 week, **M** 1–3 weeks, **L** 4+ weeks (one engineer).

| # | Add-on | Why relate doesn't have it | Effort | Risk |
| --- | --- | --- | --- | --- |
| 1 | **Domain schema** — `:Wiki`, `:Document`, `:Node`, `:Edge`, `:Fact`, `:Community`, `:Alias`, `:Commit`; unique constraints on external ids | It is a generic property graph | M | Schema choices are load-bearing; changing relations later is a migration |
| 2 | **External-id + revision discipline** — opaque `doc-N`/`wiki-N` as unique properties; optimistic `revision` compare in the same statement | Internal ids are integers | S | Low |
| 3 | **Wiki isolation** — every read/write carries a wiki filter (no subgraphs in relate) | Fixed namespaces (`neo4j`, `system`) | M | **Leak risk** — needs a query-builder that cannot omit the filter |
| 4 | **Document state machine + publish gate** — legal transitions, `UnresolvedReference` computed from live reference states, all in one transaction | No triggers; domain logic is app-side | M | Gate must be atomic with the transition |
| 5 | **Reference-state derivation + propagation** — Fresh/Stale/Resolved/Broken, re-stamp on target change, bump revisions | No triggers | L | This is the most subtle existing logic; must be re-proven |
| 6 | **Facts/citations** — min-1 citation, grounding resolution, unique `factKey` per wiki, merge with citation union, candidate-fact validation | Generic store | M | Parity of rejection codes |
| 7 | **Triples** — relation edges carrying `relationType`, direction/type filters | Cypher gives the traversal, not the shape | S–M | Low |
| 8 | **Communities** — declare/get/list/update, member edges, `STALE` on member touch, re-derive, pre-joined context | No triggers | M–L | Staleness propagation must ride the same transaction |
| 9 | **Entity resolution** — durable alias map, path compression, canonical authorship | No equivalent | M | Algorithm is small; concurrency is the risk |
| 10 | **Authorship** — record on `Fact`/`Community`/alias map; required positional argument in the Rust API | No equivalent | S | Low |
| 11 | **Profile summary** — derived aggregate over facts | No equivalent | S | Low |
| 12 | **Query audit log** — `:QueryAudit` append with retention | No equivalent | S | Low |
| 13 | **Retrieval legs** — BM25 and vector are native; map Gnosis's indexable text (`factKey`/title/tags/node text) into indexed properties, `factKey` into a keyword index | Schema mapping | S–M | **Score parity is impossible** (different analyzers); parity must be rank-level |
| 14 | **Graph walk mode** — hop limit, cycle detection, `blockedBy` trace over reference→fact | Cypher paths exist; the fail-state semantics do not | M | Must reproduce precedence and determinism |
| 15 | **Hybrid RRF** — 3 legs, exact tie-break, leg-degrades-to-empty rules | Demonstrated but not a library API | S–M | Determinism requires explicit tie-breakers |
| 16 | **Multi-query / HyDE / compression / parent expand** — service-layer | Same as today (stand-ins) | S | Low |
| 17 | **Binary first pass (Hamming)** — not supported | Relate indexes float vectors only | M | Could stay absent (it degrades to full search today) |
| 18 | **Change cursor + commit token + `GET /changes`** — `:Commit` node with monotonic `seq`, written in each mutating transaction; retention/floor | No change feed | M | Must be in the same transaction or the token lies |
| 19 | **Wire layer** — keep Gnosis's envelope/routes/SSE/error map/auth as the front; translate `StoreError` ↔ relate errors | relate has its own error/GQL model | S | Translation table is the contract |
| 20 | **Durability contract** — either re-pin to relate's format (`durability` modes, refuse-not-migrate, diagnostics) or keep a shim | Different file formats | M | **Contract break** if re-pinned |
| 21 | **Index freshness / derived cache** — *deleted*: relate indexes are transactional; `U5-ADV-1`/U6/D-D1's M-matrix become moot | — | — | Deleting contract surface is itself a decision |
| 22 | **Conflict mapping** — relate write-write conflict ⇒ `ConflictError` 409; no retry | — | S | Low |
| 23 | **Test port** — rewrite ~40% of targets; keep the wire/integration ~60% | — | L | The parity oracle is also the work |
| 24 | **Fork hygiene** — NOTICE/attribution, upstream tracking, security patches, no PRs upstream | Their contribution policy | ongoing | Permanent 10–20% tax |

### 5.3 Fork patches vs adapter code

A useful distinction: **almost none of the list above requires modifying
relate**. Items 1–18 are a layer *on top of* Cypher. The only plausible fork
patches are:

- a **commit sequence** exposed on the session/transaction (or accept the
  `:Commit` node workaround);
- **binary vector fields / Hamming** (if that optimisation is required);
- **BM25 analyzer** hooks (if score/term parity matters — it should not);
- **change-feed subscription** (if `GET /changes` must be push-based rather than
  polled from the `:Commit` log).

If that list stays empty, the correct shape is a **dependency, not a fork**, and
the licence question is trivial.

---

## 6. Three routes to "rebased at parity"

| | **A. Fork + port** | **B. Adapter (relate as a library)** | **C. Component adoption (no fork)** |
| --- | --- | --- | --- |
| What changes | Vendor a relate fork as a workspace crate; port the 8.2k-line domain onto Cypher; keep the wire layer | Keep the Gnosis crate; add a `RelateStore: RagStore`; migrate method groups behind a feature flag | Keep everything; add `tantivy` (persistent BM25), `usearch`/`hnsw_rs` (ANN), a reranker (`ort`/`candle`), refresh the index on write |
| Effort to P1 | **16–24 pw** | **12–18 pw** | **6–10 pw** |
| Risk | High (semantics re-proven, permanent fork tax) | Medium (strangler, tests stay green) | Low (incremental, reversible) |
| Reversibility | Low | High | High |
| Buys | Cypher/GQL ecosystem, multi-language clients, mature storage, transactional indexes | Same engine benefits without the fork tax | Closes the scaling gap (BM25 scan, brute-force ANN, no reranker) |
| Keeps | Only the wire/contract | Wire + domain API + tests | Everything |
| Kills | The 8.2k-line domain as written; the D-D1 format contract | Nothing (old store remains the fallback) | Nothing |
| When to choose | Strategic requirement for Cypher/ecosystem and a mandate to stop owning storage | You want the engine benefits but must ship continuously | You want the missing capabilities with the least disruption |

**Recommendation.** Do **C** now (it is the 80/20 and it fixes the real defect
class: stale/frozen indexes and O(n) lexical scans). In parallel, timebox **B**
to the **read path only** — `bm25_search`, `vector_search`, `rag_query(hybrid)`
over relate — and measure (a) rank parity on the eval corpus, (b) latency at
10k/100k nodes, (c) how much domain logic migrates cleanly. Choose **A** only if
that spike proves the domain ports without semantic drift *and* the strategy
requires the ecosystem. The current engine's durable store, wire contract, auth,
and 1.1k-test suite are assets; a fork-and-port throws the last one away and has
to re-earn it.

---

## 7. If you do proceed with a rebase: sequence and gates

1. **Phase 0 — parity harness (1–2 pw).** Freeze P1 as a conformance suite:
   route table, error map, SSE frames, and the state/fail-state matrix. Run it
   against the current engine to record the baseline. This is the oracle; without
   it "parity" is an opinion.
2. **Phase 1 — read path (3–4 pw).** Domain schema; `get/list` reads; BM25 +
   vector + hybrid via relate indexes; eval-corpus rank parity (not score
   parity); paged reads.
3. **Phase 2 — write path (5–7 pw).** CRUD + state machine; reference states +
   publish gate; facts/citations; triples; communities; entity resolution;
   authorship. Each group lands behind a flag with its slice of the suite green.
4. **Phase 3 — operational (3–4 pw).** `:Commit` log + cursor + token + change
   feed; durability contract decision; auth; backup/restore; corruption paths.
5. **Phase 4 — cutover (2–3 pw).** Run both stores in shadow, diff every
   response; then retire the old implementation and archive the trackers.

**Gates that matter:** rank parity on the labeled eval corpus; every fail-state
reachable with the same precedence; cursor/token survive restart and trim;
`kill -9` during a commit burst leaves no torn state; 10k-document latency
budget; a wiki-isolation property test (no cross-wiki leak from any route).

---

## 8. Decision points for the owner

1. **What is the rebase *for*?** (a) Stop owning storage/index code; (b) gain
   Cypher/GQL and multi-language clients; (c) scale past in-memory brute force;
   (d) ecosystem/marketing. Only (a) and (b) justify a fork; (c) is cheaper
   without one.
2. **Is the wire contract frozen?** If the shell is live against the 22 routes,
   any re-pin of the durability format or error taxonomy is a breaking change;
   the adapter keeps it, the fork-port may not.
3. **Is "one writer, whole graph in memory" acceptable for the next 3 years?**
   relate and Gnosis share that ceiling. If the answer is no, the real candidate
   is LadybugDB (columnar, larger-than-memory), not relate — and the port cost
   rises because the domain layer must be expressed in C++-backed Cypher.
4. **Who owns the fork?** relate accepts no PRs; every upstream security fix is
   a manual rebase. Budget 10–20% ongoing.

---

## Appendix A — evidence

Commands run against the tree on 2026-12-07: `git log`, `wc -l src/**/*.rs`,
`grep` of `RagStore`/`route_bijection`/`server_status`, `docs/specs/gnosis.md`
§4.1–§4.6, `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`.
Candidate facts come from each engine's own docs: relatedb.ai
(`docs/index.md`, `limitations`, `vector-search`, `full-text-and-hybrid-search`),
the relate README, the LadybugDB README/blog, the CozoDB README, the HelixDB
README/review, and SurrealDB's licence page. Licences were read at source, not
from memory.

## Appendix B — the shortest possible parity checklist

- [ ] 22 routes respond with the same envelope, statuses, and SSE frames
- [ ] 22 error codes reachable with the same precedence
- [ ] Document lifecycle + optimistic concurrency
- [ ] Reference states + publish gate + propagation
- [ ] Facts/citations + grounding rejection
- [ ] Triples + direction/type filters
- [ ] Communities + staleness + re-derive + context
- [ ] Entity resolution + authorship
- [ ] flat / graph / vector / hybrid parity (rank-level)
- [ ] cursor + change feed + commit token across restart and trim
- [ ] durable modes, recovery-or-refuse, loopback + token
- [ ] eval corpus within agreed tolerances
- [ ] no cross-wiki leak on any route

---

## Addendum — Option A started (2026-12-07)

The owner chose **Option A** and authorized a branch spike. Branch:
`rebase/relate-option-a`.

Landed on the branch:

- `third_party/relate/` — vendored relate **v1.5.0** (commit `2e1b4ad`),
  Apache-2.0, with `FORK.md` (provenance, re-sync procedure, patch policy).
- `crates/gnosis-relate/` — a standalone spike package: domain schema +
  external ids, BM25, vector search, exact-RRF fusion, and the commit sequence.
  It is deliberately **not** a workspace member, so the main trio is unchanged.
- `docs/specs/relate-rebase-review.md` — the gate-1 record (validity ∥
  critique → architecture → change analysis, risks, parity gates, owner
  decisions).

Two findings from the spike change the plan:

1. **The commit sequence is free.** `QueryResult.bookmark` is `relate:<n>`, the
   store's monotonic commit sequence (ADR-0502 §7). The change cursor and the
   commit token can be built on it with no fork patch — add-on items 18/20 drop
   from **M** to **S**.
2. **A vendored workspace cannot be a path dependency of an outer workspace.**
   Its crates inherit `workspace.package.*` from its own root; Cargo resolves
   the outer workspace and fails (`error inheriting 'edition' …`). The fork
   should live in **its own repository** (pinned by git rev) or the vendored
   manifests must be normalised. This is recorded as gate-1 decision **D-1**.

### Addendum 2 — the performance probe reverses the lexical premise (2026-12-07)

Measured on the branch (`examples/bench.rs`, `examples/probe.rs`, release,
median of 50):

| operation | 2k nodes | 20k nodes | shape |
| --- | --- | --- | --- |
| relate FTS (`FULLTEXT … SEARCH`) | 13.5 ms | 160–176 ms | **linear** |
| Gnosis lexical (`bm25_search`) | 4.5 ms | 56 ms | linear |
| relate ANN (`VECTOR … SEARCH`) | 1.0 ms | 5.9 ms | **sublinear** |

relate v1.5.0 executes full-text search as a live BM25 **scan**
(`relate/relate-executor/src/exec/fulltext/mod.rs`; the plan is
`NodeByLabelScan … SEARCH, strategy: Walker`), so the lexical leg would be a
2–3× **regression**, not a win. The vector leg is the opposite and is the
rebase's real retrieval benefit.

Consequence: option A's benefit column is now *storage + transactions + Cypher +
ANN*, not "a real BM25 index". The lexical leg must be re-homed — keep Gnosis's
BM25, add `tantivy`, or patch the fork with a postings list — before phase 1.
Recorded as decision **D-6** in `docs/specs/relate-rebase-review.md` §10.

### Addendum 3 — D-6 resolved to (b): tantivy lexical sidecar (2026-12-07)

The owner chose option **(b)**. The spike now hosts the lexical leg in
`tantivy` beside relate; same corpus, same query, release, median of 50:

| operation | 2k nodes | 20k nodes |
| --- | --- | --- |
| **tantivy BM25 (D-6b)** | **13.4 µs** | **22.8 µs** |
| relate FTS (scan) | 22.9 ms | 174 ms |
| Gnosis lexical (scan) | 4.6 ms | 55.8 ms |
| relate ANN | 1.36 ms | 5.75 ms |
| hybrid (tantivy + ANN + RRF) | 0.94 ms | 4.94 ms |

The lexical question is closed — ~1,000–7,600× faster than relate's FTS and
~340–2,400× faster than Gnosis's scan, effectively flat in corpus size here. The
hybrid is now dominated by the ANN leg (~5 ms at 20k), which is the next
performance target. Design and the port's remaining obligations are in
`docs/specs/relate-rebase-review.md` §11.

### Addendum 4 — D-1 resolved to A1: the fork lives in its own repository (2026-12-07)

The owner took the recommendation. The vendored tree is removed from `HEAD`;
the spike consumes relate from the live fork
(`Auspicion-ai/relate`, pinned at the v1.5.0 base commit `2e1b4ad`; the fork's
`main` is ahead of the release and has no tags, so the base is pinned by SHA).
This also dissolves the
nested-workspace inheritance problem, because cargo clones the fork as its own
workspace.

Setup, patch policy, re-sync and the licence note:
`docs/specs/relate-fork-setup.md`. The branch's earlier vendor commit remains in
history only; squash before pushing if a lean branch is wanted.

### Addendum 5 — phase 1 started: the adapter slice (2026-12-07)

D-4 resolved to **adapter-first**. The branch now carries `RelateStore`
(`crates/gnosis-relate/src/store.rs`): wikis/documents/content nodes with the
landed `Document`/`Wiki`/`Summary` types, plus `bm25` (tantivy), `vector`
(relate ANN) and `hybrid` (exact RRF). Four parity tests compare it against the
landed store — fields/ids, lexical top-k, vector order, and the full hybrid
order — and all four pass, with the 9 spine tests.

Two findings that the port must not miss: Gnosis's `doc-N`/`wiki-N` share **one
store-wide counter** (per-kind counters diverge by one), and the landed hybrid
**degrades the vector leg to empty without a provider** (so a parity harness
must wire one). Gaps named for the next slice: edges/reference states, snippets,
`ConflictError` mapping.

### Addendum 6 — slice 2: edges, reference states, publish gate (2026-12-07)

Slice 2 added edges + the reference-state derivation + the publish gate + the
consistency report, and the parity set is now 7/7. Two design findings worth
carrying: edges must be stored as **nodes** (a Broken link's target does not
exist, so a relationship cannot represent it), and only reference kinds are
state-derived (structural DocHead/DocEnd edges stay `None`).

### Addendum 7 — slice 3: facts, citations, resolution (2026-12-07)

Facts/citations and `resolve_references` landed; parity is 10/10 (19/19 with the
spine). Three storage findings: relate rejects **nested list properties**
(citations are encoded as `"doc\u{1f}node"` strings), a committed fact is a
**live target even without a graph node** (the fact map must be consulted before
the graph in liveness/canonical derivation), and the fact location is
`(document_id, "fact-{key}")`, which update propagation must target.

### Addendum 8 — slice 4: communities and entity resolution (2026-12-07)

Communities and entity resolution landed; parity is 12/12 (21/21 with the spine).
The engine's actual semantics differ from its decision text in two ways worth
carrying: `declare_community` does **not** validate member existence, and
community staleness flips from the updated document's **new node set**, so a
removed member does not mark its community stale. Entity resolution is an
authoritative overwrite with path compression; the engine-chosen canonical
records `System/System` and retired canonicals lose their authorship entry.

### Addendum 9 — slice 5: propose and merge (2026-12-07)

`proposeCandidateFact` and `mergeFacts` landed; parity is 14/14 (23/23 with the
spine). Three semantics worth carrying: `mergeFacts` **does not delete** the
merged members (it enriches the canonical only), the presented `authorship`
never sets the merged record (max-authority member wins), and the candidate gate
mixes `Ok(accepted:false)` schema rejections with `Err` grounding/duplicate
failures.

### Addendum 10 — slice 6: triples and profile (2026-12-07)

Triples (`add`/`get`/`query`) and the profile summary landed; parity is 16/16
(25/25 with the spine). Two contract/implementation notes: `queryTriples` does
not validate `limit` although the contract says 1..=100, and the profile
summary's order is a HashMap's (parity is asserted on the set of parts).
`Triple.created_at` is a sidecar in the landed engine; the adapter keeps it on
the edge.

### Addendum 11 — slice 7: the query surface (2026-12-07)

`ragQuery` (flat/vector/hybrid), `ragStream`, the audit log and
`getEngineStatus` landed; parity is 18/18 (27/27 with the spine). Named gaps: the
adapter requires `wikiId`, graph mode is not ported, and the advanced options
(multiQuery, expand, compression, subTaskDag, binaryFirstPass) are accepted but
ignored — they must be implemented or explicitly refused before P1 sign-off.

### Addendum 12 — slice 8: CRUD wire routes (2026-12-07)

The 11 CRUD routes now run over the adapter using the **landed codecs**, and a
full lifecycle decodes identically to the landed store; parity is 19/19 (28/28
with the spine). Gaps: no `commitToken` (the adapter lacks a store-head surface),
the wire update passes no embeddings, and the rag/override/paged/changes/
maintenance/SSE routes are not yet routed.

### Addendum 13 — slice 9: query/status/override routes (2026-12-07)

`ragQuery`, SSE, the status report, maintenance and the four override routes now
run over the adapter; parity is 20/20 (29/29 with the spine). `ragQuery` accepts
an absent `wikiId` again (closing the slice-7 gap, and required by the no-wiki SSE
surface). Gaps: placeholder override `commitToken`, paged reads + `/changes` not
routed, no embeddings on the wire update, graph mode unported.

### Addendum 14 — phase-1 close-out (2026-12-07)

The adapter now runs the whole RagStore surface plus 15/22 wire routes, with 29
green tests against the landed engine. D-2 (durability) and D-3 (index freshness)
are written up as **recommendations for owner sign-off**: re-pin durability to
relate's WAL/format and use the write's `relate:<n>` bookmark as the commit token;
delete the derived-cache M-1…M-6 contract because relate's indexes are
transactional. The named gaps before P1 sign-off are tabulated in
`docs/specs/relate-rebase-review.md` §13.

### Addendum 15 — D-2 / D-3 accepted; commit token landed (2026-12-07)

The owner accepted both contract calls: durability is re-pinned to relate's
WAL/format, and the derived-cache M-1…M-6 contract is retired. The branch now
surfaces the real `relate:<n>` write bookmark as the wire `commitToken` (CRUD and
override responses), and a fenced handle reports `durability: "disabled"`. The
main engine keeps its current durable store until cutover; the port's design is
the decided one.

### Addendum 16 — slice 10: paged reads and changes (2026-12-07)

Paged wiki node/edge reads and `GET /changes` landed; parity is 21/21 (30/30 with
the spine). The paged read uses the landed resume-token shape
`"<watermark>:<page>"`, so a stale snapshot restarts at page 1. Named gaps: the
feed is a one-shot frame set (not a live subscription), the change row is a second
commit after the mutation (crash window), the retention-floor refusal is not
surfaced, and events omit the id sets.

### Addendum 17 — slice 11: write-path embeddings and status honesty (2026-12-07)

The wire `updateDocument` now embeds node text through the request provider before
the graph transaction, so wire-written documents enter the ANN leg; and
`getEngineStatus` applies the landed honesty rule (no provider ⇒ UNAVAILABLE,
`vector`/`embedding` false; provider ⇒ READY, both true). Gaps 3 and 6 from the
close-out table are closed; 31 tests green.

### Addendum 18 — slice 12: graph mode (2026-12-07)

Graph mode and the hybrid graph leg landed; the suite then held 19 parity tests
plus the 9 spine tests and 1 wire test. The walk, the trace steps, citations and the empty-result `blockedBy`
all match the landed engine. Named gaps: graph-root filters ignored, and the
reference-root snippet differs cosmetically. Gap 4 from the close-out table is
closed.

### Addendum 19 — slice 13: snippets, compression, expand, multiQuery (2026-12-07)

Snippets, `compression: filter` and `expand: parent` landed and match the landed
engine; `multiQuery` is explicitly refused rather than silently ignored, and
`subTaskDag` stays validated-only. The suite held 20 parity tests plus the 9
spine tests and 2 wire targets at that point. The
only retrieval-option gap left is multiQuery (refused, documented).

### Addendum 20 — slice 14: retention refusal and the feed boundary (2026-12-07)

The paged-read and change-feed routes now run the landed `classify_cursor`
against a (currently 0) retention floor and render 400 `resync_required` below
it. The live tail stays transport-side by design: the store exposes
`change_cursor`/`changes_since`, and the transport owns the polling loop. Parity
is **32 tests in total** (20 parity + 9 spine + 3 wire targets; the running
per-addendum counts above are indicative, and this line is the authoritative
count). Phase 4 (the landed-suite port) is the remaining work.

### Addendum 21 — phase-4 pilot: the landed store target runs on the adapter (2026-12-07)

`tests/store_integration.rs` was ported by import swap over a `PortStore` facade:
**48/48 pass**, and the oracle found seven real adapter bugs (missing wiki/title
validation, unknown-wiki error mapping, invalid-graph acceptance, silent delete of
a missing id), all fixed. The two multi-thread concurrency tests await a `Sync`
adapter (`RefCell`/`Cell` → mutex/atomics). The branch now runs **80 tests** in
total.

### Addendum 22 — phase-4 unit 2: facts target, Sync adapter (2026-12-07)

The adapter is now Send+Sync (Mutex + atomics), so the store target's two
concurrency tests run: 50/50. The facts target is ported: 36/36, and it found
three more bugs — concurrent fact uniqueness (unique uid constraint + Conflict
mapping), the delete gate ignoring fact citations, and a non-30-char timestamp
format. The branch runs **118 tests** in total.

### Addendum 23 — phase-4 unit 3: consistency + agent memory (2026-12-07)

The consistency target (22/22) and agent-memory target (6/6) now run on the
adapter. Five more real bugs surfaced and were fixed: target-archive propagation,
the community-staleness publish gate, a missing transactional re-sync, the
report's unknown-wiki error, and conflict retries under the fact/publish/re-sync
stress. The branch runs **146 tests** in total; graph/rag/retrieval targets remain.

### Addendum 24 — phase-4 unit 4: the graph target (2026-12-07)

The graph target (66/66) now runs on the adapter; the branch holds **212 tests**.
Four more bugs surfaced and were fixed: accessor error classes (unknown document
vs invalid node), `query_triples` limit validation, `:Known` markers so a removed
node yields empty triples, and state-annotation reconciliation for a concurrent
`set_reference_state` + `update_document`. Five landed targets are ported; the
rag/retrieval targets (which seed the landed's in-memory index) remain.

### Addendum 25 — phase-4 unit 5: the RAG-query target (2026-12-07)

`tests/rag_query_integration.rs` runs on the adapter: 33 passed / 0 failed / 3
ignored (multiQuery ×2 — explicitly refused — and the slow 40×48 determinism
fixture). Two more real bugs were fixed: hybrid must degrade the vector leg when
no provider is wired (it returned `EmbeddingUnavailable`), and the lexical leg
must index document titles/tags (a doc is retrievable by its title). The branch
holds **245 passing tests** across six ported landed targets.

### Addendum 26 — phase-4 unit 6: the retrieval-stack target (2026-12-07)

The retrieval-stack target runs on the adapter: 17 passed / 0 failed / 2 ignored
(binary default-pool — no binary field on relate's ANN; multiQuery — refused).
The oracle corrected two details: compression's `hits/tokens >= 0.25` threshold
and the binary sign rule (`> 0.0`). Seven landed targets are now ported; the
branch holds 262 passing tests (5 documented ignores).

### Addendum 27 — phase-4 unit 7: the live transport host (2026-12-08)

A thin axum host over the wire dispatcher is live: CRUD returns the landed
envelope with a real commit token, status is honest without a provider, and the
SSE route serves `text/event-stream`. Boundaries: loopback, no transport auth
yet, no provider, one-shot SSE frame sets. The branch holds 262 tests across
seven ported landed targets.

### Addendum 28 — phase-4 unit 8: transport auth (2026-12-08)

The host reuses the landed AUTH seam (generate → validate → wrap → hand-over →
bind). Live: status is exempt (200), every other route is 401 without the boot
token and 200 with it, and the 401 body is the pinned `unauthenticated` literal.
Policy authorization remains shell-side.

### Addendum 29 — phase-4 unit 9: the optional provider (2026-12-08)

The host reads the Ollama env, probes `/api/tags`, and wires the provider only
when reachable. The unreachable path was verified live: one boot warning and an
honest `Unavailable`/`embedding:false` status. A reachable provider makes the
wire write path embed and the status read `Ready`.

### Addendum 30 — phase-4 unit 10: durability + a real change window (2026-12-08)

`GNOSIS_RELATE_STORE_PATH` selects relate's durable format and the status reads
`durability:"durable"`; a restart against the same path serves the stored wiki
(and rebuilds the lexical sidecar from the graph). `set_change_retention(n)`
trims `:Change` rows, advances a persisted floor, and `GET /changes?since=<floor`
answers the landed `400 resync_required`. Live: four mutations with a two-row
window → `since=0` refused. The SSE routes remain retained-window (the live tail
is transport-side).

### Addendum 31 — build once, capped fan-out (2026-12-08)

The session restarts during long runs tracked the compiler fan-out, not test
parallelism: the box has 7 GiB RAM and a single rustc peak near 2.7 GiB, while
cargo scheduled several jobs. `.cargo/config.toml` now pins `[build] jobs = 2`
(env-overridable), and `scripts/test-relate.sh` builds once (`--no-run
--locked`) before the serial (`--test-threads=1`) run. Measured: max 2 concurrent
rustc, one compile phase (1m11s), then 263 passed / 0 failed / 5 ignored, no
leftover processes or stores.

### Addendum 32 — phase-4 unit 11: the live feed and the landed frame (2026-12-08)

Change rows now carry the landed metadata and render the exact 7-key frame in
order (`type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp`) with the
journal's snake_case op tokens; `edgeIds` is the six-term `EdgeIdRef` identity.
The host turns `GET /changes` into a subscription: cursor + retained window,
then a 100 ms poll of the tail (atomic epoch gate), no keep-alive and no done.
Absent `since` resumes at the floor; an explicit below-floor `since` is the 400
`resync_required`. A pre-existing routing defect (literal `:id` placeholders on
the POST document actions) was found and fixed. Live: a change committed after
connect was framed without reconnecting. Suite 265 / 0 / 5.

### Addendum 33 — phase-4 unit 12: the Degraded-wired provider (2026-12-08)

A configured-but-unreachable provider is now kept wired and reported as the
landed `Degraded` (embedding:true, vector:false, the pinned lastError); nothing
configured is `Unavailable`; reachable is `Ready`. The flag is an adapter
`set_status_degraded` read by `get_engine_status_with`, so the wire status
handler is unchanged. Verified live against an unreachable URL.

### Addendum 34 — the change floor across a durable reopen (2026-12-08)

The cutover spec's condition 2 found that unit 10's documented floor restore was
not implemented: `open_path` reset the floor to 0. The adapter now reads the
persisted `Meta change_floor` (and the change head) at open, so a reopened
durable store refuses a pre-floor cursor and resumes the retained window; pinned
by `wire_paged::change_floor_and_head_survive_reopen`.
