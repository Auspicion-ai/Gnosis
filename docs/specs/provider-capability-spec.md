# Provider capability — the usable-embedding contract (gate-1 decision record)

- **Unit:** `U13a` (contract) → `U13b` (code) for `docs/defects.md` **`U5-ADV-6`**, the
  WIRED-BUT-UNUSABLE PROVIDER class (`docs/defects.md:109`).
- **Date:** 2026-12-09. **Role:** SpecWriter. **Branch:** `rebase/relate-option-a`.
- **User decision in force:** **option B — author the provider-capability contract**
  (do not merely record the defect). This artifact is that contract; it is a
  **gate-1 decision record**, not a landing.
- **Status:** `APPROVE-WITH-CONDITIONS` (see §8). **No unit's code is authorized**
  by this pass; `U13b`'s code is owed the user's go-ahead after the reviewer loop
  returns `EMPTY`.
- **Non-goals:** no code, no tests, no `cargo`, no tracker edit, no push. Every
  behaviour claim below cites `file:line`; anything I did not measure is marked
  **UNVERIFIED**.

---

## 1. Scope and invariants

### 1.1 What "usable" means

A wired embedding provider is **usable** for this engine iff, for the store's
configured width `W`, it produces vectors that the vector leg can **discriminate**
with:

1. **width-correct** — `len(embed(t)) == W` for every `t`;
2. **finite and non-zero** — every coordinate finite, and `‖embed(t)‖ > 0`;
3. **discriminating** — distinct texts do not collapse to the same direction
   (equivalently: the provider's output is a function of the text, not a
   constant).

"Wired" is the provider probe's fact — `GET /api/tags` succeeding
(`src/bin/gnosis_server.rs:1057-1068`). "Usable" is a **different** fact, and today
**no contract and no code pins it**: `set_node_embedding` stores the provider's
vector verbatim (`src/relate/store.rs:2160-2200`, the `vector($vec, dim, FLOAT32)`
at `:2194`), and the served CRUD write embeds each node text and stores the result
verbatim (`src/relate/wire.rs:317-348`, the `p.embed(text)` at `:335`). Nothing
compares a returned vector to a width, a norm, or another vector.

### 1.2 The four failure modes, and where each stands today

`W` = the store's configured width (`RelateEngine::dim`, `src/relate/mod.rs:733-735`).

| # | Failure mode | What happens today (measured by reading the bytes) |
| --- | --- | --- |
| F1 | **Dimension mismatch** — `len ≠ W` | **Write:** relate's `vector()` rejects a coordinate count that disagrees with the declared dimension (`relate/relate/relate-executor/src/eval/vector.rs:129-131`); the error surfaces as `StoreError::EngineError` (502) through `store_error`'s catch-all (`src/relate/port.rs:1099-1108`) and `spike_store_error`'s (`src/relate/wire.rs:155-166`). **Query:** the ANN resolves the index and rejects a width mismatch (`relate/relate/relate-executor/src/exec/vector.rs:100-106`, `VectorIndexDimensionalityMismatch`) ⇒ again `EngineError`/502. **Exception:** the binary first pass returns **`Ok(Vec::new())`** on a mismatch (`src/relate/mod.rs:559-561`) — the same fault is a silent empty `200` on that path. |
| F2 | **Zero-length** — `len == 0` | The boot's width probe maps an empty embed to `None` and falls back to `BOOT_FALLBACK_DIM = 4` (`src/bin/gnosis_server.rs:1080-1088`), so a zero-length provider is **still reported wired** and the store is opened at 4. At use, F1's mismatch fires (empty ≠ 4), so: `EngineError`/502, never an embedding outcome. |
| F3 | **Non-finite** — `NaN` / `±inf` | Rejected by relate's FLOAT32 coercion on the typed write (`tests/u10_finite_scores.rs:141-155` pins it) and by `RelateStore::ensure_finite_scores` on every score emission (`src/relate/store.rs:4351-4356`, called at `:4450` and `:4813`) ⇒ `EngineError`/502. **Already handled** (U10 / `P-9`), and this contract does not move it. |
| F4 | **Corpus-degenerate** — constant / identical across nodes, non-zero | **Fully silent, and the defect's core.** A constant provider yields, on the relate ANN, **every candidate scoring `1.0`**: relate's cosine skips only the *all-zero* candidate (`relate/relate/relate-executor/src/vector_similarity.rs:153-155`) and a zero query (`:103`), so constant non-zero vectors all tie at the top. The leg returns **non-empty hits in `(documentId, nodeId)` order**, insensitive to the query text, while `state:"Ready"`, `vector:true`, `embedding:true` (`src/relate/port.rs:617-649`). Note the **all-zero corpus** variant is *not* a tie on relate — relate skips the candidate (`:153-155`) ⇒ **`200` with zero hits** over a green status. The legacy `200`-with-tied-hits mechanism the defect row describes survives only as the constant case. **Nothing rejects, flags or logs either variant.** |

**The finite guard does not cover F4.** The comment at `src/relate/store.rs:4347-4348`
calls a zero-norm cosine non-finite; the local kernel in fact returns `0.0`
(`src/relate/mod.rs:933-948`) and relate's ANN skips the candidate. Either way the
score is finite, so `ensure_finite_scores` passes. Do not read `P-9` as covering
this class.

### 1.3 Single source of truth (unchanged)

Vectors live in the graph as `n.embedding`, with the derived sign code in
`n.binary_sig` (`src/relate/store.rs:2183-2198`; `docs/specs/relate-cutover-spec.md`
§24.1). This contract adds **no** vector store, **no** retained probe vector and
**no** persisted capability artifact:

- the probe's two vectors are **transient** — computed, compared, dropped;
- the capability latch is a **derived flag** (a cause-bearing `AtomicBool`-class
  status term), exactly the `durability`/`status_degraded` shape
  (`src/relate/store.rs:4909-4914`), never data;
- the width is read from relate's schema (`engine.dim()`), never cached in a second
  place.

---

## 2. The contract

Three rules. Each names its **boundary** (the one function where the rule is
enforced) and its **outcome** (the one fail-state that carries it).

### R-1 — Dimension law

> **Every provider-produced vector that enters the store or the query planner has
> `len == W`. A violation is `StoreError::EmbeddingDimensionMismatch { stored, provider }`
> (503 `embedding_dimension_mismatch`, both widths named) and no vector is
> written and no ANN scan runs.** ***(D-41 AMENDMENT, 2026-12-14: this rule
> originally mapped the width violation onto `EmbeddingUnavailable` (FS-13, 503).
> The consumer's D-41 report showed that mapping makes a persisted-width mismatch
> read as *"the provider is unreachable"*; the outcome is now the distinct
> variant above and `EmbeddingUnavailable` is kept strictly for a genuinely
> unreachable/refusing provider (and for R-2's unusable class). The rule's
> boundary list and "no write, no scan" clause are unchanged; §3's option-A
> table and §5's `r1_*` witness names are the dated record of the earlier
> mapping.)***

- **Boundaries:** `RelateStore::set_node_embedding` (`src/relate/store.rs:2160-2200`);
  the served CRUD write's embed loop (`src/relate/wire.rs:331-340`); `embed_query`
  (`src/relate/store.rs:5395-5406`), which is the single vector-mode/dense-leg
  ingest (`:4509` for `mode=vector`, `:4559` for the hybrid leg). Checking inside
  `embed_query` and the two write boundaries is sufficient: those are the only
  places a provider vector crosses into the graph or the ANN. The adapter's
  `PortStore::vector_search` (`src/relate/port.rs:541-569`) embeds at `:554` and
  then delegates — it needs the check only if it keeps its own ingest; the
  contract permits it to delegate to `embed_query`'s guard instead (**either site,
  exactly one**).
- **Boundary detail that must move:** the binary first pass's silent
  `Ok(Vec::new())` (`src/relate/mod.rs:559-561`) becomes unreachable for a
  *provider* mismatch (R-1 fires first). It stays in force for a **corrupt stored
  signature**, which is §4.5.3a.4's skip discipline, not this rule.
- **Zero-length** is R-1 with `len == 0`; no separate clause.

### R-2 — Usability law (finite + non-zero)

> **Every accepted provider vector is finite and has a non-zero norm.
> `NaN`/`±inf`/all-zero is `EmbeddingUnavailable` at the same boundary.**

- **Boundaries:** the same three as R-1.
- **Why all-zero must be rejected and not merely skipped:** relate skips an
  all-zero candidate (`vector_similarity.rs:153-155`), so an all-zero corpus or an
  all-zero query is a **silent empty result** over a green status. Rejecting at the
  boundary names the cause instead of degrading to nothing.
- **Non-finite** keeps its current *behaviour* (rejected) and gains the *named*
  outcome here; `ensure_finite_scores` (`src/relate/store.rs:4351-4356`) stays as
  the last line for the raw-seed paths that bypass the typed boundary
  (`tests/u10_finite_scores.rs:104-114`). U10's `EngineError` contract is
  **untouched**: a non-finite *score* is still FS-9.
- **`f32` note:** `set_node_embedding` takes `&[f32]`, so a coordinate that
  underflows to `0.0` in `f32` (e.g. `1e-320`) is **all-zero** by the time the
  guard sees it — R-2 catches it on the typed path.

### R-3 — Capability (discrimination) law

> **A boot may not claim a usable vector leg until the wired provider has
> demonstrated that it discriminates. The demonstration is one predicate over one
> pair of fixed texts.**

**The rule (one predicate, one pair, two embeds).** With `W = engine.dim()` and the
fixed pair

```
PROBE_A = "a cat sat on a warm windowsill"
PROBE_B = "quantum chromodynamics lattice gauge theory"
```

call `ProviderCapability` = `discriminates(provider, W)`:

```
va = provider.embed(PROBE_A);  vb = provider.embed(PROBE_B)
Usable  iff  len(va) == W ∧ len(vb) == W
          ∧ both are finite with non-zero norm
          ∧ cos(va, vb) < 1 − ε        (ε = 1e-6)
```

Any other outcome is a capability failure. **`cos = 1` is exact** for identical
vectors, so a constant provider is rejected by a wide margin; the two probe texts
are semantically maximally distant so a real model's margin is large.

- **Boundary:** the **durable** boot of the production bin, immediately after the
  width is provider-measured (`src/bin/gnosis_server.rs:1134-1138`) and before the
  status is applied (`:1184-1196`). The check is expressed as one lib-visible seam
  beside `boot_wiring` (`src/lib.rs:69-110`) so the register's rows are lib-witnessed:

  ```rust
  pub enum ProviderCapability { Usable, WrongWidth { expected: usize, got: usize },
                                Empty, ZeroNorm, NonDiscriminating }
  pub async fn provider_capability(provider: &dyn EmbeddingProvider, width: usize)
      -> ProviderCapability
  ```

  It is a **pure function of two provider calls** — no store, no state, no I/O
  beyond the provider. Cost: **exactly 2 embeds**, so a durable boot's pre-bind
  provider-call budget goes from 1 (`provider_dimension`) to **3**, each bounded by
  the existing `provider_client` timeout (`src/provider.rs:18`, `:58`). This is the
  explicit bound against `U5-ADV-2`'s cost class.

- **Scope (stated, not silent):** the probe runs **only where `W` was measured from
  the provider** — i.e. the durable boot, the same condition the width probe already
  uses (`src/bin/gnosis_server.rs:1134`). The in-memory boot keeps its pinned
  zero-embed budget (`:1115-1118`; the SSE battery reads the stub's **absolute**
  embed counter and fails on any boot-time embed,
  `tests/blind_sse_response_surface_greens.rs:1234-1247`), so it does **not** run the
  probe. Consequence, recorded rather than hidden: an in-memory boot with a wired,
  degenerate provider can still read green — an in-memory boot also cannot serve a
  usable vector leg for any provider whose width ≠ `BOOT_FALLBACK_DIM` (4), so the
  status was already an over-claim there. **The write/use guards R-1/R-2 still apply
  on that boot**, so its writes still refuse loudly.

- **Corpus degeneracy is reduced to provider degeneracy, deliberately.** If the
  provider maps two distinct texts to one direction, *every* multi-node corpus of
  distinct texts is degenerate by construction; conversely a provider that
  discriminates on two fixed, distant probes is not corpus-degenerate on the texts
  it discriminates. **Rejected alternative:** a per-query "every candidate score is
  equal within epsilon ⇒ fail" guard. It cannot tell a degenerate provider from a
  **legitimately tied** result set (duplicate or equally relevant documents), so its
  false-positive risk is a user-visible regression: real queries would start
  failing. This contract never inspects query-time ties (see `P-TP-14`, §4).

- **Stated false negatives (the price of tractability):**
  1. a provider that discriminates on the two short probes but collapses *document*
     texts (e.g. a model that truncates long inputs) passes;
  2. a near-collapse with `cos(va, vb)` just under `1 − ε` passes;
  3. the in-memory boot is out of scope (§ above).
  All three are **named residuals**, not silent gaps, and each leaves the index
  *partially* discriminable rather than uniformly non-discriminating.

### R-3 outcome — where it surfaces

> **A capability failure makes the boot `Degraded`, and the status never reads
> green.**

| field | value |
| --- | --- |
| `state` | `Degraded` |
| `subsystems.store` / `graph` / `lexical` | `true` |
| `subsystems.vector` | **`false`** |
| `subsystems.embedding` | **`true`** (the provider *is* wired and answering — the U11 capability reading, unchanged) |
| `subsystems.reranker` | `false` |
| `lastError` | **`"the configured embedding provider cannot produce usable embeddings"`** (new, fixed literal) |
| `durability` | derived as today (durable boot ⇒ `"durable"`) |

**Two code consequences, both small and both required:**

1. The `status_degraded` latch must carry a **cause** so the two `Degraded` causes
   are distinguishable: `Unreachable` ⇒ today's literal (byte-identical),
   `Unusable` ⇒ the new literal. The latch is a bool today
   (`src/relate/store.rs:4909-4914`) and an `EngineState` in the façade
   (`src/relate/port.rs:486-491`). **Additive shape:** keep
   `set_status_degraded(bool)` (it stays the `Unreachable` cause) and add
   `set_status_unusable(bool)`; the read picks the literal by cause precedence.
   No existing call site or test moves.
2. **The façade must subtract the latch from `vector`.** `PortStore::get_engine_status`
   computes `vector: embedding` (`src/relate/port.rs:631`), while the adapter's read
   already computes `vector: embedding && !degraded` (`src/relate/store.rs:4935`).
   On today's paths the divergence is latent (the `Degraded` boot has no provider, so
   `embedding` is false and both read `vector:false`). The capability failure is
   exactly the `Degraded` + `embedding:true` instance, so without this fix the
   production surface would report **`Degraded` with `vector:true`** — the
   `U5-ADV-3` contradiction class with the flags swapped. The two emitters must agree
   with `src/relate/store.rs:4935`.

**The served query consequence, stated exactly.** On `PortStore`, every mode except
`Graph` refuses when the state is not `Ready` (`src/relate/port.rs:580-585`,
`:604-609`) ⇒ a capability-degraded boot answers `EngineUnavailable` (FS-8, 503) for
`flat`/`vector`/`hybrid`, and `graph` stays available. That is the **existing**
`Degraded` behaviour for an unreachable provider, adopted unchanged — a bad
embedding provider must not silently serve meaningless ranking, and the repo's
already-pinned stance is that a broken configured provider degrades the query
surface. The **`EmbeddingUnavailable`** arm is the *mid-session* case: a provider
that degrades **after** a `Ready` boot, where R-1/R-2 fire at `embed_query` and the
vector/hybrid leg refuses with FS-13. That split is the honest one and it is what
makes the outcome choice in §3 about FS-13 rather than about a new state.

---

## 3. Outcome choice — extend `EmbeddingUnavailable`, or grow the taxonomy?

| option | cost | verdict |
| --- | --- | --- |
| **A. Extend FS-13 `EmbeddingUnavailable`** (no new §11 row) | one canonical-contract wording change (`docs/specs/gnosis.md` §4.6.1's `ragQuery` throw column at `:872` and §6 FS-13 at `:1037`), one dated sub-ruling in `docs/specs/engine-wire-contract.md` §16 (the which-variant-fires authority, `:2241`), and an upstream ask in `docs/HANDOFF.md` (the canonical file is copied from the architecture repo). §11's map stays **22** rows (`docs/specs/engine-wire-contract.md:1490-1521`), `code_table()` stays 22 (`src/wire/error.rs:94`). | **RECOMMENDED** |
| B. Reuse FS-9 `EngineError` (502) for the guard | no canonical change, no golden move | **REFUSED.** The provider returned a *well-formed* body; calling it "the engine returns a malformed result" is a false cause — the exact untruth class U11 closed for the `Degraded` sentence. It also tells the consumer "upstream bug/retry later", not "the vector leg is unavailable". |
| C. New variant + §11 row (`ProviderIncapable` / `EmbeddingDegenerate`) | §11 22 → **23**, `code_table()` 23, `server_status` (`src/server.rs:19-33`), the whole-enum PBT corpus (the `22`-variant totality in `docs/specs/7-2-wire-property-register.md`'s `P-IM-1`/`P-IM-3`, re-derived to 22 by the D-D1 fold and since closed), the shell's error handling, and an FS-27 upstream addition | **NOT RECOMMENDED.** The blast radius is a cross-unit contract move for a distinction the consumer cannot act on differently: both outcomes are 503 "vector retrieval unavailable". |

**Exact FS-13 wording change (option A, the recommendation).**

- `docs/specs/gnosis.md` §6, FS-13's observable cell (`:1037`), from
  *"`ragQuery`/`ragStream` in `mode: 'vector'`/`'hybrid'` (or with `hyde: true`) when
  the embedding provider is unreachable"* to
  *"… when the embedding provider is **unreachable or cannot produce a usable
  embedding** (a vector whose length differs from the index width, a non-finite or
  zero-norm vector, or a provider whose distinct inputs collapse to one direction)"*.
- The same file's `ragQuery`/`ragStream` throw columns (`:872`/`:873`), the
  `EmbeddingUnavailable` clause, from *"if the embedding provider is unreachable"* to
  *"if the embedding provider is unreachable or returns an unusable embedding (see
  FS-13)"*.
- `docs/specs/engine-wire-contract.md` §16 gains one dated sub-ruling: **the variant
  that fires on a provider-produced vector that fails the width/norm/discrimination
  test is `EmbeddingUnavailable` (FS-13, 503), never `EngineError`** — and §11's row
  is unmoved in count and in code.
- No rename, no remap: `"embedding_unavailable"`/503 stays
  (`engine-wire-contract.md:938`, `:1515`).

---

## 4. Register rows

New register, four rows, ids continuing the tree's global sequence (highest in force:
`P-IM-52`/`P-SM-15`/`P-TP-13`, `docs/specs/u5-index-availability.md`). Authoring rule
as `docs/specs/4-5-retrieval-property-register.md:21-26`: ids `P-<CLASS>-<N>`,
`CLASS ∈ {IM, SM, TP}`, **≤ 8 rows**, invariants crisp and black-box observable
through the public surface, **TRUE of the green implementation** — hence R-1/R-2/R-3
must land in `U13b` **before** the rows can be HELD (the TestWriter reports the reds
first, per TDD).

| Property-id | Class | Invariant | Strat |
| --- | --- | --- | --- |
| `P-IM-53` | IM | **Width law.** For any seeded store of width `W` and any provider whose `embed` returns a vector of length `≠ W`, every entry point — `set_node_embedding`, the served CRUD update's embed loop, a `mode=vector` query, a `mode=hybrid` query, and the same queries with `binaryFirstPass` — returns `EmbeddingUnavailable`; no node's `embedding` property changes on the write arms; no ANN scan is issued on the query arms; and no arm returns an empty `Ok` for the mismatch. | `strat:width-law` |
| `P-IM-54` | IM | **Usability law.** For any provider returning a zero-length, all-zero, `NaN` or `±inf` vector, every entry point of `P-IM-53` returns `EmbeddingUnavailable`, and no such vector is stored; a finite, non-zero, width-correct vector is accepted unchanged (verbatim — the stored coordinates equal the provider's). | `strat:usability-law` |
| `P-SM-16` | SM | **No green over an unusable provider.** With a wired provider whose two fixed probes are identical, a booted durable store's status is `state:"Degraded"`, `vector:false`, `embedding:true`, `lastError` equal to the fixed unusable sentence — never `Ready`, never `vector:true`; and a `mode=vector`/`mode=hybrid` query on that boot is refused (FS-8 on the served façade), never a `200` with hits. The `Unreachable` cause still reads its own (unchanged) sentence. | `strat:capability-status` |
| `P-TP-14` | TP | **Positive control / no false rejection.** A width-correct, non-zero, discriminating provider boots `Ready` + `vector:true`; a vector query over a seeded corpus returns `200` with non-empty hits whose membership changes when the query text changes (two queries, two different embeddings, different hit sets); and a corpus of **two identically-valued nodes** still returns its rows (legitimate ties are never rejected). | `strat:capability-positive` |

**Caps arithmetic.** `P-IM-53` 40 + `P-IM-54` 40 + `P-SM-16` 36 + `P-TP-14` 30 =
**Σ 146 ≤ 400** (per-row ≤ 100, ≤ 8 rows, no class over its bound: IM ×2, SM ×1,
TP ×1 = 4 rows). The **executed** Σ is the TestWriter's red-run literal, pinned then
and unmoved at green (the repo's standing discipline); it is not guessed here. The
**fourth budget witness** (a test asserting the cap/executed arithmetic) is owed with
the layer.

---

## 5. Tests — named witnesses

**Unit / lib (`tests/provider_capability.rs`, new):**

| witness | rule |
| --- | --- |
| `r1_write_with_wrong_width_is_embedding_unavailable` (widths `W−1`, `W+1`, `0`; asserts the stored `n.embedding` is unchanged) | R-1 |
| `r1_query_with_wrong_width_is_embedding_unavailable` (both the full ANN path and `binaryFirstPass`; the second asserts **not** an empty `Ok`) | R-1 |
| `r2_all_zero_vector_is_embedding_unavailable` | R-2 |
| `r2_non_finite_vector_is_embedding_unavailable` (extends `tests/u10_finite_scores.rs:141-155` from `.is_err()` to the **named** variant) | R-2 |
| `capability_probe_accepts_a_discriminating_provider` | R-3 (positive) |
| `capability_probe_rejects_a_constant_provider` | R-3 (the defect instance) |
| `capability_probe_rejects_a_zero_norm_provider` | R-3 |
| `capability_probe_rejects_a_truncated_provider` (returns `W−1` coordinates) | R-3 |
| `p_tp14_legitimate_ties_still_return_results` (**false-positive control**: two identically-valued nodes, both returned, no error) | P-TP-14 |
| `p_tp14_query_text_changes_the_hit_set` (text-derived stub; two query texts ⇒ different hit membership) | P-TP-14 |

**Wire (`tests/relate_wire.rs`, additions; `tests/relate_port_rag_query_integration.rs`,
additions):**

- `degenerate_boot_status_is_degraded_with_the_unusable_sentence` — the eight-field
  status shape of §2's table, on the `PortStore` façade (catches the
  `vector: embedding` divergence, §2 item 2).
- `vector_and_hybrid_are_refused_on_a_capability_degraded_boot` — `EngineUnavailable`
  on both; `graph` still `200`.
- The façade status test's `Degraded` case gains the `Unusable` cause beside the
  existing `Unreachable` one; **`tests/relate_wire.rs:331-343` must keep passing
  byte-identically** for the `Unreachable` sentence.

**Live (new target `tests/blind_provider_capability_greens.rs`, spawned
`gnosis-server`):**

- `l_cap01_degenerate_provider_boot_is_degraded_not_ready` — stub HTTP provider
  (`/api/tags` 200, `/api/embed` **constant**), `GNOSIS_SERVER_STORE_PATH` at a temp
  durable store ⇒ `GET /engine/status` reads `Degraded` + `vector:false` +
  `embedding:true` + the unusable sentence. **The negative control.**
- `l_cap02_the_degenerate_boot_refuses_the_vector_leg` — `POST /rag/query
  mode=vector` ⇒ 503 (never a `200` with hits).
- `l_cap03_discriminating_provider_boot_is_ready_and_hits_follow_the_query` — a
  text-derived stub, a durable store seeded in-process before the spawn (the
  battery's standing shape) ⇒ `Ready` + `vector:true`, and two different query texts
  return different hit sets. **The false-positive control, live.**

**The one landed premise this contract invalidates, named now.** The SSE battery's
three stub providers return a **constant** `[1.0,0.0,0.0]` for every embed
(`tests/blind_sse_response_surface_greens.rs:585`,
`tests/blind_sse_response_surface_doc_greens.rs:559`,
`tests/props_sse_response_surface.rs:1164`) and their spawns assert `Ready`
(`tests/blind_sse_response_surface_greens.rs:1229`, `:1302`). Those stubs are
**exactly the wired-but-unusable provider** this contract refuses, so `U13b` must
make them **discriminating** (a text-derived 4-coordinate vector) — a stub change,
not a contract change — or move their `Ready` premise. The SSE cells' own assertions
(media type, frames, the **absolute** zero-embed counter at `:1234-1247`) are
unaffected because the probe runs only on the durable boot. **Derived by reading,
not executed** — flagged so the implementation unit measures it first.

---

## 6. Impact

**Moves (with the unit):**

1. **Status projection** — the cause-bearing latch and its two literals
   (`src/relate/store.rs:4909-4950`, `src/relate/port.rs:486-491`, `:617-649`); the
   façade's `vector` term (`port.rs:631`).
2. **Boot** — the capability probe and its two-embed cost, in the durable branch only
   (`src/bin/gnosis_server.rs:1134-1143`, `:1184-1196`); the new lib seam
   (`src/lib.rs`, beside `boot_wiring`).
3. **Goldens.** **V-8.1 and V-8.2 are byte-identical** (the `Unreachable` boot shape
   keeps its sentence). One **new** golden, **V-8.3**, is the capability-degraded
   literal:
   `{"schemaVersion":1,"idFormat":"opaque-string-v1","state":"Degraded","version":"…","subsystems":{"store":true,"graph":true,"lexical":true,"vector":false,"embedding":true,"reranker":false},"lastError":"the configured embedding provider cannot produce usable embeddings","durability":"durable"}`
   (`tests/wire_conformance.rs` gains the case; V-8.2 stays as landed at `:1165-1172`).
4. **The status-literal **set**.** `tests/props_auth.rs:3006`'s "*null-or-one-literal*"
   property must admit **two** literals, and `docs/specs/engine-transport-auth-spec.md:371`'s
   "one fixed literal" clause must read "one of the two fixed literals". This is the
   only status-surface assertion set that moves.
5. **Canonical contract** — `docs/specs/gnosis.md` §4.6.1/§6's FS-13 wording (§3), the
   `engine-wire-contract.md` §16 sub-ruling, and the **upstream ask** in
   `docs/HANDOFF.md` (the canonical file is copied from the architecture repo).
6. **`U5-ADV-6` close-out** — the implementation unit closes it with a dated marker
   citing this contract, its register and its live target. **Note for that unit:**
   `docs/pending.md:219-225` already claims `U5-ADV-6` is "**CLOSED (U8, 2026-12-08) as
   obsolete**", which contradicts the user's decision to author this contract and is
   wrong in substance — the row's *citations* were deleted by U3/U4/U8, but the class
   survives on the relate adapter (§1.2 F1/F4). That tracker claim must be corrected
   **by the implementation unit** (this pass does not touch trackers).
7. **Cutover record** — `docs/specs/relate-cutover-spec.md` gains **§25** (the
   landing record), in the §22/§23/§24 style.

**Does NOT change:** the route surface (`route_bijection`, 22 rows,
`src/server.rs:90-126`); the §11 map and `code_table()` (22, `docs/specs/engine-wire-contract.md:1490-1521`,
`src/wire/error.rs:94`); `EngineState`'s four values (`src/store/mod.rs:644-649`);
`EngineSubsystems`' six frozen bools (`src/store/mod.rs:655-660`); `HealthReport`'s
top-level keys; the five configuration reads; `provider_dimension` and the
durable-only width policy (`src/bin/gnosis_server.rs:1080-1088`, `:1134`);
`ensure_finite_scores` and U10's FS-9 contract; the in-memory boot's zero-embed
budget; the freshness question (there is no freshness predicate on the relate
adapter — `docs/defects.md:109`'s `vector_index_is_fresh` citation is a
retired-store coordinate); and every non-vector query path.

---

## 7. Open questions (genuinely user-decidable)

1. **`U13b` code authorization.** Not authorized by this record. After the spec gate
   returns `EMPTY`, the user's go-ahead is owed before any `src/`/`tests/` byte
   moves (the standing autonomy rule).
2. **The `docs/pending.md:219-225` claim.** It asserts `U5-ADV-6` is closed as
   obsolete; the user has just ordered the contract for it, and the class is live on
   the adapter. Decide: **revert that closure** (recommended — it is factually wrong
   in substance) or **mark it superseded in place** with a dated rider. Either is a
   tracker edit for the implementation unit; I made none.

**Decided here, with rationale (not open):**

- **`Degraded`, not a new `EngineState`.** The state enum is consumer-visible
  (`src/store/mod.rs:644-649`); adding a value breaks the shell's exhaustive handling
  and moves the V-8.x set for a condition the existing `Degraded` state already
  expresses. The *cause* is carried by the `lastError` literal.
- **`embedding:true` on the capability failure.** The U11 ruling stands: the flag is
  the **wired capability**, not live usability (`src/relate/store.rs:4933-4937`,
  `docs/specs/relate-cutover-spec.md` §23). The truth is carried by `vector:false`
  and the sentence, not by redefining the capability flag.
- **No status flip on a mid-session failure.** A use-time `EmbeddingUnavailable` does
  **not** write the status latch. Making the status a projection of request traffic
  would break the read-time-derivation rule (`docs/specs/durable-store-spec.md` §2.11)
  and add cross-request state; the 503 is already loud. The residual is inherited
  from `docs/defects.md`'s `U6-RESID-1` (provider/model drift is not a status term)
  and is **not** claimed as closed.
- **The sentence's exact wording** is pinned above; the user may amend the prose at
  review without touching the shape.

---

## 8. Gate-1 verdict

**`APPROVE-WITH-CONDITIONS`** — the decision record (option B) is sound, the three
rules are enforceable at named boundaries with named outcomes, and the change set is
small and additive. **No unit's code is authorized by this pass.**

**Conditions (all owed by `U13b`, in the same unit):**

- **C-1.** The FS-13 wording amendment lands in `docs/specs/gnosis.md` §4.6.1/§6 and
  the `engine-wire-contract.md` §16 sub-ruling, **with** the upstream ask filed in
  `docs/HANDOFF.md`; §11's row count and code are unmoved. (If the user declines the
  canonical amendment, the fallback is FS-9 for the guard — refused above for
  truthfulness, but named so the fallback is not silent.)
- **C-2.** The latch is extended **additively** (`set_status_unusable`), the
  `Unreachable` literal stays byte-identical, and `PortStore::get_engine_status`
  subtracts the latch from `vector` (`src/relate/port.rs:631`) so `Degraded` never
  reports `vector:true`.
- **C-3.** V-8.1/V-8.2 stay byte-identical; **V-8.3** is added; `tests/props_auth.rs`
  and `engine-transport-auth-spec.md`'s single-literal set admits both literals in
  the same unit.
- **C-4.** The probe runs only on the durable boot (width provider-measured), costs
  exactly 2 embeds (boot budget 1 → 3), and leaves the in-memory zero-embed pin
  intact; the probe's results are transient (no second store).
- **C-5.** The binary first pass no longer returns a silent empty `Ok` for a
  provider/query width mismatch (the R-1 guard precedes it); the corrupt-signature
  skip stays.
- **C-6.** The SSE battery's three constant-vector stubs are made discriminating (or
  their `Ready` premise is moved) in the same unit, and the change is measured, not
  assumed.
- **C-7.** The register's four rows land with the executed-Σ literal pinned from the
  red run and the budget witness; Σ caps **146 ≤ 400**.

**Next action:** the spec gate's reviewer loop against this file (validity ∥
critique → architecture → change-analysis), then the user's go-ahead for `U13b`.

---

## 9. Landing record (U13b, 2026-12-09)

**The contract landed.** R-1/R-2 are enforced by the one predicate
`check_provider_vector` (`src/relate/store.rs`), called at every named boundary:
`RelateStore::set_node_embedding`, the served CRUD update's embed loop
(`src/relate/wire.rs`), `embed_query` (vector/hybrid/hyde), and the façade's
`PortStore::vector_search`. A violation is `StoreError::EmbeddingUnavailable`
(FS-13, 503). R-3 is the lib seam `provider_capability` / `ProviderCapability`
(`src/lib.rs`), called **only** on the durable boot, after
`provider_dimension`; its failure sets the **additive** `set_status_unusable`
latch (`RelateStore` + `PortStore`), and the status read subtracts the latch
from `vector`. The `Unreachable` literal is byte-identical (V-8.2); the new
literal is V-8.3.

### 9.1 The register (four rows, HELD at green)

| Property-id | Class | Cap | Executed | Strat |
| --- | --- | ---: | ---: | --- |
| `P-IM-53` | IM | 40 | **24** | `strat:width-law` |
| `P-IM-54` | IM | 40 | **16** | `strat:usability-law` |
| `P-SM-16` | SM | 36 | **12** | `strat:capability-status` |
| `P-TP-14` | TP | 30 | **5** | `strat:capability-positive` |
| | | **Σ 146 ≤ 400** | **Σ 57** | |

- Tags (pinned): `U13PIM53` / `U13PIM54` / `U13PSM16` / `U13PTP14`.
- Pinned seed: `0x5531_3342_5043_4150` (`"U13BPCAP"`).
- **Red run:** with the R-1/R-2 predicate shimmed to `Ok(())`, `p_im_53_width_law`
  and `p_im_54_usability_law` failed at their first case (the write arms),
  while `p_sm_16` / `p_tp_14` / the budget witness were green (the `Unusable`
  latch and the probe are additive and already compiled). The **executed Σ
  literal is 57**, the full-corpus count re-confirmed at green; the budget
  witness (`tests/props_provider_capability.rs::provider_capability_layer_budget_discipline`)
  pins `Σ caps == 146`, `Σ executed == 57`, every `executed > 0`, every
  `executed ≤ cap`, and `cases != cap` (the fourth budget witness).
- The corpus shape: `P-IM-53` 2 widths × 3 bad shapes × 4 arms (write,
  vector, hybrid, binaryFirstPass) plus the façade's binary embed site;
  `P-IM-54` 4 bad vectors × 4 arms; `P-SM-16` 8 status terms + 4 served
  refusals; `P-TP-14` 5 positive controls.

### 9.2 Named witnesses

| Layer | File | Witnesses |
| --- | --- | --- |
| lib/façade | `tests/provider_capability.rs` | the R-3 predicate (accept / constant / zero-norm / truncated / empty), the two-embed cost, the write/query width law, the finite/non-finite/zero-norm law, the verbatim acceptance, the `Degraded` shape, the two distinct sentences, the refused legs, the legitimate-ties control, the text-derived hit-set control |
| properties | `tests/props_provider_capability.rs` | the four register rows + the fourth budget witness |
| wire | `tests/relate_wire.rs` | the CRUD update embed loop: 503 `embedding_unavailable` for width/zero/non-finite, stored embedding unchanged |
| live | `tests/blind_provider_capability_greens.rs` | a constant provider's durable boot is `Degraded` + V-8.3 + the 3-embed budget; the refused vector/hybrid legs; a discriminating provider is `Ready` and the hit set follows the query text |
| golden | `tests/wire_conformance.rs` | **V-8.3** (V-8.1/V-8.2 byte-identical) |
| status set | `tests/props_auth.rs`, `docs/specs/engine-transport-auth-spec.md` §2.6 | the **two** fixed literals |

### 9.3 C-6 measurement (the SSE battery's three stubs)

The three constant `[1.0,0.0,0.0]` stubs
(`tests/blind_sse_response_surface_greens.rs`,
`tests/blind_sse_response_surface_doc_greens.rs`,
`tests/props_sse_response_surface.rs`) now return a **text-derived 4-coordinate**
vector and read the request body. Measured after the change: the greens target
**2/2**, the doc twin **18/18**, the props target **4/4** — unchanged pass
counts. The cells' assertions (media type, frames, the absolute zero-embed
counter) are untouched; the probe runs only on the durable boot.

### 9.4 Residuals (named, not silent)

- The in-memory boot does not run the probe (C-4's scope); a degenerate
  in-memory provider can still read green *as a status*, but R-1/R-2 at the
  write/use boundaries still refuse loudly, and an in-memory boot cannot serve
  a usable vector leg for any width ≠ `BOOT_FALLBACK_DIM`.
- The three R-3 false negatives (§2's stated list) stand: a provider that
  truncates *document* texts, a near-collapse just under `1 − ε`, and the
  in-memory boot.
- A mid-session `EmbeddingUnavailable` does not write the status latch (no
  status flip on request traffic; `U6-RESID-1` is inherited, not claimed
  closed).
- The canonical `docs/specs/gnosis.md` FS-13 wording is amended **here**; the
  upstream architecture repo still owes the same edit (`docs/HANDOFF.md`).

---

## 10. D-41 amendment (2026-12-14) — the width outcome is named

The width law's outcome moves from FS-13's `EmbeddingUnavailable` to the distinct
`StoreError::EmbeddingDimensionMismatch { stored, provider }` (503
`embedding_dimension_mismatch`). The cause, measured by the consumer: a durable
store created at width 16, reopened against a provider measuring 768, read as
*"the configured embedding provider is unreachable"* because the guard returned
FS-13 and U14's runtime latch turns that variant into the unreachable sentence.
The width and reachability facts are different, and a provider answering a
well-formed 768-wide vector is not unreachable.

| element | in force after D-41 |
| --- | --- |
| R-1 boundary outcome | `EmbeddingDimensionMismatch { stored, provider }`, `Display` = `embedding dimension mismatch: stored vector width <stored>, provider width <provider>` |
| R-2 boundary outcome | unchanged: `EmbeddingUnavailable` (the unusable class) |
| provider unreachable/refused | unchanged: `EmbeddingUnavailable` |
| wire | §11 gains a **23rd** row (503 `embedding_dimension_mismatch`); `code_table()` 22 → 23; the frame shape is unchanged (both widths ride `message`; `from_wire` parses the canonical sentence) |
| status cause | an additive fourth `Degraded` cause (`set_status_incompatible`): `the store's vector width does not match the provider's`; precedence invalid ontology > width mismatch > unusable > unreachable |
| boot | the durable open reads the **persisted** index width from relate's catalog (`SHOW INDEXES … options.indexConfig`), adopts it as the store width, and the boot compares it with the provider's measured width; a mismatch is served `Degraded` and the vector leg refuses with the named 503 — never "unreachable" |
| store width source | the vector index's own `vector.dimensions` (the authority the ANN enforces); no second width record is written to the graph |

The R-1/R-2 register rows (`P-IM-53`/`P-IM-54`) keep their strata and caps; only
the asserted variant in `P-IM-53`'s arms moves (`tests/props_provider_capability.rs`),
and R-2's arms keep `EmbeddingUnavailable`. Witnesses: the four `d41_*` cells in
`tests/provider_capability.rs`, `tests/relate_wire.rs::d41_a_width_mismatch_is_the_named_503_and_not_unreachable`,
and the live `tests/blind_provider_capability_greens.rs::l_d41_persisted_width_mismatch_is_named_not_unreachable`
(including the durable reopen).
