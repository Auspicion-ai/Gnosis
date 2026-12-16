# `A1` — the authorship-provenance unit — behavior contract (typed §5.x register + consumer appendix)

- **Unit:** **`A1`** — the **authorship-provenance unit**: the code-bearing realization of decision
  `AUTHORSHIP-SOURCE-PROPERTY` (`docs/decisions.md:125`), and the **first half of the un-parked `GR-8` flow**
  (`A2`, the override/traversal routes, is its **dependent** and lands after it).
- **Spec:** the canonical contract `docs/specs/gnosis.md` **§4.2.8** (manual override / communities, incl.
  **§4.2.8.2** `declareCommunity`/`updateCommunitySummary`, **§4.2.8.4** the manual-override-authoritative
  invariant), **§4.2.9 / §4.2.9.1** (`resolveEntities`/`mergeFacts`), **§4.3.1**/**§4.3.2**/**§4.3.2a**
  (`createFact`/`updateFact`/`proposeCandidateFact` + the deterministic gate), **§4.5.4** (`listFacts`). **The
  canonical file is CITED by clause throughout and is never edited by this unit** (an upstream reconcile is a
  `docs/HANDOFF.md` ask — §11).
- **Authority (each read this pass):** the gate-1 record **`docs/specs/gr8-enrich-and-shell-auth-review.md`**
  (the architecture stage's **A1** section + its **POST-RECORD UPDATE 1**, and the **STAGE 4** change-analysis
  with its 10 MUST-FIX-class corrections) and the stage-1∥2 body **`archive/reviews/2026-09-22-gr8-enrich-and-shell-auth-gate1.md`**
  (**VALID-AMENDED** + its **POST-RECORD UPDATE 1**: the user's three decisions, of which *"land authorship
  provenance FIRST, then the routes"* is this unit's charter). **Verdict carried: `A1` = PROCEED-WITH-AMENDMENTS
  (gate-1 PASSED; R-B, R-C and R-D all ANSWERED by the user 2026-09-22).**
- **Date:** 2026-09-22. **Role:** SpecWriter (`spec_writer`).
- **Status: THE SPEC PHASE IS AUTHORIZED; THE CODE IS NOT.** The gate-1 conditions are satisfied (the three
  automatic-path rules stand to be pinned here — §4; R-B decided — §5; R-C and R-D decided — §4/§3). **This file
  authorizes no code, writes no `src/`, no `tests/`, no `Cargo.toml` and no tracker.** The remainder of the
  sequence is the repo's own: **this spec's reviewer loop must return EMPTY**, and — because `A1`'s code was
  **not** already authorized — **the user's go-ahead for this unit's code** is then sought at the unit boundary
  (`AGENTS.md`'s spec-gate + autonomy rules). Only then does the TestWriter derive the red set from this file
  alone. **Nothing else in the repo is affected by this file.**
- **Layer (RCA-12): DOC-LAYER ONLY.** Every claim here is a **contract** claim. **No green at any layer proves a
  provenance value was persisted**: the three automatic-path rules, the order totality and the round-trip are
  *claims*, realized only by the red set → green → the property layer → the blind set (§8).
- **The one deliverable this file owes outside itself:** the **7-clause consumer appendix** — **landed** as a **new
  subsection `docs/specs/engine-wire-contract.md` §14.3** (`:2015`, dated 2026-09-22; the `durable-store-spec.md`
  §8A precedent; §10 and its **§10 note 1**). ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 6: this cell read *"the
  **7-clause consumer appendix** — landed as a new subsection `docs/specs/engine-wire-contract.md` §14.3 …"*, i.e.
  **owed**; the appendix **landed in a parallel pass** and the clause is now in force: the deliverable is
  **discharged**, and §6.1 note 3 records that this unit's **only existing-file edit** is that §14.3 insertion.**)***
- **Remand state (the loop).** ***(A1 REMAND ROUND 1, 2026-09-22.)*** Round 1 returned **7 MUST-FIX + 5
  SHOULD-FIX + 4 NOTE** (`archive/reviews/2026-09-22-a1-spec-gate-round1.md`) and the `A1` spec gate was **NOT
  open**; this pass lands the one-pass remand **docs-only**, annotating in place with dated markers and keeping the
  superseded wording verbatim. **Nothing in the register moves:** 7 rows, the same seven ids, caps
  `60/60/60/65/65/70/20 = 400 ≤ 400`, the tally **`IM 5 · SM 1 · TP 1`** (adjudicated RIGHT against the gate
  record's `IM×4 · TP×2`). **The gate re-opens only when a reviewer's round 2 returns EMPTY** — the gate is still
  **not** open and no TDD may start from this file until then.
- **Annotation rule (this file's own).** This is a **NEW file**, so it carries **no dated in-place markers** —
  the whole file is the dated artifact (`Date: 2026-09-22`). **Every existing file this unit must touch is named
  in §6.1/§10 with the marker it owes**, and **no existing file was edited by this pass** (see §6.1 note 3 and
  §10 note 1). ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 6: the two clauses this bullet carried in their
  authored form — *"carries **no dated in-place markers**"* and *"**no existing file was edited by this pass**"* —
  are **superseded as statements about the tree** and kept here as the authored pass's dated record. **In force:**
  this file **now carries dated `A1 REMAND ROUND 1, 2026-09-22` markers** (the remand's annotation discipline), and
  **one existing file IS edited by this unit — `docs/specs/engine-wire-contract.md`, whose §14.3 insertion landed
  in the parallel pass** (§6.1 note 3(a) and §10 note 1). Everything else stands: `src/`/`tests/`/`Cargo.toml` and
  the trackers are untouched by this unit's spec phase.***)***
- **LANDED STATE (in force).** ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — THE TWO STATUS CLAUSES ABOVE ARE
  SUPERSEDED IN FACT BY THE UNIT'S OWN LANDING AND ARE KEPT VERBATIM AS THEIR DATED RECORD; they were true of the
  spec phase each describes, and neither describes the tree this pass audited.*** **In force, re-verified this pass
  against the landed tree:** unit **`A1` is LANDED-GREEN**. The three types are in `src/store/mod.rs` —
  `AuthorshipSource` (`:280`), `Authority` (`:292`, the only ordered type), `Authorship` (`:305`) — with
  `Community.authorship` (`:272`) and `Fact.authorship` (`:383`); `Store.entity_authorship` is a live cell
  (`:2005`) with `Corpus.entity_authorship` on the corpus (`src/store/durable.rs:457`); the accessor
  `entity_canonical_authorship` is declared on the trait (`:1632`) and implemented (`:4938`); **all seven surfaces
  carry the required positional `&Authorship` on both halves** (trait declarations `:1551`/`:1577`/`:1605`/`:1649`/
  `:1681`/`:1716`/`:1739`, impls `:4365`/`:4468`/`:4663`/`:4958`/`:5114`/`:5283`/`:5396`); **`FORMAT_VERSION` is `2`**
  (`src/store/durable.rs:274`) with refuse-not-migrate and **no `#[serde(default)]`**; the three names are
  re-exported on the one `pub use self::store::{ … }` list at `src/lib.rs:133-148` (the three names themselves on
  **`:134`**, the `A1` comment block at `:127-132`). **The register is EXECUTED and all seven rows are HELD**, at the pinned
  **cap vector `[60, 60, 60, 65, 65, 70, 20]`, `Σ caps = 400 ≤ 400`** and the **executed vector
  `[27, 23, 45, 31, 40, 29, 11] = Σ 206 ≤ 400`** (the landed count constants: `tests/props_a1.rs:198-204` and
  `:211-221`, with `A1_EXECUTED_TOTAL = 206` at `:221` and `A1_CAP_TOTAL = 400` at `:224`) — so the *"[RED — code
  OWED]"* verdict in every §7.1 row is **the register's authored-state record, superseded in fact by the landing**;
  the rows' invariants, ids, caps, kinds, tags and `strat:` ids are **unmoved**. **The landing figures, named with
  their instrument (the trio is the supervisor's `cargo test` run, not a re-derivation by this docs-only pass; the
  per-target test counts below are re-derived here by `#[test]`/`#[tokio::test]` attribute counts):**
  **`cargo test -- --test-threads=1` ⇒ `1000 passed / 0 failed / 1 ignored` on `50` test targets**, identical with
  and without `GNOSIS_SERVER_OLLAMA_URL`; `cargo fmt --check` exit 0; `cargo clippy --all-targets` **0 warnings**;
  `cargo build` clean; and the unit's three new targets read **22** (`tests/a1_authorship_provenance_conformance.rs`),
  **8** (`tests/props_a1.rs` = the 7 register rows **+ the 7th budget witness**) and **16**
  (`tests/blind_a1_authorship_provenance_greens.rs`). **The spec gate itself: OPEN** (round 3 returned EMPTY of
  MUST-FIX) **and the unit has since passed gates 3–5** (TDD red → green, the gate-4 adversarial pass — 16 findings,
  **2 MUST-FIX host defects fixed and regression-tested** — and the gate-5 blind set). **What this marker does NOT
  touch:** every contract clause, the register's 7 rows/ids/caps/`Σ`/tally/`strat:` ids/tags, the `223` call-site
  figure, the `FORMAT_VERSION 1 ⇒ 2` pin, and §7.4's pins.***
- **How to read this file:** §0 the unit in one paragraph · §1 what it owns and does **not** own · §2 the shapes
  + the order rule + the reservation · §3 the seven surfaces · §4 the three automatic-path rules · §5 the
  durability/format-version consequence · §6 the same-unit edit list · §7 the **typed register** + the budget
  witness · §8 what the TestWriter derives · §9 the live-battery answer (**none**) · §10 the **consumer
  appendix** · §11 the tracker obligations · §12 the **residuals** (what this file had to decide) · §13 the
  census.

---

## 0. What this unit is, in one paragraph

Today the engine **records no authorship** anywhere: `Community` (`src/store/mod.rs:260`) and `Fact` (`:323`)
carry no provenance, there is no `entity_authorship` map, no `Authorship` type, no `Authority` order, and the
seven writing surfaces take no authorship argument. So a lower-authority caller can overwrite a human
declaration and **no record names the winner** — the exact hole the gate-1 stage-1 review priced as **R1** and
which the user's decision **refused to accept** (`gr8-enrich-and-shell-auth-review.md` §POST-RECORD UPDATE 1;
`archive/reviews/2026-09-22-gr8-enrich-and-shell-auth-gate1.md` §POST-RECORD UPDATE 1 item 1: *"the silent-overwrite
hole (risk R1) is therefore NOT accepted"*). **`A1` closes the hole by construction:** every write that can mint
a `Community`, a `Fact` or an alias→canonical entry takes an **explicit required `authorship` argument**, and
every such record persists it. **The lock is NOT part of this unit** — `A1` records provenance; the future
opt-in lock (`authority(new) >= authority(prior)`) *reads* it (§2.3). ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — THE PRESENT-TENSE DIAGNOSIS IN THIS PARAGRAPH IS THE PRE-LANDING STATE AND IS KEPT VERBATIM AS THIS SECTION'S DATED RECORD; a reader must take the *"no authorship anywhere"* half as past tense.*** **In force: the hole is closed in the landed tree** — the three types exist (`src/store/mod.rs:280`/`:292`/`:305`), both record fields carry `Authorship` (`:272`/`:383`), the `entity_authorship` cell exists (`:2005`), `Authority`'s derived order is the order rule, and all **seven** surfaces take the required positional argument on both halves; **the lock half is unchanged** (not part of this unit, still RESERVED). **The two printed positions (`:260`, `:323`) are pre-landing; the landed positions are `:266` and `:375`** (§13 note 2's cross-walk). **No clause of this section moves.***)***

---

## 1. What this unit owns — and, in terms, what it does NOT

| # | `A1` OWNS | pinned at |
| --- | --- | --- |
| 1 | the two new record fields (`Community.authorship`, `Fact.authorship`) and the new `entity_authorship` store cell + its read accessor | §2.1 |
| 2 | the three types (`Authorship`, `Authority`, `AuthorshipSource`) and the **order rule** (declaration order, `Ord`) | §2.2, §2.3 |
| 3 | the **explicit required `authorship` parameter** on the **seven** writing surfaces (4 enrichment + 3 fact-writing — the user's **R-D**) | §3 |
| 4 | the **three automatic-path rules** (engine-chosen canonical ⇒ `System`; merge ⇒ `max` — R-C; `re_derive_community` ⇒ no write) | §4 |
| 5 | the **durability consequence** (R-B): `authorship` joins the persisted corpus, `FORMAT_VERSION 1 ⇒ 2`, and the unit's pinned behaviour is **REFUSE, not migrate** | §5 |
| 6 | the **same-unit edit list** (the two frozen-`Fact` comment cells, the **seven** production record/impl sites, the `resolve_entities` sidecar site, the **223** call-site arguments, the `Snapshot` pair) ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 2(iii): this cell read *"the five production sites"* and *"the ~230 call-site arguments"*; the site count is corrected to the seven the list actually names — the four literals (rows 3/4/5/7) **plus** the two **in-place** mutations `update_fact` (`:5024`, row 6) and `update_community_summary` (`:4358`, §6.1 note 3(b)) — the `resolve_entities` sidecar site (row 13) is named too, and the argument count is the measured **223** (§6.2) — plus **row 14**'s `durable-store-spec.md` marker cells, **UNWRITTEN** (that file's §2.1 class table, §2.3 corpus clause, §2.2/`P-IM-20` invariants and §8A.1 `F-1`, which must name the new `Corpus.entity_authorship`; see §6.1 note 3(a)).***)*** | §6 |
| 7 | the **typed §5.x register** (7 rows) + the execution plan + the **7th budget-discipline witness** | §7 |
| 8 | the **7-clause consumer appendix** (landed at `engine-wire-contract.md` §14.3) | §10 |
| 9 | the **tracker/record obligations** (§11 — landed by the supervisor, not by this file) | §11 |

**What `A1` does NOT own, in terms (so no reader has to infer it):**

- **No route. No wire shape. No golden. No enumerator.** All **seven** surfaces are **lib-only and unrouted**
  today — measured this pass: `src/server.rs`'s `route_bijection()` (`:76-98`) carries **17** rows, **none** of
  them naming any of the seven, and a sweep of `src/` for the seven call spellings returns **zero** hits outside
  `src/store/mod.rs`'s own definition sites. **`authorship` therefore never crosses the wire in `A1`**, the
  `route_bijection()` count is **unmoved by this unit** (it stays **17**; the `17 ⇒ 21` arithmetic belongs to
  **`A2`**, which also inherits the **18** count sites, the verbatim-equality guard and `R-L9`). Consequently
  `A1` owes **no** `wire_conformance.rs` obligation, **no** golden-vector move, **no** `code_table()` row and
  **no** enumerator move — and the four wire-visible frozen surfaces (`EngineSubsystems`, `HealthReport`,
  `code_table()`, the V-1…V-8 goldens) are untouched.
- **No §11 row and no `StoreError` variant.** See §2.4 (`InsufficientAuthority` stays RESERVED).
- **No enforcement.** The lock is not landed, not configured, and **not reachable**: `authority` is *recorded*,
  never *compared*, by every path in this unit.
- **No automatic enrichment pass, no community-summary generation, no text-generation seam** (ruled out twice:
  `docs/specs/f4-llm-enrichment-integration.md:139-149`; `docs/pending.md`'s F4-LLM row).
- **No canonical-spec edit.** `docs/specs/gnosis.md` is cited, never edited; the reconcile is an upstream ask
  filed on `docs/HANDOFF.md` (§11).

---

## 2. The shapes

### 2.1 The three carriers (the persisted provenance)

| carrier | shape | persisted where | read back by |
| --- | --- | --- | --- |
| **`Community.authorship: Authorship`** | a **new field** on the frozen `Community` (`src/store/mod.rs:260-265`) | the `Corpus.communities` vector (`src/store/durable.rs:431`) | `get_community`/`list_communities`/`update_community_summary`/`re_derive_community` |
| **`Fact.authorship: Authorship`** | a **new field** on `Fact` (`src/store/mod.rs:322-330`) | the `Corpus.facts` vector (`src/store/durable.rs:433`) | `get_fact`/`list_facts`/`merge_facts`/`create_fact`/`update_fact`/`propose_candidate_fact` |
| **`Store.entity_authorship: RwLock<HashMap<(DocumentId, NodeId), Authorship>>`** | a **new `Store` cell beside `entity_resolution`** (`src/store/mod.rs:1882`) — the map is **keyed by the CANONICAL** `(DocumentId, NodeId)`, never by the alias | the **new** `Corpus.entity_authorship` term beside `Corpus.entity_resolution` (`src/store/durable.rs:435`) as a `Vec<((DocumentId, NodeId), Authorship)>` — the list-of-records form the corpus already uses for every keyed map (§2.1 note 3) | the new accessor `entity_canonical_authorship` (§2.5) |

**§2.1 note 1 — `authorship` is REQUIRED, never `Option`, never defaulted.** Both record fields are of type
`Authorship` (**not** `Option<Authorship>`) and both are **explicit** `pub` fields. There is no `Default` impl on
`Authorship` and no `#[serde(default)]` on either carrier nor on the new `Corpus` term (§5.3).

**§2.1 note 2 — the `Fact` comment cells are AMENDED by this unit, not honoured.** ***(A1 REMAND ROUND 3,
2026-09-22 — MUST-FIX S-3(a): THE TWO CITATIONS RE-ANCHORED BY CLAUSE AS WELL AS BY LINE, the two superseded
positions kept verbatim in the two cells below as their dated record.** The cells are cited **by their clause
first**, because a `file:line` in a tree that grows is only a position: **cell (a) = the §4.3 fact/citation
surface-types comment block** — the block headed *"§4.3 — Fact/citation tracking surface types"* immediately
above `DeclareCommunityOptions`/`ResolveEntitiesOptions`/`MergeFactsOptions`/`UpdateFactRequest`/`CandidateFact`,
whose prohibition names the **frozen §4.2 `Fact` value** (`src/store/mod.rs:449-454` in today's tree, its `A1`
dated amendment marker at **`:456-464`**) — and **cell (b) = the §4.3 impl-family comment block** inside
`impl RagStore for Store` — the block headed *"§4.3 — fact/citation surface (GREEN)"*, whose prohibition names
*"the frozen `Fact` value type"* (`src/store/mod.rs:5162-5167`, its `A1` dated amendment marker at
**`:5168-5173`**). ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — CELL (b)'S TWO POSITIONS ABOVE ARE STALE AND ARE KEPT VERBATIM AS THIS NOTE'S DATED RECORD: `src/store/mod.rs:5162-5167` does **not** resolve to the *"§4.3 — fact/citation surface (GREEN)"* block in the landed tree — it is the `create_fact` `Fact` literal — and there is **no `A1` marker at `:5168-5173`**.*** **In force, re-read this pass:** the block is **`src/store/mod.rs:5206-5212`** (header `:5206`, the prohibition at **`:5208`**: *"These operations are implemented (not RED stubs) and must NOT add fields to the frozen `Fact` value type."*), its **`A1 AMENDMENT (dated marker, 2026-09-22)` at `:5214-5219`**, and it sits **below `create_fact`'s end (`:5203`) and immediately above `list_facts` (`:5222`)** in the §4.3 impl family. **A `44`-line drift, not the one-or-two-line range-start drift most rows show** — and the reason the cells are cited **by clause first**. **Cell (a)'s pair (`:449-454`, marker `:456-464`) is CORRECT as printed** (re-read: header `:450`, prohibition `:454`, marker `:456-464`). **Nothing else in this note moves; the amendment obligation it states is discharged in both cells.***)*** **MEASURED THIS PASS, and the reason the old numbers are kept rather than deleted:** the
superseded positions were ***cell (a) `src/store/mod.rs:399-401`*** and ***cell (b)
`src/store/mod.rs:4893-4901`*** — read against today's tree, the first resolves to `TripleDirection::In/Both`
and the second to the `merge_facts` signature, i.e. **neither resolves to the clause it names**; the file's own
rule (§13 note 1: a self-citation is resolved by **content**, never by position) is what the re-anchored pair
above follows, and §6.1 rows 1/2 carry the correction in the same words.**)*** The two cells, named by clause:
**cell (a)** — `src/store/mod.rs:449-454`
(*"These are the §4.3.1–§4.3.4 surface types built on the **frozen** §4.2 `Fact` value (fact_key / value /
document_id / node_id / updated_at / citations). **The Implementer must NOT add fields to `Fact`.**"*, with this
unit's amendment marker at `:456-464`) and **cell (b)** — `src/store/mod.rs:5206-5212` ***(PROOFREADER gate (A1), 2026-09-22 — this cell carried `:5162-5167`, a stale position its own dated marker above records; the in-force anchor is `:5206-5212`, marker `:5214-5219`.)***
(*"These operations are implemented (not RED stubs) and **must NOT add fields to the
frozen `Fact` value type**."*, with this unit's amendment marker at `:5214-5219`) are **contract-frozen comment cells** whose prohibition this unit **supersedes**.
`A1` **must** amend both in the same pass — each with a **dated in-place marker** stating that
`Fact.authorship` is the **one** field added, that the amendment is this unit's (decision
`AUTHORSHIP-SOURCE-PROPERTY`, unit `A1`), and that every other part of the prohibition's meaning stands (no
`created_at`, no per-fact `state`, no second vocabulary; the §4.3 register's `P-TP-1` note — *"no `created_at`
field exists on `Fact`"* — remains true).

**§2.1 note 3 — why the corpus term is a `Vec` and not a map.** `serde_json` cannot serialize a
`(DocumentId, NodeId)` tuple as an object key (the same constraint `DerivedVectorEntry` records at
`src/store/durable.rs:447-454`), so `Corpus.entity_authorship` is a **`Vec<((DocumentId, NodeId), Authorship)>`**,
decoded straight back into the live map — **never a second source of truth** (§4.2.7.2).

### 2.2 The types (new, in `src/store/mod.rs`, re-exported from `src/lib.rs`)

```rust
/// Who/what authored the record — the ATTRIBUTION dimension (mirrors
/// `Document.author` / `QueryAuditEntry.requester`). ATTRIBUTION-ONLY: this type
/// is NEVER compared, ordered, or used as a lock key (§2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuthorshipSource { Human, Agent, LlmHost, System }

/// The COMPARABLE authority rank — the future lock's comparison key. The
/// DECLARATION ORDER below IS the order rule (§2.3); `Ord` is derived from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Authority { System, Agent, LlmHost, HumanJunior, HumanSenior }

/// One record's persisted provenance (§4.2.8 attribution + the lock's key).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Authorship { pub source: AuthorshipSource, pub authority: Authority }```

**§2.2 note 1 — the type NAME `AuthorshipSource` is pinned, and why it is not `Source`.** The gate record's
architecture section spells the attribution dimension `Source { Human | Agent | LlmHost | System }`, but the crate
**already has a `Source`**: `src/store/mod.rs:691-696`, `§4.5.1`'s result-item source (`Local | Zodiac`),
**re-exported at the crate root** (`src/lib.rs:137`). A second `Source` in the same module is a **hard compile
error**, and a second crate-root re-export is a collision. So the attribution type is **`AuthorshipSource`** —
which is also the name the decision's own design pass chose (`docs/specs/authorship-source-review.md:25`,
*"`pub enum AuthorshipSource { Human, Agent, LlmHost, System }`"*). **`Authority`** is free (no such item exists
in the tree) and keeps the gate record's spelling. The field names are `source` and `authority` (`Authorship`),
so every `{source, authority}` phrase in the decision and the gate record reads verbatim.

**§2.2 note 2 — derives are part of the contract.** The TestWriter needs `PartialEq`/`Eq` to assert equality,
`Copy` to move a value into a persisted corpus term without a clone, `Hash` for key/value use, and
`Serialize`/`Deserialize` because all three carriers are persisted. **`Authority` ALONE additionally derives
`PartialOrd` + `Ord`** — **`AuthorshipSource` must NOT** (it is attribution-only; giving it an order
would fabricate a second, meaningless comparison key — §2.3 note 3) **and `Authorship` must not either** (§2.3
item 2). ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 1: the sentence above replaces, verbatim in place, the
unsatisfiable reading it supersedes: *"`Authority` and `Authorship` additionally derive **`PartialOrd` + `Ord`**
— **`AuthorshipSource` must NOT** (it is attribution-only; giving it an order would fabricate a second,
meaningless comparison key — §2.3 note 3)."* That reading was a **hard compile error**: `#[derive(PartialOrd,
Ord)]` on `Authorship` (fields `source: AuthorshipSource`, `authority: Authority`) requires `Ord` on
`AuthorshipSource`, which the same sentence forbids. **The derive discipline in force, one line per type:**
`AuthorshipSource` = `Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize`; `Authority` =
`Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize`; `Authorship` =
`Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize` (**no ordering**). The reason and the
consequence are §2.3 item 2's decision cell; the consequence for the order test is §7.1 `P-IM-33`'s
***(A1 REMAND ROUND 1, 2026-09-22 — its observable restated)*** marker.**)***

### 2.3 The order rule (the future lock's key)

1. **`Authority`'s variant declaration order is exactly `System, Agent, LlmHost, HumanJunior, HumanSenior`**, and
   the derived `Ord` on that declaration order **is** the order rule: for the five ranks,
   `System < Agent < LlmHost < HumanJunior < HumanSenior`. **The rule is pinned by an ORDER TEST over the
   declaration order — never by a doc sentence** (§7 row `P-IM-33`), because a doc sentence cannot fail when a
   variant is reordered and a test can.
2. **The comparison key is the `authority` component ALONE — one field, not a two-field lexicographic order** ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 1, THE DECISION AND THE COMPILE CONTRADICTION IT CLOSES: the wording this cell carried, kept verbatim as its dated record, was "**The comparison key is a two-field lexicographic order** (the derived `Ord` on `Authorship`): `source` is compared **first**, then `authority`. §2.3 note 3 states exactly what this means and does not mean."* That claim was **unsatisfiable and a hard compile error**, not a stylistic choice: `#[derive(PartialOrd, Ord)]` over a struct with a `source: AuthorshipSource` field requires `AuthorshipSource: PartialOrd + Ord`, which §2.2 note 2 and this item's own third sentence **forbid** — the two cells could not both land. **Decided (the derive/order discipline now in force, one reading for every cell):** (a) **`AuthorshipSource` derives NO ordering at all** (`Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize` only) — it stays attribution-only, exactly as §2.2 note 2 pins; (b) **`Authority` keeps `PartialOrd, Ord`**, derived over its declaration order, and **its** derived order is the whole of the order rule (§2.3 item 1); (c) **`Authorship` derives NO `PartialOrd`/`Ord` either** (§2.2's block) — the type is compared for **equality** (`PartialEq`/`Eq`, **both** components, `Copy`/`Hash` for storage and key use) and is **never ordered**. **Why (c) and not a hand-written `impl Ord` that delegates to `authority` alone:** an `impl Ord` that compared `authority` only while `Eq` compared **both** components would break the `PartialOrd`/`Eq` consistency requirement the language expects between the two traits — a derived `Ord` **plus** an `Eq` over two fields must agree with that `Eq`; the safe, derivable answer is that `Authorship` is **not** `Ord` at all. **Consequence — stated once, because it is the whole point of the choice:** every comparison, `max`/`min`, and sort in this contract is over **`Authority`** (or over a member's `Authorship` **selected** by its `authority` — §4.2), never over an `Authorship` value; there is **no reachable ordering on the `source` dimension anywhere in `A1`**, because no type in the unit implements one. `Rust`'s own `max`-on-`Authorship` is therefore **unavailable by construction**, which is the strongest possible form of the "no second, meaningless comparison key" rule §2.2 note 2 and §2.3 note 3 state. **What this costs:** §2.3 item 3's "the contract states the lexicographic order because a derived `Ord` is a total order the compiler supplies and a reader must therefore be told what it claims" loses its premise (there is no compiler-supplied order on `Authorship` to disclose) and item 3 is reworded in place; and the order test's observable must be **satisfiable** — see `P-IM-33` (§7.1), whose arithmetic (**25 ordered pairs = 10 strict-`<` + 10 strict-`>` + 5 equal**) is unaffected because it is arithmetic over the **five `Authority` ranks**, not over `Authorship` pairs.**)***
3. **`AuthorshipSource` is attribution-only and is NEVER compared as a lock key.** The contract states the
   lexicographic order (1) **because a derived `Ord` is a total order that the compiler supplies and a reader
   must therefore be told what it claims** — but the **only** ordering a future lock may use is the **`authority`
   component alone**. ***(A1 REMAND ROUND 2, 2026-09-22 — SHOULD-FIX S2, THE LAST UNMARKED TRACE OF THE SUPERSEDED TWO-FIELD KEY, NAMED AND MARKED: the sentence this item carries, kept verbatim on the two lines directly above as its dated record, read *"The contract states the lexicographic order (1) **because a derived `Ord` is a total order that the compiler supplies and a reader must therefore be told what it claims**"*. **In force, stated once and in terms:** the ONLY order this contract states is **`Authority`'s order over its declaration order** — `System < Agent < LlmHost < HumanJunior < HumanSenior`, derived as `Authority`'s own `PartialOrd`/`Ord` (§2.3 item 1, §2.2 note 2) — and **no lexicographic order exists to compare against `authorship`**, because **`Authorship` and `AuthorshipSource` derive NO ordering at all** (§2.2 note 2, §2.3 item 2's dated decision cell, §12 item 11): there is no two-field key. The sentence's reason survives the rename verbatim — a total order the compiler supplies must still be told what it claims — and its word *"lexicographic"* is superseded **in fact**, exactly as §2.2 `:147-157` and §2.3 item 2 already record for their own cells. **Nothing else in this item moves:** `AuthorshipSource` stays attribution-only and is never a lock key, and the only ordering a future lock may use is the **`authority` component alone** (item 4's predicate).***)***
4. **The future lock's key is exactly `authority(new) >= authority(prior)`.** `A1` **does not implement,
   configure or reach** that predicate: no path in this unit compares two authorities. The pin exists so the
   recording unit and the future enforcement unit cannot disagree about the key.
5. **The lock is not default-ON-able in `A1`**: there is no flag, no configuration read, no route and no
   threshold. The bin's **closed read set stays FIVE**.

### 2.4 `InsufficientAuthority` stays RESERVED — the negative half (verbatim from `RESERVED-ERRVARIANTS-DISCIPLINE`)

**`A1` adds NO `StoreError` variant.** Specifically, `InsufficientAuthority` — named by the decision
(`docs/decisions.md:125`) and by the design pass (`authorship-source-review.md:57`) as the future lock's
rejection — is **RESERVED**, and this unit pins the reservation's full negative shape:

1. **No variant**: `pub enum StoreError` (`src/store/mod.rs:1198`) gains **nothing**. The enum stays
   **22 variants (21 unit + `ValidationError(String)`)**. ***(D-41 AMENDMENT, 2026-12-14 — the enum is now **23** variants and carries a second data-bearing variant, `EmbeddingDimensionMismatch { stored, provider }` (D-41's named dimension-mismatch outcome); the authority reservation this item states is unchanged: no authority-naming variant/code, `from_wire` resolves none. The count half of this item is superseded in fact; `tests/blind_a1_authorship_provenance_greens.rs::a1g14` pins the 23-variant set and its two data-bearing variants.)*** ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 3, A CITED LINE THAT DID NOT RESOLVE: this item placed the enum at `:961`; `:961` is `pub graph: Graph,` inside `UpdateDocumentRequest` (`src/store/mod.rs:957-964`). The enum is at **`:1198`** (`src/store/mod.rs:1198`, its doc comment at `:1196-1197`, `DocumentNotFound` its first variant at `:1200`), so the `file:line` above is the repaired citation; this unit adds no variant there.**)***
2. **No §11 row**: the documented HTTP-status map stays at **22 rows** (`engine-wire-contract.md:1447-1484`).
3. **No `wire_code()` arm and no `code_table()` row**: `src/wire/error.rs`'s `wire_code()` (`:20-48`) is an
   **exhaustive** match over the enum, so a hypothetical variant would be a compile error; `code_table()` stays
   **22 rows** (`:990`). ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — BOTH POSITIONS IN THIS ITEM ARE STALE AND ARE KEPT VERBATIM AS THE ITEM'S RECORD; re-derived this pass, the file is `src/wire/error.rs` and it is only **214 lines** long.*** **In force:** `wire_code()`'s exhaustive match is at **`:20-48`**, and **`pub fn code_table() -> &'static [WireCodeRow]` is at `:94`**, its **22** `WireCodeRow` literals at `:96-213` — so **the `22`-row claim is unchanged and confirmed**, while the printed anchor `:990` (and the `:990` that `engine-wire-contract.md` §2.4/§13 cite for the same table) resolves to **nothing at all** in today's file. **`from_wire` is at `:55`**, and **`PersistenceUnavailable => "persistence_unavailable"`** at `:46` is the 22nd row the durability Q2 fold added. **No variant count, no row count and no reservation moves.***)***
4. **No `server_status` entry and no transport code**: the §5.5 closed transport-code set (the 5 decode codes +
   NEW-2) is **unmoved**; `request_decode_status` (`src/server.rs:51-66`) gains no arm.
5. **No route** and no wire-visible mention anywhere.
6. **The negative probe is a contract obligation, not a courtesy**: §7's `P-TP-8` is a **source-text negative
   probe** — a sweep of the whole tree for the token `InsufficientAuthority` must find it **only** in dated
   *record* cells (the decision row, the design review, the gate record, this spec) and **nowhere** in `src/`:
   **measured this pass, the token occurs ZERO times anywhere in `src/`, `tests/` or `Cargo.toml` — and the
   `docs/` half of that sweep is a MEASURED LIST, not a zero**: ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 4,
   A FIGURE FALSE OF THE TREE, SUPERSEDED IN PLACE: the wording this item carried, kept verbatim as its dated
   record, was *"**measured this pass, the token occurs ZERO times anywhere in `src/`, `tests/`, `Cargo.toml` or
   `docs/specs/`** (its only hits in the repo are `docs/decisions.md:125`, `docs/specs/authorship-source-review.md:57,64`,
   `docs/specs/gr8-enrich-and-shell-auth-review.md:8,11,39,64`, `docs/pending.md:58`,
   `docs/next-steps.md:1133,1135` — every one a dated record)"*. The `docs/specs/` = ZERO half was
   **self-falsifying** (this file is in `docs/specs/` and named the token in **five** of its own cells even
   before this marker added more), and its
   enumeration was wrong in three ways: `gr8-enrich-and-shell-auth-review.md` has **ONE** hit, at **`:8`** (not
   `:8,11,39,64`); `docs/next-steps.md` has **ONE**, at **`:1133`** (not `:1133,1135`); and
   **`docs/specs/f4-llm-enrichment-integration.md:61` was omitted entirely**. **RE-DERIVED, AS A MEASURED LIST
   (the in-force figure):** a whole-tree sweep for the literal token `InsufficientAuthority` returns **18 hits in 9 files** ***(A1 REMAND ROUND 2, 2026-09-22 — SHOULD-FIX S1, THE FIGURE RE-MEASURED IN ONE PASS WITH ITS INSTRUMENT NAMED: the wording this item carried, kept verbatim as its dated record, read *"a whole-tree sweep for the literal token `InsufficientAuthority` returns **16 hits in 8 files**, all of them dated record cells, and **0** in `src/`, `tests/` and `Cargo.toml` (which is the half of the original claim that is TRUE and that the reservation actually needs): `docs/decisions.md:125` (1) · `docs/pending.md:58` (1) · `docs/next-steps.md:1133` (1) · `docs/specs/authorship-source-review.md:57`, `:64` (2) · `docs/specs/gr8-enrich-and-shell-auth-review.md:8` (1) · `docs/specs/f4-llm-enrichment-integration.md:61` (1 — the omitted one) · `docs/specs/engine-wire-contract.md:2030` (1, §14.3 clause 6) · `docs/specs/authorship-provenance-spec.md` **6** (`:84`, `:178`, `:180`, `:194`, `:579`, `:724`) · `archive/reviews/` **2** (`…gate1.md:41`, `…round1.md:35`)"*. **What was still wrong, in two ways, and both are corrected here.** **(i) THE THREE SELF-CITATIONS WERE STALE, AND THE ROUND-2 REVIEW NAMED THEM: this file's own six cited positions are not where its tokens are.** Measured by a literal-token sweep of this file: `:84`, `:178` and `:180` carry **no** occurrence at all (the token is at `:101`, `:204`, `:206`, `:220`, `:234`, `:783`, `:899`, `:946`, `:1022` — **nine** hits when this marker was written, of which the three the old list named are **not** among them); the three stale `file:line`s are exactly the defect SHOULD-FIX S1 filed, and they are kept above only as the superseded list's record. **The instrument, named so a later round does not re-file this:** a whole-tree **literal-token** sweep (the docs-only role's text-search instrument; no `rg`/`grep` process of its own) for the exact string `InsufficientAuthority`, counted per file — it cannot count two occurrences inside one line as two, and it reads the tree **at the moment of the sweep**, so **this file's own count grows by one per marker this remand adds inside this item** (the same self-reference the paragraph below already tolerates). **(ii) THE COUNT MOVED TO 18 HITS IN 9 FILES, and the arithmetic is disclosed term by term:** the previous list's own terms sum to **15 hits in 8 files** (`1+1+1+2+1+1+1+6+2 = 16` as its file list reads, but the list's own `6` for this file is where it was wrong — **this file carried 6 then and carries 9 now**); **with round 1's three added self-citations the in-force figure is 18 hits in 9 files**, and the file set is **the same nine the previous list named** (`docs/decisions.md`, `docs/pending.md`, `docs/next-steps.md`, `docs/specs/authorship-source-review.md`, `docs/specs/gr8-enrich-and-shell-auth-review.md`, `docs/specs/f4-llm-enrichment-integration.md`, `docs/specs/engine-wire-contract.md`, `docs/specs/authorship-provenance-spec.md`, `archive/reviews/`). **The round-2 review's own sweep returned 21 hits in 11 files** — recorded here as a second measurement rather than silently reconciled, because the two instruments differ (its reach note states that a line carrying two occurrences counts once and that its `docs/`-wide sweep is **inflated by this pass's own added text**); **the one figure that is instrument-independent and load-bearing is unchanged and re-verified this pass: `src/`, `tests/` and `Cargo.toml` carry ZERO occurrences** (`*.rs` sweep: no matches; `Cargo.toml` sweep: no matches). **What a probe must therefore assert (the honest form): the token is ABSENT from `src/`, `tests/` and `Cargo.toml`, and every in-tree occurrence is a dated RECORD — this spec's own cells included — never a count that the spec's own text can invalidate.**)***, all of them dated *record* cells, and **0** in `src/`, `tests/` and `Cargo.toml`
   8 files**, all of them dated *record* cells, and **0** in `src/`, `tests/` and `Cargo.toml` (which is the half
   of the original claim that is TRUE and that the reservation actually needs): `docs/decisions.md:125` (**1**) ·
   `docs/pending.md:58` (**1**) · `docs/next-steps.md:1133` (**1**) ·
   `docs/specs/authorship-source-review.md:57`, `:64` (**2**) ·
   `docs/specs/gr8-enrich-and-shell-auth-review.md:8` (**1**) ·
   `docs/specs/f4-llm-enrichment-integration.md:61` (**1** — **the omitted one**) ·
   `docs/specs/engine-wire-contract.md:2030` (**1**, §14.3 clause 6) · `docs/specs/authorship-provenance-spec.md`
   **6** (`:84`, `:178`, `:180`, `:194`, `:579`, `:724` — this file's own dated records, §10 clause 6 and the
   census row §13 names; **the count grows by one per marker this remand adds inside this item**, a
   self-reference a probe must tolerate rather than fail on) · `archive/reviews/` **2**
   (`2026-09-22-gr8-enrich-and-shell-auth-gate1.md:41`, `2026-09-22-a1-spec-gate-round1.md:35`). ***(A1 REMAND ROUND 2, 2026-09-22 — SHOULD-FIX S1, WHAT THIS PARAGRAPH NOW IS, so its two figures cannot be read as a new conflict: the enumeration of nine files immediately above is the **round-1 list kept VERBATIM as its dated record** — its nine files **are** the in-force nine, and only two of its terms move: this file's own cell carries **nine** hits (not its `6`, and **not** its stale `:84`/`:178`/`:180`, which carry no token) and the total is therefore **18 hits in 9 files** (the marker on `:234`), not its `16`. The list stays in place because superseded wording is kept verbatim in this file's discipline, not because the count is still `16`; **§13's census row and `P-TP-8`'s observable carry the in-force `18 hits in 9 files`.***)*** ***(PROOFREADER gate (A1), 2026-09-22 — THE IN-FORCE TOKEN FIGURE, RE-DERIVED AND CORRECTED, because the *"18 hits in 9 files"* that §2.4's round-2 marker and §7.1 note 5 carry as in force is **not** what the landed tree reproduces under any single scope.*** **Measured this pass, with the instrument named:** a whole-tree **literal-token** sweep for the exact string `InsufficientAuthority` (the `grep` text-search instrument, matched line by line — the same instrument §2.4's round-2 marker names) — ***(DOCUMENTATION REVIEW gate (A1), gate 8, 2026-09-22 — THE FIGURES THIS MARKER PRINTS ARE THE GATE-7 DATED RECORD AND THE FIGURE IN FORCE IS RE-DERIVED IN §7.1 note 5's DOCUMENTATION REVIEW marker, once, so no reader reconciles three counts: **21 matching lines in 9 files** at the default scope, **10 in 8** with this file's own moving self-reference excluded, **+2 in 2** when `archive/reviews/` is addressed explicitly, and the load-bearing `0` in `src/`/`tests/`/`Cargo.toml` re-verified by three explicit sweeps. Nothing else in this item moves — the reservation, its negative shape, the `22`-variant count and the probe's needle rule all stand.***)*** — returns **18 matching lines in 10 files**: `docs/decisions.md:125` (**1**) · `docs/pending.md:58` (**1**) · `docs/next-steps.md:1133` (**1**) · `docs/specs/authorship-source-review.md:57`, `:64` (**2**) · `docs/specs/gr8-enrich-and-shell-auth-review.md:8` (**1**) · `docs/specs/f4-llm-enrichment-integration.md:61` (**1**) · `docs/specs/engine-wire-contract.md:2030` (**1**) · `docs/specs/authorship-provenance-spec.md` (**11** — **this file's own self-reference is MOVING by construction and its POSITIONS are deliberately NOT pinned**; the occurrences sit in §2.4's heading, item 1, item 6's three markers and the needle-rule clause, `P-TP-8`'s register row, §8 item 4, §10 clause 6 and the §13 census row — **named by clause, not by line**, because this marker's own insertion moved every position below it) · `archive/reviews/2026-09-22-gr8-enrich-and-shell-auth-gate1.md:41` (**1**) · `archive/reviews/2026-09-22-a1-spec-gate-round1.md:35` (**1**). **The two corrections to the figure, in terms:** it is **10 files, not 9** (the superseded list counted eight non-spec files and called the total nine, but the non-spec files are **seven**, so seven + this file = **eight** — the ninth was the *second* file inside `archive/reviews/`, which is a second file, not the first's second line); and **each term is a line count, and every line carries exactly one occurrence on this tree**, so *"hits"* and *"matching lines"* coincide **today** without being the same quantity. **The scope split, re-derived:** `archive/reviews/` contributes **2 matching lines in 2 files** (both named above), and the other **7 files are all under `docs/`** (`docs/decisions.md`, `docs/pending.md`, `docs/next-steps.md`, `docs/specs/authorship-source-review.md`, `docs/specs/gr8-enrich-and-shell-auth-review.md`, `docs/specs/f4-llm-enrichment-integration.md`, `docs/specs/engine-wire-contract.md` — **11 lines among them**) — so the honest readings are: **`docs/` alone: 11 matching lines in 7 files**; **`docs/` + `archive/reviews/`: 13 matching lines in 9 files**; **`docs/` + `archive/reviews/` + this file: 24 matching lines in 10 files** (this file's term grows with every marker that names the token, which is why it is counted last and never pinned). **This file's own term is a MOVING self-reference and must not be pinned** (§7.1 note 5's disclosure stands): this very marker adds occurrences of the token to this file's count, which is why the count is stated with its positions rather than as a fixed number. ***The load-bearing half is unmoved and instrument-free: the token occurs ZERO times in `src/`, `tests/` and `Cargo.toml`*** — re-verified this pass by three explicit sweeps (`src/` **0**, `tests/` **0**, `Cargo.toml` **0**). **What this marker does NOT move:** `P-TP-8`'s row, its kind, its cap `20`, its `strat:`/tag ids, its needle rule, the `ZERO` in the three homes, and the register's 7 rows / `Σ caps = 400 ≤ 400` / the tally.***

**What the probe
   asserts, stated correctly:** the token is **absent from `src/`, `tests/` and `Cargo.toml`** (0 — unchanged and
   load-bearing) and its only in-tree hits are **dated records, this spec's own included**; a probe that demanded
   zero in `docs/specs/` would fail on this file by construction. §13's census row is re-derived to match.**)*** ***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-3(b), THE SUPERSEDED *"in-force"* TOKEN FIGURE NAMED IN THIS ITEM ONE LAST TIME: the reading *"carry the in-force `18 hits in 9 files`"* is **superseded in one term**, the sentence stays verbatim as this item's dated record, and **the in-force reading is §7.1 note 5** — **17 matching lines in 8 files** under the default scope (`archive/` gitignored, `.gitignore:28`) **plus 2 matching lines in 2 files in `archive/reviews/`** when that path is addressed explicitly (19 in 10 if the archive is counted); §13's census row and `P-TP-8`'s observable now carry **that** reading, and both keep the superseded figures in place as records. **The `ZERO` in `src/`/`tests/`/`Cargo.toml` is unmoved.***)***. The probe must stay true after the Implementer's
   pass: the **reservation is a prohibition on `src/`**, and the honest spelling of a future lock's rejection is
   a **new unit with its own §11 decision**, never a variant smuggled into this one.

**The NEEDLE RULE a probe owes — stated because the tolerance clause above is incomplete without it.**
***(A1 REMAND ROUND 4, 2026-09-22 — THE TOLERANCE CLAUSE WAS INCOMPLETE: a probe that SPELLS the token makes the
invariant it asserts false BY CONSTRUCTION, so the form the probe must take is pinned here rather than left to the
probe's discretion.)*** Any probe asserting this zero **must construct its needle at runtime** — assembled or
concatenated from parts, and **never spelled as a whole literal token** — because the probe's own source sits **inside a
swept home** (`tests/`): a literal needle in it is an occurrence the probe itself created, so the sweep would count the
probe's own text and the probe would falsify the very property it checks. **The rule binds all three homes** (`src/`,
`tests/`, `Cargo.toml`): no home the sweep reads may carry the token, so the needle exists **only as a computed value**.
**The tolerance clause above is thereby COMPLETED, not narrowed:** this spec file's own self-references stay tolerated
(it is **not** one of the three homes, and its own term is a disclosed moving self-reference, §7.1 note 5), while a
probe inside `tests/` — this unit's blind set included — carries **zero**. **The observed incident and its resolution,
named as this clause's justification:** the **blind set's first version of its new test file spelled the token three
times as a literal**, which turned the landed `tests/props_a1.rs::p_tp_8_reserved_variant_negative_probe` **BROKEN** —
the three literals in that file left the `tests/` sweep reading nonzero where the row pins **0**, i.e. the probe
falsified `P-TP-8`'s own invariant. **Resolution (landed and GREEN):** the needle is **built at runtime** —
`tests/props_a1.rs:419-424` returns the token by concatenating two parts (no whole literal anywhere in the file), and
the probe calls that helper once (`:2373`) before sweeping the three homes explicitly (`:2377-2386`) — so `tests/`
carries **0** and the sweep reads **0** for the right reason. **What this clause does NOT move:** the `ZERO` in the three
homes, the reserved-token figures (§7.1 note 5), `P-TP-8`'s row, its kind `TP`, its cap **20** and its `strat:`/tag ids
— the clause adds no figure and changes no count; it states the probe's mandated form.

### 2.5 The read accessor (mirroring `entity_alias_canonical`)

```rust
impl RagStore for Store {
    /// The authorship recorded for a resolved entity's CANONICAL, or `None` when
    /// no authorship was ever recorded for it. PURE and DETERMINISTIC: a read
    /// under the map's read lock and a clone; no mutation, no journal entry, no
    /// commit, no side effect, no store-wide scan.
    fn entity_canonical_authorship(
        &self,
        canonical: &(DocumentId, NodeId),
    ) -> impl Future<Output = Result<Option<Authorship>, StoreError>> + Send;
}
```

1. **Signature mirroring.** The accessor is declared on the `RagStore` trait beside `entity_alias_canonical`
   (`src/store/mod.rs:1538-1541`) and implemented on `Store` beside it (`:4672-4678`), with the **same return
   shape discipline**: `Result<Option<T>, StoreError>` — `Ok(Some(a))` when the canonical carries a recorded
   authorship, `Ok(None)` when it does not, and **never `Err` for an absent key** (an absent key is `None`, the
   same way `entity_alias_canonical` returns `Ok(None)`).
2. **Keyed by the CANONICAL, exactly as the decision pins it** (`docs/specs/authorship-source-review.md:50`:
   *"new `entity_authorship: RwLock<HashMap<(DocumentId,NodeId), Authorship>>` keyed by canonical"*). An
   **alias** key returns `Ok(None)` — and **the map is kept STRICTLY canonical-keyed, so that is an invariant, not
   a hope**: ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 7, AN UNPINNED STATE THE REGISTER'S OWN OBSERVABLE
   DEPENDED ON: the wording this item carried, kept verbatim as its dated record, was *"An **alias** key returns
   `Ok(None)` unless an authorship was separately recorded under that exact key — which `resolve_entities` (§4.1)
   never does."* That was **false of the pin it stated**: `resolve_entities` records against the **then-canonical**,
   and a **later** call turns that node into an **alias** — the path-compression/flip case the tree documents at
   `src/store/mod.rs:4604-4624` (any prior alias of `e` is re-pointed to the new canonical; `e` itself becomes
   `Some(canonical)`) and that `tests/props_graph.rs:2414` (`p_tp2_resolve_entities_canonical_was_alias`) exercises
   (`e1` canonical ⇒ then `e2` canonical over the same pair ⇒ `entity_alias_canonical(e1) == Some(e2)`). **The
   prior canonical's `entity_authorship` entry would survive that flip**, so `entity_canonical_authorship(e1)`
   would return `Some(old)` for a key that is **now an alias** — the exact probe `P-IM-36` asserts `Ok(None)` on.
   **PINNED — KEEP / REMOVE / RE-KEY, for the prior canonical only:** **(1) REMOVE.** When a `resolve_entities`
   call makes a node that **currently carries an `entity_authorship` entry** stop being canonical, that entry is
   **removed** in the same mutation, and its **pre-image is recorded for rollback exactly like the alias map's**
   (§4.1 item 4 / §6.1 note 4 — its own per-key record, since `AliasTouch` cannot carry an `Authorship`). The map
   therefore never holds a key that is currently an alias. **(2) NOT KEEP** — keeping it would make
   `entity_canonical_authorship(alias)` return `Some(...)`, contradicting this item and `P-IM-36`, and would leave
   a ghost a re-flip could resurrect as a canonical's provenance. **(3) NOT RE-KEY** — moving the old entry's
   `Authorship` to the new canonical would **re-stamp a record the engine did not author**, the fabrication door
   §4.3 item 3 closes for a different surface; the new canonical's provenance is its own (§4.1 item 3: the
   presented `authorship` under `Some(c)`, or `System` under `None`). **The consequence, stated plainly so it is
   not a silent loss:** a node that stops being canonical **loses** its recorded provenance, and a later
   `entity_canonical_authorship` on it returns `Ok(None)`; if that node becomes canonical again, its provenance is
   whatever the **new** call records. A future unit that wants transition-history provenance owes a decision,
   because this map is a **current-state** map, not a log.**)***
3. **`ResolutionResult` is UNCHANGED.** `authorship` is **not** a field on `ResolutionResult`
   (`src/store/mod.rs:300-305`): the provenance of a resolution is the **map's**, read through this accessor.
   Adding a field to `ResolutionResult` would drag the §4.2.9.1 return shape, which the gate record does not
   authorize. **`ResolutionResult` therefore gains nothing** — and the `merged`/`aliases`/`canonical_id`
   tri-field shape stays byte-frozen.
4. **A pure read**: no lock-order hazard (it takes only the map's read lock; the uniform
   `reference_lock → shard → fact_store` order is untouched), no `commit_locked` call, so no journal entry and
   no revision move. §7's `P-IM-36` asserts this.
5. **Not routable in `A1`** (no route; §1). It is a lib-visible surface for the TestWriter and for `A2`.

### 2.6 The three option structs and the four fact-input structs are UNCHANGED

`DeclareCommunityOptions` (`src/store/mod.rs:368-371`), `ResolveEntitiesOptions` (`:375-378`),
`MergeFactsOptions` (`:382-385`), `UpdateFactRequest` (`:434-437`) and `CandidateFact` (`:443-447`) each gain
**no** field. This is the load-bearing half of the "non-fabricability by construction" rule: **the `authorship`
argument cannot be omitted at a call site because there is nothing in the struct literal to leave out** — a
missing argument is a **compile error**, whereas a missing *field* in a struct literal is also a compile error
but a `#[derive(Default)]`'d or `Option`-typed field would silently fabricate an empty provenance. The design
pass's earlier `Option<Authorship>`-on-the-options table (`authorship-source-review.md:48-51`) is thereby
**superseded in form** (kept as that file's record; this unit's authority is the gate record's
*"an explicit required parameter … not an option field … so no call site can omit it by construction"*,
`gr8-enrich-and-shell-auth-review.md` §A1). **Consequence for the same-unit list (§6): the **117** option-struct
literals need NO edit** — only the **call-site arguments** do. ***(A1 REMAND ROUND 1, 2026-09-22 — the sentence
here read *"the ~73 option-struct literals need NO edit"*; **the load-bearing half (0 edits owed) is unmoved** and
the figure is corrected to the reviewer-measured **117** (§6.2 note 1 carries the count, its basis and the
superseded `~73` record).***)***

---

## 3. The parameter set — the SEVEN surfaces (the user's R-D ruling)

**Authority.** `gr8-enrich-and-shell-auth-review.md` §A1 (the four enrichment surfaces) + **POST-RECORD UPDATE 1
R-D** (*"INCLUDE THE FACT-WRITING SURFACES … so **no `Fact` can be written without provenance**"*) +
`archive/reviews/2026-09-22-gr8-enrich-and-shell-auth-gate1.md` §POST-RECORD UPDATE 1 item 2. The gate's
architecture stage flagged **R-D** as a scope hole (*"a fact authored through them would carry no provenance,
reopening the fabricated-provenance hole by another door"*); the user closed it.

**The rule, once:** every surface that can **mint or rewrite a persisted provenance carrier** takes
`authorship: &Authorship` (a **required positional parameter**, conventionally the **last** parameter, **not** an
option-struct field). One rule, seven surfaces, no exceptions.

| # | surface | signature AFTER `A1` (the added parameter in **bold**) | impl | records into |
| --- | --- | --- | --- | --- |
| 1 | `declare_community` | `(&self, node_ids: &[(DocumentId, NodeId)], options: &DeclareCommunityOptions, `**`authorship: &Authorship`**`) -> Result<Community, StoreError>` | `:4241` | `Community.authorship` |
| 2 | `update_community_summary` | `(&self, community_id: &CommunityId, summary: &str, `**`authorship: &Authorship`**`) -> Result<Community, StoreError>` | `:4341` | overwrites `Community.authorship` |
| 3 | `resolve_entities` | `(&self, entity_ids: &[(DocumentId, NodeId)], options: &ResolveEntitiesOptions, `**`authorship: &Authorship`**`) -> Result<ResolutionResult, StoreError>` | `:4529` | `entity_authorship[canonical]` (§4.1/§4.2) |
| 4 | `merge_facts` | `(&self, fact_keys: &[String], options: &MergeFactsOptions, `**`authorship: &Authorship`**`) -> Result<Fact, StoreError>` | `:4680` | `Fact.authorship` of the merged canonical (§4.2; and the surface's **pre-write refusals** — an empty `fact_keys`, or a `canonical_key` that is **not among `fact_keys`** — are §4.2 **item 9**) ***(A1 REMAND ROUND 4, 2026-09-22 — cross-reference added: this row named only the value the surface records; the refusals are item 9's clause, and the row's signature, `impl` anchor and figures are unmoved.)*** |
| 5 | `create_fact` | `(&self, wiki_id: &WikiId, document_id: &DocumentId, fact_key: &str, value: &str, citations: &[(DocumentId, NodeId)], `**`authorship: &Authorship`**`) -> Result<Fact, StoreError>` | `:4806` | `Fact.authorship` (verbatim) |
| 6 | `update_fact` | `(&self, wiki_id: &WikiId, fact_key: &str, request: &UpdateFactRequest, `**`authorship: &Authorship`**`) -> Result<Fact, StoreError>` | `:4964` | overwrites `Fact.authorship` (verbatim) |
| 7 | `propose_candidate_fact` | `(&self, wiki_id: &WikiId, candidate: &CandidateFact, `**`authorship: &Authorship`**`) -> Result<ProposalOutcome, StoreError>` | `:5071` | `Fact.authorship` (verbatim), on an **accepted** candidate only |

**§3 note 1 — the trait and both impl sites move together.** Each surface is declared on `pub trait RagStore`
(`src/store/mod.rs:1317`; declarations at `:1483`, `:1505`, `:1526`, `:1549`, `:1576`, `:1606`, `:1623`) **and**
implemented in `impl RagStore for Store` at the line named above. **Both halves change** — a trait-only change
leaves every impl non-conforming and a compile error, which is the intended red shape (§8.1).

**§3 note 2 — `&Authorship` by reference, mirroring the existing parameter style.** Every existing data parameter
on these surfaces is by reference (`&DeclareCommunityOptions`, `&[(DocumentId, NodeId)]`, `&str`), so the new
parameter is `&Authorship`. **An `Option<&Authorship>`, a defaulted parameter, or a builder setter is FORBIDDEN**
— each is an omission path.

**§3 note 3 — the parameter is recorded, never arbitrated.** No surface compares the presented `authorship` with
any prior value, and none can reject on it (§2.4). The engine "presents it like `requester`" — the trust boundary
is the caller (the design's own words, `authorship-source-review.md:37-38`) — and `A1` records the authoritative
copy.

**§3 note 4 — verbatim persistence for the three manual fact surfaces.** `create_fact`/`update_fact`/
`propose_candidate_fact` persist the **presented** `Authorship` **unchanged** (no clamping, no upgrading, no
engine-chosen rank): the caller presents both dimensions and the engine records the authoritative copy. Only the
**engine-chosen** cases (§4.1) substitute `System`.

**§3 note 5 — `propose_candidate_fact`'s parameter is recorded on the ACCEPTED path only.** A rejected candidate
commits nothing (`§4.3.2a.2`, unchanged), so it records nothing. The reject path's `Rejection` shape
(`{code, field, message}`, `field ∈ {"fact_key","value","citations"}`) gains no `authorship` field.

---

## 4. The three automatic-path rules (all three MUST be pinned — the gate's own condition)

**Why all three:** without them the provenance is **fabricable** — a surface that writes a carrier on a path the
caller did not drive (or writes one the caller did not name) would record a value nobody presented. Each rule
below is a **pinned behaviour**, not a description of today's code.

### 4.1 `resolve_entities` with `canonical_id: None` records `System` — never the caller's presented authority

1. `resolve_entities`'s options carry an **optional** canonical. Its **engine-chosen** branch is
   `src/store/mod.rs:4545-4556` (`None => entity_ids[0].clone()`, the deterministic default: the first declared
   entity, §4.2.9.1).
2. **The rule: when the options' `canonical_id` is `None`, the recorded `Authorship` for the chosen canonical is
   `Authorship { source: AuthorshipSource::System, authority: Authority::System }`** — the **lowest** rank — and
   **NOT** the caller's presented `authorship`. The engine, not the caller, chose the canonical, so the engine is
   the author of that choice; recording a `HumanSenior` presented for some other purpose under a canonical the
   engine picked would be a fabricated provenance claim.
3. **The presented `authorship` argument is still REQUIRED and still consumed** (it is a parameter — §3): the
   surface accepts it and the **engine-chosen** branch does not persist it. The rule is about **which value is
   recorded**, not about the parameter's presence. (Where the caller **does** present a canonical — the
   `Some(c)` branch at `:4546-4553` — the presented `authorship` is recorded verbatim against `c`.)
4. **The map's write is keyed by the canonical** (§2.1) and journaled through the mutation's existing
   `commit_locked("resolve_entities", …)` call (`:4644`), with the **same per-key pre-image/compare-and-set
   rollback discipline** (`AliasTouch`, `:4570-4624`/`:4649-4662`): a failed commit restores the
   `entity_authorship` entry to its pre-image exactly as it restores the `entity_resolution` entry (H-2's shape,
   extended to the second sidecar). **A failed commit must leave NO new authorship entry.** ***(A1 REMAND
   ROUND 1, 2026-09-22 — MUST-FIX 2(i): THE PRE-IMAGE SHAPE IS PINNED HERE, because the sentence above cited
   `AliasTouch` as the vehicle and `AliasTouch` CANNOT carry an `Authorship`: it is
   `type AliasTouch = ((DocumentId, NodeId), Option<(DocumentId, NodeId)>, Option<(DocumentId, NodeId)>)`
   (`src/store/mod.rs:1970-1976`, recorded for this very mutation at `:4567` and used by the rollback loop at
   `:4649-4662`), i.e. **alias-map values only**. **The pinned shape (a second, separate per-key record, not a
   widened `AliasTouch`):** `let mut touched_authorship: Vec<((DocumentId, NodeId), Option<Authorship>)>`
   — **`(key, the entry's pre-image)`, `None` when the key held NO entry** — accumulated by the same
   first-touch-only rule (`:4568-4579`) and rolled back by the same **compare-and-set** discipline: after a
   failed `commit_locked`, re-take the `entity_authorship` write guard and, for each touched key whose current
   value **is the value this mutation installed**, restore the pre-image (`Some(prev) => insert`, `None =>
   remove`). **Why not widen `AliasTouch`:** the alias record's third field is the value the mutation
   **installs** (it is read back by the compare-and-set), and an `Authorship` is not a
   `Option<(DocumentId, NodeId)>` — a generic widening would change the meaning of the landed H-2 record and of
   every `note_touched` call site. **Two properties the TestWriter can derive from this cell:** (a) a failed
   commit leaves `entity_canonical_authorship(canonical)` exactly as it read before the call
   (`Ok(None)` on a first-ever resolution, the prior value otherwise); (b) a failed commit does **not** disturb
   the `entity_resolution` pre-image — the two record sets roll back independently and neither is a clone of the
   whole map.**)***

### 4.2 `merge_facts`' merged record carries the `max` of the merged facts' authorities (the user's R-C)

1. **Authority.** `gr8-enrich-and-shell-auth-review.md` §POST-RECORD UPDATE 1 **R-C** (*"`merge_facts`' merged
   record carries **the highest authority among the facts merged** — a merge by a lower-authority caller can
   never downgrade a human-authored record. **This rule is pinned in the contract because the source decision
   does not state it.**"*). The architecture stage returned it as **R-C** because a wrong pin *"becomes a P1a-class
   re-decision once the lock lands"*.
2. **The rule: the merged canonical `Fact.authorship.authority` is the MAXIMUM `authority` over the facts named
   by `fact_keys` (the canonical included), under the §2.3 order** **(the `max` is taken over the facts' `Authority`
   values — `Authorship` itself implements **no** ordering, §2.2 note 2/§2.3 item 2 — and the winner's whole
   `Authorship` is then selected, item 3)**. The caller's presented `authorship` argument
   does **not** set it.
3. **The `source` component of the merged `Authorship` is pinned too, because the `max` is only defined over the
   ordered component:** the merged provenance is the **`Authorship` of the highest-authority member**, taken
   **whole** (`source` and `authority` from the **same** member's `Authorship`). Ties are broken
   **deterministically by first appearance in `fact_keys`** — so the result is a **function of the inputs and
   their order**, never of map iteration order.
4. **Where it is computed:** in `merge_facts` (`src/store/mod.rs:4680-4782`), after the merged fact set is
   gathered (`:4711`) and **before** the merged `Fact` literal at `:4736-4743`, which gains
   `authorship: <the pinned value>`. The value is persisted with the row (`:4750-4756`) and returned.
5. **A merge by a lower-authority caller cannot downgrade a human record** — the invariant the user's ruling
   states in its own words (`R-C`'s reason clause). §7's `P-IM-35` is its property.
6. **The union-citation / `updated_at` / minimum-citation behaviour is UNCHANGED** (`:4719-4734`): the merge
   still unions citations deduped by first appearance, still refreshes `updated_at` (`iso_now()`), still refuses
   an empty citation set with `ValidationError("fact requires at least one citation")`, and still returns
   `ConflictError` on conflicting values with no resolution (`:4714-4718`). `authorship` joins the record; it
   changes no other clause.
7. **What this rule does NOT do:** it does not compare against the **caller's** authority, does not refuse a
   lower-authority merge (that is the future lock, §2.3), and does not journal differently.
8. **The NON-canonical members are UNCHANGED — their `Fact.authorship` is neither re-stamped, nor removed, nor
   touched.** ***(A1 REMAND ROUND 1, 2026-09-22 — NOTE 16, PINNED BECAUSE IT WAS UNMENTIONED: the sentence above
   is the new pin; before it, this section said nothing about the rows named by `fact_keys` other than the
   canonical. **The measured basis, so the pin is not a preference:** `merge_facts` writes **one** row — the
   canonical key — via `fact_store…entry(wiki_id…).insert(options.canonical_key.clone(), merged.clone())`
   (`src/store/mod.rs:4750-4756`), restores that **one** key's pre-image on failure (`:4768-4779`), and its only
   whole-set use of the merged members is a **read** (`merged_facts`, `:4711`, read at `:4714` and `:4721` for the
   conflict check and the citation union) — no removal, no rewrite, no reinsertion of a non-canonical key appears
   anywhere in the mutation. The canonical's `Fact` is **replaced whole**, so its `authorship` is the R-C `max`
   (§4.2 items 2/3); each non-canonical row keeps **the `Authorship` it was created with**, verbatim, and
   `get_fact` on that key still returns it. **Why re-stamping is refused:** pushing the `max` onto the
   non-canonical members would record a provenance the engine never received for those records (the fabrication
   door §4.3 item 3 and §3 note 4 close elsewhere). **Why removal is refused:** §4.2.9 `mergeFacts` merges
   *duplicate* fact keys into the canonical's record and does not delete the others (`docs/specs/gnosis.md`
   `:463-466`: the canonical keeps the value, the **union of citations becomes the canonical's**), and no landed
   test asserts a non-canonical row's disappearance after a merge. **The observable a TestWriter can derive:**
   after a merge, `get_fact(non_canonical_key).authorship` equals the value that row's `create_fact` presented —
   for every member, independently of the ranks in the set.**)***

9. **A `canonical_key` that is NOT a member of `fact_keys` is refused by a pre-write validation of its own — it records
   no provenance and moves nothing, and its consequence is the failed-merge pre-image item 6 pins.** ***(A1 REMAND
   ROUND 4, 2026-09-22 — NOTE 17, PINNED BECAUSE IT WAS UNMENTIONED: a blind fixture presented a `canonical_key` **not
   among `fact_keys`** and the engine refused it with `ValidationError("canonicalKey must be among factKeys")` — a
   landed behaviour no in-force cell pinned, because item 2 above states the `max` over `fact_keys` and its parenthetical
   (*"the canonical included"*) only **implies** the canonical is a member. This clause is the cell the blind set could
   not derive.)***
   - **(a) The rule, matching the landed code exactly** (re-read this pass; the clause is named so the citation survives
     a line move, §13 note 1's rule): in `merge_facts` (`src/store/mod.rs:4958`) the **empty-`fact_keys` guard fires
     FIRST** — `fact_keys.is_empty()` ⇒ `StoreError::ValidationError("factKeys must be non-empty")` (`:4971-4975`) — and
     then `!fact_keys.contains(&options.canonical_key)` ⇒ **`StoreError::ValidationError("canonicalKey must be among
     factKeys")`** (`:4976-4980`). **So for `fact_keys == []` the diagnostic is `factKeys must be non-empty`, never the
     membership one** — the order is landed, and a TestWriter must pick the expected message with it. ***(A2 REMAND
     ROUND 1, 2026-09-22 — A STALE `file:line` PAIR INHERITED FROM THIS CELL, REPAIRED IN PLACE: the two spans this
     item printed, kept verbatim above as its dated record, were **`:4971-4975`** and **`:4976-4980`**. **In force, by
     CONTENT — the landed positions are `src/store/mod.rs:4984-4988`** (the empty-`fact_keys` guard:
     `fact_keys.is_empty()` ⇒ `StoreError::ValidationError("factKeys must be non-empty".into())`) **and
     `:4989-4993`** (the membership guard: `!fact_keys.contains(&options.canonical_key)` ⇒
     `StoreError::ValidationError("canonicalKey must be among factKeys".into())`). **The superseded pair resolved to
     the `fn merge_facts` signature and its comment block** (`:4971` the `async fn merge_facts(` line, `:4977-4982` the
     *"the parameter is REQUIRED and consumed … deliberately not read"* comment) — i.e. to **real, unrelated code**,
     which is exactly why the citation was invisible from the outside. **Rule stated for this cell and for every
     citation in this file: a `file:line` into a live file resolves BY CONTENT, NEVER BY POSITION** — the clause name
     (*the empty-`fact_keys` guard*, *the membership guard*) is the anchor, and the numbers are its measured
     position. **No clause, count, pin, form or register row of this file moves by this repair; it changes two
     citations and nothing else.** **The downstream cross-walk cell of §13 that repeats the same pair is NOT edited
     here (out of the repair's scope) and is flagged for the owner.***)***
   - **(b) "Before anything is written" is the load-bearing half, and it is measurable:** both refusals return **before**
     the `fact_store` read guard (`:4981`), before the unknown-wiki refusal (`:4982-4984`, `"no facts exist in this
     wiki"`), before the unknown-key `DocumentNotFound` loop (`:4988-4992`), before the merged `Fact` literal
     (`:5043-5051`), before the **single** `insert` of the canonical key (`:5058-5064`) and before
     `commit_locked("merge_facts", …)` (`:5065-5074`). **Consequences, stated so a TestWriter can derive all of them:**
     a refused call **records NO provenance** (the caller still presents the argument — it is a required parameter,
     §3 — and it is consumed only as `let _ = _authorship;`, `:4970`, never set on any record: items 2/3/7, §3 note 3),
     **moves NO revision and appends NO journal entry** (no `commit_locked` is reached), and **leaves the pre-image
     intact** — **item 6's failed-merge consequence, named here as the effect of this refusal:** the canonical row's
     `Authorship` after the refusal is exactly the value it carried before the call (the landed `previous`/rollback pair
     is `:5058-5088`, F-6's *"nothing moved"*), and **no member's `authorship` is touched** (item 8).
   - **(c) The fail-state class is NOT new, and §2.4's reservation is unmoved:** the refusal reuses the landed
     `StoreError::ValidationError(String)` — **no new variant, no new `wire_code()` arm, no `code_table()` row and no
     §11 row** (§2.4 items 1-5). The landed message is a `String` payload, not a wire code (§2.4 item 3).
   - **(d) What this clause does NOT do:** it adds no refusal the tree lacks, arbitrates no authority (§2.3 item 4,
     §3 note 3), and leaves items 1-8 unmoved — it states what the landed surface already does, so the red set can
     assert it **without reading `src/`**.

### 4.3 `re_derive_community` writes NO summary today ⇒ it writes NO authorship, and the contract says so

1. **Measured this pass:** `re_derive_community` (`src/store/mod.rs:5356-5405`) reads the community
   (`:5363-5369`), flips `community_states[community_id] = CommunityState::Fresh` (`:5379-5382`), commits
   (`:5383-5392`), and returns the **community record it read** (`:5404`). **It never writes
   `community.summary`** — automatic summary derivation is PARKED (F4; the trait declaration says so at
   `:1665-1668`: *"Automatic summary derivation is PARKED (F4), so re-derive = clear the `STALE` flag"*).
2. **The rule: `re_derive_community` takes NO `authorship` parameter and writes NO `Community.authorship`.**
   It is a **state-annotation** operation (the `state_annotations` class, `:1878`), not an authorship-bearing
   write: it authors no content, so it records no author. The community's existing `authorship` is
   **preserved verbatim** — the returned `Community` carries the same `authorship` it carried before the call.
3. **This is an explicit contract clause because its omission is the fabrication door**: a reader could otherwise
   assume "any write to a community sets its authorship", and an Implementer could plausibly stamp the
   re-derivation with the caller's rank. **It must not.** A future unit that lands automatic summary generation
   (`F4`) must come back to this clause with its own decision, because *then* the engine authors text.
4. **The same reasoning covers `set_reference_state`** (`:1515`/`:4378`): it is not one of the seven surfaces,
   writes no carrier, and takes no `authorship`. The four §4.2.8.1 override surfaces this unit does **not**
   cover (`setReferenceState`, and the named `declareSegment`/`addTriple`) are `A2`'s scope question, not
   `A1`'s; `A1` **adds no authorship to any of them and states that here so no reader assumes otherwise.**

---

## 5. The durability consequence (the user's R-B) — `FORMAT_VERSION 1 ⇒ 2`, and the unit **REFUSES**, it does not migrate

**Authority.** `gr8-enrich-and-shell-auth-review.md` §POST-RECORD UPDATE 1 **R-B** (*"**BUMP THE FORMAT VERSION —
refuse/migrate old artifacts; NO silent provenance.**"*, with the spec required to *"state which of the two the
unit does, with the diagnostic"*) + STAGE 4 correction 5, which re-derived the path and pinned **REFUSE, no
migration**.

### 5.1 The persisted-corpus addition

1. **`authorship` joins the persisted corpus** in all three carriers (§2.1): `Community.authorship` and
   `Fact.authorship` ride inside the already-persisted `Corpus.communities` (`src/store/durable.rs:431`) and
   `Corpus.facts` (`:433`); the third carrier joins as the **new** `Corpus.entity_authorship` term beside
   `Corpus.entity_resolution` (`:435`).
2. **The full-corpus write is the round-trip guarantee.** Every durable commit gathers the **whole** authoritative
   snapshot (`Snapshot::gather_snapshot`, `src/store/durable.rs:704-770`, which builds the `Corpus { … }` literal
   at `:755-767`), and `Store::from_corpus` restores it (the `entity_resolution` restore loop at `:1597-1605` is
   the exact shape the new term follows). **So the same-unit set includes both halves of the corpus pair** — the
   writer's `Corpus` literal and the reader's restore loop — plus the `entity_authorship` **gather** step beside
   the `entity_resolution` gather (`:745-751`). A half-landed pair would compile only if one side defaulted,
   which §5.3 forbids.
3. **The derived cache is NOT a carrier.** `authorship` is authoritative state and belongs to the **authoritative
   artifact** only; it must **not** be added to the derived cache's shape (`DerivedVectorEntry` and the derived
   artifact's payload). The derived cache degrades to the existing **M-1 ⇒ rebuild** class (a cache key/index
   mismatch costs a rebuild at the next boot — *"best-effort: a cache write failure costs a rebuild at the next
   boot, never a failed commit"*, `src/store/durable.rs:772-779`), **never a boot refusal**.
4. **The first-boot path stays valid.** `open_store`'s absent-path branch writes a **fresh** artifact from
   `Corpus::default()` (`src/store/durable.rs:1219-1238`). The new `Corpus` term is therefore a `Vec` with
   `Default` (via the struct's `#[derive(…, Default)]` at `:414`) so that path keeps compiling and a fresh v2
   artifact is written with an empty `entity_authorship` — **and note the distinction §5.3 pins: the *corpus
   term* has a default because the struct derives `Default`; the *values it will ever hold* come from the
   parameter, and the persisted `authorship` field has no serde default.**

### 5.2 `FORMAT_VERSION 1 ⇒ 2` and the pinned behaviour: **REFUSE, NOT MIGRATE**

1. **`src/store/durable.rs:268` (`const FORMAT_VERSION: u32 = 1;`) becomes `2`** in the same unit. The version is
   written into the artifact header by `header()` (`:288-295`, the `FORMAT_VERSION.to_string()` write at `:292`).
2. **The pinned behaviour is REFUSE. `A1` pins NO migration of a v1 artifact.** A v1 artifact is **refused by the
   existing recover-or-refuse path**, and the refusal is **not** softened into a degraded boot, a rebuild, or a
   silent read.
3. **The exact diagnostic path** (measured this pass, every hop read):
   - `parse_header` (`:299-327`) compares the artifact's version to `FORMAT_VERSION` and, on mismatch, returns
     at **`:320-325`**: `OpenError::FormatMismatch { found, expected }` (`:187`).
   - `load_corpus` propagates it (`:1455-1456`).
   - `open_store` propagates it (`:1214-1218`, the `load_corpus(&bytes)?` hop at `:1216`).
   - `main` (`src/bin/gnosis_server.rs:893-899`) matches the `Err` and exits: **`std::process::exit(1)`**
     printing `eprintln!("gnosis-server: the durable store could not be opened: {e}")` — where `{e}` is
     `OpenError`'s `Display` (`:192-204`, the `FormatMismatch` arm at `:197-200`):
     **`store format version {found} is not the expected version {expected}`**.
   - **The exit happens BEFORE the loopback bind** (`src/bin/gnosis_server.rs:1012-1015`):
     **no listener, no HTTP status, no port served.** That is `§2.5`/`F-7`'s pinned sequence and the
     `R-L6`/`open_store` precedent.
4. **The user-visible behaviour, stated once, so nothing infers it:** *a store written by the previous build
   (v1) is refused with a non-zero exit and the diagnostic above; it is never read, never partially read, and
   never migrated.*
5. **`tests/dd1_durable_store_conformance.rs:580-615` stays GREEN — verified, and here is why.** The F-2 test
   (`f2_format_version_mismatch_fails_closed`) **does not read `FORMAT_VERSION`**: it rewrites the **first**
   decimal digit run in the artifact's bytes to `b'7'` (`:596-602`, `next[b] = b'7'`), then asserts
   `Err(FormatMismatch { found, expected })` **with `found != expected`** (`:605-608`), tolerating
   `Err(Corrupt(_))` as the same fail-closed class (`:609-612`), and `panic!`s on any `Ok` (`:613`). Post-bump the
   artifact's header reads `2`, the rewrite makes it `7`, `expected` is `2`, and `found != expected` still holds
   **by construction** — the assertion is version-agnostic. **This is the check the unit must re-run; a red here
   would mean the rewrite had found no `1..=9` byte or the refusal had been softened.**

### 5.3 The serde cell — **`authorship` carries NO `#[serde(default)]`** (verbatim obligation)

1. **Neither `Community.authorship`, nor `Fact.authorship`, nor `Corpus.entity_authorship` may carry
   `#[serde(default)]`** (nor may the `Authorship`/`Authority`/`AuthorshipSource` types carry
   `#[serde(default)]` on any inner field).
2. **Why, in the gate record's own terms, and it belongs in this cell:** *"else a hand-edited v2 artifact
   silently mints empty provenance"* (`gr8-enrich-and-shell-auth-review.md` STAGE 4 correction 5). Concretely: a
   v2 artifact with the `authorship` key **removed by hand** would deserialize into a defaulted value and the
   engine would serve a record whose provenance it never recorded — the fabricated-provenance hole, reopened
   through the file system. With **no** default, the same artifact is a **`serde_json` parse error**, which
   `load_corpus` maps to **`OpenError::Corrupt(...)`** (`:1457-1458`) — the same fail-closed family as `F-2`.
   **Fail closed; never mint.**
3. **The `Default` that IS required lives on the corpus term's TYPE, not on the field's serde:** `Corpus`
   derives `Default` (`:414`) and `open_store`'s first-boot branch uses `Corpus::default()`
   (`:1219-1238`) — so the new term must be a type whose `Default` is the **honest empty** (`Vec::new()`), which
   is what a **fresh** store genuinely holds. This is not a serde default and mints nothing: no *record* is
   produced by it, only an empty map. **State both halves in the same cell so a reader cannot trade one for the
   other.**
4. **No `#[serde(rename)]`, no `#[serde(rename_all = "camelCase")]` on any of the three types.** Every other
   store-surface type in `src/store/mod.rs` serializes its field names as-is (the only two `rename_all =
   "camelCase"` sites in the crate are the wire files `src/wire/status.rs:13` and `src/wire/envelope.rs:13`), and
   `authorship` is **not wire-visible** in `A1` (§1). The persisted key is therefore **`authorship`**, and the
   inner keys are **`source`** and **`authority`** with the variant names as written
   (`Human`/`Agent`/`LlmHost`/`System`; `System`/`Agent`/`LlmHost`/`HumanJunior`/`HumanSenior`) — pinned so the
   golden-free round-trip test has an exact expectation.

---

## 6. The same-unit edit list (named so the TestWriter and the Implementer cannot miss it)

**Measured this pass; every count and every `file:line` below reproduces from its own terms.**

### 6.1 `src/` — production (**thirteen rows**: the nine record/impl sites, the `resolve_entities` sidecar site (row 13), the corpus pair and the version bump) ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 2(i)/(ii): the heading read *"twelve sites: nine record/impl sites, the corpus pair and the version bump"*; row **13** is added below because the list named no `resolve_entities` site at all, and the heading's count is corrected with it — **13 numbered rows**, of which rows 9 and 10 are the corpus pair and the version bump.**)*** ***(A1 REMAND ROUND 2, 2026-09-22 — MUST-FIX: the count moves **13 ⇒ 14** because **row 14** is added below (the `durable-store-spec.md` marker cells — an existing file this unit's landing touches, the cells UNWRITTEN); **the heading's own "thirteen rows" is kept verbatim above as the superseded count's record**, and rows 1–13 with their `file:line` anchors are unmoved.**)***

| # | site | `file:line` | what `A1` does |
| --- | --- | --- | --- |
| 1 | the §4.3 frozen-`Fact` comment cell (**cell (a)** — the *"§4.3 — Fact/citation tracking surface types"* block; §2.1 note 2) | `src/store/mod.rs:449-454` (marker `:456-464`) ***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-3(a), THE CITATION RE-ANCHORED BY CLAUSE AS WELL AS BY LINE: this cell read `src/store/mod.rs:399-401`, which resolves to `TripleDirection::In/Both` in today's tree; the superseded position is kept verbatim as this row's dated record, and the in-force anchor is the §4.3 fact/citation surface-types block at `:449-454`.***)*** | **amend in place with a dated marker** (§2.1 note 2) |
| 2 | the §4.3 impl-family frozen-`Fact` comment cell (**cell (b)** — the *"§4.3 — fact/citation surface (GREEN)"* block; §2.1 note 2) | `src/store/mod.rs:5162-5167` (marker `:5168-5173`) ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — THIS ROW'S POSITIONS ARE STALE AND ARE KEPT VERBATIM AS THE ROW'S DATED RECORD; §2.1 note 2 carries the same correction.*** **In force, re-read this pass: `:5206-5212`** (header `:5206`, the prohibition at `:5208`), **its `A1 AMENDMENT` marker `:5214-5219`** — the block sits below `create_fact`'s end and immediately above `list_facts` (`:5222`), so **`:5162-5167` resolves to the `create_fact` `Fact` literal in the landed tree**, a **44**-line drift. **Cell (a)'s pair in row 1 is correct as printed.***)*** ***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-3(a), THE CITATION RE-ANCHORED BY CLAUSE AS WELL AS BY LINE: this cell read `src/store/mod.rs:4893-4901`, which resolves to the `merge_facts` signature in today's tree; the superseded position is kept verbatim as this row's dated record, and the in-force anchor is the §4.3 fact/citation **impl-family** block at `:5162-5167`.***)*** | **amend in place with a dated marker** (§2.1 note 2) |
| 3 | `DeclareCommunityOptions`-building `Community` literal | `src/store/mod.rs:4261-4266` | set `authorship: authorship.clone()` |
| 4 | `merge_facts`' merged `Fact` literal | `src/store/mod.rs:4736-4743` | set the **R-C** `max` value (§4.2) |
| 5 | `create_fact`'s `Fact` literal | `src/store/mod.rs:4856-4863` | set the presented `authorship` |
| 6 | the **fifth production site** (the architecture stage missed it; STAGE 4 correction 3): `update_fact`'s **in-place** mutation | `src/store/mod.rs:5024` (`existing.value = …`) | **also set `existing.authorship`** (the pre-image at `:5023` covers it automatically) |
| 7 | `propose_candidate_fact`'s `Fact` literal | `src/store/mod.rs:5139-5147` | set the presented `authorship` |
| 8 | `CommunityContext { … }` — a **read-only** fusion | `src/store/mod.rs:5707-5713` | **propagate or exclude — this unit pins EXCLUDE** (§6.1 note 1) |
| 9 | the `Corpus` literal in `Snapshot::gather_snapshot` + its gather step + `Store::from_corpus`'s restore loop | `src/store/durable.rs:745-751`, `:755-767`, `:1597-1605` | add the `entity_authorship` term on all three sides (§5.1) |
| 10 | `const FORMAT_VERSION` | `src/store/durable.rs:268` (written at `:292`) | `1 ⇒ 2` (§5.2) |
| 11 | the `Store` field + its init + the trait/impl accessor | `src/store/mod.rs:1882` (beside `entity_resolution`), `:2037` (the `Store::new()` init), declaration at `:1538`, impl at `:4672` | add `entity_authorship` + the accessor (§2.1/§2.5) |
| 12 | the three new types + the seven trait declarations + the seven impls + the **three** `lib.rs` re-exports ***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-2, THE COUNT CORRECTED IN PLACE: this row read *"the two `lib.rs` re-exports"*, and the superseded *"two"* is kept verbatim here as its dated record. **In force: the landed tree re-exports THREE names** — `Authority`, `Authorship`, `AuthorshipSource`, all three on the one `pub use self::store::{ … }` list at `src/lib.rs:133-134` (the `A1` marker's own three names at `:127-132`, §2.2, §1 item 2) — so **2 ⇒ 3** is the corrected figure and §13's census carries it as a row of its own.***)*** | `src/store/mod.rs:1317 ff.` / `src/lib.rs:126-140` | add the types, the parameter on both halves, the re-exports |
| 13 | **`resolve_entities`' `entity_authorship` write + its own per-key pre-image + the guard-release-before-commit rule + the prior-canonical transition rule** ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — THE SIX ANCHORS IN THIS ROW ARE PRE-LANDING POSITIONS AND ARE KEPT VERBATIM AS THE ROW'S DATED RECORD; **in force, resolved by clause and re-derived this pass:** the `entity_resolution` write guard `:4736`; the path-compression/flip loop (which makes a prior canonical an alias) `:4757-4802`; the guard-release comment + `drop(map);` `:4815-4820`; `commit_locked("resolve_entities", …)` `:4875`; the H-2 rollback loops `:4880-4922` (the `entity_authorship` compare-and-set at **`:4909`**, the gate-4 MUST-FIX defect's site); `Ok(ResolutionResult { … })` `:4923-4927`; and the second sidecar's own record/rollback block `:4821-4874`/`:4899-4919`. §13 note 2 carries the whole cross-walk. No clause, count or pin of this row moves.***)*** ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 2(i) and 2(ii), ADDED BECAUSE THE TWELVE-SITE LIST ABOVE NAMED NO `resolve_entities` SITE AT ALL)*** | `src/store/mod.rs:4559` (`let mut map = self.entity_resolution.write()…`, the guard to pair), `:4604-4624` (path compression / the flip that makes a prior canonical an alias), `:4638-4643` (`drop(map)` — the landed guard-release rule), `:4644` (`commit_locked("resolve_entities", …)`), `:4649-4662` (the H-2 rollback loop), `:4665-4669` (`Ok(ResolutionResult { … })`) | write `entity_authorship[canonical]`, record the second per-key pre-image (§4.1 item 4), **drop the `entity_authorship` write guard BEFORE `commit_locked` and never hold it into the commit** (§6.1 note 4), and **remove the prior canonical's entry** when this call makes it an alias (§2.5 item 2) |
| 14 | **the `durable-store-spec.md` marker cells** ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — THE *"UNWRITTEN … owed by that pass"* STATUS BELOW IS SUPERSEDED IN FACT AND IS KEPT VERBATIM AS THIS ROW'S DATED RECORD. **In force: the five cells are LANDED** — each names `Corpus.entity_authorship` with its own dated `(A1 LANDING, 2026-09-22 …)` marker, and **a literal-token sweep of `docs/specs/durable-store-spec.md` for `entity_authorship` returns exactly 5 matching lines in 5 cells**, re-derived this pass (`:164`, `:188`, `:224`, `:2523`, `:1799`; the pre-landing anchor `:189` is now `:188`, the insertion landing inside that clause). **The `ZERO matches today` sentence in this row is the pre-landing measurement and is superseded**; the obligation it names is discharged. No other term of the row moves.***)*** ***(A1 REMAND ROUND 2, 2026-09-22 — MUST-FIX, ROW ADDED BECAUSE ROW 13 WAS THE LIST'S LAST AND IT NAMED NO `durable-store-spec.md` CELL; the heading's count moves with it, 13 ⇒ **14 numbered rows**.)*** — **an EXISTING FILE this unit's LANDING touches, and the cells are UNWRITTEN (owed by that pass, not by this spec pass)** | `docs/specs/durable-store-spec.md:164` (F-1's **§2.1 class table**, the `AUTHORITATIVE — must survive` row: it names `entity_resolution` at `:1617` and **not** the new cell) · `:189` (**§2.2's pinned recovery invariant**, *"same entity-resolution map … and the same `epoch`"* — `P-IM-20`'s observable) · `:224` (**§2.3's corpus clause**, *"the **`entity_resolution`** map; the **`known_nodes`** sets …"*) · `:2523` (**§8A.1's `F-1` cell**, *"WHAT IS PERSISTED"*) · `:1799` (**`P-IM-20`'s own invariant cell**, which lists `state_annotations`, `entity_resolution`, `known_nodes` and **not** the new term) | at **landing**: add the **new corpus term** `Corpus.entity_authorship` to each cell's **persisted-state enumeration** (as the second sidecar beside `Corpus.entity_resolution`, restoring its `authorship` into the `entity_authorship` map), and add it to `:2523`'s **§2.1 class-table + §2.3 corpus-clause citation** (the cell cites *"**§2.1**'s class table … + **§2.3**'s corpus clause"*, so both must carry the list if they are to name the term) — **with a dated in-place marker per cell, the five `file:line` anchors above kept verbatim as each cell's record.** **A sweep of that file for the token `entity_authorship` returns ZERO matches today** (measured this pass: the token occurs nowhere in `durable-store-spec.md`), which is the measured basis of this row. **What this row does NOT do: it edits nothing** — the `durable-store-spec.md` edits are the **landing** pass's (the unit's own same-unit edits); this spec pass is docs-only and **names the obligation with its pending status** (§6.1 note 3(a) and §10 note 1 carry the same reading). **No register figure moves:** rows 14 (not 13) in this table, and §7's **7** rows, the caps `60/60/60/65/65/70/20`, `Σ 400 ≤ 400` and the tally `IM 5 · SM 1 · TP 1` are all unmoved. |

**§6.1 note 1 — `CommunityContext` is EXCLUDED, and the reason is this unit's own rule.** `CommunityContext`
(`src/store/mod.rs:276-282`) is documented as *"a **read-only** fusion … All fields are **verbatim** from the
stored records — no derivation, no generation, no mutation"*, and it is F4's `get_community_context` return shape
(`§7.5 F4-COMMUNITY-RETRIEVAL`). **`A1` pins EXCLUDE**: `CommunityContext` gains no `authorship` field. Reasons,
in order: (a) adding it would change an F4-frozen **read** return shape, which `A1` has no authority to change;
(b) it is not a carrier (§2.1) and nothing in the register needs it; (c) `get_community_context` is a **read**
with no authorship parameter and therefore no value to place there; (d) the literal at `:5707` is named in the
gate record *as a site to decide* (*"propagate-or-exclude"*), so the decision must be **explicit** — and a
consumer that wants the provenance reads it from `get_community` (§10 clause 4). **If `A2` (which routes this
surface) wants it propagated, `A2` owns that amendment with its own same-unit set.**

**§6.1 note 2 — no `src/` call site passes `authorship` yet, because no route exists.** A sweep of `src/` for
the seven call spellings returns **zero** hits outside `src/store/mod.rs`'s definition sites (measured), so the
only production edits are the definition/impl/corpus sites above. The `[[bin]]` never calls any of the seven.

**§6.1 note 3 — THIS PASS WROTE NONE OF THE SITES ABOVE.** The table is the **Implementer's** work list, stated
here because the gate record's own condition is that the implementer *"cannot miss it"*. Every edit above owes a
**dated in-place marker** where it supersedes existing text (the two frozen-`Fact` comment cells — **cell (a)** and
**cell (b)** of §2.1 note 2 and of §6.1 rows 1/2, whose in-force anchors are `:449-454` and `:5206-5212` ***(PROOFREADER gate (A1), 2026-09-22 — the second anchor read `:5162-5167`, which resolves to the `create_fact` `Fact` literal in the landed tree; the block is `:5206-5212`, marker `:5214-5219`. §2.1 note 2 and §6.1 row 2 carry the same correction.***)*** ***(SUPERVISOR / TRACKER gate (A1), 2026-09-22 — THE FOUR ANCHORS IN THIS CROSS-WALK ARE NOW `+13` IN FACT, RECORDED HERE RATHER THAN ABSORBED SILENTLY: the gate-8 doc-review fix to the `Fact`-amendment comment at `src/store/mod.rs:366-383` (a comment-only correction that keeps the superseded `:399-401` anchor verbatim and replaces the drifted numeric anchor with the clause) inserted **13 `///` lines**, so the §4.3 fact/citation **surface-types** cell is now header `:463` / prohibition `:467` / marker `:469-477`, and the §4.3 **impl-family / GREEN** cell is now header `:5219` / prohibition `:5221-5222` / marker `:5227-5232` — each printed anchor above `**+13**`. **The in-force rule is the one this file already states (§13 note 1): a `file:line` into a live file is resolved BY CONTENT, never by position; the printed numbers stay verbatim as this cell's dated record. No other figure moves.***)***
***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-3(a): this parenthetical cited them as *":399-401` and `:4893-4901"*, the two **superseded** positions §2.1 note 2 and §6.1 rows 1/2 keep as their dated record; the two positions resolve elsewhere in today's tree and the cells are cited **by clause** in force.***)*** in particular), and **this spec pass edited no existing file** — it authored one new file
(this one) and records the `engine-wire-contract.md` §14.3 cell as a **same-unit obligation** (§10 note 1). ***(A1
REMAND ROUND 1, 2026-09-22 — MUST-FIX 6, THE "NO EXISTING FILE WAS EDITED" CLAUSE RECONCILED TO THE LANDED
APPENDIX, AND MUST-FIX 2(iii): two clauses of this note were FALSE of, or silent about, the tree this remand
measured.*** **(a) The no-edit clause names §14.3's edit.** The sentence *"this spec pass edited no existing
file"* was true of the pass that **authored** this file, and it is superseded as a statement about the tree: the
**parallel pass landed the consumer appendix INSIDE the existing file `docs/specs/engine-wire-contract.md`** as
its new subsection **`§14.3`** (`:2015`, dated 2026-09-22 — **that is an edit to an existing file**, the one this
unit owns; §10 note 1 carries the dated APPENDIX LANDED marker and the pre-insertion/post-insertion anchors).
**The in-force reading: this unit's ONLY existing-file edit is the `engine-wire-contract.md` §14.3 insertion, and
it is LANDED** ***(A1 REMAND ROUND 2, 2026-09-22 — MUST-FIX, THIS "ONLY" CLAUSE IS FALSE AS WRITTEN AND IS QUALIFIED IN PLACE: an "only" clause must name EVERY existing file the unit's landing touches, and the landing touches **two**. **The measured basis:** `docs/specs/durable-store-spec.md`'s persisted/restored-state cells do not name the unit's new `Corpus.entity_authorship` term (`:164` F-1's §2.1 class-table row, `:189` §2.2's pinned recovery invariant, `:224` §2.3's corpus clause, `:2523` §8A.1's `F-1` cell, `:1799` `P-IM-20`'s own invariant cell — each read this pass, each verified to omit the term, and **a sweep of that file for the token `entity_authorship` returns ZERO matches today**), so **that file's §8A.1 `F-1` cell is a second, independent location of this gap and the landing pass owes a correction there too** (this pass read F-1 for the omitted corpus term; whether that cell additionally carries an "only existing-file edit" phrasing is **a landing-pass check named as an obligation, not a claim made here**) — recorded as **a pending obligation on that cell (row 14's own cell text names it)**, so it is not re-filed a third time. **In force, the whole list: (i) `docs/specs/engine-wire-contract.md` §14.3 — LANDED; (ii) `docs/specs/durable-store-spec.md` — five marker cells OWED by this unit's LANDING pass (row 14), UNWRITTEN.** ***This spec pass edits NEITHER: it names the obligations with their pending status.*** **Nothing else about this note moves:** every `src/`/`tests/` site in §6.1/§6.2 remains UNWRITTEN (the Implementer's list) and no tracker was written.***)***; every `src/`/`tests/` site in §6.1/§6.2 remains UNWRITTEN (the Implementer's list), and no tracker
was written.*** **(b) `update_community_summary`'s in-place site is named, in the same class as `update_fact`'s.**
***(MUST-FIX 2(iii).)*** `src/store/mod.rs:4358` is `community.summary = summary.to_string();` — an **in-place
field assignment on a borrowed record inside the communities write guard** (`:4351-4354` obtains it via
`guard.get_mut`), exactly the shape of `update_fact`'s `existing.value = …` at `:5024` (row 6). **Its
`authorship` half is therefore also an in-place assignment**, and its pre-image needs no new mechanism: the
mutation already clones the whole record at **`:4357`** (`let previous = community.clone();`, the GATE-4 finding-5
pre-image) and restores that clone on a failed commit at **`:4368-4372`**, so the clone covers the authored field
automatically — the same reason row 6's pre-image at `:5023` covers `update_fact`. **What the Implementer owes
here and nowhere else:** set `community.authorship` in the same mutation (the surface overwrites it verbatim
per §3 note 4), and **write no new pre-image code**.

**§6.1 note 4 — the GUARD-RELEASE-BEFORE-COMMIT rule, pinned explicitly (a DEADLOCK hazard, not a style rule).**
***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 2(ii).)*** The tree already documents this discipline for the
**first** sidecar — *"D-D1 §2.4.1: the durability edge is taken LAST, and it re-reads the `entity_resolution`
sidecar — so the mapping's own write guard is released *before* the commit (holding it would make the commit's
read block on this thread forever: the same self-held-lock defect the per-shard `locked` hand-off exists to
avoid)"*, `src/store/mod.rs:4638-4642`, with the operative `drop(map);` at **`:4643`** — and `gather_snapshot`
**reads** that sidecar at `src/store/durable.rs:745-751`. **Post-`A1` `gather_snapshot`'s `Corpus` literal gains
the `entity_authorship` gather term (§5.1 item 2), so it will read the SECOND sidecar too — and the same rule
therefore binds the second guard:** the `entity_authorship` write guard must be **acquired after** the
`entity_resolution` guard and **released before** `commit_locked("resolve_entities", …)` is called, i.e. in the
same `drop` region as the landed `:4643`. **If it is held into the commit, `resolve_entities` self-deadlocks on
the second sidecar exactly as the first would have** (a `std::sync::RwLock` write guard held by the thread that
then takes its read lock). **Pinned lock-order, stated once:** `entity_resolution` → `entity_authorship` →
(`commit`/`gather`, read-only, both guards released) — the unit's own extension of the uniform
`reference_lock → shard → fact_store` order, and the rollback path re-takes both guards **after** the failed
commit in that same order. **Does any PRE-EXISTING guard-order cell move? NO** — this is a **new** sidecar
entering an **existing** read set (`gather_snapshot`'s), so the discipline is reused, not amended; nothing in
`durable-store-spec.md` §2.4.1, `src/store/mod.rs:4638-4643`'s comment, or any landed test's lock-order
expectation is re-worded by `A1`, and the TestWriter's round-trip row can assert the mutation **returns**
(a deadlock would hang rather than fail, which is why the rule is stated as a contract clause and not left to the
Implementer's inference).

### 6.2 `tests/` — the call-site argument set (**223 edits; the honest red set is a compile-error set**) ***(A1 REMAND ROUND 1, 2026-09-22: the heading read *"**~230 edits**"*; the measured figure this section goes on to state is **223**, and §8.1 now cites the same number, so the heading is aligned with the measured total.**)***

**Measured this pass, and stated so it reproduces from its own terms:** a single `tests/` sweep for the seven
call spellings returns **223** total call sites (the sweep was capped at 250 and returned **223**, so the figure
is the sweep's own total and not a truncation), against **0** in `src/`. **`props_facts.rs` leads the set by
COUNT (44) and `facts_integration.rs` leads it by RATIO (39 of its own calls)** ***(A1 REMAND ROUND 1,
2026-09-22 — MUST-FIX 5, A CLAIM FALSE OF THE TREE: the wording this cell carried, kept verbatim as its dated
record, read *"**`facts_integration.rs` is the densest** (`create_fact`/`update_fact`/`propose_candidate_fact`
dominate it), and **the two `blind_*` files plus `props_facts.rs`/`facts_integration.rs` are all in the set**
(the architecture stage's eight-file list missed them — STAGE 4 correction 4)."* **Both halves were wrong:**
(a) the density claim inverted the reviewer-measured counts below (`props_facts.rs` **44** > `facts_integration.rs`
**39** by count; the ratio claim is the honest way to state what was meant); and (b) **no `tests/blind_*.rs` file
calls any of the seven surfaces** — a sweep for the seven call spellings in `tests/blind_*.rs` returns **zero**
calls; the only occurrence of the names in a blind file is the **string list** `KIND_SET` at
`tests/blind_u4_cursor_paged_reads_greens.rs:625-632` (`"declare_community"`, `"update_community_summary"`,
`"resolve_entities"`, `"merge_facts"`, `"create_fact"`, `"update_fact"`, `"propose_candidate_fact"` as
**names**, not calls), which owes no argument and **must not be edited** — it is a name census, not a call site.)***
The affected `tests/` targets, each of which must move with the signatures (the **eleven** files that carry calls;
no `blind_*` file does):

`facts_integration.rs` · `props_facts.rs` · `props_graph.rs` · `dd1_gate4_host_findings.rs` ·
`consistency_integration.rs` · `graph_integration.rs` · `community_context_integration.rs` ·
`props_consistency.rs` · `props_community_context.rs` · `props_dd1.rs` · `agent_memory_integration.rs`.** *(A1
REMAND ROUND 1, 2026-09-22 — the sentence that followed read *"· **the two `blind_*` files named by STAGE 4
correction 4** (`tests/blind_*_greens.rs` targets)."*; it is superseded in place, and STAGE 4 correction 4's
`blind_*` half is REFUTED with the bytes above. **The eleven-file list is the in-force one.**)*

***(PROOFREADER gate (A1), gate 7, 2026-09-22 — THE `blind_* = 0` CLAUSE ABOVE IS TRUE ONLY OF THE PRE-LANDING TREE AND IS NOW FALSE OF THE LANDED ONE; it is kept verbatim as its dated record, and the in-force reading is stated here.*** **Re-derived this pass, with the instrument named:** a sweep of `tests/` for the seven call spellings (the `.`-anchored method-call form, `grep`-class, matched per line) returns **352** matching lines **after** the landing, of which the **three new `A1` targets contribute 126**: `tests/a1_authorship_provenance_conformance.rs` **58** · `tests/props_a1.rs` **35** (recounted by hand against the spill: the `props_a1` listing is 35 lines) · `tests/blind_a1_authorship_provenance_greens.rs` **39** — so the **eleven** pre-landing targets carry **226** (against the pinned **223**), and the unit's own three new targets carry the rest. **What this means, in terms, and it is the whole reason the clause is marked rather than moved:** the **`223` figure is the PRE-LANDING edit count on the eleven landed targets** (the number of arguments the Implementer owed them, §8 item 1), and it is **not** the post-landing call-site census of the whole `tests/` tree — the two measure different things, which is why the landed total exceeds it. **The re-derivation limit, disclosed rather than papered over:** this docs-only pass can count **post-landing** call sites, not pre-landing edits, so it **cannot reproduce `223` from the landed tree**; the `226` it measures over the same eleven files is **the post-landing reading of the same class** and differs from `223` by **3**, a difference this pass **cannot attribute with the instruments available** (the plausible causes — calls the new targets added to a shared helper, or a call that already carried an extra argument — are named as candidates, not claimed). **No figure moves by this marker:** the `223` stays pinned as the §8.1/§13 red-set figure, the per-file split's `blind_* = 0` stays as the reviewer's pre-landing reading (§6.2 note 0), and the eleven-file list stays the pre-landing list. **`blind_*` is now plainly NOT zero** — `tests/blind_a1_authorship_provenance_greens.rs` is this unit's own blind set and calls all seven surfaces (39 call sites) — so a reader must take the `blind_* = 0` cells as pre-landing records, which is exactly what this marker is for.***

**§6.2 note 0 — the per-file split, now PUBLISHED (replacing this note's "no per-file count" reading).** ***(A1
REMAND ROUND 1, 2026-09-22 — MUST-FIX 5, SECOND HALF.)*** **The superseded wording, kept verbatim as this note's
dated record:** *"why no per-file count is published here (deliberate, and the honest choice). This pass could
measure the **total** (223) reliably but could not, with the instruments available to a docs-only role, verify a
per-file split that **sums back to 223** — so **no per-file number is claimed**. The total is the figure the
contract needs, and it is the one that reproduces. **The per-file split is a TestWriter deliverable**: the red set
is a **compile-error set**, so the compiler enumerates the sites precisely and no stale census can pass silently
(§8.1)."* **The reviewer produced the split that the earlier pass could not, it sums to the measured total, and
this contract adopts it as the counted expectation:** `props_facts` **44** · `facts_integration` **39** ·
`props_graph` **34** · `graph_integration` **27** · `dd1_gate4_host_findings` **18** ·
`props_community_context` **18** · `community_context_integration` **15** · `consistency_integration` **11** ·
`props_consistency` **9** · `agent_memory` **7** · `props_dd1` **1** · **`blind_*` 0** —
`44 + 39 + 34 + 27 + 18 + 18 + 15 + 11 + 9 + 7 + 1 + 0 = 223` ✔ (the same total §6.2's opening measured; the
reviewer's own per-file sweep, `archive/reviews/2026-09-22-a1-spec-gate-round1.md` MUST-FIX 5). **`props_facts`
leads by count and `facts_integration` by ratio** (39 calls inside one target). **What the red set still is:**
a **compile-error set** — the split is the expected shape, the compiler remains the enumerator, and a stale
per-file count cannot pass silently because the missing arguments will not compile. **The twelve rows here are a
census a reviewer can re-check in one sweep; they assert no criterion.** ***(A1 REMAND ROUND 2, 2026-09-22 — NOTE N1, WHAT IS LOAD-BEARING IN THIS NOTE AND WHAT IS A MEASURED READING: round 2 measured that these per-file figures **do not reconcile per-file** with the two option-struct classes — `props_graph` **34** against the **32** its class literals give, and `props_community_context` **18** against its class literals — **although the 223 total holds** (`44 + 39 + 34 + 27 + 18 + 18 + 15 + 11 + 9 + 7 + 1 + 0 = 223` ✔). **The reconciliation, stated explicitly rather than left to a later round:** the per-file numbers in the paragraph above are **the reviewer's measured reading** (`archive/reviews/2026-09-22-a1-spec-gate-round1.md` MUST-FIX 5), reproduced here as a **census of the same 223**; **only the `223` TOTAL is load-bearing**, because it is the figure this contract's red-set shape and §8.1's compile-error set depend on — **a per-file cell is a re-checkable hint, not a claim any row or test asserts.** **Why the split is not forced to reconcile here:** the two figures measure **different classes** — a **call site** of the seven surfaces vs. a **literal** of one of the five option/input structs — so a file may carry more call sites than option-struct literals and their ratio is not a contract quantity (the same instrument-bound spread this file discloses for `117` vs `98`/`115` in §6.2 note 1, which round 2 adjudicated **immaterial, 0 edits owed under every reading**). **The instrument, disclosed so a later round does not re-file it:** the split is a **per-file, line-level sweep** of the `tests/` tree for the seven call spellings, which **cannot split a line carrying two calls** — round 2's own recorded reach limit. **What does NOT move:** the **223** total, the **eleven** affected files, **`blind_*` = 0**, and every §7 register figure.***)***

**§6.2 note 1 — the option-struct literals need NO edit; the `CandidateFact` literals PROVE it.** The **117**
literals of `DeclareCommunityOptions`, `ResolveEntitiesOptions`, `MergeFactsOptions`, `UpdateFactRequest` and
`CandidateFact` are **untouched**, because the parameter is **not** an option field (§2.6). ***(A1 REMAND
ROUND 1, 2026-09-22 — SHOULD-FIX 9, A FIGURE THAT DID NOT REPRODUCE: this note read *"The ~73
literals"*. The **`~73` does not reproduce** — the reviewer measured **117** literal sites** (119 lines) under
the same five-struct pattern, and **the load-bearing half of the note is TRUE and unmoved: 0 edits owed**; this
cell now carries the reviewer's figure and the earlier `~73` is kept as the superseded record in this marker.
**My own re-measurement, disclosed with its instrument so the next round can reconcile the two:** a per-struct
`\{`-anchored sweep (the tool here, one pattern, `tests/`) returns **98 matching lines** and does not separate a
literal *inside* a struct-literal position from a helper **return-type/declaration** line (e.g.
`community_context_integration.rs:174-175` and `graph_integration.rs:1256-1257` are a helper's signature plus its
literal), and it cannot count several literals sharing one line. **So `117` is the count in force** (the
reviewer's, whose sweep is the one that produced `223` as well and whose class definition is the one this
contract uses); **what the contract needs is unchanged either way: the class needs NO edit, and the `0` is the
figure a TestWriter verifies by the compiler rather than by a census.**)*** The measured proof
is the `CandidateFact` class: a `tests/` sweep for its literal spelling returns **21** hits —
`facts_integration.rs` (12), `props_facts.rs` (8), `dd1_gate4_host_findings.rs` (1) — and **every one needs no
edit**, because the value travels as the third **argument**, not as a field. **Do not "helpfully" add an
`authorship` field to any option/input struct — that is exactly the omission path this unit exists to close.**

**§6.2 note 2 — no test constructs a `Community`, `Fact`, `ResolutionResult` or `CommunityContext` literal**
(measured this pass: a sweep of `tests/` for those four literal spellings returns **zero** hits — the only
matches are `CandidateFact`). **Therefore there is NO serde/enumerator golden move in `A1`** and the new fields
break no test-side literal. The red set is: **the missing types/symbols and the missing arguments — a
compile-error set, which is the honest red shape** (the gate record's own phrasing, STAGE 4 §Verification:
*"compile-red from the new types/params is the honest red set"*).

**§6.2 note 3 — the TestWriter's new targets.** Two new targets, the gate record's *"two new targets"*: a
**conformance/blind** target carrying round-trip + the three automatic-path rules + refusal-not-mint, and the
**property layer** (`tests/props_a1.rs` — the 7 register rows of §7 + the **7th budget-discipline witness**).
Their exact names are the TestWriter's; the conventional landed spellings are
`tests/a1_authorship_provenance_conformance.rs`, `tests/blind_a1_authorship_provenance_greens.rs`, and
`tests/props_a1.rs` (the `props_u4.rs`/`props_dd1.rs` precedent).

---

## 7. The typed §5.x register (7 rows) + the execution plan + the budget witness

**Home:** this file (**`docs/specs/authorship-provenance-spec.md` §7**), **not** an existing register file.
**Why not `docs/specs/4-2-graph-property-register.md`:** that file was extended for F4 because F4 **re-derived**
an existing §4.2 row — a *same-concern* extension. `A1`'s seven concerns are a **new concern set** (a
cross-cutting provenance property over §4.2.8/§4.2.9/§4.3 surfaces, three carriers, a derived-format refusal)
whose rows belong to **no** existing register's §-family; the four §-registers each cap at **≤ 8 rows** and each
is scoped to its own section. So the register is a **unit register beside the unit contract** — exactly the
`durable-store-spec.md` §6 and `u4-cursor-paged-reads.md` §5 precedent (both author their unit's register inside
the unit's own contract file). **The ids are free:** a `docs/`-wide sweep for `P-IM-33`…`P-IM-37`, `P-SM-10`
and `P-TP-8` finds **no claim** — the only textual hits are the gate record's own *"ids free"* planning cells and
`u4-cursor-paged-reads.md:830`'s note that `P-TP-8` **"is unclaimed"** (U4 declined to take it), **plus two
further "not claimed" cells** ***(A1 REMAND ROUND 1, 2026-09-22 — SHOULD-FIX 8: this sentence read *"The ids are
free: a `docs/`-wide sweep for `P-IM-33`…`P-IM-37`, `P-SM-10` and `P-TP-8` finds no claim — the only textual hits
are the gate record's own "ids free" planning cells and `u4-cursor-paged-reads.md:830`'s note that `P-TP-8` "is
unclaimed" (U4 declined to take it)."* **The "only textual hits" clause was incomplete** — two more textual hits
exist, both of them disclaimers rather than claims, so **the conclusion (every one of the seven ids is free)
HOLDS and is strengthened by naming them:** (a) **`u4-cursor-paged-reads.md:819`** names
`P-IM-26`/`P-IM-27`/`P-SM-10`-class candidates and records that *"none is taken"*; (b) **`durable-store-spec.md:2244`**
states *"`P-IM-26`/`P-IM-27`/`P-SM-10`-class candidates is claimed, **none is taken**, and §6.1's tag table stays
at 8 tags."* **The in-force enumeration is therefore: the gate record's own "ids free" planning cells
(`gr8-enrich-and-shell-auth-review.md:11`, `:68`, `:83`), `u4-cursor-paged-reads.md:830` / `:1325` (both spelling
`P-TP-8` *unclaimed*), `u4-cursor-paged-reads.md:819` and `durable-store-spec.md:2244` (both *not claimed*) —
**and no cell anywhere claims any of the seven ids.***)*** **`A2` must
NOT re-claim them; it reserves `P-IM-38…`/`P-SM-11`/`P-TP-9`.**

### 7.1 The register

| id | kind | invariant | observable | `strat:` | tag | cap |
| --- | --- | --- | --- | --- | --- | --- |
| **`P-IM-33`** | IM | **`Authority` is a TOTAL ORDER on the declaration order.** ∀ pairs `(a,b)` of the five ranks: `a < b` holds **exactly** when `a` precedes `b` in the declaration order `System, Agent, LlmHost, HumanJunior, HumanSenior`; the order is total (exactly one of `<`, `==`, `>` for every pair), and `max`/`min` over the five agree with it. **`AuthorshipSource` implements no ordering AT ALL and `Authorship` implements none either** — `Authority`'s order is the only comparable order in the unit (§2.2 note 2/§2.3 item 2), so **no `source`-based comparison key exists to be misused**. **[RED — code OWED]** | `a1_authority_order` — **the satisfiable half (executable):** the five ranks' **25 ordered pairs** = **10 strict-`<`** + **10 strict-`>`** + **5 equal** (the same arithmetic as before; it is arithmetic over `Authority`, which is ordered), a shuffled-vector `sort()` landing in declaration order, and `min`/`max` agreeing with the declaration order. **The negative half is a SOURCE-TEXT PROBE (stated, because it has no executable form):** the probe reads the three declarations and asserts that `AuthorshipSource`'s and `Authorship`'s derive lists contain no `PartialOrd`/`Ord`, while `Authority`'s does — *(the superseded observable read:* *"plus a cross-type negative: no `AuthorshipSource`-only order is used as an authority key"*, **which was not a satisfiable observable** — under the in-force derive discipline that misuse cannot be written at all, so the only honest discharge is the text probe)*** ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 1: the observable is restated so the order row is satisfiable *and* so its negative half names its instrument. The counts are unmoved: 25 = 20 + 5; 10 strict-`<`; 5 equal.***)*** | `strat:authority-order-totality` | `A1PIM33` | **60** |
| **`P-IM-34`** | IM | **The three carriers ROUND-TRIP through the persisted corpus — across a reopen AND across a process restart.** ∀ committed write that returns `Ok` and sets an `authorship`: after a durable **reopen** (`open_store` on the same path, new handle **in the same process**) — and, at the **live/blind layer**, after a **NEW PROCESS** booted on the same path (`R-L5`'s own shape: kill the bin, re-boot, read) — `get_community`/`get_fact`/`entity_canonical_authorship` return the **same** `Authorship` (both components, `PartialEq`) that the write persisted — for `Community.authorship`, `Fact.authorship` and `entity_authorship[canonical]` alike; and no carrier reads back a **defaulted** value for a record that carried one. **[RED — code OWED]** | `a1_provenance_round_trip` — write each carrier with a distinct `Authorship`, reopen, read all three back; plus the v2-artifact shape probe (the persisted JSON carries the `authorship` key with `source`/`authority`). ***(A1 REMAND ROUND 1, 2026-09-22 — NOTE 15, WIDENED: the invariant and this cell pinned a **reopen** only; the durable half's real question is whether the bytes survive a **process restart**, which `R-L5` (iii) exercises for documents/communities/journals (`docs/specs/dd1-durable-store-live-report.md`). **The widening is a clause, not a second target:** the lib-level row keeps its reopen observable (a same-process `open_store` on the same path must be enough for the property layer), and the **same claim is asserted at the blind/live layer with a real second process** — because a reopen shares an in-process `Corpus`-shaped cache only if the code made one, and a restart cannot. **What does NOT move:** the row, its id, its tag, its `strat:` id and its cap `60`; `Σ` = `400 ≤ 400` stands.***)*** | `strat:provenance-corpus-round-trip` | `A1PIM34` | **60** |
| **`P-IM-35`** | IM | **The merged fact's provenance is the `max` of the merged facts' authorities (R-C), and a merge never downgrades.** ∀ merges: `merged.authorship` equals the **whole `Authorship` of the highest-authority member** of the merged set (`fact_keys`), ties broken by first appearance in `fact_keys` — **regardless of the caller's presented `authorship`**; consequently for every merged set containing a member of authority ≥ `a`, the result's authority ≥ `a` (a lower-authority caller cannot downgrade). Deterministic: the same inputs in the same order yield the same value. **[RED — code OWED]** | `a1_merge_authority_max` — merges over sets with ranks drawn from all five, the caller presenting each rank in turn (incl. below the set's max), with tie cases; assert `max` + first-appearance tie-break + no-downgrade + order-determinism — **plus the pre-write refusals a reader looks for here: an empty `fact_keys` and a `canonical_key` that is not among `fact_keys` are both `ValidationError`, refused before anything is written, so the merge that never happens records no provenance, moves no revision and keeps its pre-image (§4.2 item 9; this row's invariant is the merged value itself, and the refusal clause lives there)**. | `strat:merge-authority-max` | `A1PIM35` | **60** |
| **`P-IM-36`** | IM | **`entity_canonical_authorship` is PURE and DETERMINISTIC, the map is STRICTLY canonical-keyed, and the engine-chosen canonical records `System`.** ∀ reads: repeated identical calls return identical values (`Ok(Some(a))`/`Ok(None)`, never a different `Err` class), the read moves **no** revision, appends **no** journal entry and mutates **no** carrier; **an alias key reads `Ok(None)`** — because the map holds no key that is currently an alias (§2.5 item 2's REMOVE rule: a node that stops being canonical has its entry **removed**, so `entity_canonical_authorship(prior_canonical_that_is_now_an_alias) == Ok(None)`, **not** `Some(old)`); **an entry survives a path-compression flip only for the NEW canonical**; and ∀ `resolve_entities` calls with `canonical_id: None`, the authorship recorded against the chosen canonical is **exactly `{source: System, authority: System}`** — **never** the caller's presented authority (which the call is free to present at any rank). **[RED — code OWED]** | `a1_accessor_purity_and_system_rule` — read-after-read equality, revision/journal invariance around a read, **the alias-vs-canonical probe (the three-key shape: `resolve_entities` with `canonical = e1` over `[e1,e2]` ⇒ `Ok(Some(h))` for `e1` and `Ok(None)` for the alias `e2`; a SECOND call with `canonical = e2` ⇒ `Ok(None)` for `e1` (the REMOVE rule, §2.5 item 2) and the new value for `e2`)**, and the `canonical_id: None` case with a `HumanSenior` argument. ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 7: the observable now names the state the row's own `Ok(None)` claim depends on, and the superseded invariant wording (*"an alias key reads `Ok(None)` unless separately recorded"*) is kept as this row's dated record — under the REMOVE pin "separately recorded" can no longer be satisfied for an alias, which is exactly what makes the probe derivable.***)*** | `strat:accessor-purity-system-rule` | `A1PIM36` | **65** |
| **`P-IM-37`** | IM | **Provenance cannot be fabricated: every carrier is written from an EXPLICIT REQUIRED argument (non-fabricability by construction).** ∀ `Community`/`Fact` records reachable through the seven surfaces: the record's `authorship` equals the value the corresponding parameter carried (`declare_community`/`create_fact`/`update_fact`/`propose_candidate_fact` verbatim; `update_community_summary` overwriting verbatim; the engine-chosen/merged cases per `P-IM-35`/`P-IM-36`), and **no** carrier can be minted without one — the surfaces admit **no** omission path (no option-struct field, no defaulted argument, no `Option` parameter, no `Default` on `Authorship`). **The omission-path half is proved by CONSTRUCTION at compile time (a call without the argument does not compile) and by SOURCE-TEXT PROBES for the structural claims** — see the observable. **[RED — code OWED]** | `a1_non_fabricability` — the presented-vs-recorded equality matrix over the seven surfaces × the five ranks — **in force, this is a DIAGONAL (one rank per surface, the five ranks covered across the seven rows' surface set), which this pass ADJUDICATED as the row's satisfiable form: the row's assertion is per-surface *"the record's `authorship` equals the value the parameter carried"*, which one sampled rank per surface exercises with the five ranks covered; the full 7 × 5 = 35-cell CROSS PRODUCT is deliberately NOT required, because it adds rank coverage the invariant does not depend on and no cap can carry it — so no owed obligation arises from this narrowing, and the TestWriter's parallel rank-coverage widening (more than one rank per surface where the cap allows) is a strengthening of the same claim, never a new requirement** ***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-4, THE LANDED NARROWING ADJUDICATED IN TERMS: the observable this cell carried, kept verbatim as its dated record, read *"the presented-vs-recorded equality matrix over the seven surfaces × the five ranks, the overwrite cases (`update_community_summary`, `update_fact`), and the failed-commit cases (no new entry survives)"* — **a full matrix clause the landed row does not implement (it implements a diagonal, one rank per surface), stated here rather than left for a reader to infer.** **Decided: (i) ACCEPT the diagonal as the row's satisfiable form — and NAME where the other half lives.** **Why (i) and not (ii):** the diagonal satisfies the invariant as written (per-surface equality, both components), while the 35-cell product is a strictly stronger sampling shape that the row's cap of `65` does not reflect and that the invariant's own words do not require; demanding it would be an over-strong obligation of exactly the class MUST-FIX S-1 re-derived away, and the rank dimension is covered anyway by `P-IM-33` (all five ranks, 25 pairs), `P-IM-35` (ranks drawn from all five) and this row's own five-rank diagonal. **The failed-commit half is NOT dropped — it is homed, as the landing did: it lives in the unit's conformance target and its blind set** — a failed commit leaves **no** new authorship entry (the second per-key pre-image of §4.1 item 4 and the per-key compare-and-set rollback of §2.5 item 2) — **so this row names that home in terms and a reader cannot take the diagonal for a coverage gap** (§6.2 note 3, §8 items 1/3: the conformance/blind target carries round-trip + the three automatic-path rules + refusal-not-mint; §7.1 note 4's precedent — a fail-state class is homed outside the register, and it is still claimed **somewhere**). **Nothing else in this row moves:** its id, kind, tag, `strat:` id and cap `65` are unmoved, and the three source-text probes (a)/(b)/(c) and the compile-negative are untouched.***)***, the overwrite cases (`update_community_summary`, `update_fact`), and the failed-commit cases (no new entry survives) — **the failed-commit half LIVES in the unit's conformance target and its blind set** (the new targets of §6.2 note 3 and the blind claims of §8 item 3): a failed commit leaves **no** new `entity_authorship` entry (§4.1 item 4's second per-key pre-image; §2.5 item 2's per-key compare-and-set rollback), so this row's diagonal and that target's failed-commit cells are the two halves of one obligation, **both named**; **the negative half DISCHARGES AS SOURCE-TEXT PROBES (three of them, stated because none has an executable form):** (a) `Authorship` has no `Default` impl; (b) the five option/input structs carry no `authorship` field; (c) no surface's **declaration** admits a call without the parameter (the trait declarations and impls are read, and the seven signatures are asserted to each carry `authorship: &Authorship`). **The compile-negative is the fourth instrument and the strongest:** a call missing the argument **cannot be written**, so its absence is witnessed by the *presence* of the parameter in every declaration rather than by a test that asserts a compile failure. ***(A1 REMAND ROUND 1, 2026-09-22 — NOTE 15: the observable's negative side is now named as source-text probes; the row, id, tag, `strat:` id and cap `65` are unmoved.***)*** | `strat:non-fabricable-provenance` | `A1PIM37` | **65** |
| **`P-SM-10`** | SM | **The provenance of a `STALE`-cleared community is preserved, and `re_derive_community` authors nothing.** ∀ communities: after `re_derive_community`, the returned and re-read `Community.authorship` is **identical** to the pre-call value (the state flips `STALE → Fresh`, the provenance does not move), and the surface takes **no** authorship argument and writes **no** `authorship` — an engine state-annotation is not an authorship-bearing write (rule §4.3). **[RED — code OWED]** | `a1_rederive_preserves_provenance` — declare with each rank, force `STALE` via the §4.4.1a propagators, re-derive, assert provenance equality + the no-parameter shape; plus the `set_reference_state` negative (no carrier touched). | `strat:rederive-preserves-provenance` | `A1PSM10` | **70** |
| **`P-TP-8`** | TP | **`InsufficientAuthority` is RESERVED: it exists nowhere in `StoreError`, `wire_code`, `code_table`, `server_status`, the transport-code set, or §11 — and has no §11 row.** A negative property over the **tree's text and the public surfaces**: the token occurs **zero** times in `src/`, `tests/` and `Cargo.toml`; `StoreError`'s variant count is unchanged (**22** = 21 unit + `ValidationError(String)`); §11's map is unchanged (**22 rows**); `wire_code()`/`code_table()` are unchanged; and **no comparison of two `Authority` values is used to reject, gate, narrow, clamp or arbitrate a write**, so there is **no lock and no rejection path** — the two halves of §1's *"no enforcement"* clause and of §2.3 item 5 stay pinned, and `InsufficientAuthority` **stays RESERVED** (§2.4) ***(A1 REMAND ROUND 4, 2026-09-22 — the needle rule this row's sweep depends on is §2.4 **item 6**'s new clause: the needle is CONSTRUCTED at runtime and never spelled as a literal in any of the three swept homes (`src/`, `tests/`, `Cargo.toml`), so the probe cannot falsify the zero it asserts; row, kind, cap and `strat:`/tag ids unmoved.)*** ***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-1, THE CLAUSE RE-DERIVED (not softened): the wording this clause supersedes, kept verbatim here as its dated record, read *"no lock, no rejection path and no authority comparison is reachable from any surface"*, discharged as *"no comparison of two `Authority` values appears in the seven surfaces or their impls"* (cited at this file `:784`). **As worded that clause was UNSATISFIABLE and it contradicted §4.2:** `merge_facts` — one of the seven surfaces — **must** compare two `Authority` values to compute R-C's `max` (§4.2 items 2/3, landed as the R-C reduce in `merge_facts`; the reduce is a `>` over two members' `Authority` values that **selects a value and returns `Ok`**), so a clause demanding that no comparison appear in the seven impls could never be discharged, and the probe the row originally named was **under-defended**: it read the seven trait **signatures** only, where no comparison can appear at all. **IN FORCE, one reading, so a reader cannot mistake the sanctioned comparison for a violation:** (a) **no comparison of two `Authority` values is used to reject, gate, narrow, clamp or arbitrate a write** — the lock/refusal half of §1's *"no enforcement"* clause, of §2.3 item 5 and of §2.4 stays pinned (no lock, no rejection path, `InsufficientAuthority` RESERVED); (b) **the R-C `max` reduction inside `merge_facts` is the ONE SANCTIONED COMPARISON** — it is a **value computation over the merged set's members** (§4.2 items 2/3), never a comparison of the **caller's presented** `authorship` against any prior value, never a rejection, and it **cannot** return `Err` — and it is named here so that a later round cannot file it as a violation; (c) **nothing else compares authorities**: no other comparison of two `Authority` values exists anywhere in `src/`, and none of the other six impl bodies contains one — **the boundary stated so the probe is checkable: a comparison whose result feeds a `return Err`, a guard or an early return is a VIOLATION; a comparison that only selects a value the mutation then records is the sanctioned R-C shape, and exactly one such comparison exists, in `merge_facts`, over the merged set's members, reading no presented `authorship` (§4.2 item 7).** **Nothing else in this row moves:** its id, kind, tag, `strat:` id and cap `20` are unmoved, and the register's load-bearing half (the literal-token sweep and the count probes) is untouched by this marker.***)*** — **the last clause discharges as a SOURCE-TEXT PROBE, not as an executable negative**, because "no comparison is reachable" has no runtime witness; **the instrument is named, and its boundary with the sanctioned comparison is made checkable, in the observable below** — **whose S-1 instrument is restated compactly here, so its boundary is unmistakeable: a source-text probe over the SEVEN IMPL BODIES** (each located **by content**, by its own signature — never by line, and never by a signature alone, which is the reading that made the superseded probe under-defended), **asserting (i) NO comparison of two `Authority` values in the SIX bodies other than `merge_facts`, and (ii) EXACTLY ONE in `merge_facts` — the sanctioned R-C reduce**, whose identifying form is *a value selection that returns the chosen member's whole `Authorship` and can return no `Err`, reading no presented `authorship`*; **the probe's own boundary rule, stated so it is checkable: a comparison whose result reaches a `return Err(…)`, a guard or an early return is a violation; a comparison that only selects a value the mutation records is the sanctioned shape — and none of the seven bodies contains the former, nor does any other `src/` path (the sanctioned comparison is the only comparison of two `Authority` values in `src/`).** **[RED — code OWED]** | **A source-text sweep for the token, a count probe and a behavioural negative — named in that order, because the row's observable is the sweep, not its `strat:` id.** (1) **the sweep:** the token occurs **zero** times in `src/`, `tests/` and `Cargo.toml`, and its only in-tree hits are dated records (§2.4 item 6's measured list — **17 matching lines in 8 files** under the instrument named there, of which **2** more sit in `archive/reviews/` and are counted only when that path is addressed explicitly ***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-3(b): this observable carried the round-2 figure *"18 hits in 9 files"*, which was **not the reviewer's** and **not re-derivable as one figure at all**: the reviewer's line-level sweep measured **17 matching lines in 8 files** under the default (archive-gitignored) sweep and **+2 in `archive/reviews/`** when that path is addressed explicitly, and **both figures are instrument-bound** — so neither figure is printed unqualified in force, and §2.4 item 6 carries the re-measurement, the two scopes and the self-reference caveat. **The half THIS observable actually asserts is unmoved and is instrument-free: ZERO occurrences in `src/`, `tests/` and `Cargo.toml` — each of those three addressed explicitly, not inferred from a default sweep (re-verified this pass).** The superseded *"18 hits in 9 files"* was not re-derivable as one figure at all.***)***, this spec's own cells included) — **and the sweep's two scopes are stated, because the figure is instrument-bound:** the **load-bearing** half (`zero` in `src/`, `tests/` and `Cargo.toml`) is measured by **addressing each of those three explicitly**, and the remaining hits live in `docs/` (and, on the explicit path, `archive/reviews/`), never in the three the reservation needs; (1b) **the sanctioned-comparison probe (S-1's instrument, named because the clause it discharges is a text property):** a **source-text probe over the SEVEN IMPL BODIES** — the seven `impl RagStore for Store` bodies located **by content** (each by its own signature, e.g. the body whose signature carries `_authorship: &Authorship` is the R-C `merge_facts` impl, never the trait declaration), then read over their **bodies and not their signatures** — asserting **`no comparison of two Authority values`** in **six of the seven**, and in `merge_facts` asserting **exactly one**, **the sanctioned R-C reduce**: the `>` over two members' `Authority` values inside the merged-set reduction of §4.2 items 2/3 — whose identifying form is **a value selection that returns the chosen member's whole `Authorship` and can return no `Err`**, the boundary being that **it reads no presented `authorship`** (the parameter is deliberately unread in that surface — §4.2 item 7) **and sits in no `return Err(…)`, no guard and no early-return path**; the probe additionally asserts that **no comparison of two `Authority` values anywhere in `src/` sits in a `return Err`, a guard or an early-return path** — i.e. **none rejects, gates, narrows, clamps or arbitrates a write**, which is the re-derived clause's whole content; **(2) **the count/purity probes:** `code_table().len() == 22` (the `code_table()` function — `src/wire/error.rs:94` in today's tree; the `:990` this row's superseded text cited resolves elsewhere, and **the probe resolves the function by its clause name, never by that position**), the enum's variant set unchanged (**22 = 21 unit + `ValidationError(String)`** — the `pub enum StoreError` declaration at `src/store/mod.rs:1262` in today's tree, **again resolved by clause name**; the `:1198` this row's superseded text cited resolves elsewhere now), the §5.5 transport set unmoved; (3) **the behavioural negative:** no call, at any rank combination, returns a rejection attributable to authority — every call over the seven surfaces returns `Ok` (or a pre-existing class: `ValidationError`, `ConflictError`, `*NotFound`), and `InsufficientAuthority` has no wire code a client could match. ***(A1 REMAND ROUND 1, 2026-09-22 — SHOULD-FIX 10: the observable cell read *"`strat:reserved-variant-negative-probe` — a source-text sweep for the token (zero hits outside dated records) + the count/purity probes … + the behavioural negative …"*, i.e. it **began with the `strat:` id** while the other six rows name an observable first, and its *"no authority comparison is reachable"* clause had **no executable form**. The cell above names the observable first and assigns the reach-clause to a **source-text probe**; **the `strat:` id is unmoved** (`strat:reserved-variant-negative-probe`, in its own column, as before), and the row, id, tag and cap `20` are unmoved.***)*** | `strat:reserved-variant-negative-probe` | `A1PTP8` | **20** |

**§7.1 note 5 — `P-TP-8`'s OBSERVABLE, RE-DERIVED IN FORCE (the round-3 readings that replace the *"18 hits in 9 files"* figure and the *"16 hits in 8 files"* figure before it).** ***(DOCUMENTATION REVIEW gate (A1), gate 8, 2026-09-22 — THE TOKEN FIGURES PRINTED IN THIS NOTE, IN §2.4 ITEM 6 AND IN §7.2's ROUND-3 CLAUSE ARE ALL SUPERSEDED IN FACT AND ARE KEPT VERBATIM AS THEIR DATED RECORDS; the in-force reading is below. **Instrument, named:** a line-level literal-token sweep for the exact reserved string, run from the repo root — the `grep` text-search instrument of this docs-only role; it matches LINES, it honours `.gitignore` (so `archive/` sits outside the default scope), and a second sweep addresses that path explicitly. **The token is deliberately not spelled anywhere in this marker** (§2.4 item 6's needle rule), so the figures below stay reproducible under it. **(1) Default scope: 21 matching lines in 9 files**, split as `docs/decisions.md` **1** (`:125`) · `docs/pending.md` **1** (`:58`) · `docs/next-steps.md` **1** (`:1133`) · this file **11** (`:130`, `:250`, `:252`, `:266`, `:280`, `:291`, `:887`, `:889`, `:1020`, `:1084`, `:1161`) · `docs/specs/engine-wire-contract.md` **1** (`:2030`) · `docs/specs/authorship-provenance-greens.md` **1** (`:60`) · `docs/specs/gr8-enrich-and-shell-auth-review.md` **1** (`:8`) · `docs/specs/authorship-source-review.md` **3** (`:9`, `:59`, `:66`) · `docs/specs/f4-llm-enrichment-integration.md` **1** (`:61`). **(2) The same scope with this file's own moving self-reference EXCLUDED: 10 matching lines in 8 files** — the figure that does not move when this file is edited, and the one a later round should re-derive. **(3) `archive/reviews/` addressed explicitly: +2 matching lines in 2 files** (`2026-09-22-gr8-enrich-and-shell-auth-gate1.md:41`, `2026-09-22-a1-spec-gate-round1.md:35`) ⇒ **23 matching lines in 11 files** with the archive counted. **(4) The load-bearing zero, re-verified this pass by three explicit sweeps: `0` in `src/`, `0` in `tests/`, `0` in `Cargo.toml`** — and it holds for the right reason: the landed property row assembles its needle at runtime (`tests/props_a1.rs:419-424`, called at `:2373`, sweeping the three homes at `:2377-2386`) and no byte under those three homes spells the token. **The three readings this supersedes** — *"17 matching lines in 8 files"* (the round-3 default-scope figure), *"11 matching lines in 7 files under `docs/` alone … 13 in 9 … 24 in 10"* (the gate-7 reading) and *"18 matching lines in 10 files"* (the gate-7 measure inside §2.4 item 6) — **reproduce under no scope this pass could construct with this instrument**; none is deleted and none is in force. **What does NOT move:** the reservation, `P-TP-8`'s row, its kind `TP`, its cap **20**, its `strat:`/tag ids and every register figure.***)*** ***(PROOFREADER gate (A1), 2026-09-22 — THE FIGURE IN THIS NOTE'S READING (1)(a) IS SUPERSEDED IN FACT AND IS KEPT VERBATIM BELOW AS THIS NOTE'S DATED RECORD; the reading in force is §2.4 item 6's PROOFREADER marker, re-derived from the landed tree.*** **Corrected, with the instrument named:** *(a)* is **11 matching lines in 7 files under `docs/` alone** (and **13 in 9** if `archive/reviews/` is addressed explicitly; **24 in 10** if this file's own moving self-reference is counted too) — **not** *"17 matching lines in 8 files"*; *(b)*'s **+2 matching lines in 2 files** is **correct as written** (`2026-09-22-gr8-enrich-and-shell-auth-gate1.md:41`, `2026-09-22-a1-spec-gate-round1.md:35`, both re-verified this pass); and the *"19 lines in 10 files if the archive is counted"* parenthetical is **superseded** (it double-counted this file's term and mis-counted the `docs/` set). **What does NOT move:** reading **(2)** — the load-bearing, instrument-free **ZERO in `src/`, `tests/` and `Cargo.toml`**, re-verified this pass by three explicit sweeps — and reading **(3)**, the probe's boundary. **No row, cap, id, kind, tag or `strat:` id moves.)*** ***(A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-1 and S-3(b).)*** The two figures named above are **kept verbatim in the observable and in §2.4 item 6 as those cells' dated records** — this file never deletes superseded wording — and **their in-force reading is stated here, once, so no reader has to reconcile three counts:** **(1) the token figure is INSTRUMENT-BOUND and is two figures, not one.** The instrument is a **line-level literal-token sweep** for the exact string `InsufficientAuthority`, counted per file, **with its scope named**: **(a) DEFAULT scope, `archive/` gitignored (`.gitignore:28`): 17 matching lines in 8 files** — `docs/decisions.md:125` · `docs/pending.md:58` · `docs/next-steps.md:1133` · `docs/specs/authorship-source-review.md:57`, `:64` · `docs/specs/gr8-enrich-and-shell-auth-review.md:8` · `docs/specs/f4-llm-enrichment-integration.md:61` · `docs/specs/engine-wire-contract.md:2030` · `docs/specs/authorship-provenance-spec.md` — **(b) `archive/reviews/` addressed explicitly: +2 matching lines in 2 files** (`2026-09-22-gr8-enrich-and-shell-auth-gate1.md:41`, `2026-09-22-a1-spec-gate-round1.md:35`) — i.e. **19 lines in 10 files if the archive is counted**, and **this file's own term is a MOVING, self-referential one** (it grows by one for each marker that names the token), so it is disclosed rather than pinned. **(2) The load-bearing half is the half this observable actually asserts, and it is INSTRUMENT-FREE: ZERO occurrences in `src/`, `tests/` and `Cargo.toml`** — re-verified this pass by **three explicit sweeps** (`src/` **0**, `tests/` **0**, `Cargo.toml` **0**), and a probe must **address those three explicitly** rather than infer their zero from a default sweep. **(3) The S-1 probe's boundary** is stated in the row's invariant cell and its observable (six bodies free of comparison; exactly one sanctioned R-C reduce in `merge_facts`; no comparison anywhere reaching a `return Err`, a guard or an early return). **(4) What this note does NOT move:** the row, its id, kind, tag and `strat:` id, its cap **20**, the register's **7** rows, the cap vector `[60, 60, 60, 65, 65, 70, 20]`, `Σ caps = 400 ≤ 400`, the tally `IM 5 · SM 1 · TP 1` and the *"no lock, no rejection path"* half of the invariant — all unmoved, **re-reproduced from the table above rather than copied**; the superseded token figures stay in place as records. **(5) Two more citations in that observable are DRIFTED and are named here so the probe resolves them by clause, never by position** ***(A1 REMAND ROUND 3, 2026-09-22 — the same class as S-3(a), recorded because the observable cannot be edited in place:)* the `code_table()` count probe: the function is `src/wire/error.rs:94` in today's tree (**not** the `:990` the observable prints, which resolves elsewhere), and the `StoreError` variant-set probe: the `pub enum StoreError` declaration is `src/store/mod.rs:1262` in today's tree (**not** the `:1198` the observable prints) — **each probe resolves its target by clause name, and the printed positions stay verbatim as that cell's dated record**; and note for the record that the *counts* those probes assert are **not** re-derived here: a sweep of `code_table()`'s own rows returns **22** `WireCodeRow` entries (`src/wire/error.rs:96-208`, read this pass, 22 rows — consistent with the row's `22`), while the `StoreError` **enum body carries 22 variant entries (21 unit + `ValidationError(String)`) — RE-MEASURED BY THE SUPERVISOR, 2026-09-22, AND THE `24`/`23 unit` READING THIS SENTENCE FIRST CARRIED IS SUPERSEDED AS A MEASUREMENT ERROR (kept as its dated record): a per-variant line sweep of the enum body at `src/store/mod.rs:1262-1333` returns exactly the 22 declarations `DocumentNotFound · WikiNotFound · ValidationError(String) · ConflictError · DocumentInUse · InvalidState · UnresolvedReference · CommunityNotFound · CycleDetected · HopLimitExceeded · EngineUnavailable · EngineError · TraceUnavailable · EmbeddingUnavailable · VectorIndexUnavailable · LexicalIndexUnavailable · RerankerUnavailable · CompressionFailed · HyDEGenerationFailed · MultiQueryExpansionFailed · SubTaskDagFailed · PersistenceUnavailable`, so the observable's *count* reproduces as written and nothing in §13's `StoreError` census row moves**, **the load-bearing half of the probe being unmoved: the variant SET must not gain `InsufficientAuthority`** — a set comparison, which is what the reservation asserts, not an absolute count.**

**§7.1 note 1 — the negative probe is `P-TP-8`'s whole point and it is not a fail-state row.** The register's
authoring rule forbids fail-state rows (§6/FS-n rows); `P-TP-8` is **not** a fail-state row — it is a
**negative existence property** over a reserved symbol, which is exactly what `RESERVED-ERRVARIANTS-DISCIPLINE`
requires be *proved* rather than assumed. Its observable is a **sweep + a count + a behavioural negative**.

**§7.1 note 2 — all seven rows are `[RED — code OWED]`**, ***(DOCUMENTATION REVIEW gate (A1), gate 8, 2026-09-22 — THIS NOTE'S STATUS TOKENS AND THE PRESENT-TENSE PREMISE THAT FOLLOWS THEM ARE THE SPEC-PHASE RECORD AND THE READING BELOW IS IN FORCE; nothing above or after is deleted. **In force: unit `A1` is LANDED-GREEN**, every `A1` symbol this note calls absent exists — the three types `src/store/mod.rs:280`/`:292`/`:305`, both record fields `:272`/`:383`, the `entity_authorship` cell `:2005` (init `:2161`), the accessor declared `:1632` and implemented `:4938`, and the required positional `&Authorship` on **all seven** surfaces (trait `:1551`/`:1577`/`:1605`/`:1649`/`:1681`/`:1716`/`:1739`; impls `:4365`/`:4468`/`:4663`/`:4958`/`:5114`/`:5283`/`:5396` — each re-read by this pass) — and **the register is EXECUTED with all seven rows reporting HELD** (the verdict runs are the supervisor's landed trio `cargo test -- --test-threads=1` and the gate-5 blind run; this docs-only pass has no shell and **cannot execute `cargo`**). **The same reading supersedes the `[RED — code OWED]` tokens in §8 item 2**, which are the red-set plan's authored-state record. **What this pass re-derived statically, named as its instrument** (a read and line-level text search of the landed tree, no build executed): `tests/props_a1.rs`'s cap constants `:198-204` = `[60, 60, 60, 65, 65, 70, 20]`; its executed constants `:211-217` = `[27, 23, 45, 31, 40, 29, 11]`, `A1_EXECUTED_TOTAL = 206` `:221`, `A1_CAP_TOTAL = 400` `:224`; its eight test functions `:651`/`:898`/`:1276`/`:1529`/`:1743`/`:2080`/`:2370`/`:2914` (seven register rows + the 7th budget witness); its seven `strat:` ids `:865`/`:1245`/`:1509`/`:1708`/`:2045`/`:2331`/`:2529`, all matching §7.1's table; and the witness's own verdict line `:2993` (`HELD=true`). **LAYER (RCA-12), stated so this marker cannot be misread:** every green named here is **lib/boot-level** — pure data, records and parameters; **nothing verifies an assembled or rendered application**, and this repo has **no MCP/UI surface at all** (Gnosis is a headless backend, so D4 parity lives at the Astrographer shell). **This marker adds no clause and moves no row, cap, id, kind, tag or `strat:` id — and it inserts no line**, so every `file:line` above and below it is where the proofreader left it.***)*** because no `A1` symbol exists in the tree today
(measured: no `Authorship`, no `Authority`, no `entity_authorship`, no accessor, no parameter). **No row is
HELD, BROKEN or PENDING at authoring time** — the property layer's verdicts are the TestWriter's and the
Implementer's to produce, and **no row may be reported as HELD before the Implementer's pass**.

**§7.1 note 3 — each row's generator stays inside its own invariant.** Rows whose invariant is about
**recording** (34/35/36/37) generate writes across the five ranks; the **order** row (33) generates rank pairs
only; the **preservation** row (SM-10) generates `STALE`-forcing propagator sequences; the **negative** row
(TP-8) generates sweeps and count probes. No row asserts another row's invariant.

**§7.1 note 4 — R-B's durability half is DELIBERATELY OUTSIDE this register (a fail-state class), and that is not a coverage gap.** ***(A1 REMAND ROUND 1, 2026-09-22 — NOTE 14: this register said nothing about where the refusal lives, so a reader could take its absence for an uncovered obligation.)*** The `FORMAT_VERSION 1 ⇒ 2` **refusal** (§5.2) is a **fail-state** — a v1 artifact is **refused at boot** with the pinned diagnostic before the bind — and the register's authoring rule **forbids fail-state rows** (§7.1 note 1's rule, the §6/FS-n class). Its obligations are therefore homed where the repo homes the durable fail-states, and **all three homes are named so the sweep is complete:** (a) **the landed conformance test** `tests/dd1_durable_store_conformance.rs:580-615` (`f2_format_version_mismatch_fails_closed`, version-agnostic — `found != expected`), which **stays GREEN post-bump** (§5.2 item 5); (b) **the landed lib/boot path** `open_store` → the bin's `std::process::exit(1)` (`src/bin/gnosis_server.rs:893-899`, before the bind); and (c) **the blind set** the TestWriter lands (§8 item 3), which carries *"a v1 artifact is refused"* and *"a hand-edited v2 artifact that drops the `authorship` key is refused (never minted)"* as its own claims. **What carries the durability half inside §7 is `P-IM-34`** (the round-trip across a reopen **and** a restart — note 15's widening), because a round-trip is a property and a refusal is a fail-state. **Consequence for the arithmetic: none** — 7 rows, 7 ids, `Σ caps = 400 ≤ 400`, `IM 5 · SM 1 · TP 1` all unmoved; the refusal is claimed where it belongs and is claimed **somewhere**.

### 7.2 The arithmetic (reproduced from its own terms)

```
P-IM-33 60 + P-IM-34 60 + P-IM-35 60 + P-IM-36 65 + P-IM-37 65 + P-SM-10 70 + P-TP-8 20
  = (60 × 3) + (65 × 2) + 70 + 20
  = 180 + 130 + 90
  = 400  ≤ 400  ✔
```

- **Σ caps = 400 ≤ 400** ✔ (reproduced from the row terms above, not copied). ***(A1 REMAND ROUND 2, 2026-09-22 — NOTE: the register is re-checked and UNMOVED by the small remand too: 7 rows, the seven ids, the cap vector `[60, 60, 60, 65, 65, 70, 20]`, the three `strat:`/tag pairs, `Σ = 400 ≤ 400`, every row ≤ 100 (max 70) ✔, the tally `IM 5 · SM 1 · TP 1` ✔. What round 2 changed in §7.1 is the `P-TP-8` observable's token figure only (**16 hits in 8 files ⇒ 18 hits in 9 files**, re-measured in §2.4 item 6) — no invariant's meaning, cap, id, kind, tag or `strat:` id moved. §6.1's site list grows **13 ⇒ 14 rows** (row 14 is the `durable-store-spec.md` obligation, a docs cell, **not** a register row) — the register's own row count stays **7**.**)*** ***(A1 REMAND ROUND 3, 2026-09-22 — NOTE, THE ROUND-2 SENTENCE ABOVE IS KEPT VERBATIM AND IS SUPERSEDED IN ONE TERM: its *"16 hits in 8 files ⇒ 18 hits in 9 files"* moved the figure to a value that is **neither the reviewer's nor reproducible under any single scope**, so the in-force reading is now **§7.1 note 5** — the default scope **17 matching lines in 8 files**, **+2 in `archive/reviews/`** when addressed explicitly — with **the load-bearing `ZERO` in `src/`/`tests/`/`Cargo.toml` unmoved**. **The register itself is re-checked and unmoved by this third pass too, re-reproduced from §7.1's own table rather than copied:** **7 rows**; the seven ids `P-IM-33`…`P-IM-37`/`P-SM-10`/`P-TP-8` (no eighth, no alias); the cap vector `[60, 60, 60, 65, 65, 70, 20]` element-wise; `Σ = (60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400 ≤ 400` ✔; every row ≤ 100 (max 70) ✔; the tally `IM 5 · SM 1 · TP 1 = 7` ✔; the seven `strat:` ids and tags unmoved. **What round 3 changed in §7.1 is `P-TP-8`'s invariant/observable wording and `P-IM-37`'s observable wording only** — no cap, id, kind, tag or `strat:` id moved, and `Σ caps = 400 ≤ 400` stands.**)*** ***(A1 REMAND ROUND 1, 2026-09-22 — the whole register is RE-CHECKED and UNMOVED by this remand: 7 rows; the seven ids `P-IM-33`…`P-IM-37`/`P-SM-10`/`P-TP-8`; the cap vector `[60, 60, 60, 65, 65, 70, 20]`; the three `strat:`/tag pairs each unmoved (`A1PIM33`…`A1PTP8`); `Σ = (60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400 ≤ 400` ✔; every row ≤ 100 (max 70) ✔; the tally `IM 5 · SM 1 · TP 1 = 7` ✔. **What the remand touched in §7.1 is observable/decision wording only** (`P-IM-33`'s negative half, `P-IM-34`'s restart widening, `P-IM-36`'s alias pin, `P-IM-37` and `P-TP-8`'s probe wording) — **no invariant's meaning, cap, id, kind, tag or `strat:` id moved**, which is why the arithmetic above still reproduces from its own terms.**)***
- **Every row ≤ 100** ✔ (max 70).
- **Kind tally: IM × 5 · SM × 1 · TP × 1 = 7 rows** — **and note the correction this file makes to the gate
  record's split:** `gr8-enrich-and-shell-auth-review.md` §A1 and STAGE 4 both spell **`IM×4 · TP×2 · SM×1`**,
  which assigns `P-TP-8` and one other id to `TP`. §7.1 assigns **IM × 5 · TP × 1 · SM × 1**: the seven ids are
  exactly the gate record's (`P-IM-33`…`P-IM-37`, `P-SM-10`, `P-TP-8`) and the **caps are exactly the gate
  record's per-row list** (`60/60/60/65/65/70/20`), but the `P-IM-33…37` block is **`IM`-prefixed**, so five of
  the seven rows are `IM` rows. **The gate record's `IM×4 · TP×2` is internally inconsistent with its own id
  list** (four `IM` rows cannot fill five `P-IM-*` ids), and this file resolves it **in favour of the ids and the
  caps**, which are the figures the gate record verified against the tree. **What does NOT move: 7 rows, the
  seven ids, and `Σ caps = 400 ≤ 400`.**
- **Per-row cap reasoning** (so the caps are not arbitrary): the four write/record rows and the merge row carry
  the widest generated matrices (ranks × surfaces, ties, overwrites) → `60` each; the accessor row and the
  non-fabricability row carry an extra negative dimension (purity probes; the omission-path probes) → `65` each;
  the preservation row carries the longest fixture chain (declare → force `STALE` → re-derive → re-read) → `70`;
  the negative existence probe is a sweep plus three counts → `20`.
- **The register is RE-CHECKED and UNMOVED again by the round-4 closing remand, re-reproduced from §7.1's own table
  rather than copied:** **7 rows**; the seven ids `P-IM-33`…`P-IM-37`/`P-SM-10`/`P-TP-8` (no eighth, no alias); the cap
  vector `[60, 60, 60, 65, 65, 70, 20]` element-wise; `Σ = (60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400 ≤ 400` ✔;
  every row ≤ 100 (max 70) ✔; the tally `IM 5 · SM 1 · TP 1 = 7` ✔; the seven `strat:` ids and tags unmoved.
  **What round 4 changed in §7.1 is two cross-references inside two rows' existing cells** — `P-IM-35`'s observable and
  `P-TP-8`'s invariant now point at §4.2 **item 9** and at §2.4 **item 6**'s needle rule respectively — **and no
  invariant's meaning, cap, id, kind, tag or `strat:` id moved**; §7.4's pins are untouched, and no census figure in
  §13 is added, moved or re-derived, because the two clauses state behaviour and probe form rather than a count.
  ***(A1 REMAND ROUND 4, 2026-09-22 — the closing remand's own re-check note.)***

### 7.3 The execution plan

1. **Seed:** one pinned `SEED` per layer, with each row's tag through the landed `row_seed(tag) =
   splitmix64(SEED ^ tag)` discipline (`tests/props_u4.rs:40-41`, `props_gnosis_server.rs:39`). **Tags are
   pinned in §7.1's table**: `A1PIM33`, `A1PIM34`, `A1PIM35`, `A1PIM36`, `A1PIM37`, `A1PSM10`, `A1PTP8`.
2. **Caps and executed counts are kept in SEPARATE constants** (the U3 layer's H6 rule,
   `props_u4.rs:59-62`): the caps are literal constants and each row's executed count is accumulated at runtime,
   so **no budget guard is a constant-vs-constant tautology**.
3. **`stop-after-5`:** a row aborts and reports at most **5** distinct counterexamples; its verdict line is
   `[<Property-id>][<Strategy-id>] HELD` / `BROKEN: <≤5 counterexamples>`, followed by
   `[<Property-id>] generated cases: N HELD=true|false`.
4. **Layer tally:** the layer reports **7/7 rows** with a verdict, the **executed** per-row counts, and
   `Σ caps = 400 ≤ 400` and **every row ≤ 100** held by the witness below.
5. **Skips are reported, never silent** (the `props_u4.rs` `U4_SKIPPED_*` precedent): if a generated instance is
   not executable under the unit's contract (e.g. a **persisted round-trip** instance in a target that cannot
   open a durable store), the row **counts and prints** the skip rather than shrinking its corpus silently.

### 7.4 The 7th budget-discipline witness — **OWED BY THIS UNIT** ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — THE *"OWED"* IN THIS HEADING IS THE SPEC-PHASE STATUS AND IS KEPT VERBATIM AS THE HEADING'S DATED RECORD; **in force the witness is LANDED** — `tests/props_a1.rs`'s `a1_layer_budget_discipline` (`:2913`), which the landed property target counts as its **8th** test (7 register rows + this witness). **Every pin below is discharged and re-derived this pass:** `caps.len() == 7`; the exact cap vector `[60, 60, 60, 65, 65, 70, 20]`; `Σ caps == 400`; every cap ≤ 100; the executed vector `[27, 23, 45, 31, 40, 29, 11]` with `Σ 206` (the pinned literal `A1_EXECUTED_TOTAL`), every executed count `> 0` and `≤` its own row's cap. **Item 3's `A1`-does-not-join-`1592` pin is unmoved and confirmed** (the witness asserts no other unit's total). This marker adds no clause and moves no cap, id, tag or `strat:` id.***)***

1. **The obligation, in terms:** a **7th** budget-discipline witness, in the shape of the six existing ones —
   `u2`/`u3`/`u5`/`u6_layer_budget_discipline` (`tests/props_gnosis_server.rs:4219`, `:5795`, `:8548`, `:11332`),
   `u4_layer_budget_discipline` (`tests/props_u4.rs:3158`), `d1_layer_budget_discipline`
   (`tests/props_dd1.rs:656`) — **none of which covers this unit.** The gate record names it explicitly
   (`gr8-enrich-and-shell-auth-review.md` STAGE 4 row **A1**: *"a **7th budget-discipline witness** (none exists
   for this unit today)"*).
2. **Its home and spelling (pinned here; the TestWriter lands it):** a `#[test] fn a1_layer_budget_discipline()`
   in `tests/props_a1.rs`, asserting: **`caps.len() == 7`**; the **exact cap vector**
   `[60, 60, 60, 65, 65, 70, 20]` element-wise (so a later edit cannot move one cap without moving the
   arithmetic); **`Σ caps == 400`** as a **literal**; **every cap ≤ 100**; every **executed** count `> 0` and
   **≤ its own row's cap**; and the **executed Σ** against a pinned literal (the U4 form, so a corpus edit fails
   on a literal instead of agreeing with itself).
3. **What it must NOT assert:** no other unit's cap total (the binary total is a **sum** of per-unit layers, not
   a per-unit violation — the `D1_BINARY_TOTAL_OTHER_TERMS` discipline, `props_dd1.rs:160-164`), and no
   constant-vs-constant equality that a tautology could satisfy. **AND — stated explicitly so the `1592` cells'
   fate is readable (SHOULD-FIX 12): `A1`'s `400` does NOT join the `1592` binary total, and this unit owes no
   edit to any `1592` cell.** ***(A1 REMAND ROUND 1, 2026-09-22 — SHOULD-FIX 12, THE BINARY-TOTAL QUESTION: the
   landed assertion is `tests/props_dd1.rs:693-698`, `sum + D1_BINARY_TOTAL_OTHER_TERMS == 1592` with
   `D1_BINARY_TOTAL_OTHER_TERMS = 400 + 127 + 355 + 310` (`:160-164`) — i.e. the printed terms are **D-D1's 400
   first**, then `U2 400 · U3 127 · U5 355 · U6 310`, and **U4's `400` is absent from the term list**; the spec
   side reads the same way (`docs/specs/p2-gnosis-server.md:2795-2797`: *"`1592` | `400 + 400 + 127 + 355 + 310`
   — **D-D1 = 400** first, then U2/U3/U5/U6 | the **in-force five-unit total**"*, with `U4`'s layer explicitly
   *"a sixth layer and is NOT added into either printed total"*, `docs/specs/u4-cursor-paged-reads.md:878-884`).
   **So the in-force reading, which `A1` states here rather than leaving to inference: the `1592` is a five-unit
   sum whose terms are named; `A1`'s caps are PER-UNIT (`Σ caps = 400 ≤ 400` for THIS layer only) and the unit
   joins no binary term — exactly U4's position, not U2's.** The two consequences a reader may otherwise get
   wrong: (a) **no `1592` cell moves in `A1`**, and the Implementer owes **zero** edits to
   `tests/props_dd1.rs` (the row is `[RED — code OWED]` for its own layer only, and `props_dd1.rs:695`'s literal
   `1592` is untouched by this unit); (b) if a **later** unit's same-unit pass chooses to admit `A1`'s `400` into
   the binary ledger, **that ledger is the supervisor's** (`u4-cursor-paged-reads.md:883`'s own rule) and it is
   **not** this spec's to move. **The row, the ids, the caps, `Σ` and the tally are all unmoved by this note.**)***
4. **The ids it pins:** `P-IM-33`…`P-IM-37`, `P-SM-10`, `P-TP-8` — the seven of §7.1, no eighth and no alias.

---

## 8. What the TestWriter derives (red-set readiness)

**The red set is derived from THIS FILE ALONE.** Its shape, per the gate record's own verification plan (STAGE 4
§Verification): **two new targets** (a conformance/blind target and `tests/props_a1.rs`) **plus the touched
landed integration/property targets** of §6.2, and **`compile-red from the new types/params is the honest red
set`**.

1. **The compile-red half** (§6.2): the absent symbols (`Authorship`, `Authority`, `AuthorshipSource`,
   `entity_canonical_authorship`, the new fields) and the seven missing arguments — the **223** call-site edits
   become compile errors until the Implementer lands the least code.
2. **The executable-red half** (§7): the 7 register rows, all `[RED — code OWED]`, plus the **7th budget
   witness**.
3. **The blind set** (round-trip, the three automatic-path rules, refusal-not-mint): a **new blind file**, per the
   gate record. Its claims are: the three carriers round-trip through a durable reopen; `canonical_id: None`
   records `System`; a merge records the `max`; `re_derive_community` preserves provenance; a **v1 artifact is
   refused**, and **a hand-edited v2 artifact that drops the `authorship` key is refused (never minted)**.
   ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — LANDED, with its counts re-derived this pass:** the blind set is
   `tests/blind_a1_authorship_provenance_greens.rs`, **16** tests (`a1g01`…`a1g16`, counted by
   `#[test]`/`#[tokio::test]` attributes), reported in its own gate-5 record
   `docs/specs/authorship-provenance-greens.md` at **16 GREEN / 0 RED / 0 NOT-EXECUTED** plus **4 documented
   NOT-VERIFIED cells**, every one of the four carrying its structural reason. This item's claim list is
   discharged as written.***)***
4. **What the red set must NOT include:** any route, wire-shape, golden or enumerator obligation (§1); any
   `InsufficientAuthority` rejection expectation (§2.4 — the correct expectation is its **absence**); any
   assertion that a lock can be turned on (§2.3).
5. **Trio expectation.** The gate record's baseline is `954 passed / 0 failed / 1 ignored` (47 binaries), and
   *"trio `954/0/1` → +A1's functions, `1 ignored` unchanged"*. The new targets add to the pass count; the plan
   is **`cargo test` green in both environment states**, the `1 ignored` unchanged, and `fmt --check` /
   `clippy --all-targets` clean.
   ***(PROOFREADER gate (A1), 2026-09-22 — THE TWO FIGURES IN THE SENTENCE ABOVE ARE THE DATE-STAMPED PRE-LANDING EXPECTATION
   AND ARE KEPT VERBATIM AS THIS ITEM'S RECORD; the landed trio figures differ, and the difference is stated here so
   a reader cannot take `954`/`47` for the landed state.*** **In force, and instrument-named:** the trio measured at
   `A1`'s landing (the supervisor's trio run, **the instrument is the supervisor's `cargo test` run, not a
   re-derivation by this docs-only pass**) is **`1000 passed / 0 failed / 1 ignored` on `50` test targets, identical
   with and without `GNOSIS_SERVER_OLLAMA_URL`** (hermetic), with `cargo fmt --check` exit 0, `cargo clippy
   --all-targets` **0 warnings** and `cargo build` clean. The pre-`A1` baseline of `954/0/1` **on 47 targets** is
   the expectation the passage above records, and `954` is the figure `docs/specs/dd2-retention-trim-greens.md`'s
   suite cell carries as the D-D2-time pass-time total — i.e. **the same number at a different date, not a
   contradiction**. **`1000 − 954 = 46`** and **`50 − 47 = 3`** are the landed deltas, and they reconcile with the
   unit's own target arithmetic: **22** (`tests/a1_authorship_provenance_conformance.rs`) **+ 8**
   (`tests/props_a1.rs` — the 7 register rows **+ the 7th budget witness**, §7.4) **+ 16**
   (`tests/blind_a1_authorship_provenance_greens.rs`) **= 46**, over the **3** new targets — every term of the
   arithmetic re-derived by this pass from `#[test]`/`#[tokio::test]` attribute counts in the three landed files
   (`22` / `8` / `16` matching test functions, the two `#[tokio::test(flavor = "multi_thread", …)]` declarations in
   the conformance file included). **What does NOT move:** the `1 ignored` (unchanged), the two-env-state rule, and
   the `fmt --check`/`clippy --all-targets` clean requirement — all three hold as written.***

---

## 9. Live battery — **NO row for `A1`**

**`A1` owns no live-battery row**, and the reason is structural, not an omission: a live battery criterion must
be **spawn-observable** (the `R-L*` rows run against a spawned `gnosis-server` over HTTP), while `A1` is
**lib-only**: all seven surfaces are **unrouted** (§1), so **nothing about `authorship` is reachable through a
spawned bin** in this unit. A live row could only assert the bin's *pre-existing* behaviour, which is no
criterion. The one spawn-adjacent behaviour `A1` does touch — the **`FORMAT_VERSION 1 ⇒ 2` refusal** — is
already carried by a **lib-level** conformance test (`tests/dd1_durable_store_conformance.rs:580-615`, §5.2
item 5) and by `open_store`'s exit path (`src/bin/gnosis_server.rs:893-899`), which the D-D1 battery's own rows
exercise. ***(A1 REMAND ROUND 1, 2026-09-22 — NOTE 13, THE DATED-REPORT RECONCILIATION CELL ADDED BECAUSE THIS PARAGRAPH LEANED ON "THE D-D1 BATTERY'S OWN ROWS" WITHOUT SAYING WHAT THE BUMP DOES TO THEIR PRINTED FIGURES: the two dated live reports carry the literal `version 1` / `expected version 1` as their PASS-TIME readings — `docs/specs/dd1-durable-store-live-report.md:82` (*"header version `1`"*), `:83` (*"artifact header `1`"*), **`:84`** (*"future version 99 … `store format version 99 is not the expected version 1`"*), `:148`, `:159`, and `docs/specs/dd2-durable-store-live-report.md:131`, `:168`, `:196`. **Post-bump a re-run of the same probe reads `expected version 2`**, so those literals are **pass-time records of an earlier build, not live assertions** — and they stay correct as records: **no landed TEST asserts `version 1`** (measured: `tests/dd1_durable_store_conformance.rs:581-615` asserts only `found != expected`, and no `tests/` file contains the literal), so the bump makes **no test red** and **no live criterion moves** (`R-L5`/`R-L6`'s criteria are written against the *artifact* and the *fail-closed exit*, not against the digit). **The reconciliation rule for a future live re-run, stated once: a re-run's report is a NEW dated record; it must not be edited back into the old one, and a re-run that prints `2` is the expected result rather than a regression.**)***

**The wire-parameter half rides `A2`'s new row `R-L9`** (`gr8-enrich-and-shell-auth-review.md` §A1: *"the
wire-parameter half rides **A2's** new row `R-L9`"*; STAGE 4: A2 *"must carry … the live row **`R-L9`** (+ §3.6's
row count FIVE ⇒ SIX)"*). **`A1` must not add, edit or reserve an `R-L*` row** — and, because `A2`'s routes are
the only wire surface the parameter can reach, an `A1`-authored live row would be unspawnable by construction.

---

## 10. The consumer appendix — 7 clauses, clause-name-first, landed at `engine-wire-contract.md` §14.3

**Where it lives and why there.** The consumer-facing half of `A1` is **`docs/specs/engine-wire-contract.md`
§14.3**, a **new subsection** authored **in this unit** (the row/cell is `§14.3` itself; the precedent is
`durable-store-spec.md` §8A, the D-D1 shell-interface amendment, and §14.1/§14.2 beside it). **Why that file:**
§14 is the contract's own *"Cross-references and ownership hand-off"* section — §14.1 is the `GRQ-8` refusal and
§14.2 is the per-route transport-posture appendix — so a consumer-facing interface appendix belongs in §14's
region, **not** in this file and **not** in the canonical `gnosis.md` (which is cited, never edited, §11).
**The §14.3 subsection adds no route, no wire field, no variant, no §11 row and no lib-visible item**, so the
file's section count and every census figure stand (§8A.5's own discipline).

**The 7 clauses, clause-name-first (each pins what the shell may rely on and cites its contract cell):**

| # | clause name | what it pins | cites |
| --- | --- | --- | --- |
| **1** | **THE PER-ACTION AUTHORSHIP PARAMETER — AND ITS REQUIRED-NESS** | every call the shell makes to an enrichment/manual-override surface (and to the fact-writing surfaces) **must present** an `Authorship`; it is a **required** argument, not an option, so a caller **cannot** omit it. The shell decides *which* rank to present per action (§10 clause 7), and the engine persists the authoritative copy of what it presented. | this file §3; `gnosis.md` §4.2.8/§4.2.9/§4.3.1 |
| **2** | **THE AUTHORITY ORDER — AND THAT IT IS NOT AN AUTHORIZATION CHECK TODAY** | the order is exactly `System < Agent < LlmHost < HumanJunior < HumanSenior`, and **no call is refused, gated or arbitrated by it in this unit**: the engine **records** a rank, it does not **enforce** one, and there is no lock, no flag and no configuration to turn one on. A shell that expects a `403`-class refusal for a low rank will get a successful write. | this file §2.3/§2.4; `docs/decisions.md`'s `AUTHORSHIP-SOURCE-PROPERTY` (the lock's default-OFF clause) |
| **3** | **THE DISPLAY SEMANTICS OF THE SIX `(source, authority)` RENDERINGS** | the `source` dimension renders as **six** distinct `(source, authority)` combinations the UI must label distinctly — `Human/HumanJunior`, `Human/HumanSenior`, `Agent/Agent`, `LlmHost/LlmHost`, `System/System`, **and the off-diagonal "attribution ≠ rank" rendering** (a `source` whose `authority` is not that source's canonical rank — legal and persisted verbatim). The shell must render **both components** and must not infer one from the other; a rendered label is **attribution**, not a claim of who is *allowed* to edit. | this file §2.2/§2.3, §3 note 4; `docs/specs/authorship-source-review.md` §1 |
| **4** | **THE CANONICAL-KEYED ENTITY MAP** | resolved-entity provenance is keyed **by the canonical**, read through the accessor (§2.5); an alias key reads `None`. A shell that wants an entity's provenance **reads it for the canonical** (following `resolveEntities`' returned `canonicalId`), and `ResolutionResult` itself carries **no** authorship field. | this file §2.1/§2.5; §4.2.9.1 |
| **5** | **THE MERGED-FACT RULE** | a merge's merged record carries the **`max` (whole `Authorship`) of the facts merged**, ties broken by first appearance — so a merge **never downgrades** a higher-authority member's provenance, whatever rank the calling shell presented. | this file §4.2 (the user's R-C) |
| **6** | **WHAT THE SHELL MUST NOT ASSUME** — no lock, no rejection, no `InsufficientAuthority` | the shell must **not** assume (a) that a lower-authority write is refused; (b) that any error code naming authority exists — **`InsufficientAuthority` is RESERVED and has no variant, no wire code and no §11 row**, so a client matching on it can never fire; (c) that provenance is a permission; (d) that `re_derive_community` re-stamps or clears provenance (it preserves it); (e) that a v1 durable artifact is readable — the format version is **bumped and old artifacts are REFUSED** with a non-zero exit before the bind, with the diagnostic `store format version {found} is not the expected version {expected}`. | this file §2.4, §4.3, §5.2, §9 |
| **7** | **THE SHELL'S OWN AUTHORITY ↔ CALLER MAPPING STAYS SHELL-SIDE (C5)** | **which** caller identity corresponds to **which** `{source, authority}` pair is the shell's mapping and **is not** an engine policy — the engine holds no user-facing credentials and does no authorization (the `C5` boundary record: *"authorization gate → SHELL"*; `GNOSIS-RBAC-EDIT-ENFORCEMENT`). The engine records what it is told; the shell decides what it tells. | **the `C5` boundary record: `docs/research/astrographer-engine-shell-boundary.md:87`** (*"C5 RBAC to selective versions | SHELL | the authorization gate at the access boundary → SHELL"*) — **the citation corrected in place by SHOULD-FIX 11, see the marker**; plus this file's own shell-owned items (`engine-wire-contract.md:227`/`:1979` — **bind/auth/TLS + loopback enforcement**, which carry **no** `C5` label and are NOT the `C5` cells); `gnosis.md:898-903` (the engine holds no user-facing credentials). ***(A1 REMAND ROUND 1, 2026-09-22 — SHOULD-FIX 11, ALIGNED WITH THE LANDED §14.3 NOTE 1: this cell read *"`docs/specs/engine-wire-contract.md:227`/`:1979` (the `C5` boundary cells); `gnosis.md:898-903` …"* — **`engine-wire-contract.md` carries NO `C5` cell at all**: its boundary list ends at **C4** (`:1955-1957`, *"Boundary C4 (as-of-N reconstruction)"*), and the only `C5` record in the repo is `docs/research/astrographer-engine-shell-boundary.md:87`. The two cited lines are real and correctly named items — `:227` = *"Bind/auth/TLS + loopback enforcement (recorded **shell-owned**)"* and `:1979` = *"Bind-loopback + auth/TLS policy (recorded shell-owned) + loopback enforcement"* — but they are **not `C5` cells**, so the parenthetical that called them that is superseded. **The landed `engine-wire-contract.md` §14.3 note 1 already carried this correction; this A1 cell now says the same thing, which is what aligning the two cells means.** Clause 7's **meaning is unchanged** — the mapping stays shell-side — and **`engine-wire-contract.md` needs no further edit for this finding.** The related boundary motion, recorded so the shell is not surprised: gate-1 moves the boundary to *"transport authentication → ENGINE; policy authorization stays SHELL"* (`GNOSIS-ENGINE-TRANSPORT-AUTH` superseding `GNOSIS-RBAC-EDIT-ENFORCEMENT`) — **which does not make `authority` an authorization input** (clause 2 stands).*** |

**§10 note 1 — the appendix is a CELL, not a file (the same-unit obligation on `engine-wire-contract.md`).**
Because the `edit` instrument cannot match multi-line `old_string`s, the landed form is a **single-line-anchored
insertion**: the new `### 14.3 …` heading and its table are inserted **between §14.2's last paragraph
(`engine-wire-contract.md:2015`) and the `---` at `:2017`** that closes §14's region before `## 15` (`:2019`).
**The exact cell is: `docs/specs/engine-wire-contract.md`, new subsection `§14.3`, anchored at the line
immediately after the `:2015` paragraph.** Recorded here as a **same-unit obligation on that file** ***(APPENDIX LANDED 2026-09-22 — THE OBLIGATION IS DISCHARGED AND THIS CELL IS NO LONGER "OWED": the 7-clause appendix is `docs/specs/engine-wire-contract.md` **§14.3** (*"Appendix — the consumer-facing interface of the authorship-provenance unit (`A1`) …"*), landed by this pass as a new subsection inside §14's cross-reference/hand-off region **between §14.2's last paragraph and the `---` that closes that region before `## 15`** — the adjacency this note names. **Measured after the insertion:** the `### 14.3` heading is `engine-wire-contract.md:2015`, so the two line numbers quoted above (`:2015` for §14.2's last paragraph, `:2017` for that `---`) are now the **pre-insertion** reading and have moved (`:2052`/`:2054`); **the obligation was stated by clause name and by adjacency for exactly this reason, and the landing is verified that way.** What landed, one line each: the **7-clause table** (clause *n* = this file's §10 clause *n*, by clause name, each citing this file's cells rather than restating their semantics), the **six-rendering table** (the five diagonals + the off-diagonal *"attribution ≠ rank"* class, with the exact serde token spellings), and **§14.3 notes 1–4** (the `C5` citation correction — this file's §10 clause 7 cites `engine-wire-contract.md:227`/`:1979` as *"the `C5` boundary cells"*, while that file carries **no** `C5` cell; the true `C5` record is `docs/research/astrographer-engine-shell-boundary.md:87`, and the `:227`/`:1979` hits are the **shell-owned bind/auth/TLS + loopback** items, correct for what they name — plus the fail-closed-boot note, the rendering discipline, and the **routing / wire-parameter half is `A2`'s** note). **The prose of this cell is unchanged and is kept verbatim — the marker is inserted mid-sentence, so the cell's two wrapped lines above keep their exact wording as this cell's dated record; the appendix adds no route, no wire field, no error code, no §11 row, no golden and no lib-visible item, and this marker moves no census figure.***)***, so a
reviewer can verify the landing by clause name (`§14.3`) and by adjacency, not by a line number that this pass's
own insertion would move. ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 6, THE APPENDIX CONTRADICTION RECONCILED IN THIS CELL, THE ANCHORS RE-MEASURED: the two paragraphs above state the obligation and its landing, and this note is the in-force reconciliation of the two readings a reviewer found side by side — the note's first sentence describes the insertion as an OWED same-unit obligation with **pre-insertion** anchors, while the dated marker inside it records the landing. **Both halves are now stated in one reading:** the obligation was **OWED**, and it has been **DISCHARGED** — the dated `APPENDIX LANDED 2026-09-22` marker is the in-force half, and the *"inserted between §14.2's last paragraph and the `---`"* clause plus its two line numbers are the **pre-insertion** anchors, kept verbatim as this cell's record (as the marker itself says). **RE-MEASURED THIS PASS, so the landed state is verifiable by number as well as by clause name:** the `### 14.3` heading is **`docs/specs/engine-wire-contract.md:2015`**, §14.3's last paragraph before the region's closer is at `:2052-2053`, the `---` that closes §14's region is at **`:2054`**, and `## 15` follows at **`:2056`** — i.e. the appendix sits exactly where this note predicted, one region over from `## 15`. **THE ONE CONSEQUENCE THAT MOVES A WORD IN THIS FILE, named because the reviewer asked for it explicitly: the "no existing file was edited" clause is a statement about the AUTHORING pass and is superseded as a statement about the tree** — see §6.1 note 3's ***(A1 REMAND ROUND 1, 2026-09-22)*** marker, which now says in terms that **this unit's only existing-file edit is the `engine-wire-contract.md` §14.3 insertion, and it is landed**. **What does NOT move:** clause count 7, the clause/authority table, and the `no route, no wire field, no variant, no §11 row, no lib-visible item` pin — §14.3 adds none.***)*** ***(A1 REMAND ROUND 2, 2026-09-22 — MUST-FIX, THE CELL'S OWN "ONLY EXISTING-FILE EDIT" CLAUSE QUALIFIED: the clause this cell carried, kept verbatim as its record, read *"this unit's only existing-file edit is the `engine-wire-contract.md` §14.3 insertion, and it is landed"*. **In force, the whole list — TWO existing files, because an "only" clause must name every file the unit's landing touches:** **(i) `docs/specs/engine-wire-contract.md`** — the §14.3 insertion, **LANDED** (this cell's own dated `APPENDIX LANDED 2026-09-22` marker); **(ii) `docs/specs/durable-store-spec.md`** — **five marker cells OWED by this unit's LANDING pass and UNWRITTEN today** (`:164` F-1's §2.1 class-table row · `:189` §2.2's pinned recovery invariant · `:224` §2.3's corpus clause · `:2523` §8A.1's `F-1` cell · `:1799` `P-IM-20`'s own invariant cell), each of which must name the new **`Corpus.entity_authorship`** term (§6.1 **row 14** carries the obligation list and the what-each-must-say detail, §6.1 note 3(a) carries the same reading). **Why this clause is in this cell too, and not only in §6.1:** a reader who reaches §10 through the appendix should not have to find §6.1 to learn that the unit's landing touches a second existing file. **What does NOT move:** clause count **7**, the clause/authority table, the `no route, no wire field, no variant, no §11 row, no lib-visible item` pin, and the **appendix half's own status** (LANDED). **What this pass did:** it edited **neither** of the two files — the `durable-store-spec.md` cells are named obligations with their pending status, because naming them is this pass's job and landing them is the landing pass's.***)***

**§10 note 2 — what the appendix does NOT do.** It adds no route, no wire field, no error code, no §11 row, no
golden and no lib-visible item; it changes **no** route behaviour and adds **no** enforcement (§14.2's own
posture rule). It is the shell's contract **for the half it must implement after `A1` lands**.

---

## 11. Tracker / record obligations — **the supervisor's**, named so the sweep is complete

**This pass writes none of these** (constraint: docs-only, and the trackers are the supervisor's).

| # | record | location | what it must say once `A1` lands |
| --- | --- | --- | --- |
| 1 | **the new ACTIVE decision row** | `docs/decisions.md` | a row **from** `AUTHORSHIP-SOURCE-PROPERTY` (whose own row at `:125` stays as its dated record) recording that the property is **code-bearing-landed** as unit `A1`: the three carriers, the seven parameters, the order rule pinned by an order test, the three automatic-path rules, the R-C `max` rule, the R-D scope ruling, the `FORMAT_VERSION 1 ⇒ 2` refusal, and that the lock remains RESERVED (no §11 row). |
| 2 | **the `ENRICH` row** | `docs/next-steps.md` (the `ENRICH` row at `:1133`) | that **`A1`'s spec is authored** (this file) and that `A1` is the first unit of the split; `A2` remains its dependent and now **may** be specced (its register's id space is reserved: `P-IM-38…`/`P-SM-11`/`P-TP-9`). |
| 3 | **the authorship row** | `docs/pending.md:58` | the SPECULATIVE row becomes an active-unit record: `A1`'s contract is authored here; the revisit condition's first disjunct (`AUTHORSHIP-SOURCE-PROPERTY` code-bearing) is **in progress**, and the row must stop calling the property *"doc/design-only now"*. |
| 4 | **the consumer ask** | `docs/HANDOFF.md:99` | the existing consumer-side ask gains the **`A1` half**: the shell owes the **per-action authorship mapping** and the six-rendering display semantics, and the engine has now **authored** its half (this spec + `engine-wire-contract.md` §14.3) — the ask is *"adopt the appendix; author your own spec"*, not an engine patch. |
| 5 | **the upstream reconcile** | `docs/HANDOFF.md` (a new or existing upstream row) | the canonical `docs/specs/gnosis.md`'s **§4.2.8/§4.2.9/§4.3** do **not** yet mention `authorship`; the reconcile is an **upstream ask** (this repo must not edit the canonical copy). **Named so the sweep is complete; this pass writes no tracker.** |

---

## 12. Residuals — what the gate record left under-pinned, and what this file had to decide

Each is stated with **what I decided** and **why**, so a reviewer can overturn any one of them explicitly rather
than by reading a silent choice.

| # | the gate record's gap | this file's decision | why |
| --- | --- | --- | --- |
| **1** | The architecture record spells the attribution type **`Source`**, which **collides** with the landed §4.5.1 `Source` (`src/store/mod.rs:691`, re-exported at `src/lib.rs:137`) — a hard compile error. | **`AuthorshipSource`** (§2.2 note 1), with the field named `source`. | The decision's own design pass chose `AuthorshipSource`; the gate record's `Source` is unusable as written. `Authority` has no collision and keeps its spelling. |
| **2** | The register's kind split is stated as **`IM×4 · TP×2 · SM×1`** while its id list is **five `P-IM-*`**. | **IM × 5 · TP × 1 · SM × 1** (§7.2), ids and caps unmoved. | The ids and the caps are what the gate record verified against the tree; the tally was internally inconsistent with its own list. `7 rows` and `Σ caps = 400 ≤ 400` are unmoved. |
| **3** | The design pass's table puts `authorship` on the **options structs** as `Option<Authorship>` (`authorship-source-review.md:48-51`), which the architecture stage **contradicts** (explicit required parameter). | **The parameter form wins** (§2.6); the options-field form is recorded as superseded. | The architecture record is the later, more specific authority, and its stated reason (non-fabricability by construction) is the unit's purpose. Consequence: the option/input-struct literals need no edit — **117** of them (§6.2 note 1; this cell said `~73` until MUST-FIX 9 re-measured it, and **0 edits** is the unmoved half). |
| **4** | The gate record names `CommunityContext {` as **"propagate-or-exclude"** without deciding. | **EXCLUDE** (§6.1 note 1). | It is an F4-frozen **read** shape in a unit that owns recording, not read-shape changes; a consumer reads provenance from `get_community`. `A2` may amend it with its own set. |
| **5** | R-C fixes the **`max` authority** but not the merged record's **`source`** or its **tie-break**. | **The whole `Authorship` of the highest-authority member**, ties by **first appearance in `fact_keys`** (§4.2 item 3). | A `max` over an order needs a total, deterministic selection function; taking the member's whole `Authorship` keeps `source` consistent with `authority`, and an order-based tie-break removes map-iteration nondeterminism. |
| **6** | The gate record does not say whether `re_derive_community` (or `set_reference_state`) preserves or clears provenance; it only says "no authorship write". | **PRESERVES** it, and takes no parameter (§4.3). | The surfaces author no content; a cleared provenance would be a provenance the engine fabricated (absence). |
| **7** | The gate record does not name the **accessor's** spelling, its key discipline beyond "keyed by canonical", or its `ResolutionResult` interaction. | **`entity_canonical_authorship(&(DocumentId, NodeId)) -> Result<Option<Authorship>, StoreError>`** (§2.5), mirroring `entity_alias_canonical`; `ResolutionResult` **unchanged**. | The gate record requires *"a read accessor mirroring `entity_alias_canonical`"*; mirroring its shape is the only reading that satisfies both that clause and the `Ok(None)`-for-absent discipline. |
| **8** | The gate record does not pin the **persisted key spelling**. | `authorship` / `source` / `authority`, variant names as written, **no serde rename** (§5.3 item 4). | The crate renames only in `src/wire/`; the store types serialize verbatim, and `A1` adds no wire surface. |
| **9** | The gate record says the **v1 refusal** is `parse_header → FormatMismatch → load_corpus → open_store → bin exit 1`, but not **which** `Corrupt`-vs-`FormatMismatch` class a **hand-edited v2 artifact that drops the key** falls in. | **`Corrupt`** (the `serde_json` parse failure path, `durable.rs:1457-1458`) — fail-closed, never minted (§5.3 item 2). | The `#[serde(default)]` prohibition exists precisely to make that artifact a parse failure; this file names the class so the blind set can assert it. |
| **10** | The gate record's **~230 call-site edits** figure was not enumerated per file, in the record or here. | The **total** is measured and pinned — **223** `tests/` call sites, **0** in `src/` (§6.2) — **and the per-file split IS now published** (§6.2 note 0: `44 · 39 · 34 · 27 · 18 · 18 · 15 · 11 · 9 · 7 · 1 · 0 = 223`, the reviewer's count, `blind_*` = **0**). ***(A1 REMAND ROUND 1, 2026-09-22 — MUST-FIX 5: this cell read *"and **§6.2 note 0 states, in terms, that no per-file split is claimed** because this pass could not verify one that sums back to 223"*; that reading is superseded in place — the split exists, sums to the measured total, and §6.2 note 0 now prints it.***)*** | The figure must reproduce from its own terms; the **total** is the terms, and the split is the **same count's** per-file face. The red set remains a **compile-error set**, so the compiler enumerates the sites precisely and a stale per-file count cannot pass silently (§8.1). |
| **11** | **The derive/order contradiction**: §2.2's block derived `PartialOrd, Ord` on `Authorship` (`{source, authority}`) while §2.2 note 2 forbade an order on `AuthorshipSource` — a hard compile error, found at the spec gate (**MUST-FIX 1**). | **`Authority` is the only ordered type** (§2.2 note 2, §2.3 item 2): `AuthorshipSource` derives none, `Authorship` derives none, and **the lock's key is the `authority` component alone**. | **The order rule must be the lock's key, and the lock's key is one field** (§2.3 item 4: `authority(new) >= authority(prior)`); a two-field lexicographic key would be a *different* key than the decision pins. The derivable answer is also the sound one: `derive(Ord)` requires `Ord` on **every** field, so ordering `Authorship` is only possible by giving `source` an order the unit forbids, and a hand-written `impl Ord` over `authority` alone would contradict `Eq`'s two-field equality. **Consequence: `Authorship` has no order, so no `source`-based comparison exists to misuse — and `P-IM-33`'s order arithmetic (25 = 10 strict-`<` + 10 strict-`>` + 5 equal) is over `Authority`, so it still reproduces.** |
| **12** | Nothing pinned **what happens to the prior canonical's `entity_authorship` entry** when a later `resolve_entities` call turns that node into an alias (the path-compression/flip case, `src/store/mod.rs:4604-4624`) — the state `P-IM-36`'s `Ok(None)`-for-an-alias claim depends on (**MUST-FIX 7**). | **REMOVE** (§2.5 item 2): the entry is removed, with its pre-image recorded for rollback. | Keeping it would make `entity_canonical_authorship(alias)` return `Some(old)`, contradicting the accessor's own contract; **re-keying** it onto the new canonical would re-stamp a record the engine did not author (the fabrication door §4.3 item 3 closes). The cost — a node that stops being canonical loses its provenance — is stated in the cell rather than hidden, and history-keeping provenance is left to a future unit with its own decision, because this map is a **current-state** map, not a log. ***(A1 REMAND ROUND 2, 2026-09-22 — NOTE, THE PIN IS CONFIRMED AS A DESIGN-INTENT CALL AND THE REMAND'S OWN READING IS RECORDED: round 2 adjudicated this cell and left it **unmoved** — *finding 7's REMOVE-on-path-compression is a **design-intent call, not a derivability defect*** — so **the REMOVE pin stays in force and nothing in §2.5 item 2, `P-IM-36`'s observable or this cell changes**. Recorded here in the cell so a later round reads the pin as a decided design intent rather than an under-pinned default: the *"KEEP / REMOVE / RE-KEY"* choice is forced by the accessor's own contract (a kept entry would make `entity_canonical_authorship(alias)` return `Some(old)`, contradicting `P-IM-36`'s `Ok(None)`-for-an-alias claim) and by the fabrication door re-keying would open; the cost — a node that stops being canonical **loses** its provenance — is stated in §2.5 item 2 rather than hidden, and transition-history provenance is left to a future unit with its own decision.***)*** |

---

## 13. Census and cross-references (each figure reproduces from its own terms)

| figure | value | its own terms |
| --- | --- | --- |
| the seven surfaces | **7** | 4 enrichment + 3 fact-writing (`§3`'s table) |
| the three carriers | **3** | `Community.authorship`, `Fact.authorship`, `entity_authorship` |
| the three automatic-path rules | **3** | `System`-for-engine-chosen · merge `max` · `re_derive_community` writes none (§4) |
| the types added | **3** | `Authorship`, `Authority`, `AuthorshipSource` (§2.2) |
| the `lib.rs` re-exports added | **3** | `Authority`, `Authorship`, `AuthorshipSource` — the three names on the one `pub use self::store::{ … }` list at `src/lib.rs:133-134` (read this pass; the `A1` marker's three names at `:127-132`), against the superseded *"two"* §6.1 row 12 carried (**A1 REMAND ROUND 3, 2026-09-22 — MUST-FIX S-2: the row added so the figure reproduces from its own terms; the superseded count is kept in that row's dated marker**) |
| the register rows | **7** | `P-IM-33`…`P-IM-37` + `P-SM-10` + `P-TP-8` (§7.1) |
| the register kinds | **IM 5 · SM 1 · TP 1 = 7** | §7.1's own table |
| `Σ caps` | **400 ≤ 400** | `(60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400` |
| max row cap | **70 ≤ 100** | §7.1's own table |
| the new budget witness | **1** (the 7th) | the six existing are `props_gnosis_server.rs` ×4, `props_u4.rs` ×1, `props_dd1.rs` ×1 (§7.4) |
| `tests/` call-site arguments owed | **223** | the measured sweep (§6.2) — **with its per-file split published** in §6.2 note 0 (`44 · 39 · 34 · 27 · 18 · 18 · 15 · 11 · 9 · 7 · 1 · 0 = 223`; **`blind_*` = 0**, MUST-FIX 5) ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — BOTH TERMS ARE PRE-LANDING READINGS AND ARE KEPT VERBATIM AS THIS ROW'S RECORD; the in-force reading is §6.2's PROOFREADER marker.*** **`223` is the number of ARGUMENTS the Implementer owed the eleven landed targets** (a pre-landing edit count, unmoved as the unit's §8.1/§13 red-set figure), and **`blind_*` is NOT `0` in the landed tree** — this unit's own blind set, `tests/blind_a1_authorship_provenance_greens.rs`, calls all seven surfaces (**39** call sites, re-derived this pass). A post-landing sweep of `tests/` for the seven call spellings returns **352** matching lines, of which the eleven pre-landing targets carry **226** and the three new `A1` targets **126** — **different quantities from `223`, which this docs-only pass cannot reproduce from the landed tree** (stated as the gap it is, §6.2's marker). **No figure in this row is moved by this marker.***)*** |
| `src/` call sites of the seven surfaces | **0** | the measured sweep (§6.1 note 2) — **re-verified this pass: `0` remains TRUE of the landed tree** (a sweep of `src/` for the seven call spellings outside `src/store/mod.rs`'s own definition sites returns nothing) |
| option/input-struct literal edits owed | **0** — of **117** literal sites in the class | the parameter is **not** a field (§2.6); the class count **117** is the reviewer's measured figure (§6.2 note 1, where the superseded `~73` is kept in place) |
| test-side `Community`/`Fact`/`ResolutionResult`/`CommunityContext` literals | **0** | the measured sweep (§6.2 note 2) |
| `FORMAT_VERSION` | **1 ⇒ 2** | `src/store/durable.rs:268` (§5.2) |
| `route_bijection()` rows | **17 — unmoved by `A1`** | `src/server.rs:76-98`; `A1` adds none, `A2` takes `17 ⇒ 21` |
| `StoreError` variants | **22 — unmoved** | 21 unit + `ValidationError(String)` (§2.4) |
| §11 rows | **22 — unmoved** | `engine-wire-contract.md:1447-1484` (§2.4) |
| `code_table()` rows | **22 — unmoved** | `engine-wire-contract.md:990` (§2.4) |
| `InsufficientAuthority` occurrences in `src/`/`tests/`/`Cargo.toml` | **0** — **TRUE half, re-measured this pass** ***(DOCUMENTATION REVIEW gate (A1), gate 8, 2026-09-22 — the in-force token figure is re-derived once, in §7.1 note 5's DOCUMENTATION REVIEW marker: **21 matching lines in 9 files** at the default scope, **10 in 8** with this file's own moving self-reference excluded, **+2 in 2** when `archive/reviews/` is addressed explicitly, and the load-bearing `0` in `src/`/`tests/`/`Cargo.toml`. The figures this row prints later are that cell's dated record, not the in-force reading.)*** | the measured sweep (§2.4 item 6); the same sweep's in-tree figure is **INSTRUMENT-BOUND and is not one number** — the superseded *"18 hits in 9 files"* is **kept verbatim in that cell and in `P-TP-8`'s observable as their dated record**, and the in-force reading is **§2.4 item 6's PROOFREADER marker and §7.1 note 5**: **11 matching lines in 7 files under `docs/` alone**, **13 in 9** when `archive/reviews/` is addressed explicitly, **24 in 10** when this file's own moving self-reference is counted (the superseded reading *"17 matching lines in 8 files"* is the dated record of that same cell) ***(PROOFREADER gate (A1), 2026-09-22 — the figure re-derived with its instrument (a line-level literal-token sweep, `grep`-class) and each scope named; **the census figure that matters is the `0` in this row's own left-hand column**, re-verified by three explicit sweeps.***)*** — **not** the superseded *"ZERO … in `docs/specs/`"*, and re-derived in §2.4 item 6's ***(A1 REMAND ROUND 1, 2026-09-22)***, ***(A1 REMAND ROUND 3, 2026-09-22)*** and ***(PROOFREADER gate, 2026-09-22)*** markers |
| live-battery rows owned by `A1` | **0** | the surfaces are unrouted ⇒ not spawn-observable (§9); the half rides `A2`'s `R-L9` |
| consumer-appendix clauses | **7** | §10's own table |

**§13 note 1 — the hygiene re-check (landed with the round-2 remand, 2026-09-22, and re-runnable from these terms).** ***(A1 REMAND ROUND 2, 2026-09-22 — NOTE N2.)*** **Well-formedness of every table in this file, re-verified line by line after this pass's edits, every row this pass touched included:** every line beginning `| ` **ends with `|`**, and **no line is exactly `|`** (the defect the round-2 note asked to re-check) — the affected tables are §1's ownership table, §2.1's carrier table, §3's seven-surface table, §6.1's **14-row** site table (**row 14 added this pass**), §7.1's **7-row** register, §10's **7-row** clause table, §11's tracker table, §12's residual table and §13's census table. **The `Σ`, the caps, the ids and the tally are re-reproduced from their own terms, not copied:** `60/60/60/65/65/70/20` element-wise, `Σ = (60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400 ≤ 400` ✔, **every row ≤ 100 (max 70)** ✔, the seven ids `P-IM-33`…`P-IM-37`/`P-SM-10`/`P-TP-8` (**no eighth, no alias**) ✔, the tally **`IM 5 · SM 1 · TP 1 = 7`** ✔. **Caps and `strat:` ids are distinct:** the seven `strat:` ids are pairwise distinct and no two rows share a cap slot; and **no cell BEGINS with its own `strat:` id** — each row's `strat:` id sits in its own column, and the two rows whose observable cell *cites* a `strat:` id (a superseded reading kept verbatim) cite it **after** prose, never as the cell's first token. **The register figures this pass touched:** none — the only §7-adjacent change in this pass is `P-TP-8`'s observable and §13's token-census row (both re-derived, neither moving an invariant, a cap, an id, a kind, a `tag` or a `strat:` id). **THE SELF-CITATION HAZARD, STATED ONCE SO ROUND 3 CANNOT HONESTLY RE-FILE IT:** a `file:line` citation **into this same file** is invalidated by **any** insertion above it — this pass moved the token positions §2.4 item 6's marker lists (it was written before this pass's own insertions, and the in-force count has grown since) — so **a self-citation in this file is to be resolved by CONTENT (the clause and the phrase), never by position**: `:84`, `:178` and `:180` were stale **from round 1's own insertions**, not from a defect in the round-1 list's reasoning, and the honest expectation for round 3 is that **a probe re-locates the token by its clause** rather than trusting any number this file quotes about itself.

**§13 note 2 — THE LANDED `file:line` RE-ANCHOR (PROOFREADER gate (A1), gate 7, 2026-09-22): every position this file prints about the tree is resolved BY CLAUSE, and the landed positions are given here once.**
***(PROOFREADER gate (A1), 2026-09-22 — WHY THIS NOTE EXISTS, AND WHAT IT DOES NOT DO: the spec phase printed its tree anchors against the PRE-LANDING tree, and the landing itself added code to `src/store/mod.rs` (the three types, the two record fields, the accessor, the `entity_authorship` cell and the `resolve_entities` sidecar block) and to `src/store/durable.rs` (the corpus term, the gather, the restore loop and the version-bump comment), so a `file:line` in §2.1/§2.5/§3/§4/§6.1/§13 above resolves **~100–330 lines below where the clause it names now sits**. Every superseded position is **kept in place above as its dated record** — this file's own discipline — and the in-force resolution is this note. **No contract clause is renumbered, no register figure moves, and no position below is offered as a pin: §13 note 1's rule stands — a citation is resolved by CONTENT, never by position — and the positions are conveniences that a later edit may move again.*** **The instrument for every landed position is a read of the named file this pass (`src/store/mod.rs`, 7367 lines; `src/store/durable.rs`, 1754 lines; `src/lib.rs`, 178 lines; `src/server.rs`, 99 lines; `src/bin/gnosis_server.rs`), located by clause content — never by copying a number from another document.**

| clause that prints an anchor | the position it prints (dated record) | the landed position, and its instrument |
| --- | --- | --- |
| §0/§2.1 `Community` | `src/store/mod.rs:260-265` | **`:266-273`** (`pub struct Community` at `:266`, `pub authorship: Authorship` at `:272`) |
| §2.1 `Fact` | `src/store/mod.rs:322-330` | **`:375-384`** (`pub struct Fact` at `:375`, `pub authorship` at `:383`) |
| §2.1/§6.1 row 11 `Store.entity_authorship` | `src/store/mod.rs:1882`, `:2037` | **field `:2005`** (cell), **init `:2161`** (`Store::new()` at `:2143`) |
| §2.1/§5.1 `Corpus.entity_authorship` | `src/store/durable.rs:435` (and `communities` `:431`, `facts` `:433`) | **term `:457`** (`communities :437`, `facts :439`, `entity_resolution :441`; `struct Corpus` at `:421`, `#[derive(…, Default)]` at `:420`) |
| §2.1 note 3 `DerivedVectorEntry` (the `serde_json` tuple-key constraint the `Vec` form mirrors) | `src/store/durable.rs:447-454` | **`:477-483`** |
| §2.2 note 1 the landed `Source` (the collision) | `src/store/mod.rs:691-696`, `src/lib.rs:137` | **`:757`** (`pub enum Source`), **re-export still `src/lib.rs:145`** on the one `pub use` list (`:133-148`) |
| §2.2 note 2/§2.6 option + input structs | `:368-371`, `:375-378`, `:382-385`, `:434-437`, `:443-447` | **`DeclareCommunityOptions :422`, `ResolveEntitiesOptions :429`, `MergeFactsOptions :436`, `UpdateFactRequest :498`, `CandidateFact :507`** |
| §2.4 item 1 `StoreError` | `:1198` (doc comment `:1196-1197`, `DocumentNotFound` `:1200`) | **`:1262`** (the `pub enum` line; its variants follow at `:1263 ff.`) |
| §2.5 item 1 `entity_alias_canonical` | trait `:1538-1541`, impl `:4672-4678` | **trait `:1618-1621`, impl `:4930-4936`** |
| §2.5 item 1/§6.1 row 11 `entity_canonical_authorship` | declaration `:1538`, impl `:4672` | **declaration `:1632-1635`, impl `:4938-4956`** |
| §2.5 item 3 `ResolutionResult` | `:300-305` | **`:344-348`** |
| §3 the seven impl sites | `:4241`, `:4341`, `:4529`, `:4680`, `:4806`, `:4964`, `:5071` | **`:4365` (`declare_community`), `:4468` (`update_community_summary`), `:4663` (`resolve_entities`), `:4958` (`merge_facts`), `:5114` (`create_fact`), `:5283` (`update_fact`), `:5396` (`propose_candidate_fact`)** |
| §3 note 1 the trait (`pub trait RagStore` `:1317`; seven declarations) | `:1317`, `:1483`, `:1505`, `:1526`, `:1549`, `:1576`, `:1606`, `:1623` | **trait `:1381`; declarations `:1551`, `:1577`, `:1605`, `:1649`, `:1681`, `:1716`, `:1739`** |
| §4.1 item 1 the engine-chosen branch | `:4545-4556` | **`:4663-4705`** (the `None => …` arm producing `{System, System}` at `:4701-4704`) |
| §4.1 item 4 the guard, the drop and the commit | `:4559` (write guard), `:4604-4624` (flip), `:4638-4643` (guard-release comment + `drop(map)`), `:4644` (`commit_locked`), `:4649-4662` (H-2 rollback), `:4665-4669` (`Ok(ResolutionResult)`) | **`:4736` (guard), `:4757-4802` (canonical-drop + alias re-point loop), `:4815-4820` (comment + `drop(map);`), `:4875` (`commit_locked("resolve_entities", …)`), `:4880-4922` (rollback loops; the `entity_authorship` compare-and-set at `:4909`), `:4923-4927` (`Ok(ResolutionResult { … })`)** — the second sidecar's own record/rollback block is `:4821-4874`/`:4899-4919** |
| §4.1 item 4 / §2.5 item 2 `AliasTouch` | `:1970-1976` | **`:2095-2099`** |
| §4.2 item 4 the R-C reduce and the merged literal | `:4680-4782` (the mutation), `:4711` (gather), `:4736-4743` (literal), `:4750-4756` (persist) | **`:4958-5090` (mutation), `:4997` (gather), `:5043-5051` (literal), `:5058-5064` (persist)** |
| §4.2 item 6 the unchanged union/`updated_at`/conflict clauses | `:4719-4734`, `:4714-4718` | **`:5005-5020` (citation union), `:4998-5004` (conflict), `:5014-5020` (minimum-citation)** |
| §4.2 item 9 the two pre-write refusals | `:4958` (the surface), `:4971-4975`, `:4976-4980`, `:4970` (`let _ = _authorship;`), `:4981`, `:4988-4992`, `:5043-5051`, `:5058-5064`, `:5065-5074`, `:5058-5088` | **`:4971-4975` (empty-`fact_keys`), `:4976-4980` (membership), `:4970` (`let _ = _authorship;`), `:4981` (fact_store read), `:4988-4992` (unknown-key loop), `:5043-5051` (literal), `:5058-5064` (insert), `:5065-5074` (`commit_locked`), `:5075-5088` (the failed-commit pre-image pair)** — **the refusal positions the spec printed for this item already resolve correctly; only the `:4982-4984` unknown-wiki refusal is `:4982-4984` as printed** |
| §4.3 items 1/2 `re_derive_community` | `:5356-5405`, `:5363-5369`, `:5379-5382`, `:5383-5392`, `:5404` | **`:5686-5740`; read `:5693-5699`, the `Fresh` flip `:5709-5712`, the commit `:5713-5722`, the returned record `:5740`** |
| §4.3 item 1 the trait's parked-summary clause | `:1665-1668` | **`:1791-1794`** (inside the `re_derive_community` declaration at `:1786`) |
| §4.3 item 4 `set_reference_state` | `:1515` / `:4378` | **trait `:1588`, impl `:4512`** |
| §6.1 row 1 cell (a) | `:449-454` (marker `:456-464`) | **unchanged — `:449-454`, marker `:456-464`** (both re-read this pass and correct: the block header at `:450`, the prohibition at `:454`, the `A1 AMENDMENT` marker at `:456`) |
| §6.1 row 2 cell (b) | `:5162-5167` (marker `:5168-5173`) | **`:5206-5212` (the block; prohibition at `:5208`), `A1 AMENDMENT` marker `:5214-5219`** — **the printed `:5162-5167` is NOT this block:** in today's tree it is the `create_fact` `Fact` literal (cell (b) sits **below** that function's end, immediately above `list_facts` at `:5222`), so this is a **44-line drift**, not the one-or-two-line range-start drift the other rows show. **Re-read this pass; the clause resolves by content, the position does not.** |
| §6.1 row 3 the `Community` literal | `:4261-4266` | **`:4386-4393`** |
| §6.1 row 6 `update_fact`'s in-place mutation (and its pre-image `:5023`) | `:5024`, `:5023` | **`:5344` (`existing.value = request.value.clone();`), pre-image `:5343` (`let previous = existing.clone();`), the new authorship assignment `:5351`** |
| §6.1 row 8 `CommunityContext { … }` literal | `:5707-5713` | **the struct `:319-325`; the `get_community_context` impl `:6027 ff.`** |
| §6.1 row 9 the corpus pair (gather + literal + restore) | `durable.rs:745-751`, `:755-767`, `:1597-1605` | **gather `:768-773` (first sidecar) and `:779-785` (the new term); `Corpus { … }` literal `:789-802`; restore loops `:1633-1640` (first sidecar) and `:1646-1653` (the new term)** |
| §6.1 row 10 `const FORMAT_VERSION` | `durable.rs:268` (written at `:292`) | **`:274`** (`const FORMAT_VERSION: u32 = 2;`), **written by `header()` `:294-301` (the `to_string()` write at `:298`)** |
| §6.1 row 12 the types, the re-exports | `src/store/mod.rs:1317 ff.` / `src/lib.rs:126-140` | **trait `:1381 ff.`; the re-export list `:133-148` (the three names on `:134`), the `A1` comment block `:127-132`** |
| §6.1 note 3(b) `update_community_summary`'s in-place site | `:4358` (`community.summary = …`), clone `:4357`, restore `:4368-4372`, guard `:4351-4354` | **`:4486` (`community.summary = summary.to_string();`), clone `:4485`, the new authorship assignment `:4492`, restore `:4503-4506`, guard `:4479-4482`** |
| §6.1 note 4 the guard-release rule (comment + `drop(map);`, `:4643`) | `:4638-4642`, `:4643` | **`:4815-4819` (comment), `:4820` (`drop(map);`)** — the second guard's own region is `:4857-4874` |
| §6.2 the `blind_*` `KIND_SET` string list (U4's census, not a call site) | `tests/blind_u4_cursor_paged_reads_greens.rs:625-632` | **`:625-632`** — re-read this pass: **correct as printed** |
| §5.2/§7.1 note 4 the F-2 conformance test | `tests/dd1_durable_store_conformance.rs:580-615` (the rewrite at `:596-602`) | **`:579-615`** (the fn at `:581`, the `b'7'` rewrite at `:598`) — **the clause resolves; the printed range start is one line early** |
| §5.2 item 3 the diagnostic path | `durable.rs:299-327` (mismatch `:320-325`), `:187` (`FormatMismatch`), `:1455-1456`, `:1214-1218`; `src/bin/gnosis_server.rs:893-899`, `:1012-1015`; `durable.rs:192-204` (the `Display` arm `:197-200`) | **`parse_header :305-333` (mismatch `:326-331`), `OpenError::FormatMismatch :188`, `load_corpus` prop. `:1491`, `open_store` hop `:1251`; bin `:893-899` and the bind `:1013-1015`; `Display` `:193-205` (the `FormatMismatch` arm `:198-201`)** — **`src/bin/gnosis_server.rs`'s two ranges are correct as printed** |
| §5.2 item 5/§5.3 item 3 `Corpus::default()` first boot | `durable.rs:1219-1238`, `:414` | **`:1254-1275`** (the absent-path branch, `Corpus::default()` at `:1262`), **the derive at `:420`** |
| §5.3 item 2 the `Corrupt` parse-failure path | `durable.rs:1457-1458` | **`:1492-1493`** (`load_corpus`'s `serde_json::from_slice` → `OpenError::Corrupt`) |
| §5.3 item 4 the two wire-only `rename_all` sites | `src/wire/status.rs:13`, `src/wire/envelope.rs:13` | **re-read this pass: both correct as printed** |
| §12 item 1/§2.2 note 1 the landed `Source` | `src/store/mod.rs:691`, `src/lib.rs:137` | **`:757`, `src/lib.rs:145`** |
| §13 note 1's own token positions / §2.4 item 6's self-citations | the positions listed in §2.4 item 6's markers | **superseded by this file's own insertions — resolved by clause name only** (§2.4 item 6's PROOFREADER marker names them by clause for exactly this reason) |
| §13 census `route_bijection()` | `src/server.rs:76-98` | **`:76-99`** (`pub fn route_bijection` at `:76`, the **17** rows at `:79-97`, the closing `}` at `:99`) — **the row count `17` is re-verified: `11` CRUD + `3` retrieval-trio + `3` U4 = `17`** |
| §7.4 item 1 the six existing budget witnesses | `props_gnosis_server.rs:4219`, `:5795`, `:8548`, `:11332`; `props_u4.rs:3158`; `props_dd1.rs:656` | **all correct as printed EXCEPT the last: `d1_layer_budget_discipline` is `tests/props_dd1.rs:684`** (re-read this pass) — the five others resolve exactly |
| §7.4 item 3 / §12 the `1592` binary-total cells | `tests/props_dd1.rs:693-698`, `:160-164` | **`:722-723` (the `sum + D1_BINARY_TOTAL_OTHER_TERMS == 1592` assertion) and `:192` (the constant `400 + 127 + 355 + 310`)**, with the prose record at `:28`/`:176`/`:680` — **the arithmetic (`400 + 400 + 127 + 355 + 310 = 1592`, D-D1's `400` first, U4's `400` absent, `A1` owes `0` edits) is confirmed; the two printed ranges are pre-move positions** |
| §2.4 item 4 `request_decode_status` | `src/server.rs:51-66` | **`:56-67`** (the signature at `:56`, the **five** decode codes at `:59-63`, the `_ => return None` catch-all at `:64`) — **the clause (a transport-level status, no `StoreError`, no §11 row) resolves; the printed range start is five lines early** |
| §2.4 item 4 `server_status` (the §11 map's own renderer) | not printed | **`:19-49`** (`use StoreError::*;` at `:20`, the 22-arm status match at `:21-47`, `Some((status, e.wire_code()))` at `:48`) — **`server_status` does NOT carry the §11 row catalogue; it is the renderer beside it, which is why §2.4 item 2's `22 rows` figure is a §11-catalogue claim** |
| §13 census `code_table()` rows | `engine-wire-contract.md:990` | **not re-derived by this note** — see the census row's own marker; the landed property test asserts `code_table().len() == 22` (`tests/props_a1.rs:2390`) |

**What §13 note 2 does NOT do:** it moves **no** clause, **no** register row, **no** cap, **no** id, **no** tag, **no** `strat:` id, **no** `Σ`, **no** tally and **no** census *figure* — the census table above carries values the landing did not move (`7` surfaces, `3` carriers, `3` types, `3` re-exports, `7` rows, `IM 5 · SM 1 · TP 1`, `400 ≤ 400`, max cap `70`, `0` `src/` call sites, `0` option-struct edits, `0` test-side literal edits, `FORMAT_VERSION 1 ⇒ 2`, `route_bijection()` **17**, `StoreError` **22**, §11 **22**, `code_table()` **22**, live rows **0**, appendix clauses **7**), and it does **not** re-open or re-decide anything.*** ***(PROOFREADER gate (A1), 2026-09-22.)***

**Cross-references (by clause, never by edit):** `docs/specs/gnosis.md` **§4.2.8 / §4.2.8.1 / §4.2.8.4 /
§4.2.9 / §4.2.9.1 / §4.3.1 / §4.3.2 / §4.3.2a / §4.4.3 / §4.5.1 / §4.5.4 / §11 / §7.5(F4)**;
`docs/decisions.md`'s **`AUTHORSHIP-SOURCE-PROPERTY`**, **`RESOLVE-ENTITIES-AUTHORITATIVE-OVERWRITE`**,
**`RESERVED-ERRVARIANTS-DISCIPLINE`**, **`GNOSIS-RBAC-EDIT-ENFORCEMENT`**, **`PBT-GATE-MANDATORY`**;
`docs/specs/gr8-enrich-and-shell-auth-review.md` **§A1** + **STAGE 4** (+its corrections 3/4/5/10);
`archive/reviews/2026-09-22-gr8-enrich-and-shell-auth-gate1.md` (stages 1∥2 + POST-RECORD UPDATE 1);
`docs/specs/authorship-source-review.md` (the design pass — **record**, superseded in form per §12 note 3);
`docs/specs/engine-wire-contract.md` **§5**/**§5.5**/**§11**/**§14** (+ the new **§14.3**);
`docs/specs/durable-store-spec.md` **§2.3**/**§2.12**/**§6**/**§8A** ***(A1 REMAND ROUND 2, 2026-09-22 — NOTE: this cross-reference is a **citation list**, and the same file now also carries **five UNWRITTEN marker cells this unit's landing owes** (`:164`, `:189`, `:224`, `:2523`, `:1799` — §6.1 **row 14** and note 3(a), §10 note 1). **The unit cites that file's clauses by clause and edits none of them in this pass**; the landing pass adds the `Corpus.entity_authorship` term to its persisted-state enumerations.***)*** ***(PROOFREADER gate (A1), gate 7, 2026-09-22 — THE "FIVE UNWRITTEN CELLS" CLAUSE ABOVE IS SUPERSEDED IN FACT BY THE LANDING AND IS KEPT VERBATIM AS ITS DATED RECORD. **In force: the obligation is DISCHARGED — all five cells are WRITTEN**, each carrying the `Corpus.entity_authorship` term and its own dated `(A1 LANDING, 2026-09-22 …)` marker: `:164` (the `AUTHORITATIVE — must survive` class-table row, the term marked `**A1 LANDING**`), `:188` (the §2.2 pinned recovery invariant — *"same entity-authorship map"*; **the row's printed anchor said `:189`, and the clause now sits at `:188` because the insertion lands inside it**), `:224` (§2.3's corpus clause), `:2523` (§8A.1's `F-1` cell), `:1799` (`P-IM-20`'s own invariant cell). **Measured this pass with the instrument named** (a literal token sweep of that file for `entity_authorship`): **exactly 5 matching lines in 5 cells** — the `ZERO` this row's own text records is the pre-landing reading and is superseded. **What does NOT move:** the citation list itself, the five clause identities, and the rule that this unit cites that file's clauses by clause rather than editing them from here.***)***;
`docs/specs/u4-cursor-paged-reads.md` **§5** (+ its `P-TP-8`-unclaimed note at `:830`);
`docs/specs/4-3-facts-property-register.md` (`P-TP-1`'s *no `created_at`* note);
`docs/specs/4-4-consistency-property-register.md`; `docs/specs/p2-gnosis-server.md` §5.2/§5.5;
`docs/specs/f4-llm-enrichment-integration.md:139-149`; `docs/pending.md`'s F4-LLM row;
`docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6 (A2's `R-L9`).

## ER-01 E1 dated amendment (2026-12-16) — the `StoreError` count is 24

**Additive dated marker; no A1 clause, register row, cap, id, tag or `strat:`
id moves.** Unit `ER-01` E1 appends `StoreError::FactNotFound` (the served fact
read's unknown key, wire code `fact_not_found`, 404), so the in-force figures
that the A1 record reads as **23** are now:

- `StoreError` is **24 variants** = **23 unit + `ValidationError(String)`**.
- The **two data-bearing variants stay** `ValidationError(String)` and
  `EmbeddingDimensionMismatch { stored, provider }`; `FactNotFound` is unit.
- `code_table()` is **24 rows** (D-41's `embedding_dimension_mismatch` remains
  the 23rd; `fact_not_found` is appended 24th), codes pairwise distinct.
- `from_wire` remains bijective over the **23 unit** variants plus
  `validation_error`-with-a-message; `server_status` is total over all 24.
- `P-TP-8`'s reservation is untouched: the authority-rejection token is still
  absent from `src/`, `tests/` and `Cargo.toml`, and no authority-naming code
  exists.

Where an A1 cell above prints **23** (`§2.4` items 1–3, `§7.1`'s `P-TP-8`
observable, `§13`'s census), that cell is the D-41-era dated record; this marker
is the in-force reading. The A1 blind cell `a1g14` was re-derived to 24 with the
data-bearing set still exactly two.
