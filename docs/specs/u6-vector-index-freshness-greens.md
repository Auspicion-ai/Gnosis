# §7.2 P2 **U6** — the vector-index freshness/honesty predicate + the provider request-timeout knob — **BLIND-GREENS SET**

- **Unit:** **U6** (`docs/specs/p2-gnosis-server.md` §9.5.6) — the vector-index freshness/honesty
  predicate (`snapshot.vectors.is_some() ∧ snapshot.epoch == store.epoch()`, derived at read time,
  consulted at four sites) plus the authorized provider-request-timeout knob
  `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` and its lib-visible pure resolver.
- **Gate:** **5 — blind-greens** (the AGENTS.md role set: *Blind-test writer*), after the
  adversarial gate and before the doc-review/trio gates.
- **Artifact (executable):** `tests/blind_u6_vector_index_freshness_greens.rs` (new; an own test
  file, unmistakably a blind set by name and by the header banner).
- **Artifact (this report):** `docs/specs/u6-vector-index-freshness-greens.md`.
- **Author-role:** **blind_test_writer** (documentation-only). **No `src/` file was read** to
  discover a symbol, a semantic, a shape or a behaviour: every expectation is taken from the
  contract's own cells, listed under *Derived sources* below. **The unit's own test layer was not
  read either** — `tests/props_gnosis_server.rs`'s U6 rows, `tests/u6_vector_freshness_conformance.rs`
  and `tests/u5_boot_vector_index_conformance.rs` were **never opened**, so this set is not a
  self-verification of them. The only non-doc inputs were: (a) the **generated-rustdoc item list**
  (`target/doc/gnosis/**`, produced by `cargo doc --no-deps --lib`) for the *signatures* needed to
  compile and drive the scenarios — the sanctioned resolution path for a documented path that does
  not resolve — (b) `Cargo.toml` (the bin name `gnosis-server`; the three lib-visible items), and
  (c) two **driving** details, each disclosed under *Spec gaps* (the well-formed graph's
  `DocHead`/`DocEnd` endpoint ids, and an Ollama-shaped test stub's response bodies).
- **Verdict vocabulary:** **GREEN** (verified) / **RED** (a contradiction with the contract — reported,
  never reconciled by editing the engine or another test) / **NOT-VERIFIED** (not derivable, with the
  contract's own reason). This set carries **30 executed scenarios, all GREEN**, **0 RED**, and **3
  NOT-VERIFIED** cells (plus the executable record `blind_u6_e05`, `#[ignore]`d with its reason).
- **Run (1)** `cargo test --test blind_u6_vector_index_freshness_greens -- --test-threads=1`
  ⇒ **30 passed / 0 failed / 1 ignored**; **Run (2)** the same command ⇒ **30 passed / 0 failed / 1
  ignored** (identical — see *Run evidence*). **Full suite** `cargo test -- --test-threads=1`
  ⇒ **802 passed / 0 failed / 1 ignored** over 35 test targets = the reported pre-blind baseline
  **772** + this set's **30** executed scenarios. **`cargo fmt --check`** clean; **`cargo clippy
  --all-targets`** exit 0, **0 warnings**.
- **Date:** 2026-09-26.

**Reading convention.** "The corpus" is a store seeded **only** through the public `RagStore`
surface, per §9.5.5's *corpus seeding* clause (`create_wiki` → `create_document` →
`update_document` carrying the node graph + exactly one `DocHead` and one `DocEnd` edge). "The
injected provider" is a deterministic `EmbeddingProvider` whose `embed` returns a fixed vector and
counts its calls; the fixtures put that same vector in the index, so a **fresh** leg must serve the
node it covers and a **stale** leg must not. Hit sets are compared by `(document_id, node_id)`
identity only — never by snippet text, per §9.5.6's *`node_snippet` is NOT the observable* pin.

---

## Derived sources (docs ONLY), with the cells each scenario reads

- **`docs/specs/p2-gnosis-server.md` §9.5.6** — the honesty predicate and its two terms; the surface
  table **#1** (the lib-visible predicate, total and pure, `None` never fresh), **#2** (the consumers
  + the *per-site consultation clause*: the two EXPLICIT sites refuse with
  `Err(StoreError::VectorIndexUnavailable)`, the **fusion** site consults the SAME predicate with the
  refuse **suppressed** ⇒ empty leg + `Ok`), **#3** (one snapshot clone per site), **#4**
  (`P-IM-19`'s marker, its failure-only firing, its order **before** the composition, the
  byte-identical status surface, and the **`U6 RED-STAGE AMENDMENT`** that re-homes the observable),
  **#5** (the five-part knob contract: name / default `30 000` ms / no-set ⇒ default /
  `1..=600 000` ms honoured else fail-closed / closed-and-asserted set), **#6** (the lib-visible
  `PROVIDER_REQUEST_TIMEOUT` + `provider_client` seam); the **knob-value mechanism `(R1)`–`(R7)`** —
  `(R1)` the pure total resolver, `(R2)` the branch table + edge-form policy (`[0-9]+` only; leading
  `+`, whitespace, radix prefixes and the empty string rejected), `(R3)` the bin-private seam and its
  two in-contract call-site spellings, `(R4)` the three surviving text forms `RT(1)`/`RT(2)`/`RT(3)`
  and the pinned `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), …))` anchor, `(R5)` the **ten**
  instances, `(R6)` the **five** edge forms, `(R7)` what no row asserts; the **valid/fail state table
  (states 1–9)**; the **freshness rules 1–3** (the build moves no epoch; the boot's composition stamps
  `epoch: store.epoch()`; `boot_wiring` keeps the pre-U6 surface so `derived == flags` is scoped to
  epoch-aligned snapshots); the cost clause (any committed journal entry advances `epoch()` — naming
  `create_wiki` among the non-corpus mutators); the "After a provider change" bullet (the epoch-only
  term, folded as contract by Q1 = (a)); the register rows `P-IM-16`…`P-IM-19`, `P-SM-8`, `P-TP-6`
  (incl. `P-SM-8`'s ratified tolerance: a **single inline read** satisfies the clone witness);
  the **`U6 RED-STAGE AMENDMENT`** (item 1's re-homed `P-IM-19` observable and its **NOT DERIVABLE**
  spawned-stderr half; item 2's `P-SM-8` tolerance; item 3's scoping of `RT(3)`'s literal ban to the
  provider-construction region).
- **§9.5.3** (execution-plan form: the property layer's hermeticity rule — no case may read **or**
  set the process environment; the per-unit caps are a **sum**, not a budget for this layer), **§9.5.4**
  (the six U6 coverage notes, incl. `P-IM-19`'s failing-build axis and the two no-fire boundaries
  `Ok(None)`/`Ok(Some(_))`), **§9.5.5** (the *corpus seeding* clause + the build-seam signature).
- **§5.8** (the amended `vector` predicate; the flags freeze is a **shape** freeze; `GET
  /engine/status` stays the single always-200 surface), **§5.9** (the pinned precedence: the READY
  gate precedes every leg check for non-`graph` modes; within `mode=vector` the index is checked
  **before** the provider; FS-13/14 describe the explicit-leg case only; fusion degrades), **§10**
  (the `POST /rag/query` U6 note: the stale instance is FS-14 ⇒ 503; the `GET /engine/status` row:
  always 200), **§11** ("U6 adds no row" — the closed map is untouched by this unit), **§12 item 5**,
  **§13's U6 bullet** (no route / variant / wire code / §11 row / frozen-type field; the one
  authorized configuration read; the three lib-visible items), **§U1**'s U6 bullets (the charter, the
  decision fold, the same-unit list).
- **`docs/specs/engine-wire-contract.md` §9.1** (the `vector` flag row + its U6 note) and **§12**
  (V-8.1/V-8.2 literal goldens; the sentence pinning the provider-**absent** boot's derived mask as
  V-8.2's vector with `state:"Unavailable"` and `lastError:null`).
- **`docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6 `R-L4`** — U6's whole-clause live row
  and its four criteria (i)–(iv), its one-spawn/in-process preconditions, and its own record that the
  knob's remaining instances are **not** observable through any spawn.
- **`docs/decisions.md`** — `GNOSIS-SERVER-TIMEOUT-KNOB` (the four read forms, the default, the band,
  fail-closed, the two asserting instruments) and `ENGINE-DURABLE-INDEX-PERSISTENCE` (the boundary:
  the **runtime** predicate stays **epoch-only**; provider/model identity is that unit's **load-time**
  validation key and is unlanded).
- **`docs/defects.md`** — `U5-ADV-1` (the defect class this unit closes: a frozen boot index ⇒ a
  silent 200 with missing hits) and `U5-ADV-2` (the bound whose absence `P-TP-6` removes).

---

## Scenario table

`E` = the expected value derived from the cell; `O` = what the live module observed.

| id | the doc cell it derives from | expected | observed | verdict |
| --- | --- | --- | --- | --- |
| `a01` | `P-IM-16` + surface #1 (the predicate is the conjunction; `None` never fresh; total and pure) | over 7 `(vectors, snap.epoch, store_epoch)` samples the predicate equals `is_some() ∧ epoch == store_epoch`; `vectors: None` is never fresh; repeat calls agree | exact equality on all 7; `None` false at every epoch; pure | **GREEN** |
| `a02` | `P-IM-16` (the epoch term is an **equality**, not a "later-than" reading) + state 9 | behind ✗, aligned ✓, **ahead ✗**; the derived flag equals the predicate on ONE bound clone per state | exact | **GREEN** |
| `a03` | `P-IM-16`/states 1+2+4 + state 9 (the status read is always honest, always 200-shaped) | unbuilt ⇒ `false`; stale ⇒ `false`; aligned ⇒ `true` | exact | **GREEN** |
| `a04` | `P-IM-16` ("the value is a **projection**": `set_subsystems` is inert, no mutator writes a mask) | any stored mask is ignored: all-`false` mask + fresh snapshot ⇒ `true`; all-`true` mask + stale snapshot ⇒ `false` | exact | **GREEN** |
| `b01` | `P-IM-17` + state 3 + §5.9's explicit-leg row (§10: FS-14 ⇒ **503 `vector_index_unavailable`**) | READY + stale (behind) ⇒ flag `false`, `Err(VectorIndexUnavailable)`, `server_status == (503,"vector_index_unavailable")`, **never** `Ok`; aligned control serves the covered node; **ahead**-labelled index refuses identically | exact on all three legs | **GREEN** |
| `b02` | state 4 (`vectors: None` on a READY store ⇒ the same existing FS-14) | `Err(VectorIndexUnavailable)` ⇒ 503 `vector_index_unavailable` | exact | **GREEN** |
| `b03` | state 5 (stale **and** no provider ⇒ still FS-14: the freshness check precedes the provider check) | FS-14, **not** FS-13 | exact | **GREEN** |
| `b04` | `P-IM-17` ("the injected provider's `embed` call count == 0 on that path") + the per-site clause | `rag_query(mode=Vector)` and the direct `vector_search` both refuse with `embed` count **0**; the aligned control serves with count > 0 | exact | **GREEN** |
| `b05` | state 6 + the per-site consultation clause (fusion consults the SAME predicate, refuse suppressed ⇒ empty leg + `Ok`; "a stale index may not contribute a hit here either") | `hybrid(stale) == hybrid(vectors: None)` (the pinned absent-leg behaviour); the query token is absent from the node's text so the node is vector-only (**discrimination witness**: it is *not* in the absent-leg result); `hybrid(aligned)` is `Ok` and **contains** the node; adding a leg never shrinks the set | exact, incl. the discrimination witness and the fresh contribution | **GREEN** |
| `b06` | state 8 (fresh index + no provider ⇒ FS-13) | flag `true`; `Err(EmbeddingUnavailable)` ⇒ **503 `embedding_unavailable`** | exact | **GREEN** |
| `b07` | state 7 + §5.9's precedence bullet (the pre-READY gate precedes every leg check) | on `Degraded`/`Unavailable`, all three snapshot shapes (stale/fresh/unbuilt) ⇒ `Err(EngineUnavailable)` ⇒ **503 `engine_unavailable`**; the flag still reports the honest snapshot value | exact | **GREEN** |
| `b08` | `P-SM-8` (deterministic side-effect-free projection; the comparison is over one clone) | repeated reads element-wise identical; `epoch()`/`journal_len()` unchanged; the snapshot `Arc` identity unchanged | exact | **GREEN** |
| `b09` | §9.5.6's "After a provider change" bullet (folded as contract by Q1 = (a)) + `ENGINE-DURABLE-INDEX-PERSISTENCE`'s boundary | `set_embedding_provider` moves **no** epoch; the index stays fresh (`vector:true`, the accepted model-drift residual); the read serves while the **new** provider embeds | exact (the epoch-only term; the identity term is D-D1's and unlanded) | **GREEN** |
| `c01` | `(R2)`'s two pinned equalities | `PROVIDER_REQUEST_TIMEOUT == Duration::from_secs(30)`; `resolve_provider_timeout(None) == PROVIDER_REQUEST_TIMEOUT` | exact | **GREEN** |
| `c02` | `(R5)`'s ten instances | `1`⇒1 ms; `30000`⇒30 s; `600000`⇒600 000 ms; `0`,`-5`,`abc`,`18446744073709551615`,`30s`,`1.5`,`""`⇒the default; `30000` equals the `None` branch | exact on all 11 assertions | **GREEN** |
| `c03` | `(R6)`'s five edge forms | `600001`,`+5`,`" 1"`,`"1 "`,`0x1E`⇒the default; `"007"`⇒`from_millis(7)` | exact | **GREEN** |
| `c04` | `(R1)` totality/purity + `(R2)`'s branch closure | over a 29-literal adversarial set the resolver never panics and returns **only** the default or an in-band `from_millis(1..=600_000)`; repeat calls agree | exact | **GREEN** |
| `c05` | surface #6 + `(R2)`'s wiring pin (`provider_client(resolve_provider_timeout(Some("50")))` is a 50 ms client) | against a loopback listener that accepts and never answers: the 50 ms client fails well inside 5 s, the `30 s` default client is still waiting after 1.5 s | exact | **GREEN** |
| `d01` | `(R4)` `RT(1)` (the closed four-form read set as an **exact count**) | exactly one `std::env::args()`; exactly three `std::env::var(` sites whose literals are exactly `GNOSIS_SERVER_OLLAMA_URL`/`_MODEL`/`_TIMEOUT_MS`; each read exactly once | exact | **GREEN** |
| `d02` | `(R4)` `RT(2)` (the closure sweep) | no `var_os`, `args_os`, `env!`, `option_env!`, `std::env::vars(`, `std::env::vars_os(` | absent (0 occurrences each) | **GREEN** |
| `d03` | `(R4)` `RT(3)` (the seam call site; the RED-STAGE AMENDMENT's region scoping) | exactly one `provider_client(`; its argument reaches `resolve_provider_timeout(` (directly or via the `provider_request_timeout()` wrapper); no `Duration::from_millis(`/`from_secs(` **in the provider-construction region**; no bin `Duration` **constant** feeding the provider client (and ≥1 such constant exists, so the half is not vacuous) | exact | **GREEN** |
| `d04` | `P-IM-18`'s bin-composition witness (the composed snapshot's third field term) | exactly one `DerivedIndexes` literal carrying `vectors`; its `epoch` term is `store.epoch()` — an omission or `epoch: 0` fails | exact | **GREEN** |
| `d05` | `P-IM-19`'s marker/order source-text witness | the marker literal **once**; written **before** the composed-snapshot block; on a line carrying the bin's own `eprintln!` | exact | **GREEN** |
| `d06` | `P-SM-8`'s derivation-site witness + the ratified tolerance | in `get_engine_status`'s `EngineSubsystems` projection the `vector:` term reads the snapshot **≤ 1** time, carries the epoch term, is not `self.snapshot().epoch`, and (if it reads 0 times) is fed by a named bound clone | exact (a single read satisfies) | **GREEN** |
| `d07` | `P-IM-19`'s re-homed observable, half (1) + §9.5.4's note (the lib-level build seam, the failing-build axis, the two no-fire boundaries) | over a **non-empty** corpus: always-`Err` provider ⇒ `Err(EmbeddingUnavailable)` ⇒ `(503,"embedding_unavailable")`; `None` ⇒ `Ok(None)`; all-`Ok` ⇒ `Ok(Some(_))`; the build moves no epoch and stamps no snapshot | exact | **GREEN** |
| `e01` | §12's provider-absent sentence + §5.9's precedence + §5.8's always-200 status | **byte-exact** V-8.2 vector with `state:"Unavailable"`, `lastError:null`; `mode=vector`/`hybrid`/`flat` ⇒ **503 `engine_unavailable`**; `mode=graph` (not READY-gated) ⇒ **200** | byte-exact; 503/503/503 + 200 | **GREEN** |
| `e02` | surface #5's fail-closed part (`GNOSIS-SERVER-TIMEOUT-KNOB`) + `P-IM-19`'s failure-only firing | `unset` / `=0` / `=abc` spawns answer with an **identical** status surface (no state/flag/`lastError` change, no boot error) and **no** marker line on stderr | identical JSON in all three; no marker; all serve | **GREEN** |
| `e03` | surface #5's rendering rule + `(R7)` ("a request timeout ⇒ the existing `EmbeddingUnavailable` ⇒ FS-13") + surface #5's one shared client | with the bound applied to a shared client covering the probe **and** `embed`: the boot is `Ready`/`vector:true` and the `mode=vector` read times out through FS-13 ⇒ **503 `embedding_unavailable`**, with the embed leg reached | exact; FS-13; `embed` called | **GREEN** |
| `e04` | `(R5)` instance 2's **corrected** outcome + the battery's `R-L4` (iv) + instance 1/5/7/10's contrasts | knob `=1` against a probe delayed ~300 ms ⇒ the shared client times the **probe** out ⇒ **byte-exact V-8.2** (`Degraded`, `embedding:false`, `vector:false`, the fixed `lastError`) and `mode=vector` ⇒ 503 `engine_unavailable` (**never** `vector_index_unavailable`, never 200); the three contrasts (`unset`,`=abc`,`=0`) ⇒ `Ready`/`vector:true`/200 | byte-exact; 503 `engine_unavailable`; all three contrasts `Ready` + 200 | **GREEN** |
| `e06` | `R-L4` (i)+(iii) + the cost clause (a post-boot `create_wiki` advances `epoch()`) + `U5-ADV-1` | one spawn, in-process, **no restart**: fresh boot ⇒ `vector:true` + 200; after a post-boot CRUD mutation ⇒ `vector:false` + **503 `vector_index_unavailable`** (never a silent 200), while `mode=hybrid` still answers **200** | exact | **GREEN** |
| `e05` | `P-IM-19`'s spawned-stderr half (the `U6 RED-STAGE AMENDMENT`'s own **NOT DERIVABLE** cell) | — | **not constructible** on the landed bin | **NOT-VERIFIED** (see below) |

**Totals:** **30 GREEN / 0 RED / 1 NOT-VERIFIED scenario-record (`blind_u6_e05`, `#[ignore]`d)**,
plus two further NOT-VERIFIED cells that are not scenarios at all (they cannot be expressed as an
assertion on this tree) — see *NOT-VERIFIED*.

---

## Run evidence

**Command (both runs):** `cargo test --test blind_u6_vector_index_freshness_greens -- --test-threads=1`

```
running 31 tests
…
test blind_u6_e05_not_verified_the_spawned_stderr_marker_half ... ignored, NOT DERIVABLE (docs/specs/p2-gnosis-server.md §9.5.6, U6 RED-STAGE AMENDMENT): the empty in-memory boot store makes zero embed calls, so no build Err — and therefore no P-IM-19 marker on a spawned stderr — can exist on the landed bin
test blind_u6_e06_a_post_boot_mutation_flips_the_flag_and_refuses_fs14_without_a_restart ... ok

test result: ok. 30 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 3.46s
```

**Run 2** is byte-identical in every test line (`diff` over the `^test ` lines reports only the
elapsed-time field: `3.46s` vs `3.47s`).

**Hermeticity evidence.** The set was also executed with the provider configuration present in the
**ambient** environment —
`GNOSIS_SERVER_OLLAMA_URL=http://127.0.0.1:1 GNOSIS_SERVER_OLLAMA_MODEL=ambient GNOSIS_SERVER_OLLAMA_TIMEOUT_MS=42
cargo test --test blind_u6_vector_index_freshness_greens -- --test-threads=1`
⇒ **30 passed / 0 failed / 1 ignored**, identical. Every spawn removes the three provider variables
from the inherited environment first and then applies an explicit environment, and no property-layer
scenario reads or sets the process environment (§9.5.3's hermeticity rule, `(R7)`).

**Full suite** (`cargo test -- --test-threads=1`):

```
test result: ok. 802 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out   (35 targets, summed)
```

= the reported pre-blind baseline **772** + this set's **30** executed scenarios. **0 failed.**

**Trio hygiene:** `cargo fmt --check` ⇒ clean (no diffs); `cargo clippy --all-targets` ⇒ exit 0,
**0 warnings**; `cargo build` clean.

---

## Corrections made to my own scenarios (disclosed — every one a fix to my derivation, never a weakening to match the engine)

1. **The `P-IM-18` witness's extraction was wrong on my side.** My first form indexed the space after
   `DerivedIndexes` instead of the literal's opening brace, so the brace-matcher panicked. Fixed by
   locating the opening brace and by skipping literals that carry no `vectors:` term. **No expectation
   moved** — the claim (one composed snapshot; its `epoch` term is `store.epoch()`) is unchanged.
2. **The `P-SM-8` witness initially matched the trait *declaration*.** `get_engine_status` exists
   twice in `src/store/mod.rs` (the `RagStore` declaration, then the impl), and my first form took the
   first `{` after the name, i.e. the wrong region. Fixed by skipping a declaration that ends in `;`
   before any `{`. **No expectation moved.**
3. **The live harness deadlocked.** My first `Spawned` read the child's stderr **to EOF** while the
   child was still running (the run hung). Fixed by redirecting the child's stderr to a temp file and
   reading that file. Harness-only; no claim moved.
4. **The fusion scenario was not discriminating.** It first queried `"alpha"`, a term **present** in
   the seeded node's text, so `hybrid(stale) == hybrid(vectors: None)` could have been satisfied by
   the lexical leg alone. I **strengthened** it: the query token is now absent from the node's text and
   the scenario asserts its own discrimination witness (the node is **not** in the `vectors: None`
   result), so the equality is a genuine vector-leg claim, and the fresh case asserts the node **is**
   contributed. This is a strengthening, and it changed nothing in the engine's behaviour.
5. **Added after the first review of my own coverage:** the **ahead**-epoch leg refusal (`b01`), the
   lib-level build seam with its two no-fire boundaries (`d07`), the provider-change boundary (`b09`),
   the end-to-end post-boot-mutation honesty scenario (`e06`), and a non-vacuity guard on `RT(3)`'s
   `Duration`-constant half (`d03`). Each is derived from a named cell (table above); none replaces or
   softens an earlier assertion.

---

## NOT-VERIFIED cells (with the reason the contract itself records)

1. **`P-IM-19`'s spawned-process stderr half.** *Reason (the contract's own):* §9.5.6's
   **`U6 RED-STAGE AMENDMENT`** — the landed bin boots an **empty in-memory store**, so a spawn makes
   **zero** `embed` calls ⇒ the build answers `Ok(Some(empty VectorIndex))` on **every** spawn ⇒ **no
   build `Err`, hence no marker, can exist on any spawn**. The amendment re-homes the observable to
   (1) the **lib-level build seam** on a non-empty corpus, (2) the marker's presence/order by
   **source-text witness**, (3) the byte-identical failure-branch status literal, (4) the two no-fire
   boundaries. This set verifies (1) as `d07`, (2) as `d05`, and records (4) inside `d07`; the
   spawned-stderr half is recorded **executably** as `blind_u6_e05`, `#[ignore]`d with its reason, so
   the non-derivable cell is traceable and is **not** reported as a pass. The park's un-park trigger
   is the battery's `R-L3` (v): *a boot path composing a snapshot over a pre-bind/seedable corpus*.
2. **`P-IM-19`'s "status surface byte-identical with and without the diagnostic" half.** *Reason:*
   the same non-derivability — the comparison needs a boot whose build **fails** (`Err`), which no
   spawn of the landed bin can produce. Not expressible as an assertion on this tree; the failure
   branch's *pinned literal itself* (V-8.2 + `embedding:true` + `vector:false`, §9.5.5's `P-IM-15`) is
   a U5 row and is out of this unit's blind set.
3. **The knob's remaining live instances** (`30 000`, `600 000`, `-5`, `u64::MAX`, `30s`, `1.5`, the
   `empty` sibling). *Reason (the battery's own `R-L4` cell records it):* those values are **not
   observable through any spawn** — they are `(R5)`/`(R6)` **resolver** cases on literal inputs, and
   this set asserts them exactly there (`c02`, `c03`, `c04`). `R-L4` asserts `=1` plus the three
   contrasts (`unset`, `=abc`, `=0`), which this set reproduces live (`e04`).

---

## Spec gaps (things the docs did not pin well enough for a blind derivation — no reading invented)

1. **The well-formed graph's two edge endpoints are elided.** §9.5.5's *corpus seeding* clause pins
   the two mandatory edges with `NodeId(…)` **elided** on both endpoints (only "exactly one `DocHead`
   and one `DocEnd`" is pinned). A blind driver therefore cannot derive the endpoint ids; I used the
   repo's own fixture shape (`ROOT` sentinel → first node, last node → `END` sentinel) as a **driving
   detail only** and assert nothing about it. *Ask:* pin the two endpoint ids (or say "any ids; only
   the kinds are validated").
2. **The provider stub's response bodies are unpinned.** The contract pins only that the probe
   (`/api/tags`) "answers within 30 s" ⇒ `Reachable`, and that a request timeout renders as
   `EmbeddingUnavailable`. It does not pin whether the probe's acceptance is a **status-only** check
   or a **body-shaped** one, nor the `embed` response's key (`embeddings` vs `embedding`). I returned
   a `models` array for the probe and **both** keys for the embed, and the observed behaviour matches
   the contract. *Ask:* pin the probe's acceptance rule (status-only vs parsed) — it decides whether a
   blind live stub can ever be built from the docs alone.
3. **The `(R4)` `RT(3)` "provider-construction region" is defined prose-first.** For the text witness
   the region is "the `OllamaProvider::from_env` body that resolves the knob, plus the statement
   carrying the single `provider_client(` call". I implemented exactly that (with the `from_env` body
   found by brace-matching), plus the region-independent "no second `Duration` constant **for the
   provider client**" half; a reader could also reasonably include the `provider_request_timeout`
   wrapper's body. Both readings agree on the landed text, but the region's boundary should be pinned
   if a future witness is expected to fail on a mutation.
4. **The battery's `R-L4` status cell still reads PARKED / CONTRACT-ONLY** with a parenthetical whose
   premise ("U6's code is NOT authorized") is superseded in fact — the code is landed (the p2 file's
   own PROOFREADER marker records U6 as `AUTHORIZED and LANDED-GREEN`, and the tree compiles the
   three lib items). The two files therefore disagree in wording. This is a **tracker/documentation
   drift finding for the supervisor**, not a scenario failure: my `e01`/`e02`/`e03`/`e04`/`e06`
   scenarios **do** execute the R-L4 criteria live against the landed bin, and `R-L4` remains, as the
   p2 record says, "PARKED only because its live pass has not been run".

---

## Findings (RED = none) and other observations

- **No RED.** No scenario falsified a contract cell; no engine or test edit was made or needed.
- **Observation (tooling, not a contract defect):** between 01:48 and 01:50 during this pass the tree was
  **concurrently modified** by another writer — `tests/props_gnosis_server.rs` temporarily failed to
  compile (`E0425: cannot find function u6_guard_window_unclosed_braces` at `:10300`, observed by a
  `cargo clippy --all-targets` run) and `cargo fmt --check` reported one diff in that same file
  (`:8815`). After that writer's next save the tree compiled, `fmt --check` was clean and `clippy`
  exited 0 with 0 warnings. **I did not touch that file** (I own only the two artifacts named in the
  header); the figures reported above are from runs *after* the tree settled. Any reader re-running
  the trio should confirm no other writer is mid-save.
- **Coverage statement (so nothing is credited twice):** this set is a **verification layer**, not a
  register: it claims **no** `Property-id`, **no** `strat:` id, **no** cap, and adds **no** row. The
  U6 layer's own caps/ids/tags and the battery's `R-L4` are the contract's; the lib-level halves of
  `P-IM-16`/`P-IM-17`/`P-IM-18`/`P-SM-8`/`P-TP-6` are asserted in their own register layer, and this
  set re-derives them independently from the same cells.
- **Out of scope here (declared, per §9.5.6's own table):** `U5-ADV-3` (the `Degraded` +
  `embedding:true` `last_error` wording — scheduled after U6), `U5-ADV-5` (the lock-poison class),
  `P-9` (the non-finite-score panic path), the model-drift residual's **identity term** (D-D1's
  load-time key, unlanded) and every durability/persistence surface.


***(`U5-INSTALL-SEAM-EPOCH` TWIN-RECORD RE-POINT — DATED APPEND, 2026-09-27 (gate-4 adversarial finding F6). THIS BLOCK IS APPENDED; every sentence above is kept byte-unchanged.** **The `e05` row above is SUPERSEDED IN FACT:** its `#[ignore = …]` attribute is **deleted** and its body is **replaced in place** with the seeded-durable-store spawn (`tests/blind_u6_vector_index_freshness_greens.rs`; the unit's `B-1`/`B-2`/`B-3` live in that cell and `B-4` in the appended cell after the file's last line). The park reason this file records — *“the landed bin boots an empty in-memory store, so a spawn makes zero `embed` calls”*, and the *“not constructible on the landed bin”* clause — is **false since D-D1's landing**: the bin boots a **seedable durable store** via `GNOSIS_SERVER_STORE_PATH` (`src/bin/gnosis_server.rs:1102` → `open_store` `:1123` → `Arc::new` `:1130` → the seam `:1181-1182`), which is exactly the un-park trigger the battery's `R-L3` (iii)/(v) named. **The recorded run totals above (“30 passed / 0 failed / 1 ignored” and the `#[ignore]`d row) are dated pass-time readings**, not current ones. The authority for the re-derivation is the battery's dated append (`docs/specs/p2-gnosis-server-live-pending-battery.md`, the `U5-INSTALL-SEAM-EPOCH` UN-PARK RECORD) and the unit's own live cells.***)***