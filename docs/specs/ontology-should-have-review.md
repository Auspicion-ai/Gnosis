# Ontology should-have requirements — gate-1 proposal review (REVISION 5)

- **Status:** **PROPOSAL / GATE-1 — COMPLETE AND CLOSED, REVISION 5, 2026-12-19.**
  Not a contract change and not an implementation unit. Nothing here is authorized;
  no `src/`, `tests/` or other doc was touched. The validity ∥ critique loop is
  **EMPTY**, every finding from all four passes is disposed (§11), and **every
  decision is closed (D3-1…D3-10)** — **the only remaining human action is the
  go-ahead for the first code unit.**
- **POST-LANDING (2026-12-19):** **unit 1 — the six record routes — is LANDED**
  (branch `feat/should-have-rules`, rows 35–40; full suite **1282 / 0 / 3**, the
  unit suite **70/0**, the blind set **28/28**). The eight readings the blind set
  had to choose are pinned as **errata E2 (§14)** and the clauses they touch carry
  `(E2)`. **Unit 2 — `GET /wikis/:id/incomplete` (row 41) — is LANDED** (branch
  `feat/should-have-view`, stacked on unit 1): the evaluation, the four-term
  score, the ordering, the aggregates, waiver suppression and SH-47's bench, with
  its **37/0** cell set and the four readings it had to choose pinned as **errata
  E3 (§15)** — the clauses they touch carry `(E3)`. The pre-landing status text
  above and unit 1's record are kept as the dated record.
- **Revision 4 → 5:** **the last six user decisions** — D3-4/D3-5/D3-6 (§0.4) and,
  in the closing edits, **D3-7/D3-8/D3-9 decided as recommended** (§0.5) and
  **D3-10** (§0.6, the read-side-now/write-side-future-config ruling with its analysis
  in §4.9) — plus the
  three cosmetic residuals from the confirmation pass (SH-47 joined to its table;
  §5.6's `integrity` object; §12's L-4 pointer). **The earlier upstream-ask framing —
  used for the batch surface — is RETIRED for this feature by D3-6:**
  `docs/specs/gnosis.md` is this repo's canonical contract and is amended here, not
  asked for elsewhere. **§9.1 is empty: nothing awaits a user decision.**
- **Revision 3 → 4:** **nine re-review findings (N-19…N-27)**, all disposed here
  (§0.3), including **N-19 (blocking)** — the Revision-3 duplicate-winner rule
  would have inerted a re-declared waiver — and the **§12 low-severity remap
  (N-20)**. **Revision 3** had recorded the user's three decisions (D3-1, D3-2,
  D3-3) and disposed N-1…N-18; that record stands. **Every clause keeps its
  `SH-n` id; one clause is appended (`SH-47`, NEW).**
- **Feature:** `ONTOLOGY-SHOULD-HAVE` — **wiki-scoped, consumer-authored soft
  (`should`) requirements**, evaluated on read; a per-subject **waiver** (the
  §4.2.8 manual override); and a **derived, fully ranked** incomplete-subject
  view ordered by **interconnectedness**.
- **Request (verbatim, 2026-12-19):** *"Should-have" requirements are entirely
  consumer-written and specific to a wiki.* A consumer can **view incomplete
  nodes ordered by interconnectedness** — e.g. a fact cited by 10 decisions
  outranks one referenced once.
- **Grounding:** `docs/specs/gnosis.md` **§4.2.8/§4.2.8.4** (the manual override),
  **§4.2.7.2** (single source of truth; every index derived), **§4.3.1/§4.3.2**
  (fact home + citation grounding), **§4.4.2** (reference states), **§4.5.3**
  (RRF's field-wise `(documentId, nodeId)` tie-break), **§4.6.2** (headless);
  `docs/pending.md`'s `ONTOLOGY-SHOULD-HAVE` entry, the pinned constraint **"a
  fiat approval clears the hard block but must NOT satisfy a should-have"**, and
  **`:251`** (the fact-identity question is **CLOSED**: `factKey` is canonical);
  `docs/specs/commit-batched-writes-review.md` **§12.2**, **§12 decision 2**;
  `docs/specs/engine-wire-contract.md` **§14.10 clause 8**, **§4.3**, **§11**;
  `docs/specs/ontology-surface-spec.md` (registry, §1.4's seven constraints,
  §3.4, §6.1–§6.3); `docs/specs/er-01-fact-read-surface-review.md` **§10.3**,
  **§12.2**, **§13.1**, **§13.2**; **`src/relate/store.rs:7968`**
  (`attestations_at`, the set-valued accessor) and **`:12271`/`:12285`**
  (`is_embed`, the value-dependent crosslink state); **`src/facts/mod.rs:442`**
  (`attestation_of`, the single-record projection this contract must *not* use);
  **`src/relate/store.rs:9718`/`:10161`** (`declare_community` /
  `declare_community_checked`) and **`:9765`/`:10221`** (the
  `CREATE (c:Community …)` writes — a `:Community` row, not an `:N` node); **`src/relate/mod.rs::init_schema`**
  (`INIT_CONSTRAINTS`, the one source of the seven).
- **House style:** mirrors `docs/specs/commit-batched-writes-review.md`.

## 0. What changed

**§0.1–§0.2** are the Revision-3 record (the user's three decisions and N-1…N-18);
**§0.3** is Revision 4 (N-19…N-27); **§0.4** is Revision 5 (D3-4…D3-6 and the three
cosmetics); **§0.5** is the closing edit (D3-7…D3-9); **§0.6** is the final decision
(D3-10).

### 0.1 The user's decisions → the clauses they changed

| Decision | Effect | Clauses / sections changed |
| --- | --- | --- |
| **D3-1** — the engine owns the **rules and the view**; keep the seven routes. | **Closes Revision 2's decision 1** (engine-side). The engine-rules-only option becomes a **rejected alternative** with its cost (§9.0 D3-1). No route, shape or census change — the seven rows stand as proposed. | **§5.1** (the route set is now *decided*, not proposed); **§9.0** (new D3-1); **§9.1** (decision 1 removed); **§8.2 O-2** (restated as the rejected alternative) |
| **D3-2** — **paginate, do not refuse**: delete the 10 000 cap and the `evaluation_budget_exceeded` 422; `limit` + `offset`; expose aggregates. | The view is **always complete over the candidate set**, ranked in full, served by a window. **No new wire code** (§11 stays **24**, `StoreError` **24**). Aggregates: `total`, `candidates`, `waived`, `byType` (+ `bySubjectKind`). The full evaluation is paid on **every request** — a stated unit cost with a bench, not a contract cap. | **SH-29** (rewritten: `limit`/`offset`, no cursor, churn rule, `subjectKind` filter), **SH-31** (rewritten: complete, no cap, no refusal), **SH-46** (NEW: the aggregates), **SH-32** (read shape), **§5.5** (the response), **§5.7** (the 422 row removed), **§6.2** (census re-derived), **§8.2 O-5**, **§8.3**, **§10** (cells), **§11** |
| **D3-3** — **waivers are in v1** (confirmed). | SH-42/SH-43 stay; the **N-1** defect in SH-43 is fixed below. | **SH-42**, **SH-43**; **§9.0** (D3-3) |

### 0.2 The re-review's findings → the clauses they changed

| Finding | What was wrong | Where it is fixed now |
| --- | --- | --- |
| **N-1 (HIGH)** waiver retirement is irreversible | Waiver identity *was* its key, and terminality applied to it too, so a retired waiver could never be re-established without retiring the whole rule (resetting every other subject's waiver). | **SH-43 rewritten:** **terminality is a rule rule only**. A waiver is identity-addressed; **at most one live row per identity**; a declare when only retired rows exist **creates a new live row**; the tombstone(s) keep `createdAt`/`retiredAt`. **No `generation` counter** — stated why. |
| **N-2 (HIGH)** `Community` cannot be enumerated | A declared community is a `:Community` row (`src/relate/store.rs:9765`/`:10221`), not an `:N` node with `kind:"Community"`, so `list_wiki_nodes` returns nothing and a live rule is silently inert. | **SH-3 amended:** `Community` is **dropped** from the built-in tokens (reason stated); the general rule pinned — **a rule whose subject set cannot be enumerated is 400 at declare time, never silently inert**; **SH-44** adds the declare-time enumeration check. |
| **N-3** waiver read scope | "the page's subjects" — but a waiver changes *which* subjects are incomplete, hence the ranking **and** the aggregates. | **SH-32 amended:** one batched read over the **candidate set** (or one paged read of the wiki's live waivers). |
| **N-4** the "no inversion" claim was overstated | The cap bounds the **ratio** at 2.25×; it does not forbid a lower-citation subject outranking a higher one (`C=4` capped = 9.0 > `C=8` = 8.0). | **SH-41 amended** (both cases side by side; "structurally excluded"/"cannot invert" withdrawn), **§8.2 O-3**, **§8.3**. |
| **N-5** budget-remedy scoping param | With the cap gone, `type=` is a filter, not a budget remedy. | **Moot by construction** — removed with SH-31's refusal; recorded here, not silently dropped. |
| **N-6** cap unmeasurable on the built-in arm | With no cap there is nothing to measure against the built-in arm. | **Moot by construction** — removed; recorded here. |
| **N-7** `typeResolvable` contradiction | SH-40 says no field is omitted; SH-20/SH-45 had a key that appeared only when false. | **SH-20 amended** (`typeResolvable` is present on **every** item: `true`/`false` for a node, **`null`** for a fact), **SH-40** (the exception list shrinks to the fact read's `attestation`). |
| **N-8** per-kind state domain wrong for `crosslink` | A crosslink's state is **value-dependent** (`is_embed = kind==Embed \|\| (kind==Crosslink && source_value.is_some())`, `src/relate/store.rs:12271`), so both `Fresh`/`Stale` and `Resolved`/`Broken` are reachable. | **SH-16 amended:** the per-kind domain is **dropped**; the violation predicate is stated over the four states directly (`Stale`, `Broken`, or `null`); cell (14a) fixed. |
| **N-9** the view cannot show suppression | A consumer could not tell "complete" from "accepted gap". | **SH-46 (NEW)** adds `waived`, and **§5.5** serves it. |
| **N-10** the status block misstated the first review | Rev 2 said L-1/L-4/L-5/L-7/L-8 were "not itemized". They are itemized and are disposed here. | **§12 (NEW)** — one disposition per L-item, pinned or explicitly declared non-normative; the status block no longer carries the claim. |
| **N-11** the subject key was not injective | `"node:<documentId>:<nodeId>"` collides if an opaque id contains `:`. | **SH-25 amended:** a **field-wise** tuple comparison (`subjectKind`, `documentId`, `nodeId`, `factKey`), the RRF precedent; no concatenation. |
| **N-12** two names for one discriminator | `appliesTo.subject` vs `subject.kind`. | **SH-3/SH-4 amended:** **one name, `subjectKind`**, in both shapes (§4.1, §5.2, §5.5 examples updated). |
| **N-13** the `registrations = paths + 1` "identity" | The `+1` is one legacy path registered as two calls, not an invariant. | **§6.2 rewritten:** the `+1` is named as that path's registration form; no identity is claimed. |
| **N-14** SH-20's `true` case | Silent. | **SH-20 amended:** a resolvable node item carries `typeResolvable:true` (present); a fact item carries `null`. |
| **N-15** a `factKey`-keyed waiver and a re-created fact | Unstated. | **SH-42 amended:** the waiver is inherited (the key **is** the identity, `pending.md:251`); the waiver rows' `createdAt`/`retiredAt` distinguish the acceptance from the fact row's life; a fresh acceptance is retire-then-redeclare. |
| **N-16** wrong citation for `attestations_at` | Cited `facts/mod.rs`. | **SH-9/§4.4 amended:** `src/relate/store.rs:7968` (`attestations_at`), `:7981` (`attestations_at_on`); `src/facts/mod.rs:442` is cited only as the projection **not** to use. |
| **N-17** a waiver on a satisfied subject | Undefined. | **SH-42 amended:** accepted (a standing acceptance), inert while satisfied, **not** counted in `waived`; cell (30h). |
| **N-18** the waiver count bound under per-request evaluation | Unbounded and unstated. | **SH-43/§8.2 amended:** no waiver cap; the read is one paged read (≤100/page), so a request costs O(⌈W/100⌉) extra reads; the unit's bench reports the `W` it measured at. |

### 0.3 Revision 4 — the re-review's findings → the clauses they changed

| Finding | What was wrong | Where it is fixed now |
| --- | --- | --- |
| **N-19 (BLOCKING)** §4.8's duplicate rule inerted a re-declared waiver | §4.8 said "the lowest `createdAt` wins; the others are inert" and called a duplicate "only reachable from a store written outside the engine". Both are false once SH-43 writes a second row **by design**: the winner rule would pick the **retired** older row, leaving the live waiver inert (`waived` never moves), and `integrity.duplicateKeys` would flag a normal history as corruption. | **§4.8 rewritten, per record type:** a **rule** has one row per `(wiki,key)`; a **waiver** has at most one **live** row per `(wiki,ruleKey,subjectKey)`, its retired rows are **history** (always readable, never counted); the lowest-`createdAt` winner applies **only to rows that violate the invariant** (two live waiver rows; two rule rows for one key). No renumbering. |
| **N-20** §12's L-ids did not dispose the findings they claimed | §12's L-4 was the review's L-1; its L-5 and L-7 were not findings; the review's **L-5** (`includeRetired` value grammar; the `type` filter's unknown-type outcome) and **L-7** (a citation to a since-deleted document) were unanswered. | **§12 remapped** to the ids actually raised; **L-5 pinned** (closed `true`/`false` grammar + the N-21 unknown-`type` pin) and **L-7 pinned** (a stored citation counts whether or not its document exists — SH-22). L-4 is a pointer (§12) because its substance is settled by SH-40/§4.1/§4.8/§5.3/§5.6. |
| **N-21** the unknown-`type` filter outcome was unpinned | A typo'd `type` could be `200` with `candidates:0` or `400` — the TestWriter had to choose. | **SH-29 amended:** an **unknown/typo'd `type` is 400 `validation_error` naming it** (the declare path's rule; a silent empty result is the typo failure §4.2 refuses). `type` also **implies `subjectKind=node`** (N-27). §5.7 row added. |
| **N-22** the measured-cost obligation lived only in non-normative prose | SH-31/SH-32 pointed at §8.2 O-5, and §12's L-1 declares §8 non-normative — so D3-2's accepted cost had no deliverable. | **SH-47 (NEW):** the unit records the measured cost at a **stated candidate count** and **stated live-waiver count** before claiming any ceiling; a DONE-row deliverable. |
| **N-23** §5.5's bodies contradicted their own request | The request was `type=Claim&subjectKind=node`; the body showed `byType {Claim:20,Decision:9}` and `bySubjectKind {node:29,fact:8}`. | **§5.5 both bodies fixed** (`byType {Claim:37}`, `bySubjectKind {node:37,fact:0}`, `total:37`), plus a line on the unfiltered case. |
| **N-24** the watermark overstated the guarantee | "read once before the evaluation … so a consumer can detect churn" is true **between** requests, not within one: no global read lock, so a page can span two commits — and this view amplifies it. | **SH-29 amended:** the watermark is the commit **at evaluation start**; a concurrent write during the evaluation is **not excluded**; the within-request residual is named **RR-2** and recorded in §8.3. |
| **N-25** `byType`'s bound unstated | Could be read as unbounded. | **SH-46 amended:** bounded by the **live rules' node types** (≤ SH-30's 32 keys); no top-K, no `other` bucket. |
| **N-26** the empty-page rule covered only the view | The two lists were silent on an offset past the end. | **SH-28 amended** + §5.3/§5.6: both lists return **200** with an empty array and their counts. |
| **N-27** `type`'s implication unstated | `type` with fact subjects was ambiguous. | **SH-29 amended:** `type` **implies `subjectKind=node`**; `type` + `subjectKind=fact` stays 400. |

**What is now moot (D3-2):** the 10 000-candidate cap, the `evaluation_budget_exceeded`
422, the §11 25th row and the `StoreError` 25th variant, the `truncated`-flag
discussion, the `type=`-as-budget-remedy (N-5), and the cap's measurability on the
built-in arm (N-6). All are removed from the clauses, the wire surface, the
census, the cells and the decision list. `type` remains a **filter**, not a
remedy.

### 0.4 Revision 5 — the last decisions and the cosmetic residuals

| Decision / residual | Effect | Clauses / sections changed |
| --- | --- | --- |
| **D3-4** — **activate the extended score now** | The weighted sum is the **live** v1 score; the ranking is citation-*dominant*, not citation-*determined*; the zero-citation and 4-vs-8 orderings are accepted and stated. | **SH-21** (live formula, quarter-units), **SH-23** (citation-dominant), **SH-41** (the four terms, the caps, the normative worked cases), **SH-20** (all four components, zeros included), **§4.3/§4.5**, **SH-47** (the bench now covers four terms per candidate), **§8.2 O-3**, **§8.3**, **D-R2-3** superseded in place, **§9.0** (D3-4), cells (20a)/(20b) |
| **D3-5** — the two lists share the view’s `limit`/`offset` | The paging question is **closed**; the divergence from `page`/`pageSize` is deliberate and stated once. | **§5.1** (the one-idiom bullet + the divergence sentence), **§5.3/§5.6/§5.7** (agreement), **§9.0** (D3-5), **§9.1** (item removed), **§11**, **§12 L-4** |
| **D3-6** — **no upstream ask; Gnosis owns its contract** | The "file the canonical ask" decision is **deleted**; `gnosis.md` is amended **directly** in this repo through the same review path when the unit lands. The batch surface’s upstream-ask framing is retired for this feature. | **§4.7** (direct amendment), **§9.0** (D3-6), **§9.1** (item removed), status block |
| Residual 1 | SH-47 rendered as prose outside §3.8’s table. | **§3.8** — SH-47 joined to the table |
| Residual 2 | §5.6’s example omitted the `integrity` object its bullet defines. | **§5.6** — example and the empty-page sentence |
| Residual 3 | §12’s L-4 pointed at SH-40/§4.1/§4.8. | **§12 L-4** — points at §5.1’s bullet and **D3-5** |

### 0.5 The closing edit — the last three decisions (decided as recommended)

| Decision | Effect | Clauses / sections changed |
| --- | --- | --- |
| **D3-7** — **rules-per-wiki cap = 32 live** | The cap is decided; retired rows do not occupy a slot, and an over-cap declare is 400 naming the cap and the active count. No clause behaviour changed — SH-30 already encoded exactly this. | **§9.0** (D3-7), **§9.1** (item removed), **§11** |
| **D3-8** — **built-in tokens for two kinds only** | `Content`/`Fact`/`Reference` are addressable for `grounded_by`/`reference_state`; never for `required_property`; `Community` refused; the enumerate-or-400 rule governs every token. No clause behaviour changed — SH-3/SH-12/SH-44 already encoded it. | **§9.0** (D3-8), **§9.1** (item removed), **§11** |
| **D3-9** — **`citingFilter` is `documentTag` only; `citingNodeType` deferred** | The one behaviour change of this edit: a `citingFilter` carrying `citingNodeType` is now **400 naming it as deferred** instead of an accepted (unimplemented) half. | **SH-13** (params), **SH-15** (documentTag only + the deferral + the one-line reason), **§4.2** (params block + bullet), cell (16), **O-7**, **§9.0** (D3-9), **§9.1**, **§11** |

### 0.6 The final decision — D3-10

| Decision | Effect | Clauses / sections changed |
| --- | --- | --- |
| **D3-10** — **evaluate on read now; score-on-write is a future config, not a rewrite** | The strategy is decided and its analysis recorded: v1 stays read-side (SH-31/SH-32/SH-47 unchanged); a write-maintained `(score, subject)` index is specified in **§4.9** as a future config behind the same wire contract, with the mutation cost table, the real costs (coupling/drift, write amplification, batch interaction, memory, boot rebuild), the read-side cost it replaces, and the adoption gate. **No clause changed; no census change.** | **§4.9** (NEW subsection), **§9.0** (D3-10), **§9.1**, **§11** |

## 1. Problem

A wiki's requirements are **hard or nothing**: an ontology `required:true`
property refuses an instance write (400); the fact gates refuse a delete/rewrite
that would orphan a home/citation (`P-SM-4`, `DocumentInUse`); and there is **no**
way to say *"this wiki's claims should be cited by three decision documents"* and
see which subjects fall short, ranked (no `must`/`should` vocabulary, no
`incomplete` flag — `docs/pending.md`).

**The fact identity is not open** (`docs/pending.md:251`): `factKey` — not
`(documentId, nodeId)` — is a fact's canonical identity; the node coordinate is a
derived handle (`fact-<factKey>`), a live graph node only when the caller
authored one. The user's example is about **facts**, so the subject model must
address a fact by `(wikiId, factKey)`.

The batch/approval unit already pinned the boundary (`commit-batched-writes-review.md`
§12.2; `engine-wire-contract.md` §14.10 clause 8): **a fiat approval clears the
hard block and does not satisfy a should-have.**

## 2. Goal / non-goals

**Goal.** A consumer can, per wiki, declare soft requirements over typed nodes and
facts, **accept a specific gap by waiver**, and read a **derived, fully ranked**
list of the subjects that still fall short — with violated rule keys, the measured
value, the score components, and aggregates that let it direct attention without
paging blind.

**Non-goals (v1).**

1. **No new write refusal.** No write route may return 4xx/5xx because of a
   `should` (§7 I-1).
2. **No `must` vocabulary here**; no hard requirement is weakened.
3. **Not a policy engine, not a config file, not an expression language.** Rules
   and waivers are records **in the graph**, per wiki (§7 I-5).
4. **No authored or cached incompleteness flag** (§7 I-3).
5. **No automatic rule or waiver generation.**
6. **No approval-produced waiver** (§7 I-2; SH-42).
7. **No batch participation** (`BATCH_METHODS` stays 8).
8. **No derived index in v1.** The full evaluation runs per request; a derived
   index is the measured exit (§8.2 O-5). **No candidate cap and no truncation**
   (D3-2, SH-31).
9. **No MCP/GUI surface** (`gnosis.md` §4.6.2).
10. **No score terms beyond the four.** The v1 score is `C + 0.5·R + 0.5·P + 0.25·M`
    with the caps (SH-21/SH-41, **active by D3-4**); a fifth term is a contract
    change, not a parameter.

## 3. The intent, restated as testable clauses

**47 clauses**: `SH-1`…`SH-40` amended in place (ids kept), `SH-41`…`SH-45` from
Revision 2, `SH-46` from Revision 3, **`SH-47` NEW** (the measured-cost
obligation). Each is derivable as a red-first cell (§10).

### 3.1 Scope and subject identity

| # | Clause |
| --- | --- |
| **SH-1** | A rule is a **first-class record in the graph**, scoped to exactly one wiki: `(wikiId, ruleKey)`. There is **no** global should-have registry and no cross-wiki rule. |
| **SH-2** | `severity` has **exactly one** admissible value in v1: `"should"`. Any other on declare is **400 `validation_error`**; never coerced, defaulted or ignored. |
| **SH-3** | **Two subject arms, one discriminator name.** `appliesTo` is exactly one of `{"subjectKind":"node","type":T}` or `{"subjectKind":"fact"}`. For the node arm, `T` is a declared custom node type **or** one of the built-in **node** kind tokens **`Content`**, **`Fact`**, **`Reference`**; an unknown name is 400. **`Community` is not addressable**: a declared community is a `:Community` row (`src/relate/store.rs:9765`/`:10221`), not an `:N` node, so `list_wiki_nodes` cannot enumerate it and its identity is `community_id`, not `(documentId,nodeId)` — the declare is **400**, never a silently inert rule. **General rule: a rule whose subject set cannot be enumerated is 400 at declare time, for every token and every type.** The fact arm has no `type`. |
| **SH-4** | **A subject is `{"subjectKind":"node","documentId","nodeId"}` or `{"subjectKind":"fact","wikiId","factKey"}`.** The fact arm addresses a fact by its **canonical identity** (`docs/pending.md:251`), never by the derived `fact-<factKey>` handle, and does **not** require a live graph node. A node subject is a live graph node in the wiki. |

### 3.2 The hard/soft separation

| # | Clause |
| --- | --- |
| **SH-5** | **A `should` violation never blocks a write.** No single-write route, batch or post-state validator may refuse, delay, downgrade or annotate a write for a `should`. A waiver is never consulted on a write. The only observable effect is a **read**. |
| **SH-6** | **A `should` violation never enters the post-state validator.** The batch's one post-state pass is unchanged: hard facts only. A rule or waiver can never make a valid batch invalid, and `dryRun` never reports a `should` as a blocker. |
| **SH-7** | **The two vocabularies are never conflated.** A hard requirement is enforced at write time and is not readable as a rule; a `should` is readable and never enforced. The same property may be a hard `required:true` **and** a soft `required_property`; the hard declaration governs writes, the soft rule governs the view, and the outcomes are reported independently. |
| **SH-8** | **A fiat approval does not satisfy a should-have.** An `approveFact` attestation contributes **zero** grounding credit and **zero** to interconnectedness. It clears the hard block only. |
| **SH-9** | **The approval is recognised by its stored binding, over the whole set — never by a tag and never through a single-record projection.** A document `D` is an attestation record **iff** `D`'s stored `(attests_wiki, attests_fact)` equals **this subject's** `(wikiId, factKey)`. The exclusion is resolved through the **set-valued** `attestations_at` (`src/relate/store.rs:7968`; the per-connection variant `:7981`) over the candidate coordinates, so **every** bound document is excluded — not only the one `attestation_of` returns (`src/facts/mod.rs:442`, home first, else the first attested citation). A caller-created document carrying the `attestation` tag is inert. |
| **SH-10** | Concretely: **every** bound attestation document counts as no distinct citing document, no relation peer and no community membership. A fact whose citations are `[home, attestation A, attestation B]` measures **1** distinct grounding document (the home) and **0** score-citation documents — with two approvals or twenty. |

### 3.3 The three v1 rule kinds (closed)

| # | Clause |
| --- | --- |
| **SH-11** | `kind` is closed at **three** values: `required_property`, `grounded_by`, `reference_state`. Any other is **400 `validation_error`** naming the closed set. |
| **SH-12 (E1)** | `required_property` — params `{property: string, nonEmpty?: bool}`. **Defaults are evaluation defaults, never materialised** (E1-3): `nonEmpty` absent means `false` for the predicate, and the stored `RuleView` echoes **only the keys the caller authored** (so `{"property":"x"}` stays exactly that). **Domain: the node arm with a declared custom type only**; on the fact arm or a built-in kind token it is **400**. **Validated at declare time** against the type's declared properties: an undeclared `property` is **400** naming the field; `nonEmpty:true` on a declaration whose value type is not `string` or a list type is **400**. **Violated** iff the instance lacks a value for `property`, or (`nonEmpty:true`) the value is a blank/whitespace-only string or an empty list. |
| **SH-13 (E5)** | `grounded_by` — params `{minDistinctDocuments: u32 in 1..=1000, citingFilter?: {documentTag?: string}}` (D3-9; `citingNodeType` is **deferred**, SH-15). **Violated** iff the subject's **measured distinct citing-document count** (§4.4) < `minDistinctDocuments`. Both subject arms are valid domains. **(E5-4)** A **fact** subject's measured count is never below **`1`**: `createFact` requires at least one citation and does **not** append the home, so the home-only shape is the floor and a fact is made incomplete only with `minDistinctDocuments >= 2`. |
| **SH-14** | `grounded_by` counts **distinct citing documents, not edges and not citing nodes**; a document citing at ten nodes counts **once**, and a duplicated citation pair counts **once**. |
| **SH-15** | `citingFilter` is **`documentTag` only in v1** (D3-9): the citing document's `tags` must contain it; absent, no tag filter. **`citingNodeType` is deferred** — a declare carrying it is **400 `validation_error` naming it as deferred** (the same status as an unknown key, with a distinct message so it reads as planned, not a typo). *Reason, one line:* it needs a per-citing-node ontology lookup for every cited document, which the v1 read does not batch; it returns as a future param under the same rule kind when that lookup is landed and measured. |
| **SH-16 (E5)** | `reference_state` — params `{edgeKinds?: ("link"\|"crosslink"\|"embed")[]}`, default all three. **Domain:** the node arm (custom type or built-in kind); on the fact arm the edges are the fact's **home coordinate**'s outgoing edges when that coordinate is a live node, else the rule is satisfied vacuously. **The violation predicate is stated over the four states directly — there is no per-kind domain:** an outgoing selected edge violates iff its state is **`Stale`**, **`Broken`**, or **`null`** (unknown is not current/validated, which is what the rule asks for). `Resolved` and `Fresh` satisfy. Both halves are reachable for a `crosslink`: its state is **value-dependent** (`is_embed = kind==Embed \|\| (kind==Crosslink && source_value.is_some())`, `src/relate/store.rs:12271`), so a value-carrying crosslink is `Fresh`/`Stale` and a pointer-only crosslink is `Resolved`/`Broken`. No selected edge ⇒ satisfied; existence is `grounded_by`'s job. **(E5-3)** The **producer of the `null`/unknown state is pinned**: a **cross-wiki** edge to a **live** target reads as unknown (the derived state pass skips a `cross_wiki` edge, so its unstated state stays unknown), and that is the shape the predicate's `null` limb is exercised with; a **same-wiki live** target reads `Resolved` (a `link`) or `Fresh`/`Stale` (a value-carrying embed/crosslink). |

### 3.4 Derivation and ordering

| # | Clause |
| --- | --- |
| **SH-17** | **Incompleteness is derived, per subject, on read.** A subject is **incomplete** iff at least one **live** rule applies to it, is violated by it, **and is not waived** for it (SH-42). No one authors the flag; no cached flag is authoritative. |
| **SH-18** | A **retired** rule (`retiredAt` set) is excluded from every evaluation; a retired waiver likewise. Both take effect on the next read, with no invalidation op and no rebuild. |
| **SH-19 (E5)** | If the wiki has **no** live rule, every subject is complete: **200** with `items: []`, `total: 0` and the other aggregates zeroed — an empty result, never an error. **(E5-2)** "Zeroed" is literal: `candidates` is **`0`** too, because the candidate set is enumerated per **live rule** (SH-44) and there is none — `candidates` is never the wiki's entity count; `byType` is `{}` and `bySubjectKind` is `{node:0,fact:0}`. |
| **SH-20 (E1, E3, E5)** | **Item shape (exact).** `{subject, type, typeResolvable, score, components, violations}`. `subject` is SH-4's arm. `type` is the type string for a node subject and **`null`** for a fact subject. **`typeResolvable` is present on every item** (E1-2): **`true`** for a node subject whose type is a **built-in kind token** (enumeration never depends on the registry), `true`/`false` for a node subject with a **custom** type (false per SH-45), **`null`** for a fact subject (no type to resolve). `components` carries **all four active score terms** — `{"citationDocuments": C, "referenceDocuments": R, "relationPeers": P, "communityMemberships": M}`, every key present including zeros — and the score (SH-21) is exactly their weighted sum. `violations` is `[{ruleKey, kind, measuredDocuments, reason}]`, ordered `ruleKey` ascending, where `measuredDocuments` is **the rule's own** measured count (§4.4) — a **different** quantity from `components.citationDocuments` (the `citingFilter` applies to the former) — and `reason` is rendered from the predicate and both numbers (e.g. `"cited by 2 documents; rule requires >= 3"`). **(E3-1)** On a **non-document** predicate (`required_property`, `reference_state`) `measuredDocuments` is **`0`** — required and present on every violation, because this shape has no optional key — and the kind-specific count lives in `reason`; the field's meaning stays "distinct citing documents". **(E3-2)** The item, `components` and `violations` objects are **exact**: no key beyond those this clause and §4.3 list. L-8's tolerance is an **input** tolerance (an authored `params`/envelope may carry extra keys) and does **not** extend to this view's output. **(E5-1)** `components` carries the **capped** terms — `min(R,C)`, `min(P,C)`, `min(M,C)` — because this clause requires `score` to be exactly their weighted sum and SH-41 caps them; the raw degree above `C` is therefore **unobservable** (a zero-citation subject reports four zero components whatever its degree). **(E5-5)** `type` is the **rule-enumerated** type: the subject's type set is filled from the live rules' node arms only, so with one rule type among a multi-typed node's declared annotations the reported value is **that rule's** type, and with rules on both types it is the lexicographically first **of those rule types** (E4-3). |
| **SH-21 (E5)** | **Score — live in v1 (D3-4).** `score = C + 0.5·R + 0.5·P + 0.25·M`, computed in **integer quarter-units** (`4C + 2R + 2P + M`) and rendered as a decimal with at most two fraction digits, where `C = citationDocuments` (§4.4), `R = referenceDocuments`, `P = relationPeers`, `M = communityMemberships` (SH-41 defines each, and caps `R`/`P`/`M` at `C`). Quarter-units are exactly representable in IEEE-754, so no float tie is introduced. **(E5-1)** The formula is evaluated over the **capped** terms, and `components` echoes those capped values (SH-20), so `score` is always exactly `C + 0.5·components.referenceDocuments + 0.5·components.relationPeers + 0.25·components.communityMemberships` — a consumer never has to re-apply the cap. |
| **SH-22** | **The citation term, exactly.** `citingDocs(S)` is a **union**, deduped by citing **document**: for a **fact subject** — (a) the document ids of the fact row's `citations` pairs, plus (b) the source document ids of `link`/`embed`/`crosslink` edges whose target is the fact's home coordinate (when that coordinate is a live node). For a **node subject** — (a) the source document ids of `link`/`embed`/`crosslink` edges whose **target is the subject**, plus (b) the citation document ids of any fact whose **home is the subject**. Then **`scoreCitationDocuments` = \|citingDocs(S) \\ {attestation-bound} \\ ownDocument(S)\|**, where `ownDocument` is the subject's own document for a node and the fact's **home** for a fact; and **`measuredDocuments` = \|citingDocs(S) \\ {attestation-bound}\|** — **including** the home document for a fact (the canonical shape, `gnosis.md` §4.3.2) and **excluding** the own document for a node. Membership (`communityMemberships`) = incoming `Member` edges **from a `Community` node to the subject** (`src/store/mod.rs:139`, `:284`); `relationPeers` = distinct peers joined by a `Relation` edge in either direction, excluding same-document peers. **A stored citation counts whether or not its document still exists** (L-7): the count is over **citing documents**, never over resolvable targets — a dangling `:Fact` citation pair is still one distinct citing document (the pair is authored grounding data; the read already surfaces the missing document as `wiki_id:null`, and the post-state validator prevents a committed write from creating one, so a dangling pair is a corrupt/legacy-store shape, never a silent grounding discount). A reference edge whose target is gone likewise still counts as its source document's citation; its brokenness is `reference_state`'s business (SH-16). |
| **SH-23** | **The score is citation-*dominant*, not citation-*determined*.** A subject with **no** citations scores **0.0** whatever its other degree (the caps make `score ≤ 2.25·C`, and `C = 0` ⇒ `0.0`), so grounding is a **necessary** condition of ranking. Beyond that it is not sufficient to fix the **order**: the non-citation terms are worth up to `1.25·C`, so a less-cited but more-connected subject **can** outrank a better-cited one (`(C=4, saturated) ⇒ 9.0` beats `(C=8, bare) ⇒ 8.0`, SH-41). This is the user's accepted trade-off (**D3-4**) — the ranking is a triage order over *interconnection*, not a citation count with tie-breakers — and it is stated here so no consumer reads the order as a grounding rank. |
| **SH-24 (E5)** | **Worked arithmetic — the user's example, on the fact arm.** Fact `license` lives in `doc-dec-0`; its `citations` are its **home** plus **ten** decision documents. `citingDocs = 11`; `scoreCitationDocuments = 11 − 1 = 10` ⇒ **`score = 10.0`**; `measuredDocuments` = **11**. `grounded_by 10` is satisfied; `grounded_by 12` is violated (`measured 11`) and that item still reads `score 10.0`. A second fact cited **only** by its home measures **1** (`grounded_by 1` satisfied — the B-1 fix) and scores **0.0**. So "cited by 10 decisions" scores 10.0 and outranks "cited by its own document once", and neither is zero-valued for the rule. **The same fact evaluated through the node arm** (if its home node carries a custom type) loses the home document in both quantities — stated so a wiki uses the fact arm for facts. **(E5-4)** "Its citations are its **home** plus **ten**" is an **authored pair set**: `createFact` does **not** append the home, so the writer passes all eleven pairs (the home among them). A fact whose only citation **is** its home measures **1** and scores **0.0**, and no fact can measure **0** — the minimum citation requirement forbids it. |
| **SH-25** | **Tie-break is total, injective and deterministic.** Order by `score` **descending**, then by the **field-wise tuple** `(subjectKind, documentId, nodeId, factKey)` **ascending**: compare field by field (absent fields compare equal to the empty string), never a concatenated key — the RRF precedent compares `(documentId, nodeId)` field-wise (`gnosis.md` §4.5.3), and a concatenation would collide when an opaque id contains `:`. `subjectKind` orders `"fact" < "node"`. Two identical reads over an unchanged store return the identical page in the identical order. |
| **SH-26 (E2, E5)** | The view never writes: no rule, waiver, cache or evaluation state persists, and **no `/changes` row is emitted**. **(E2-6)** The closed 21-token `kind` set is **not observable** from a record write; the testable half is that a rule/waiver write moves neither the frame count nor the cursor, and that a **control** write's framed kind is a member of the contract's 21-token literal. **(E5-7)** Stated for the **view**: the view's `watermark` is the change-feed cursor at evaluation start, and because a rule/waiver write advances no cursor it **cannot move that watermark** — only a control write can (E2-6's observable half, in the view's terms). |

### 3.5 The read surface's own rules

| # | Clause |
| --- | --- |
| **SH-27** | `order` is a closed set of **one** value in v1: `interconnectedness` (the default when absent). Any other is **400 `validation_error`**. |
| **SH-28 (E3)** | **`limit` is 1..=100 (default 20); `offset` is an integer ≥ 0 (default 0).** `offset + limit` **may exceed** `total`: that is a **200** with `items: []` and every aggregate present (never a 416/400 and never an error). `limit` out of range or a negative/non-integer `offset` is **400 `validation_error`**. **(E3-4)** An **unparseable/non-integer `limit`** is the **same** 400 `validation_error`, consistent with `offset`; the bounds stay `1..=100` with this clause's default. **The same empty-page rule holds for both lists** (§5.3/§5.6): an `offset` past the end is **200** with an empty array and the `counts`/`integrity` objects present — never 404, never an error. |
| **SH-29 (E3, E5)** | **Paging and filters (and what a cursor means here: nothing).** The view has **no cursor** — paging is `limit` + `offset`, and the response carries `watermark` (the engine commit read once before the evaluation) so a consumer can detect churn. **The offset is meaningful only within one commit:** a commit change may shift which subject sits at a given offset, so the consumer that sees a changed `watermark` restarts at offset 0 — the churn rule the fact page already accepts (`ER-01-WATERMARK-CHURN`), with no `resync_required` here. Because there is no cursor there is nothing to fingerprint: `order`, `type` and `subjectKind` changes simply re-page. **(E3-3)** Concretely: the response carries **no `cursor`**, a stray `cursor` **query parameter** is **ignored** like any other unknown query param, and a change of `order`/`type`/`subjectKind` **re-pages with `200`** — never a refusal and never a `resync_required`. **Filters (AND):** `type` (node arm only) and `subjectKind` (`node`\|`fact`); **`type` present implies `subjectKind=node`** (it excludes fact subjects by construction), `type` with `subjectKind=fact` is **400** (a contradiction), and an **unknown or typo'd `type` is 400 `validation_error` naming it** — a filter that silently returned `candidates:0` would be indistinguishable from "no incomplete subjects of that type", the same silent-typo failure §4.2 refuses for rule params. **The watermark is the commit at evaluation start; a concurrent write during the evaluation is not excluded** — there is no global read lock (the U4 E4 weak watermark, `docs/pending.md:346`) — so one page can be composed across two commits while reporting one, and this view is more exposed than the fact page because a single write can shift the whole ranking. **Residual RR-2**, named in §8.3 and not hidden. One meaning per route: this `watermark` is a view snapshot, never a change-feed position and never a batch high-water mark. **(E5-7)** Its value is **exactly the `/changes` cursor's own opaque decimal string**, read **once** before any candidate, rule or waiver read; it is a snapshot token, never a paging cursor, and it does **not** move on a rule/waiver write (SH-26/E2-6) — a consumer that re-reads after a record write sees the same watermark and still re-pages from offset 0 to see the new rule's or waiver's effect. |
| **SH-30 (E1)** | **Declarations per wiki are capped at 32 live rules.** Retired rules free their slot. A declare beyond it is **400 `validation_error`** whose message carries **the cap and the live count**; at the refusal boundary both are **32**, so the message has one number, in the pinned shape (E1-9): `"a wiki may hold at most 32 live rules; this wiki has 32 — retire one before declaring another"`. The two figures diverge **only if the cap is configured lower**, which v1 does not do. |
| **SH-31** | **The evaluation is complete over the candidate set — there is no cap, no refusal and no truncation.** Every request enumerates the candidate set (SH-44), evaluates it in full, and ranks it in full before the `offset`/`limit` window is cut. The whole evaluation is paid **on every request** (a stated unit cost with a bench, §8.2 O-5) — that is the accepted price of a globally ranked, always-complete triage view, and it replaces Revision 2's 10 000-candidate cap and `evaluation_budget_exceeded` outcome entirely. |
| **SH-32** | **No per-candidate reads.** A request issues a bounded number of reads that does **not grow with `limit`**: the live rule set (one read), the **waiver set over the candidate set** (one batched read, or one paged read of the wiki's live waivers — never "the page's subjects", because a waiver changes which subjects are incomplete and therefore the ranking **and** every aggregate), the candidates (per SH-44), and the wiki's edges and facts (the paged whole-wiki reads, ≤100/page), plus one batched attestation lookup. A per-candidate `edgesFrom`/`edgesTo` loop is non-conforming. Reads **do** grow with the candidate set and the waiver count — that is D3-2's accepted cost, not a defect. **There is no adjacency batch in the tree today**: the unit either pages the whole-wiki edge read or lands **one** additive adjacency accessor **with a bench** — named unit work. **Landed choice (unit 2, 2026-12-19):** the unit took the second option as **four** additive whole-wiki statements on the request's **one** connection — nodes, edges, facts, and **one merged `:Doc` scan** carrying both the citing documents' `tags` and the stored attestation bindings (the two `:Doc` reads this unit first landed are merged into one, L-3) — plus one batched instance read per **declared** type, deduped across rules on the same type (L-1). All are bounded by the candidate set, never by `limit`, and SH-47's bench measures them (`tests/should_have_view_bench.rs`). |
| **SH-33** | **Authorization is transport-only.** The routes require the Bearer token; `caller` is a decode-layer presence check and `authorship` an A1 record. The engine records, never arbitrates; no rule declares who may declare a rule or a waiver. |

### 3.6 Lifecycle

| # | Clause |
| --- | --- |
| **SH-34 (E2)** | **Declare is idempotent by content — for a LIVE rule only.** Same `(wikiId, ruleKey)`, live, same `contentHash` ⇒ **200 `applied:false`**, no commit, no token, the read-only envelope shape. Same key, live, different content ⇒ **409 `conflict`**. **Same key, RETIRED ⇒ 409 `conflict`**: a **rule key is terminal** (a re-declare would return a `RuleView` for a rule that evaluates nothing). Terminality is a **rule** rule only (SH-43). **(E2-8)** The no-op payload is `{method, result, applied:false}` — no `commitToken`, no `resultVersion`. |
| **SH-35 (E2)** | **Retire is a tombstone, never a delete:** the row keeps `createdAt`, authorship and gains `retiredAt`/`retiredBy`; retiring an already-retired rule is **200 `applied:false`** (**E2-8**: `{method, result, applied:false}`, no token, no `resultVersion`). No un-retire, no update. Retired rows are read through a paged list (§5.3). |
| **SH-36** | **Manual override (§4.2.8).** The automatic form is the engine's evaluation; the manual form is the **per-subject waiver** (SH-42): a caller declares that a specific rule's requirement is accepted as unmet for a specific subject — the "declare the result" that declaring/retiring a rule cannot express (declaring a rule changes the input for every subject). The declaration is authoritative: no automatic pass and no approval may create, satisfy, downgrade or retire a waiver. |

### 3.7 Fail-states

| # | Clause |
| --- | --- |
| **SH-37 (E1)** | Unknown `wikiId` ⇒ **404 `wiki_not_found`** on the **six record routes** of unit 1 (E1-7): `POST`/`GET /wikis/:id/rules`, `POST /wikis/:id/rules/:rule_key/retire`, `POST`/`GET /wikis/:id/waivers`, `POST /wikis/:id/waivers/retire`. The **seventh** (`GET /wikis/:id/incomplete`) is **unit 2**; its `wiki_not_found` is asserted there, not here. Malformed body/envelope ⇒ the closed transport codes (§5.7). A missing `caller`/`authorship` is **400 `invalid_envelope`**. |
| **SH-38** | Unknown `ruleKey` on retire, or an identity with **no waiver row at all** on waiver retire ⇒ **404 `not_found`**. An identity that exists only as retired rows ⇒ **200 `applied:false`** (SH-43). |
| **SH-39 (E1, E2)** | A malformed rule or waiver — bad **`ruleKey` grammar** (the pinned `^[a-z][a-z0-9_-]{0,63}$`, E1-1), unknown type, non-`should` severity, unknown kind, params failing their kind's schema, `required_property` on the fact arm or a built-in kind, an **unenumerable** subject set (SH-3), an undeclared `property`, a blank `reason` — is **400 `validation_error`** naming the field. Nothing is written, no token is returned. **(E2-3)** On a waiver declare the **grammar runs before any rule lookup**: a grammar-invalid `ruleKey` is this 400, never a 404. **(E2-7)** The **wording** around the name is non-normative; the field/value it names is normative, and the sole exact sentence is **E1-9's cap message**. |
| **SH-40 (E1, E2)** | Every refusal is the canonical `{"code","message"}` (`engine-wire-contract.md` §4.3), at the place **the landed family convention puts it** (E1-6): an **engine** refusal on this surface's write routes is `payload.error = {code, message}` inside the F2 envelope (the documents/facts/ontology-instance convention), a **transport** refusal is the **top-level** `{code, message}`; the batch's root `{failedOp, error, applied}` shape is **not** used here. A client must therefore read `status` plus `code` from the family's place, never assume a root-level error on a write or an envelope error on a transport failure. **(E2-2)** The **two list routes** also answer a query-param refusal (`limit`/`offset`/`includeRetired`) at the **top level**, even though the refusal is engine-originated: they serve plain JSON, so there is no envelope to nest in; the route family, not the error's origin, decides placement. `applied`/`failedOp` are **batch-only**. **Null vs absent:** an explicit `null` is present-and-null and is used only where this record says "none" (`type` and `typeResolvable` on an **item's** fact subject, `retiredAt`/`retiredBy` before retirement). **(E2-1)** The **rule view's** fact arm is not such a case: `appliesTo` there is exactly `{subjectKind, resolvable}` and `type` is **absent**. A field is never otherwise omitted — the single exception on this surface's neighbour is the landed fact read's additive `attestation` key, which is not part of this view. |

### 3.8 Appended clauses

| # | Clause |
| --- | --- |
| **SH-41 (E5)** | **The score's terms and caps — active in v1 (D3-4).** `C = scoreCitationDocuments` (§4.4). `R` = distinct document ids targeted by the subject's **outgoing** `link`/`embed`/`crosslink` edges — for a fact, from its **home coordinate** when that coordinate is a live node, otherwise **0**. `P` = distinct relation peers (`Relation` edges in either direction, excluding same-document peers). `M` = distinct community memberships (incoming `Member` edges from a `Community` node). **Caps:** `R`, `P` and `M` are each capped at `C`, so `score = C + 0.5·min(R,C) + 0.5·min(P,C) + 0.25·min(M,C) ≤ 2.25·C`. **Consequences, stated as the contract:** (i) `C = 0` ⇒ `score = 0.0` whatever `R`/`P`/`M` — a subject with no citations **cannot rank at all**; (ii) a **lower**-citation subject **can** outrank a higher-citation one — `(C=4,R=4,P=4,M=4) ⇒ 4 + 2 + 2 + 1 = 9.0` beats `(C=8,R=0,P=0,M=0) ⇒ 8.0` — the user's accepted trade-off (SH-23), **not** a defect; (iii) **double-count:** a document that both cites the subject and is targeted by it appears in both `C` and `R` (bounded by the caps). **Worked cases (normative):** `(0,30,10,·) ⇒ 0.0`; `(4,4,4,4) ⇒ 9.0`; `(8,0,0,0) ⇒ 8.0`; and SH-24's fact case `C=10 ⇒ 10.0` vs `C=0 ⇒ 0.0`. The four terms are computed for **every candidate on every request**, which is why the cost bench (SH-47) must report the extended evaluation. **(E5-1)** The worked cases are read over the **capped** terms, so `(0,30,10,·)` is asserted as **`score 0.0` with four zero components** — the fixture supplies the raw degree 30/10, and the item never reveals it. |
| **SH-42 (E1, E2)** | **The waiver record and its semantics.** **No subject-domain validation at declare time** (E1-5): a waiver is identity-addressed, so declaring one for a non-live node, a **deleted** fact, or a subject whose arm differs from the rule's `appliesTo` is **accepted and inert** (never a 400) — the engine checks neither the subject's existence nor its arm, because a waiver must be declarable **ahead of** the thing it accepts (a gap expected before the node is authored, or an acceptance for a fact that will be re-created). **No batch path produces a waiver** (E1-10): no batch op declares, retires or waives a rule (`BATCH_METHODS` stays **8**), and the guard that asserts it — `sh42_no_batch_path_produces_a_waiver` — is a **permanent invariant**, not unit-1 scaffolding. `{wikiId, ruleKey, subject, reason, authorship, caller, createdAt, retiredAt?, retiredBy?}`; identity `(wikiId, ruleKey, subjectKey)`; `reason` non-empty. **A live waiver for a live rule excludes that violation from the subject's `violations` and from the incompleteness decision** (SH-17); if every violation is waived the subject is **suppressed** (complete for this purpose) and leaves the incomplete set, counted in `waived` (SH-46). A waiver on a **currently satisfied** subject is **accepted and inert** (a standing acceptance) and is **not** counted in `waived` until it suppresses something. **(E2-4)** That inertness is a unit-2 observation only; unit 1 pins **acceptance and a live row**, and no unit-1 cell claims more. A waiver whose rule is retired, or whose subject is gone, is **inert** (never an error). **A waiver is never producible by an approval:** `approveFact` writes no waiver row, consults no waiver, and the engine has no path from an attestation (or its stored reason) to a waiver — a waiver requires its own declare with `caller`, `authorship` and a non-empty `reason`. **A `factKey`-keyed waiver is inherited by a re-created fact** — the key *is* the identity (`pending.md:251`), so a fact deleted and re-created under the same key is the same subject and the existing acceptance applies; the waiver rows' `createdAt`/`retiredAt` distinguish the acceptance from the fact row's own life, and a consumer wanting a fresh acceptance retires and re-declares (SH-43). |
| **SH-43 (E2)** | **Waiver lifecycle — identity-addressed, not terminal.** **Retirement is terminal for a RULE key (SH-34) only; a waiver's identity is not a terminal key.** Identity `(wikiId, ruleKey, subjectKey)` has **at most one live row**: a declare with a live row answers **200 `applied:false`** (same content) or **409 `conflict`** (different content); a declare when **only retired rows** exist **creates a new live row** (a new `createdAt`/`contentHash`, a token), while the tombstone(s) remain and keep `createdAt`/`retiredAt` — the audit trail is the list, newest first by `createdAt`, with a tie broken by **`retiredAt` DESC (NULL first), then the row identity** (**E2-5**), so the live row always leads its tombstone. Retire marks the live row (`retiredAt`/`retiredBy`); a retire with no live row but existing history is **200 `applied:false`**; with no row at all it is **404** (SH-38). **No `generation` counter** — the identity plus the single-live-row invariant plus `createdAt` ordering is unambiguous, and a counter would create a second identity space to keep consistent. **No waiver cap:** the list is paged (≤100/page), so a request's waiver cost is O(⌈W/100⌉) reads for W live waivers, which the unit's bench measures and reports (§8.2 O-5). |
| **SH-44 (E5)** | **Candidate enumeration, per arm, with the declare-time check.** Fact arm: the wiki's `:Fact` rows via the paged `list_facts`. Node arm with a custom type: the paged `list_ontology_instances` **only after** confirming the type is declared; an **absent** (hard-removed) type means the rule's candidate set is **empty** and the accessor is **not called** (it returns `ValidationError` for an undeclared type, so calling it would turn a dead rule into a failed read). Node arm with a built-in kind token: the paged `list_wiki_nodes`, filtered by `kind` in memory (the read has no kind filter) — the expensive arm. **Every arm must be enumerable at declare time (SH-3):** the declare validates that the type exists (custom) or that the token has a defined enumeration (`Content`/`Fact`/`Reference` yes, `Community` no), so no rule is ever silently inert. Enumeration is deterministic: `(documentId,nodeId)` ascending for nodes, `factKey` ascending for facts. **(E5-2)** The set is **rules-derived**, so with no live rule it is **empty** and `candidates` is `0` — never every node and fact in the wiki. **(E5-5)** The type a candidate carries into its item is likewise the **rule-enumerated** type only: a node's other declared annotations are not in the reported set. |
| **SH-45 (E1)** | **Resolvability, per arm and per token (E1-2, E1-8).** The boolean is served under **two names for two shapes**: the **rule** view carries `appliesTo.resolvable`, the **item** carries `typeResolvable` (present on every item — SH-20). Its value: **`null`** for the **fact arm** (there is no type to resolve); **`true`** for a node subject whose type is a **built-in kind token** (enumeration never depends on the registry); for a **custom type**, **`false` iff** the type is absent from the registry **or** its declaration is `deprecated:true`, else `true` (a tombstone keeps the declaration, so "absent" alone would never fire). A **tombstoned** type's existing instances **keep evaluating** (the declaration and its instances still read; only new instance writes are refused). A **hard-removed** type's rule has no candidates (SH-44) and the rules view serves `appliesTo.resolvable:false`. **The `false` case is not reachable through any v1 route** (E1-8): it requires a custom type that is absent or `deprecated`, and v1 exposes **no route** that produces either — the hard-remove and rename migrations are **store-level** (M1/M2, no wire route). It therefore arrives **with that path**, and no unit-1 cell can cover it; that is a consequence of the registry's landed surface, **not a gap in coverage**. |
| **SH-46 (E5)** | **NEW — the view's aggregates.** Every response carries, **all over the same evaluation** (same commit snapshot, same filters): **`candidates`** — subjects enumerated and evaluated (post-filter); **`total`** — subjects incomplete after waiver suppression; **`waived`** — subjects that **would be incomplete but for a live waiver** (every one of their violations is waived; a subject with one waived and one live violation is incomplete and counts in `total`, not here); **`byType`** — `{type: count}` over the **incomplete node subjects** (keys are type strings; a type with zero incomplete subjects is absent; fact subjects are **not** in `byType`); **its key set is bounded by the live rules' node types** — at most `SH-30`'s 32 keys, since the incomplete set's types are a subset of the rules' types — so there is **no top-K and no `other` bucket**; **`bySubjectKind`** — `{"node": n, "fact": f}`, **both keys always present**, summing to `total`. **Invariants, testable:** `total = sum(byType) + bySubjectKind.fact`; `candidates ≥ total + waived`; every count is a non-negative integer; `waived` counts suppression, never waiver rows. **(E5-2)** With no live rule `candidates` is **`0`** (the set is rules-derived, SH-44). **(E5-5)** `byType`'s keys are the **rule-enumerated** reported types (one per multi-typed subject). **(E5-6)** With no incomplete node subject `byType` is the **empty object `{}`** — never `null` and never a zero-valued key — while `bySubjectKind` still carries **both** keys; a consumer iterates `byType` (no key ⇒ no incomplete node subject of that type) rather than probing a type for a zero. |
| **SH-47** | **NEW — the measured-cost obligation is normative.** The implementing unit **records the evaluation's measured cost in its DONE row** — the wall-clock per request at a **stated candidate count** and a **stated live-waiver count**, on the target box — **before claiming any ceiling**, and states the number the bench produced (the ER-01 precedent's shape, §8.2 O-5, is the template: a count, a measurement and a stated ceiling, not a promise). This is a **deliverable**, not §8 commentary: D3-2 accepts the per-request full evaluation and **D3-4 makes it four score terms per candidate**, so the record of what it costs is part of the contract the unit ships. A unit that claims "fast enough" without the two counts, the **extended** evaluation and the measurement has not delivered it. |

**Clause count: 47.**

## 4. Data model

Wire names are camelCase; stored columns follow the `:Fact` row's snake_case.

### 4.1 The rule record

```json
{
  "wikiId": "wiki-1",
  "ruleKey": "fact-grounded-by-3",
  "appliesTo": { "subjectKind": "fact" },
  "kind": "grounded_by",
  "params": { "minDistinctDocuments": 3 },
  "severity": "should",
  "authorship": { "source": "Human", "authority": "HumanSenior" },
  "caller": "alice",
  "createdAt": "2026-12-19T10:00:00.000000000Z",
  "retiredAt": null,
  "retiredBy": null,
  "contentHash": "b3f1…"
}
```

| Field | Type | Authored? | Notes |
| --- | --- | --- | --- |
| `wikiId` | string | yes (path) | must exist (SH-1). |
| `ruleKey` | string | yes | **the rule's own grammar (E1-1)** — `^[a-z][a-z0-9_-]{0,63}$`: a lowercase letter, then lowercase letters/digits/`_`/`-`, at most 64 characters. It is **deliberately not** the ontology type grammar (`^[A-Z][A-Za-z0-9]{0,63}$`) nor the property grammar (`^[a-z][a-z0-9_]{0,62}$`): a rule key must carry **hyphens** (every example in this record does), and it is the **consumer's stable handle** — the one identifier a waiver is addressed by (SH-42/SH-43). Unique within the wiki; **terminal once retired** (SH-34). |
| `appliesTo` | object | yes | exactly one arm (SH-3): `{subjectKind:"node", type}` or `{subjectKind:"fact"}`. **(E2-1)** The **served** view's fact arm is exactly `{subjectKind, resolvable}` — `type` is **absent**, never present-and-`null`; the node arm is `{subjectKind, type, resolvable}`. |
| `kind` | enum, closed at 3 | yes | SH-11. |
| `params` | object, per kind | yes | §4.2. |
| `severity` | `"should"` | yes | one admissible value (SH-2). |
| `authorship` | `{source, authority}` | yes | the A1 record, recorded, never arbitrated. |
| `caller` | string | yes | the envelope's required `caller`, recorded. |
| `createdAt` | ISO-8601 UTC | engine | `iso_now()` shape. |
| `retiredAt` | ISO-8601 UTC \| null | engine | the tombstone (SH-35). |
| `retiredBy` | `{caller, authorship}` \| null | yes | the retire's attribution. |
| `contentHash` | string | engine (derived) | hashes `(appliesTo, kind, params, severity)`; drives SH-34; never authoritative over the fields it hashes. |
| `appliesTo.resolvable` | bool | engine (derived, read-only) | SH-45; read only, never stored, never hashed. The item serves the same boolean as `typeResolvable`. |

### 4.2 `params` per kind (exact)

```
required_property  { "property": string, "nonEmpty": bool = false }   (node arm, custom type only)
grounded_by        { "minDistinctDocuments": integer 1..=1000,
                     "citingFilter": { "documentTag"?: string } | absent }
reference_state    { "edgeKinds": ["link"|"crosslink"|"embed"] = all three }
```

- `minDistinctDocuments`: 0 is meaningless; >1000 is beyond this engine's target (assumption, stated).
- **Defaults are evaluation defaults, never materialised (E1-3).** `nonEmpty` absent means `false` for the predicate; `edgeKinds` absent means all three selected. The **stored** record and its `RuleView` carry **only the keys the caller authored** — `params` is echoed as authored (so `contentHash` and the idempotency branch compare the authored form, not a default-expanded one).
- **`citingFilter.citingNodeType` is deferred** (D3-9): a declare carrying it is **400** naming it as deferred, never silently ignored (the same typo discipline as an unknown param key).
- Unknown keys **inside `params`** are **400** (unlike an unknown envelope key).
- `required_property.property`/`nonEmpty` are validated at **declare time** against the type's declarations (SH-12).

### 4.3 The evaluation item (derived, per read)

```json
{
  "subject": { "subjectKind": "fact", "wikiId": "wiki-1", "factKey": "license" },
  "type": null,
  "typeResolvable": null,
  "score": 10.0,
  "components": { "citationDocuments": 10, "referenceDocuments": 0,
                  "relationPeers": 0, "communityMemberships": 0 },
  "violations": [
    { "ruleKey": "fact-grounded-by-12", "kind": "grounded_by",
      "measuredDocuments": 11,
      "reason": "cited by 11 documents; rule requires >= 12" }
  ]
}
```

- The four `components` are the **score's** terms (SH-21/SH-41: `C`, `R`, `P`, `M`), every key present (zeros included) so the order is explainable without re-deriving it; `measuredDocuments` is the **rule's** own set (filter applied) — a different quantity (SH-22). The example fact has only its citation term, so `score = 10.0`. **(E5-1)** The terms are the **capped** ones (SH-41), so `score` is exactly their weighted sum and a raw degree above `C` is **not observable** anywhere in the item.
- `violations` is `ruleKey`-ascending; `components` carries exactly the four active terms.
- A node item carries `"type": "Claim"` and `"typeResolvable": true|false`; a fact item carries `null` for both.

### 4.4 The citation term (the definition both numbers use)

1. **Union, deduped by citing document** (SH-22).
2. **Two derived quantities, deliberately different.** `scoreCitationDocuments` excludes the "own" document (a fact's **home**; a node's **own**). `measuredDocuments` **includes** the fact's home (the canonical shape) and **excludes** a node's own document. **(E5-4)** A fact's `measuredDocuments` is therefore never **`0`**: `createFact` requires at least one citation and does **not** append the home, so the minimum is **`1`** and the home-only shape is the floor (an incomplete fact needs `minDistinctDocuments >= 2`). SH-24's "home plus ten" is an **authored** eleven-pair set, not a write the engine performs.
3. **Attestation exclusion is set-valued** (SH-9/SH-10) **(E4)**: every document whose stored `(attests_wiki, attests_fact)` equals the subject's `(wikiId, factKey)` is removed from both. The set is read from the **documents' stored binding** — the view's one whole-wiki `:Doc` scan projects `attests_wiki`/`attests_fact` and builds the map directly — never `attestation_of` (`src/facts/mod.rs:442`), which returns one record home-first and would let a superseded second attestation count; the per-fact `attestations_at` lookup is **not** the landing's read, because it can drop a bound document whose node no longer resolves (M-2). **For a node subject the bound set is the union over the facts homed on it** (E4-1): an `approveFact` re-points the approved fact's citation to the attestation coordinate, so a fiat approval credits **neither the fact nor the node that hosts it**.
4. **`citingFilter`** applies to `measuredDocuments` only; the filtered count is what `reason` quotes. **(E3-1)** The two non-document predicates have no citing set of their own, so their violations carry `measuredDocuments: 0` and their `reason` names the predicate's own count.

### 4.5 The score (active)

See SH-21 for the formula and units and SH-41 for the four terms, the caps and the
normative worked cases. The score is **computed in v1** (D3-4) for every candidate,
and `components` carries all four terms. The two ordering facts are part of the
contract: `C = 0` ⇒ `score = 0.0` (no grounding, no rank), and a saturated
4-citation subject (`9.0`) **can** outrank a bare 8-citation one (`8.0`).
**(E5-1)** Because `components` carries the **capped** terms (SH-20), the
`(0,30,10,·)` case reads as **`score 0.0` with four zero components** — the raw
degree is an input to the caps, never an output of the view.

### 4.6 The waiver record

```json
{
  "wikiId": "wiki-1",
  "ruleKey": "fact-grounded-by-3",
  "subject": { "subjectKind": "fact", "wikiId": "wiki-1", "factKey": "license" },
  "reason": "accepted: the licence clause is quoted in a scanned annex",
  "authorship": { "source": "Human", "authority": "HumanSenior" },
  "caller": "alice",
  "createdAt": "2026-12-19T11:00:00.000000000Z",
  "retiredAt": null,
  "retiredBy": null,
  "contentHash": "9ac0…"
}
```

A waiver is the manual declaration of the **result** for one subject (§4.2.8). It
is authored (caller + authorship), justified (`reason`), auditable (the list),
tombstone-retirable, **re-establishable** (SH-43: a new live row, history kept),
and **never** producible by `approveFact` (SH-42).

### 4.7 Why a **separate** per-wiki record

`commit-batched-writes-review.md` §12.2 sketched "a declaration may carry hard and
soft requirements". That shape is not available: (1) **scope** — the ontology
declaration is **global** (Q2), the user's requirement is *per wiki*; (2)
**lifecycle** — a declaration is immutable and its tombstone is a global operator
path, whereas a rule must be retired per wiki by that wiki's consumer with a
terminal per-wiki key. The two are linked only by `appliesTo.type`; the hard
declaration stays global and untouched, the soft rule stays local. §12.2's wording
is reconciled **in this repo**: when this unit lands, `docs/specs/gnosis.md` is
amended **directly** through this same proposal-review path (D3-6) with the
soft/hard split, approval ≠ satisfaction, and the waiver as the §4.2.8 manual form
— there is no separate proposal to another repository and no external owner.

### 4.8 Storage and uniqueness

A rule (and a waiver) is a **relate row** labelled by a new record type — the
`:Fact` row's class (a first-class record keyed by a natural key), not a document
node.

**Uniqueness is enforced by the declare path, not by a native constraint.**
`(wiki_id, fact_key)` is served by the native **`fact_uid`** constraint, one of the
seven compiled from `crate::ontology::INIT_CONSTRAINTS` (`src/relate/mod.rs::init_schema`,
whose comment records that an eighth name would move the registry's table and
redden the reservation test). Adding an eighth (`rule_uid`) would move a **served**
surface (`GET /ontology`'s `builtins.constraints`) and the ontology spec's §1.4
census — too large a contract move for a per-wiki authored record. Instead:

- **Declare** takes the record write lock and, in one transaction, reads the rows
  for the identity: absent ⇒ insert; live ⇒ SH-34's branch; retired ⇒ 409 (rule) or
  a **new row** (waiver, SH-43). Serialized, so the engine cannot create a
  duplicate.
- **The invariant is per record type, and it is what `integrity.duplicateKeys`
  counts.** A **rule** has **one row per `(wiki, key)`** — a second row for the
  same rule key is corruption, whatever its `retiredAt`. A **waiver** has **at
  most one *live* row per `(wiki, ruleKey, subjectKey)`** — its retired rows are
  **history**, always readable, and are **never** counted by
  `integrity.duplicateKeys`, because SH-43 writes a second row by design
  (declare-after-retire). The **lowest-`createdAt`, then lowest-row-identity
  winner applies only to rows that violate their type's invariant** — two live
  waiver rows for one identity, or two rule rows for one key; the losing row is
  inert and unreachable (no route addresses a row) and the counter names the
  identity. Retired waiver rows are therefore neither inert nor counted: they are
  the audit trail. Neither read refuses on a duplicate; there is no open-time
  migration and no repair op.
- **Why this cannot be confused with a normal waiver history:** the invariant is
  **live-row** uniqueness, so the retire→re-declare pair that SH-43 creates
  (one retired + one live) is the *conforming* state; `integrity.duplicateKeys`
  stays **0** across any number of generations, and only two simultaneously live
  rows (or two rule rows for one key) move it. This is the N-19 correction: the
  Revision-3 paragraph's "lowest `createdAt` wins" and "only reachable from a
  store written outside the engine" were both false once SH-43 wrote a second row
  by design, and the winner rule would have picked the **retired** older row and
  left the live waiver inert.

### 4.9 The score's evaluation strategy (read-side now, write-side as a future config)

**D3-10 (decided 2026-12-19): evaluate on read now; score-on-write is a future
config, not a rewrite.** The user's ruling: *"Run with read-side for now, mark
write-side as a possible future config depending on production state and
benchmarks."* This subsection carries the analysis so that future decision has its
basis on the page. **No clause changes:** SH-31/SH-32/SH-47 stay exactly as written.

**v1 is read-side**, as SH-31/SH-32/SH-47 already specify: the whole candidate set is
enumerated, scored and ranked **per request**, with bounded batched reads and no
per-candidate calls; SH-47's bench is what produces the number that would trigger a
change.

**The future config is score-on-write:** four integer counters per subject (`C`, `R`,
`P`, `M`, in quarter-units), a sort key `(score, subject)`, maintained on mutation and
backed by an index ordered by that key so a page is a **range read**. It sits **behind
the same wire contract** — no clause, route, response shape or code changes; only the
evaluation strategy changes.

| Mutation | Arithmetic |
| --- | --- |
| edge create/delete | O(1) per endpoint |
| community membership | O(1) |
| fact citation rewrite | O(Δ distinct documents) |
| document delete | O(citations + edges in that document) |
| rewrite staling inbound edges | O(inbound edges) — but the propagation loop **already** issues one relate write per edge, so a counter update piggybacks nearly free |
| rule declare/retire | O(subjects of the type × rules) — rare |
| waiver | O(1) |
| aggregates | O(1) maintained |

**Where the real cost is** — not the arithmetic:

1. **Write-path coupling and silent drift.** Every mutation path must update the
   counters: edge create, edge state flips (archive, fact staleness,
   `set_reference_state`), citation rewrite, fact delete/merge, document
   delete/update, node delete, ontology property writes, rule declare/retire,
   waivers, and **every batch op**.
2. **Write amplification if persisted in the graph** — **rejected:** the score is a
   derived index (`gnosis.md` §4.2.7.2), so it belongs in memory and is rebuilt on
   open, never written as graph data.
3. **Batch interaction:** an in-transaction undo log versus post-commit application
   from the effects list, with rebuild-on-open covering a crash.
4. **Memory:** ≈100 B per candidate subject — ~1 MB at 10 k, ~10 MB at 100 k,
   ~100 MB at 1 M.
5. **A boot rebuild pass**, O(V + E), paid on every open — including in tests.

**The read-side cost it would replace:** per request O(N·k + E) plus a sort, with the
bulk accessor materialising and sorting the wiki's whole edge set per page. ER-01's
measured **1.760 s at 10 k** was **one flat containment predicate**, so this view needs
its own number (SH-47).

**The gate for adopting the future config** (a condition, not a promise):

- SH-47's measured number exceeding an interactive budget **that the bench states**;
  **plus**
- a **differential property test** (incremental versus full recompute across random op
  sequences) and a **rebuild/verify path**.

Without those two, the incremental index **must not land**: a missed mutation path is a
**silent wrong ranking**, not an error.

**What this does not change:** SH-31/SH-32/SH-47 stay exactly as written; the census
is unchanged; `score` and the response shape are **identical** under either strategy,
so a consumer cannot tell which one is running.

## 5. Wire surface

### 5.1 Routes (seven rows, five paths, appended after row 34 — **decided** by D3-1; **landed numbering: E1-11**)

| # | verb + path | handler (distinct) | mutating | request | success body |
| --- | --- | --- | --- | --- | --- |
| 35 | `POST /wikis/:id/rules` | `declare_rule_handler` | yes | F2 envelope | envelope + `commitToken` |
| 36 | `GET /wikis/:id/rules` | `list_rules_handler` | no | query params | plain JSON page |
| 37 | `POST /wikis/:id/rules/:rule_key/retire` | `retire_rule_handler` | yes | F2 envelope | envelope + `commitToken` |
| 38 | `GET /wikis/:id/incomplete` | `list_incomplete_handler` | no | query params | plain JSON page |
| 39 | `POST /wikis/:id/waivers` | `declare_waiver_handler` | yes | F2 envelope | envelope + `commitToken` |
| 40 | `GET /wikis/:id/waivers` | `list_waivers_handler` | no | query params | plain JSON page |
| 41 | `POST /wikis/:id/waivers/retire` | `retire_waiver_handler` | yes | F2 envelope | envelope + `commitToken` |

- All seven are **appended**, never interleaved (the positional guard,
  `tests/u4_cursor_paged_reads_conformance.rs:2445-2466`, and the membership guard,
  `tests/gnosis_server_conformance.rs:366-391`, stay true).
- **Erratum E1-11 — this table is the pre-landing plan; the tree numbers the rows
  differently.** The table above was written before the unit boundary (E1-7) was
  applied to the **landing order**, so it shows `/incomplete` at 38 and the three
  waiver rows at 39–41. **In force: unit 1 landed rows 35–40** — rules at
  **35/36/37** (`POST`/`GET /rules`, `POST /rules/:rule_key/retire`) and waivers at
  **38/39/40** (`POST`/`GET /waivers`, `POST /waivers/retire`) — and **unit 2
  appends `GET /wikis/:id/incomplete` at row 41.** The **path order** is the one
  this table states (`/rules`, `/rules/:rule_key/retire`, `/waivers`,
  `/waivers/retire`); only `/incomplete` moves from between the rules and the
  waivers to the end, and no other row's position or bytes move (§6.2's row and
  path counts — 41 and 35 — are unchanged by the renumbering).
- No path shadows a landed row in `src/server.rs::route_bijection()`.
- **POST-action style** (the ER-02 precedent): declare is a `POST` on a collection,
  retire a `POST` on a `/retire` action segment. The waiver retire carries its
  identity in **args** (`ruleKey` + `subject`) because a subject is a two-arm value
  that must not be encoded into a path segment (the A2 rule: identity from args, and
  a path/args disagreement is not a fail-state).
- Reads are **plain JSON**; writes are the **F2 envelope** with `resultVersion: 2`
  and a present decimal `commitToken`.
- **Token provenance.** Rule and waiver writes are registry-like records: the
  **ontology-declaration token model** (a present commit bookmark, **no `/changes`
  row**), so the closed `/changes` `kind` set stays **21**. *Assumption to confirm at
  implementation:* if the bookmark model cannot be reached without a journal row,
  the honest alternative is four new `kind` tokens (21 → 25), a census move this
  proposal does not take and would have to declare.
- **Lists use the same paging family as the view** (`limit`/`offset`), so this unit
  introduces **one** new paging idiom, not two (**D3-5**). The divergence from the
  landed fact page's `page`/`pageSize` and the ontology instances' page shape is
  **deliberate**: the view is ranked, and an absolute offset is the natural address
  of a rank cut (a page number silently changes meaning when `limit` changes), so
  the three new surfaces share the offset family while the landed surfaces keep
  theirs.

### 5.2 `POST /wikis/:id/rules` — declare

```
POST /wikis/:id/rules
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "method": "declareRule",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "ruleKey": "fact-grounded-by-3",
              "appliesTo": { "subjectKind": "fact" },
              "kind": "grounded_by",
              "params": { "minDistinctDocuments": 3 },
              "severity": "should",
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }

→ 200 { "schemaVersion": 1, "idFormat": "opaque-string-v1",
        "payload": { "method": "declareRule", "resultVersion": 2,
                     "result": <RuleView>, "commitToken": "57" } }
→ 200 { … "payload": { "result": <RuleView>, "applied": false } }     (identical live re-declare)
→ 409 { "code": "conflict", "message": "rule key 'fact-grounded-by-3' is retired; a rule key is terminal" }
→ 400 { "code": "validation_error", "message": "type 'Community' has no enumerable subject set" }
→ 400 { "code": "validation_error", "message": "required_property.property 'sourse' is not declared for type 'Claim'" }
→ 404 { "code": "wiki_not_found", "message": "wiki wiki-9 not found" }
→ 400 { "code": "invalid_envelope", "message": "payload.args.authorship is required" }
```

The no-op line mirrors the landed ontology declaration no-op shape
(`ontology-surface-spec.md` §3.4); its key placement is copied from that shape.
**(E2-8)** Stated fully: the no-op payload is `{method, result, applied:false}`
— **no `commitToken`** and **no `resultVersion`** — because nothing committed.
**The example's `ruleKey` is legal under the pinned grammar** (E1-1):
`fact-grounded-by-3` matches `^[a-z][a-z0-9_-]{0,63}$`, and its hyphens are exactly
why the rule key could not reuse the type or property grammar.

### 5.3 `GET /wikis/:id/rules` — list

```
GET /wikis/:id/rules?includeRetired=true&limit=50&offset=0
→ 200 { "wikiId": "wiki-1",
        "rules": [ <RuleView>, … ],
        "counts": { "live": 2, "retired": 1, "cap": 32, "total": 3 },
        "limit": 50, "offset": 0,
        "integrity": { "duplicateKeys": 0 } }
```

- **Paged** (`limit` 1..=100 default 50, `offset` ≥ 0; the same family as the
  view) because retired tombstones accumulate.
- `rules` ordered `ruleKey` ascending; each item carries the derived
  `appliesTo.resolvable` (SH-45).
- **`includeRetired` grammar (L-5):** exactly `true` or `false`, case-insensitive;
  **any other value is 400 `validation_error`** naming the parameter — the
  `state` filter's closed-value precedent, never a silent coerce to `false`.
  Default `false`. **(E2-2)** The refusal is **top-level** `{code, message}`;
  this list has no F2 envelope, so it does not follow the write routes'
  `payload.error` placement.
- **An `offset` past the end is a valid empty page:** 200 with `rules: []` and both
  `counts` and `integrity` present (SH-28, N-26).
- **`counts` describes the wiki, not the page or the filter (E1-4):** `counts.total` and `counts.retired` count **all rows for the wiki**, and `includeRetired` filters only the returned `rules` array — it does **not** change any count. `counts.live` and `counts.cap` are **always present**; `cap` is served so consumers need not hard-code the budget (SH-30).
- **`integrity.duplicateKeys` is the rules' own invariant only:** the number of
  **rule keys with more than one row** (§4.8). It is `0` for a wiki with any
  number of retired rules; a normal retire-and-re-declare never moves it.
- No per-key read route: the list is the read.

### 5.4 `POST /wikis/:id/rules/:rule_key/retire` — retire

```
POST /wikis/:id/rules/fact-grounded-by-3/retire
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "method": "retireRule",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }

→ 200 { … "payload": { "method": "retireRule", "resultVersion": 2,
                       "result": <RuleView with retiredAt/retiredBy>, "commitToken": "58" } }
→ 200 { … "payload": { "result": <RuleView>, "applied": false } }      (already retired)
→ 404 { "code": "not_found", "message": "rule 'x' not found in wiki wiki-1" }
```

`args.wikiId` is authoritative (the A2 §2.2 note 4 precedent); a rule not in that
wiki is the 404 above.

### 5.5 `GET /wikis/:id/incomplete` — the incomplete view

```
GET /wikis/:id/incomplete?order=interconnectedness&limit=20&offset=0&type=Claim&subjectKind=node

→ 200 { "wikiId": "wiki-1",
        "order": "interconnectedness",
        "watermark": "42",
        "limit": 20, "offset": 0,
        "candidates": 118,
        "total": 37,
        "waived": 4,
        "byType": { "Claim": 37 },
        "bySubjectKind": { "node": 37, "fact": 0 },
        "items": [ <EvaluationItem>, … ] }

→ 200 (offset past the end — a valid empty page, aggregates present)
      { "wikiId": "wiki-1", "order": "interconnectedness", "watermark": "42",
        "limit": 20, "offset": 400,
        "candidates": 118, "total": 37, "waived": 4,
        "byType": { "Claim": 37 },
        "bySubjectKind": { "node": 37, "fact": 0 },
        "items": [] }

→ 400 { "code": "validation_error", "message": "limit must be in 1..=100" }
→ 400 { "code": "validation_error", "message": "offset must be a non-negative integer" }
→ 400 { "code": "validation_error", "message": "type cannot be combined with subjectKind=fact" }
→ 400 { "code": "validation_error", "message": "unknown type 'Cniam'" }
→ 400 { "code": "validation_error", "message": "order must be \"interconnectedness\" (the only value in v1)" }
→ 404 { "code": "wiki_not_found", "message": "wiki wiki-9 not found" }
```

- **The response is always complete and globally ranked** (SH-31): `total`,
  `candidates`, `waived`, `byType` and `bySubjectKind` describe the **whole**
  evaluation, not the page (SH-46).
- **The filters in the request above are why the body is single-type and
  fact-free:** `type=Claim` implies `subjectKind=node` (SH-29), so `byType` carries
  exactly one key summing to `total` and `bySubjectKind.fact` is `0`. With **no**
  `type` filter, `byType` may carry several types (still ≤ the live rules' types)
  and `bySubjectKind.fact` may be non-zero.
- `items` is the `offset`/`limit` window of that ranking (SH-28/SH-29).
- `watermark` is the commit read **at evaluation start**; a changed watermark means
  the ranking may have shifted and the consumer restarts at offset 0 (SH-29's
  churn rule). It is **not** a guarantee of a single-snapshot page: a concurrent
  write during the evaluation is not excluded (no global read lock), and this view
  amplifies that because one write can shift the whole ranking — **residual RR-2**
  (§8.3).
- Read-only; no `/changes` row (SH-26).
- **(E5-6)** With **no** incomplete node subject `byType` is the **empty object
  `{}`** — never `null`, never a zero-valued key — and `bySubjectKind` still
  carries both keys.
- **(E5-7)** `watermark` is **exactly** the change-feed cursor's opaque decimal
  string, read once at evaluation start; a rule or waiver write emits no
  `/changes` row and advances no cursor, so it **cannot move** this watermark
  (E2-6, stated for the view).
- **(E5-8)** A fixture that wants a **fiat-approved** fact must first invalidate
  the coordinate: `approveFact` refuses a still-resolving home or citation
  (400 `validation_error`), so the unit's cells do the deletion and the approval
  in **one batch**. This is the batch surface's rule (C4), recorded here because
  it governs the should-have fixtures.

### 5.6 Waivers — declare / list / retire

```
POST /wikis/:id/waivers
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "method": "declareWaiver",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "ruleKey": "fact-grounded-by-3",
              "subject": { "subjectKind": "fact", "wikiId": "wiki-1", "factKey": "license" },
              "reason": "accepted: the clause is quoted in a scanned annex",
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }
→ 200 { … "payload": { "method": "declareWaiver", "resultVersion": 2,
                       "result": <WaiverView>, "commitToken": "59" } }
→ 200 { … "payload": { "result": <WaiverView>, "applied": false } }     (live, same content)
→ 409 { "code": "conflict", "message": "a live waiver for this subject exists with different content" }
   — and, on an identity whose rows are ALL retired, a **new live row**:
→ 200 { … "payload": { "method": "declareWaiver", "resultVersion": 2,
                       "result": <WaiverView with a new createdAt>, "commitToken": "61" } }

GET /wikis/:id/waivers?ruleKey=fact-grounded-by-3&includeRetired=true&limit=50&offset=0
→ 200 { "wikiId": "wiki-1", "waivers": [ <WaiverView>, … ],
        "counts": { "live": 1, "retired": 2, "total": 3 },
        "limit": 50, "offset": 0,
        "integrity": { "duplicateKeys": 0 } }

POST /wikis/:id/waivers/retire
{ … "payload": { "method": "retireWaiver",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "ruleKey": "fact-grounded-by-3",
              "subject": { "subjectKind": "fact", "wikiId": "wiki-1", "factKey": "license" },
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }
→ 200 { … "payload": { "method": "retireWaiver", "resultVersion": 2,
                       "result": <WaiverView with retiredAt/retiredBy>, "commitToken": "60" } }
→ 200 { … "payload": { "result": <WaiverView>, "applied": false } }    (history exists, no live row)
→ 404 { "code": "not_found", "message": "no waiver row for rule 'x' on subject 'fact:license'" }
```

- The list is newest-first by `createdAt` when `includeRetired` is on, so a
  retirement followed by a re-declaration reads as a history (SH-43).
  **(E2-5)** A `createdAt` tie is broken by **`retiredAt` DESC (NULL — the live
  row — first)**, then by the row's identity (`ruleKey`, `subjectKind`,
  `subject_document_id`, `subject_node_id`, `subject_fact_key`): the live row
  always precedes its tombstone, deterministically.
- **`includeRetired` grammar (L-5):** exactly `true` or `false`, case-insensitive;
  any other value is **400 `validation_error`** (the `state` filter's precedent).
  **(E2-2)** Like the rules list, that refusal is **top-level** `{code, message}`
  — the plain-JSON list has no envelope to nest it in.
- **An `offset` past the end is a valid empty page:** 200 with `waivers: []`,
  `counts` **and** `integrity` present (SH-28, N-26).
- **`counts` describes the wiki, not the page or the filter (E1-4):** `counts.total` and `counts.retired` count **all** waiver rows for the wiki (and its rule, when `ruleKey` is given), and `includeRetired` filters only the returned `waivers` array — never a count. `counts.live` is **always present**. There is no `counts.cap` for waivers (SH-43: no waiver cap).
- **`integrity.duplicateKeys` is the waivers' own invariant only:** the number of
  `(ruleKey, subjectKey)` identities with **more than one live row** (§4.8). A
  history of retired rows — any number of generations — is **not** counted (N-19).
- A waiver on a currently satisfied subject is accepted and inert (SH-42).
  **(E2-4)** *Inertness* is observable only in unit 2 (the evaluation); unit 1
  asserts **acceptance (200) and a live row**, and **no unit-1 cell** for the
  satisfied-subject case is added.
- **(E2-3)** On a waiver declare, **`ruleKey` grammar validation precedes any rule
  lookup**: a grammar-invalid key is **400 `validation_error` naming `ruleKey`**,
  never 404, whether or not a rule by that key exists.

### 5.7 Failure-shape summary

| Cause | Status | Code | Notes |
| --- | --- | --- | --- |
| unknown wiki (all seven routes) | 404 | `wiki_not_found` | FS-2 |
| malformed JSON | 400 | `invalid_json` | transport |
| malformed envelope / missing `caller`/`authorship` | 400 | `invalid_envelope` | transport |
| unknown method | **422** | `unknown_method` | transport (`server.rs::request_decode_status`) |
| schema version not supported | 400 | `unsupported_schema_version` | transport |
| unknown id format | 400 | `unknown_id_format` | transport |
| bad key grammar / unknown type / non-'should' / unknown kind / bad params / unenumerable subject set / blank waiver reason | 400 | `validation_error` | SH-39 |
| `limit`/`offset` invalid; `order` invalid; `type` + `subjectKind=fact`; **unknown `type`**; **`includeRetired` not a boolean** | 400 | `validation_error` | SH-28/SH-29, §5.3/§5.6 (N-21, L-5) |
| live rule key, different content; any declare on a retired **rule** key | 409 | `conflict` | SH-34 |
| live waiver, different content | 409 | `conflict` | SH-42/SH-43 |
| declare beyond the 32-live-rule cap | 400 | `validation_error` | SH-30 |
| unknown rule / no waiver row at all | 404 | `not_found` | SH-38 |
| missing/bad Bearer token | 401 | `unauthenticated` | transport |
| durable commit failure | 503 | `persistence_unavailable` | the 22nd row |

**The nesting follows the family convention (E1-6):** a refusal that originates in
the engine is carried at `payload.error` inside the F2 envelope on this surface's
write routes (the documents/facts/ontology-instance convention), a **transport**
refusal sits at the top level, and the batch's root `{failedOp, error, applied}`
shape is **not** used here — so a client must read `status` **and** `code` from
the place its family puts them, never assume one nesting (SH-40).

**No `should` outcome is ever in this table**, and **no new code is added** — the
§11 table stays **24** (D3-2).

## 6. Census delta and the versioning question

### 6.1 As it stands (2026-12-19, after PR #15)

`route_bijection()` **34**; live `router()` **31**; distinct paths **30**;
non-exempt AUTH rows **33**; `ENGINE_ENDPOINTS` **11**; §11 code table **24**;
`StoreError` **24**; closed `/changes` `kind` set **21**; `BATCH_METHODS` **8**;
init-time unique constraints **7** (`INIT_CONSTRAINTS`); `registrySchemaVersion`
**3**.

### 6.2 The delta (D3-2 re-derived; registration style pinned)

| Census | Now | Proposed | Derivation |
| --- | --- | --- | --- |
| `route_bijection()` | 34 | **41** | +7 appended rows (35–41). **The row count is the authority.** |
| distinct paths | 30 | **35** | +5 (`/rules`, `/rules/:rule_key/retire`, `/incomplete`, `/waivers`, `/waivers/retire`). |
| live `router()` registrations | 31 | **36** (pinned style) | +5: one `.route(` per new path, methods chained. **Alternative: 38** if the two-verb `/rules` and `/waivers` paths are registered as two calls each. |
| non-exempt AUTH rows | 33 | **40** | rows − 1 (`GET /engine/status` is the only exempt row). |
| `ENGINE_ENDPOINTS` | 11 | **11** | CRUD table only. |
| §11 code table | 24 | **24 (unmoved)** | D3-2 removed the only proposed row (`evaluation_budget_exceeded`). |
| `StoreError` variants | 24 | **24 (unmoved)** | same. |
| closed `/changes` `kind` set | 21 | **21** | no change row for a rule/waiver write (§5.1). |
| `BATCH_METHODS` | 8 | **8** | §2 non-goal 7. |
| init-time unique constraints | 7 | **7** | no eighth (§4.8). |
| `registrySchemaVersion` | 3 | **3** | §6.3. |

**The arithmetic, stated without an invented identity:** today `rows 34 = paths 30
+ 4` (four two-verb paths: `/documents`, `/documents/:id`, `/wikis`,
`/ontology/instances`), and `registrations 31 = paths 30 + 1` **because one legacy
path is registered as two calls** — that `+1` is that path's registration form, not
an invariant. After the change `rows 41 = paths 35 + 6` (the two new two-verb paths
join the set). Under the pinned style a new path costs one registration, so
`registrations = 31 + 5 = 36`; under the two-call style each new two-verb path
costs one more, so `31 + 5 + 2 = 38`. The row count (41), the path count (35) and
the AUTH arithmetic (rows − 1 = 40) do not depend on which style lands; only the
registration figure does, and the implementing unit records it from the tree.

### 6.3 Does a rule/waiver move `registrySchemaVersion`? Need a `labelScope` record?

**No, on both.** `registrySchemaVersion` is the format of the ontology registry
record; a rule or waiver declares no type, property, constraint or annotation
label and appears in no `versions` entry, so there is no format to mint (minting
above the readable range would make the store unreadable on the next open). No
`labelScope`-style record: that payload exists because a migration moved data;
rules move nothing, and "zero rules" is the well-defined every-subject-complete
state (SH-19). An older build opening a store written by this build simply never
reads the new rows — it is not refusing an unknown format, it is ignoring records
with no integrity obligation. Putting rules **inside** the registry record would
force a format move and create a global registry by the back door; rejected (§4.7).

## 7. Invariants the implementation must not break

| # | Invariant | Why load-bearing |
| --- | --- | --- |
| **I-1** | **Hard block ≠ soft flag.** No write is ever refused, delayed, annotated or *waived* for a `should`. | The user's boundary; the post-state validator is a hard gate. |
| **I-2** | **Approval ≠ satisfaction.** Zero credit; the exclusion is the stored binding over the whole set; no approval produces a waiver. | `docs/pending.md`; §14.10 clause 8; C4b/H1. |
| **I-3** | **Derived ≠ authored.** Incompleteness, the score and every aggregate are computed per request. | `gnosis.md` §4.2.7.2. |
| **I-4** | **Derived ≠ second source of truth.** `contentHash` hashes fields, never overrides them; the score is a projection, never stored. | §4.2.7.2; the BM25/vector/triple index pattern. |
| **I-5** | **The graph is the source of truth.** Rules and waivers are graph records; no config file, sidecar, policy engine or shell-owned store. | §4.2.8. |
| **I-6** | **The manual override is authoritative.** No automatic pass may create, overwrite, downgrade or retire a rule or a waiver. | §4.2.8.4. |
| **I-7** | **Determinism and injectivity.** Same store, same params ⇒ same page, same order, same reasons; the order is total over distinct subjects (field-wise, never a concatenated key). | Pagination stability; the RRF tie-break. |
| **I-8** | **No partial or refused ranking.** The view is **always complete** over the candidate set; there is no cap, no truncation and no budget refusal — only a window. | D3-2; the B-4 lesson. |
| **I-9** | **No new write path.** The view and the reads write nothing; only declare/retire write, and only their own record. | Single-source-of-truth; feed integrity. |
| **I-10** | **The two vocabularies stay apart.** A `should` is never readable as a `must`; a `must` is never expressed as a rule. | The failure mode this feature exists to avoid. |

## 8. Validity ∥ critique

### 8.1 The case **for** the proposal

1. **It answers a recorded, user-stated need**, and now the user has decided the
   two open questions that framed it (D3-1, D3-2).
2. **It uses existing machinery**: A1 authorship; the ontology's tombstone and
   idempotency; ER-01's snapshot/churn rule; ER-02's route style; the fact citation
   model; RRF's field-wise tie-break; §4.2.8's override.
3. **The hard/soft boundary holds by placement, plus the boundary guard cells
   (1)–(3)** — not "by construction": the evaluator is a read-path call and the
   validator a write-path call with no shared call site, so a regression needs an
   explicit new call. The cells are the guard.
4. **The approval rule is enforced where the data is**: zero credit is a property
   of the citation set's definition (§4.4 item 3), not a special case in the ranking.
5. **§4.2.8 is satisfied, not argued away**: the waiver is a real declaration of the
   computed result for one subject — and it is re-establishable (SH-43), so a wiki
   is not stuck with a gap it once accepted.
6. **The scale story is stated, not hidden**: complete evaluation per request, a
   bench obligation, and no cap pretending to be a ranking.
7. **It is additive to `gnosis.md` in one place** and **adds no wire code**.

### 8.2 Objections, each with a resolution or an explicit "open"

**O-1 — "Why not fold this into the existing constraints?"** *Resolution:* those
are hard — a violation is a 400 at write time. Folding a `should` in would either
weaken a hard gate or refuse every half-finished write. SH-7 pins coexistence.
*Cost accepted:* one concept more.

**O-2 — "Why not let the consumer compute it shell-side?"** *Resolved by D3-1:* the
engine owns the rules **and** the view. The shell-side alternative is **rejected**,
not unexamined: the shell has the same reads, so the difference is (a) **one round
trip** versus O(E/100) paged reads plus the fact and rule reads, (b) **canonical
ranking** — a shell formula forks into one formula per consumer and "outranks" stops
being a property of the data, and (c) **the waiver needs an engine-side verdict to
attach to** (a waiver declared through the engine against a ranking the engine does
not compute is a record with no effect). *Cost of the rejected option:* 3 routes
instead of 7 and no score contract, paid for with per-consumer rankings.

**O-3 — "The ranking's weights are arbitrary."** *Resolved by D3-4, with the
judgement kept visible:* the unit weight (a distinct citing document = 1) is the
user's own; the other three are **chosen policy**, accepted by the user rather than
derived. The caps bound the policy's effect at `2.25·C` (so grounding is necessary
for a non-zero rank and no subject can rank more than 2.25× its citation count), and
`components` exposes every term so a surprising order is explainable. The residue is
stated rather than argued away: a 4-citation subject with saturated terms (9.0) can
beat an 8-citation one (8.0) — SH-23/SH-41, and §8.3's second weakness.

**O-4 — "Interconnectedness is the wrong ranking: ten irrelevant citations beat two
decisive ones."** *Resolution (partial):* the duplicate-per-document case cannot
inflate (SH-14). Relevance is not solvable structurally — the repo's research puts
it in the cross-encoder's slot, not a structural scan. *Open:* `citingFilter`
(SH-15) is the v1 lever ("cited by **decision** documents").

**O-5 — "The evaluation will not scale."** *Resolution:* it is not capped, so the
honest answer is a cost, not a limit. The candidate set is the rules' subjects; the
**whole set** is enumerated, evaluated and ranked on **every request**, and each
page re-pays it. The ER-01 precedent gives the shape but **not** the number: that
measurement (**179.7 ms at 1k / 1.760 s at 10k**, `er-01` §12.2; re-baselined
**223.5 ms / 2.130 s** with 250 ms / 2.5 s ceilings, §13.1; the 232–260 ms /
2.383–2.526 s figures are §13.2's before/after pair on a slower box) is **one flat
containment predicate**. This evaluation adds the edge gather, the attestation
lookup, the waiver read (O(⌈W/100⌉) pages) and — with D3-4 — **four score terms per
candidate**, so the unit must bench its own number before claiming any ceiling — that is **SH-47's normative deliverable**, not
a §8 promise and not a contract cap. *Residual:* a wiki with a very large candidate
set pays that cost on every page; the exit is a derived, rebuildable index
(non-goal 8), and the trigger is the unit's measurement. *Second residual:* the
watermark is read at evaluation start and a concurrent write during the evaluation
is not excluded — **RR-2** (SH-29, §8.3), which this view amplifies because one
write shifts the whole ranking.

**O-6 — "A rule key is immutable; no update op."** *Resolution:* the ontology's
deliberate rule; a key means one requirement for good. *Cost accepted:* key churn.
(A waiver is identity-addressed and **not** terminal — SH-43; only a **rule** key
is.)

**O-7 — "The `grounded_by` filter should be a mini-expression."** *Resolution
(rejected):* an expression language is a policy engine; a document **tag** filter
covers "cited by 10 **decisions**". *Closed by D3-9:* `documentTag` only in v1 and
`citingNodeType` deferred (SH-15), with the one-line reason recorded.

**O-8 — "Why 32 rules, and what happens at 33?"** *Resolution:* the cap bounds
per-candidate work and the list body; at 33 the declare is refused (the caller can
act). *Closed by D3-7:* **32 live** (SH-30).

**O-9 — "Does a big wiki lose the view?"** *Closed by D3-2:* no — the view is never
refused and never truncated; the cost is paid per request and the aggregates let a
consumer triage without paging blind. *Residual:* the per-request cost (O-5), which
is the unit's measurement, not a contract question.

**O-10 — "Does this duplicate `getConsistencyReport`?"** *Resolution:* the report is
**hard** (a broken reference can block publish) and per-edge; this view is **soft**
and per-subject. `reference_state` composes with it; a consumer showing one panel
for both must label which is which.

**O-11 — "46 clauses is more contract than a soft flag deserves."** *Resolution,
with a concession:* the count is boundary and identity work, not feature surface.
*Concession:* the smallest coherent v1 is one kind (`grounded_by`) plus the view and
the waiver; it removes the "incomplete node" generality, so it is not recommended.

**O-12 — "A rule whose type is tombstoned or hard-removed."** *Resolution:* a
tombstoned type keeps its declaration, so its instances keep evaluating with
`typeResolvable:false`; an absent type means **no candidates** and the evaluator
must not call the accessor (it errors on an undeclared type) — and, per SH-3, a
type that cannot be enumerated is refused **at declare time**, so this state is
reachable only by a later hard remove. *Open:* nothing.

**O-13 — "Does the waiver make should-haves self-defeating?"** *Resolution:* yes, a
wiki can waive every gap — that is the point of a **should**; what is guaranteed is
that escaping is **visible and attributable** (caller, authorship, reason, tombstone,
list) and never produced by an approval. The `waived` aggregate (SH-46) makes the
suppression itself visible in the view, so "complete" and "accepted" are
distinguishable at the surface.

**O-14 — "Two subject arms complicate the item, the cursor and the tie-break."**
*Resolution:* forced by the data (`factKey` is the identity; a fact need not have a
live node). The cost is one discriminant (`subjectKind`) in four places and one
field-wise comparison (SH-25) — and the cursor is gone (SH-29), so one of the four
places disappeared.

### 8.3 Where the proposal is weakest (the two standing weaknesses)

1. **D3-2's per-request full evaluation.** Complete ranking plus aggregates is the
   right contract for triage, but it means the whole candidate set is walked,
   scored and sorted on **every page**, and the waiver read is O(⌈W/100⌉) pages on
   top. The ER-01 ceiling does not transfer (one flat predicate vs an edge gather,
   an attestation lookup and a waiver read), so the **number is unknown until the
   unit benches it** — and if it lands above the acceptable latency, the only exits
   are a derived rebuildable index (a new source-of-truth discipline to police) or
   a cheaper ranking. This is a real, accepted cost of the user's pagination choice.
   The cost itself is a **contract deliverable** (SH-47: the measured number at a
   stated candidate count and waiver count), so the weakness is priced rather than
   latent. **RR-2** (SH-29): a page can be composed across two commits because there
   is no global read lock; the watermark is the commit at evaluation start, not a
   snapshot guarantee.
2. **The extended-score ordering (D3-4).** The score is **active** in v1, and its
   ordering is *accepted*, not hidden. Two facts are contractual: a subject with no
   citations **cannot rank** (`C = 0` ⇒ `0.0`, so grounding is necessary), and a
   **less-cited but more-connected** subject **can** outrank a better-cited one
   (`(4,4,4,4) ⇒ 9.0` > `(8,0,0,0) ⇒ 8.0`, so grounding is not sufficient to fix the
   order). The ranking is therefore citation-*dominant*, not citation-*determined* —
   the user's accepted trade-off, **not a defect**, and the caps bound it at 2.25×C.
   The standing cost is interpretive: "interconnectedness" now means the weighted
   graph degree, so a consumer that wants a grounding rank must read
   `components.citationDocuments` rather than the page order.

## 9. Decisions

### 9.0 Decided (recorded, not open)

| # | Decision | Rationale / cost of the rejected alternative |
| --- | --- | --- |
| **D3-1** | **The engine owns the rules AND the view**; the seven routes stand. | Canonical "outranks" (one formula, not one per consumer), one round trip, and a waiver needs an engine-side verdict to attach to. *Rejected (engine-rules-only):* 3 routes and no score contract, paid for with per-consumer rankings and a waiver record the engine cannot apply. |
| **D3-2** | **Paginate, do not refuse**: no candidate cap, no `evaluation_budget_exceeded`, no new code; `limit` + `offset`; aggregates (`total`, `candidates`, `waived`, `byType`, `bySubjectKind`). | The consumer's attention is directed at the highest-priority subjects; a complete, globally ranked, aggregated page is the triage surface. *Rejected (cap + refusal):* unusable on exactly the wikis that need triage, and a `(documentId,nodeId)`-ordered prefix is not the top of anything. *Accepted cost:* the whole set is evaluated per request (§8.3). |
| **D3-3** | **Waivers are in v1** (confirmed). | §4.2.8 requires a declaration of the computed result; a per-subject waiver is that declaration. |
| **D-R2-1** | **Fact-subject identity:** `{subjectKind:"fact", wikiId, factKey}`, a first-class arm. | `docs/pending.md:251` closed it. *Cost of node-only:* the headline example is unevaluable for the default fact shape. |
| **D-R2-3** | **SUPERSEDED IN PLACE by D3-4** (kept as the dated record): v1 score was `citationDocuments` only, with the weighted sum specified and inactive. | The Revision-2 reasoning was that the capped sum still reorders; D3-4 **accepts** that reordering deliberately. The in-force decision is D3-4. |
| **D3-4** | **Activate the extended score now** — rejecting "inactive until measured". SH-21/SH-41 are the **live** score: `C + 0.5·R + 0.5·P + 0.25·M` in quarter-units, with `R`/`P`/`M` capped at `C`. | The user wants the wider interconnection property, not grounding degree alone. *Cost accepted:* a subject with no citations scores `0.0` (it cannot rank), and a less-cited but more-connected subject can outrank a better-cited one (`9.0` vs `8.0`) — the ranking is citation-*dominant*, not citation-*determined* (SH-23, §8.3). The caps bound the effect at `2.25·C`, `components` makes it explainable, and the four-term per-candidate cost is inside SH-47's bench. |
| **D3-5** | **The two lists share the view's `limit`/`offset` family** (closing the paging question). | One paging idiom for this surface; the ranked cut is an absolute offset and `offset + limit > total` is a defined empty page on all three (§5.1, SH-28). *Cost accepted:* a **deliberate** divergence from the landed fact page's `page`/`pageSize` and the ontology instances' page shape, which keep theirs. |
| **D3-6** | **No upstream ask — Gnosis owns its contract.** `docs/specs/gnosis.md` is amended **directly in this repo**, through this same proposal-review path, when this unit lands: the soft/hard split, approval ≠ satisfaction, and the waiver as the §4.2.8 manual form. The earlier "file a canonical ask" decision is **deleted**, and the batch surface's upstream-ask framing is **retired for this feature**. | The user's ruling: *"What upstream? This is the gnosis project."* *Cost accepted:* the canonical doc and this record are amended together, in one review path and two documents, rather than sequenced behind an external owner. |
| **D-R2-5** | **`required_property` is custom-node-type only.** | Built-in kinds have fixed fields and no declared properties; facts have none. |
| **D-R2-6** | **No eighth native constraint**; uniqueness is the serialized declare check, with a **per-record-type invariant** (a rule: one row per `(wiki,key)`; a waiver: at most one **live** row per `(wiki,ruleKey,subjectKey)`, its retired rows are history) and `integrity.duplicateKeys` counting only rows that **violate** that invariant (§4.8, N-19). | `INIT_CONSTRAINTS` is the single source of the seven and is a served surface; and SH-43 writes a second waiver row by design, so a "one row per identity" rule would inert the live row. |
| **D-R2-9** | **No new code** (now stronger than Rev 2: D3-2 removes the only candidate row). | Every refusal this surface can produce is in the 24-row table. |
| **D3-7** | **Rules-per-wiki cap = 32 live** (decided 2026-12-19). Retired rows do not occupy a slot; a declare beyond the cap is **400 `validation_error`** naming the cap and the active count (SH-30, §5.3 `counts.cap`). | The cap bounds the per-candidate rule work and the list body; 32 covers ten typed families × three kinds. *Rejected:* **16** (refuses a legitimately rich wiki at 30), **64** (doubles worst-case work for a case nobody has), **no cap** (removes the only bound on the list body and the per-candidate checks). |
| **D3-8** | **Built-in tokens are addressable for two kinds only** (decided 2026-12-19): `Content`/`Fact`/`Reference` are allowed for `grounded_by` and `reference_state`; **never** for `required_property` (custom node types only, SH-12); **`Community` stays refused** (SH-3) because a declared community is a `:Community` row with no `(documentId,nodeId)` identity and no `list_wiki_nodes` enumeration. The **enumerate-or-400** rule (SH-3/SH-44) governs every token. | A wiki whose content nodes are untyped can still be constrained; a built-in kind has fixed fields and no declared properties, so a soft property requirement on it would have no domain. *Rejected:* **custom-types-only** (the untyped wiki cannot be constrained at all), **allowing `Community`** (silently inert — the N-2 defect). |
| **D3-9** | **`citingFilter` is `documentTag` only in v1** (decided 2026-12-19); **`citingNodeType` is deferred** as a future param under the same rule kind — a declare carrying it is **400 naming it as deferred**, never silently ignored (SH-15, §4.2). | The tag filter covers the user's example ("cited by 10 **decision** documents"). *Rejected:* **`citingNodeType` in v1** — it needs a per-citing-node ontology lookup for every cited document, which the v1 read does not batch; *deferred, not dropped*, so it returns when that lookup is landed and measured. |
| **D3-10** | **Evaluate on read now; score-on-write is a future config, not a rewrite** (decided 2026-12-19). v1 keeps the **read-side** evaluation exactly as SH-31/SH-32/SH-47 specify; a write-maintained `(score, subject)` index is specified in **§4.9** as a **future config behind the same wire contract** — no clause, route, response shape or code change, only the evaluation strategy. | The read side is correct and already specified; the incremental index is worth its coupling only once SH-47's measured number exceeds an interactive budget. *Rejected as v1:* score-on-write — write-path coupling and silent drift across every mutation path (batch ops included), a boot rebuild on every open, and memory (≈100 MB at 1 M subjects) for a ranking nobody has yet measured as too slow. *Adoption gate (a condition, not a promise):* a measured overrun **plus** a differential property test (incremental vs full) and a rebuild/verify path (§4.9). |

### 9.1 Open decisions — **none**

**Nothing in this proposal is awaiting a user decision.** The last three were
decided **as recommended** on 2026-12-19 and are recorded in §9.0 as **D3-7**
(rules-per-wiki cap = 32 live), **D3-8** (built-in `Content`/`Fact`/`Reference`
allowed for `grounded_by`/`reference_state`, never `required_property`; `Community`
refused) and **D3-9** (`citingFilter` is `documentTag` only; `citingNodeType`
deferred); **D3-10** (evaluate on read now; score-on-write is a future config, §4.9)
was decided last. With D3-1…D3-6 already closed, **the decision list is empty** and every
alternative is kept as a **rejected option** with its cost beside the decision
(§9.0). **The only remaining human action is the go-ahead for the first code
unit.**

## 10. Test-shape plan (not tests)

**Cells: 67**, numbered for the gate record; not one-per-clause. Revision 4 added
(N-19…N-27, L-5, L-7): a **live-row duplicate** cell, the **filter** cells (unknown
`type`, `type` implies node, `includeRetired` grammar), the **dangling citation**
cell, the **`byType` bound** cell, the **lists' empty page** and two watermark
cells. Revision 5 adds (20a)/(20b): the four-term score and its two ordering
consequences.

### 10.1 Red-first cells

| Group | Cells | What must be demonstrable |
| --- | --- | --- |
| **Boundary** | 6 | (1) a write violating a declared `should` **still commits** (200, token, state moved); (2) a batch whose final state violates a `should` **still commits**, and `dryRun` says `valid:true`; (3) a `should` is absent from every write body, error body and validator finding; (4) a hard `required:true` and a soft `required_property` on the **same property** differ (400 vs incomplete) in one scenario; (5) `severity:"must"` is 400 and writes nothing; (6) no rule/waiver write appears in `/changes`. |
| **Approval ≠ satisfaction** | 9 | (7) `[updateDocument(removing the cited node), approveFact]` leaves the fact **incomplete** under `grounded_by 1`; (7a) a fact **cited by its home document only** is **satisfied** by `grounded_by 1` (the B-1 fix) while its **score is 0.0**; (7b) the same fact cited by its home **and** 10 decision documents scores **10.0** and measures **11** (SH-24); (7c) the fact arm is reachable with **no live fact node**; (7d) two subjects with equal scores order field-wise by `(subjectKind, documentId, nodeId, factKey)` and a document id containing `:` does not collide (N-11); (8) a fact whose citations are one attestation counts **0** grounding documents; (8a) **two** approvals (one superseded) also count **0**; (8b) a caller-created document carrying the `attestation` tag **does** count; (8c) another fact's attested coordinate citing this fact is inert. |
| **Kinds** | 9 | (12) `required_property` four ways (absent ⇒ violated; blank + `nonEmpty:true` ⇒ violated; blank + `nonEmpty:false` ⇒ satisfied; non-blank ⇒ satisfied); (12a) an **undeclared** `property` is **400 at declare time** with the field named, and `nonEmpty:true` on an `int` declaration is 400; (12b) **`Community` as `appliesTo.type` is 400 at declare time** and no rule is ever silently inert (N-2); (13) `grounded_by` counts 3 documents at 1 node each as 3, one document at 3 nodes as 1, a duplicated pair as 1; (14) `documentTag` filters and `measuredDocuments` reflects the filter while `components.citationDocuments` does not; (14a) `reference_state`: `Broken`, `Stale`, **and** `null` each violate, `Resolved`/`Fresh` satisfy, **and a value-carrying `crosslink` violates only in its `Fresh`/`Stale` domain while a pointer-only crosslink violates only in its `Resolved`/`Broken` domain** (N-8); (15) unknown kind / unknown `edgeKinds[]` member / `minDistinctDocuments:0` are three 400s; (16) a declare carrying `citingFilter.citingNodeType` is **400 naming it as deferred** (D3-9), while `documentTag` alone filters; (16a) a **stored citation whose document no longer exists** still counts as one distinct citing document, in both `citationDocuments` and `measuredDocuments` (L-7). |
| **Derivation & order** | 9 | (18) no live rules ⇒ 200, `items:[]`, `total:0`; (19) a retired rule/waiver stops flagging on the next read; (20) the worked example orders 10-citation above 1-citation, asserted on page order **and** on `components`; (20a) an item carries **all four** components (zeros included) and `score` equals the weighted sum of exactly those four (SH-21/SH-41); (20b) the two ordering consequences are asserted **as intended, not as defects**: `(0,30,10,·) ⇒ 0.0` (no citation, no rank) and `(4,4,4,4) ⇒ 9.0` **outranking** `(8,0,0,0) ⇒ 8.0` (D3-4); (21) a tie breaks by the field-wise tuple; (22) the same read twice is byte-identical; (23) `violations` is `ruleKey`-ascending with `measuredDocuments` and a rendered reason; (23a) a fact item carries `"type": null` **and `"typeResolvable": null`**, a node item carries its type and a **boolean** `typeResolvable` (N-7/N-14). |
| **Paging & aggregates** | 10 | (24) `limit` bounds (0 and 101 are 400s) and a negative/non-integer `offset` is 400; (25) `offset`/`limit` window at one commit returns exactly the ranked slice; (26) `offset + limit > total` ⇒ **200**, `items: []`, aggregates present (no error); (26a) the same empty-page shape on **both lists** (`rules: []`/`waivers: []` with their `counts`) (N-26); (27) a changed `watermark` may shift a page and the consumer restarts — asserted as the accepted churn, not a bug; (27a) the watermark is the commit **at evaluation start** and the report names **RR-2** for the within-request residual (N-24); (27b) `type=Claim` yields a single-key `byType` and `bySubjectKind.fact == 0` — i.e. `type` implies `subjectKind=node` (N-23/N-27); (28) `total = sum(byType) + bySubjectKind.fact`, `candidates ≥ total + waived`, and `byType` has no zero entries and no fact key (N-9/SH-46); (28a) `waived` counts **suppressed** subjects only: a subject with one waived and one live violation is in `total`, not `waived`; (28b) `byType`'s key set is bounded by the **live rules' node types** (no top-K, no `other` bucket) (N-25). |
| **Caps & filters** | 4 | (29) the 33rd live rule is 400 naming cap + live count; retiring one lets it through; (29b) **`type=Cniam` on the view is 400 naming the unknown type** (N-21); (30) an empty `params` for `grounded_by` is 400; (30a) a tombstoned type still evaluates with `typeResolvable:false`; a hard-removed type flags nothing and does **not** error (the accessor guard). |
| **Waivers** | 9 | (30b) a waiver removes the violation and, if it was the only one, removes the subject from the incomplete set; (30c) `approveFact` adds no waiver row and a waiver's `reason` is its own; (30d) a waiver on a retired rule is inert, not an error; (30e) waiving and retiring are tombstoned and the paged list shows both, newest first; (30f) the waiver's `caller`/`authorship`/`reason` are the stored declaration values; (30g) **retire then re-declare creates a NEW live row** with a new `createdAt`, both rows readable (N-1); (30h) a waiver on a **currently satisfied** subject is accepted, inert, and **not** counted in `waived` (N-17); (30i) `includeRetired=maybe` is **400**, `includeRetired=TRUE` is accepted, and `integrity.duplicateKeys` stays **0** across three waiver generations (L-5/N-19); (30j) **two live rows** for one waiver identity are the only shape that moves `integrity.duplicateKeys`, and the lowest-`createdAt` row is the one served (§4.8). |
| **Lifecycle** | 5 | (32) identical live re-declare ⇒ 200 `applied:false`, no token, no state move; (33) same key different content ⇒ 409; (34) **declare on a retired rule key ⇒ 409** (terminal); (34a) retire twice ⇒ second is `applied:false`; unknown key ⇒ 404 `not_found`; (35) a retired rule keeps `createdAt`/authorship and gains `retiredAt`/`retiredBy`. |
| **Transport & auth** | 4 | (36) token-less on all seven routes ⇒ 401, nothing written; (37) missing `caller`/`authorship` ⇒ 400 `invalid_envelope`; bad `ruleKey` ⇒ 400 `validation_error`; (38) the seven rows sit at 35–41 and every pre-existing row is byte-identical; (38a) `unknown_method` is **422** and the two schema/id codes are 400. |
| **Census** | 2 | (39) `route_bijection().len() == 41`; (40) `code_table().len() == 24`, `StoreError` 24 variants, `INIT_CONSTRAINTS` 7. |

### 10.2 The property layer

Four rows, one `#[test]` each, capped, pinned seed (Σ ≤ 400):

| Row | Property | Cap |
| --- | --- | --- |
| **P-SH-1** | **No write is ever refused or annotated by a should-have.** For a generated store + rules + waivers + mutation batch, the mutation's outcome is identical with and without them declared. | 20 |
| **P-SH-2** | **Approval adds zero, for any number of approvals.** With `k` real citing documents and `n ∈ 0..5` attestation records in any supersession order, `measuredDocuments` is a function of `k` alone and **no score term moves** (`C`, `R`, `P`, `M` unchanged). | 16 |
| **P-SH-3** | **Order is total, injective and stable.** Two evaluations are identical; any reordering of the input reads produces the same page; a permutation of subject ids never collides two distinct subjects into one order position. | 16 |
| **P-SH-4** | **Aggregates are consistent with the items.** For a generated store, `total` equals the sum of the incomplete set, `sum(byType) + fact` equals `total`, and the `offset`/`limit` window is exactly the corresponding slice of the ranking. | 12 |

### 10.3 What the red set must **not** assert

- No cell may assert a **new error code** — the table is 24 (D3-2/D-R2-9).
- Every cell that touches the score **must** assert the four terms and the two ordering consequences as **intended** (SH-21/SH-41, D3-4); a cell that treats `9.0 > 8.0` as a bug is wrong.
- No cell may assert a `/changes` frame for a rule or waiver write (§5.1).
- No cell may assert a **candidate cap**, a **truncation flag**, a `total:null` or a
  **budget refusal** — there is none (SH-31).
- No cell may assert that a fact **requires** a live node (SH-4).
- No cell may assert a cursor on the view — paging is `limit`/`offset` (SH-29).
- No cell may assert a **top-K `byType` or an `other` bucket** — the object's key
  set is bounded by the live rules' types (SH-46, N-25).
- No cell may assert that the watermark is a **single-snapshot guarantee** within
  one request — that is **RR-2** (SH-29, N-24).

## 11. Gate-1 state

**The review loop is CLOSED — EMPTY.** Every finding from the four review passes is
disposed in the record, and none remains open:

| Pass | Findings | Disposition |
| --- | --- | --- |
| Independent review 1 (R1 → R2) | **B-1…B-5** (5), **H-1…H-8** (8), **M-1…M-12** (12), **L-1…L-8** (8) | fixed in Revision 2; the L-set is disposed in §12 (remapped in Revision 4, N-20) |
| Independent re-review (R2 → R3) | **N-1…N-18** | fixed in Revision 3 (§0.2) |
| Re-review (R3 → R4) | **N-19…N-27** | fixed in Revision 4 (§0.3) |
| Confirmation pass (R4 → R5) | **three cosmetic residuals** (SH-47's table joining; §5.6's `integrity`; §12's L-4 pointer) | fixed in Revision 5 (§0.4) |
| This pass's own residuals | **RR-2** (the within-request watermark) | **named, not open**: it is a stated residual of the design (SH-29, §8.3), not an undischarged finding |

§8's **fourteen** objections: 8 resolved by the design (O-1, O-3, O-6, O-10, O-11
partly as a concession, O-12, O-13, O-14); 3 resolved by a user decision (O-2 by
**D3-1**, O-5 and O-9 by **D3-2**); the last 3 are **closed by D3-7/D3-8/D3-9**
(O-4's relevance lever, O-7's `citingFilter`, O-8's cap) — no objection remains
open as a decision.

**All ten decisions are closed and recorded in §9.0 (D3-1…D3-10):** the engine owns
the rules and the view (D3-1); paginate, do not refuse, with aggregates (D3-2);
waivers in v1 (D3-3); the extended score **active** (D3-4); the two lists share the
view's `limit`/`offset` (D3-5); **no upstream ask** — `gnosis.md` is amended
directly in this repo when the unit lands (D3-6); the **rules-per-wiki cap is 32
live** (D3-7); the built-in `Content`/`Fact`/`Reference` tokens are addressable for
`grounded_by`/`reference_state` and never for `required_property`, with `Community`
refused (D3-8); `citingFilter` is **`documentTag` only**, with `citingNodeType`
deferred (D3-9); and the score is **evaluated on read**, with score-on-write recorded
in §4.9 as a future config gated on a measurement (D3-10). **§9.1 is empty** — no
decision is outstanding.

**The two standing weaknesses are D3-2's per-request full evaluation (now a
normative deliverable, SH-47, extended to four terms by D3-4) and the
extended-score ordering (D3-4: citation-dominant, not citation-determined —
accepted, §8.3).** Both are accepted costs with a named deliverable, not open
questions.

**THE PROPOSAL IS COMPLETE AND CLOSED.** The review loop is **EMPTY**, every finding
is disposed, every decision is closed, and §9.1 is empty. Nothing in §3 is in force
until the unit is authorized; every clause remains a proposal in that sense.

**Follow-on item for the tracker (not this record):** when the unit lands, the
score-on-write config (§4.9, D3-10) is recorded as a future-features item with the
adoption gate stated there; it is a **strategy** decision, so it changes no clause.

**What remains — one action, and it is not a decision:**

- **The go-ahead for the first code unit** — the only remaining human action, and a
  **separate** authorization from this review passing. (The unit's own gates then
  run per `AGENTS.md`: spec gate → TDD red/green → adversarial → blind-greens →
  live → doc review → trio.)

**Not authorized by this document:** any `src/`/`tests/` change, any route
registration, any census move, any `gnosis.md` edit, and any commit.

## 12. Normative status of the low-severity surface (L-1…L-8)

The ids below are the ones the first independent review actually raised — **remapped
per N-20**: the Revision-3 table had attributed its L-4 row to the wrong id and
carried two rows (`contentHash`, handler names) that were **not findings**; their
substance is settled where it belongs (§4.1 for the derived `contentHash`, §5.1 for
the handler identifiers) and they are not rows here. Each id is disposed —
**pinned** or **explicitly declared non-normative** — so nothing on this surface is
left to a reader's inference. **A row states the rule now in force, not a
restatement of the finding**, and no row attributes anything to the reviewer. The
normative/non-normative split itself is the rule every row depends on: **every
`SH-n` clause, every wire shape and key in §4/§5, every code/status in §5.7 and
every census figure in §6 is normative; everything a row declares non-normative is
non-normative; §8 is argument, not contract.**

| Item | Disposition |
| --- | --- |
| **L-1** | **Declared non-normative — the `reason` string's wording (and, per E2-7, every refusal sentence's wording).** Normative only: the reason/refusal names the **measured** and the **required** numbers or the field/value and is rendered from the predicate (SH-20). The sentence itself is the implementer's — **except E1-9's cap sentence, which is exact**. |
| **L-2** | **Fixed (Rev 2; reinforced Rev 3).** One meaning per route: the fact page's `cursor` is a snapshot token, the change feed's is a journal position, the batch's is a high-water mark. **This surface has no cursor at all** (SH-29), so it cannot add a fourth meaning. |
| **L-3** | **Fixed (Rev 2; extended Rev 3).** `null` is present-and-null and is used only where the record says "none" (`type`/`typeResolvable` on a fact subject, `retiredAt`/`retiredBy` before retirement); no field is omitted (SH-40). |
| **L-4** | **Decided — D3-5.** The paging family: the two lists share the view's `limit`/`offset`, so this surface has **one** idiom. The rule and the divergence from the landed `page`/`pageSize` are stated in **§5.1's paging-idiom bullet**; the decision is **D3-5** (formerly §9.1 decision 2, now closed) and the empty-page behaviour is **SH-28**. |
| **L-5** | **Pinned (two parts).** **(a) `includeRetired` grammar:** exactly `true` or `false`, case-insensitive; **any other value is 400 `validation_error`** naming the parameter — the `state` filter's closed-value precedent (`parse_state`), never a silent coerce to `false` (§5.3/§5.6, §5.7). **(b) The `type` filter's unknown-type outcome:** an unknown or typo'd `type` is **400 `validation_error` naming it** — the declare path's rule, because a silent `200` with `candidates:0` is indistinguishable from "no incomplete subjects of that type" (SH-29, N-21). |
| **L-6** | **Fixed (Rev 2).** "By construction" is withdrawn; the boundary holds by **placement plus the guard cells** (§8.1 item 3, cells 1–3). |
| **L-7** | **Pinned — a stored citation counts whether or not its document still exists.** The count is over **citing documents**, never over resolvable targets: a `:Fact` citation pair is authored grounding data, so a dangling pair still counts as one distinct citing document; the read already surfaces the missing document (`wiki_id:null`, `cross_wiki:false`), and the post-state validator prevents a **committed** write from creating one, so a dangling pair is a corrupt/legacy-store shape — never a silent grounding discount. A reference edge whose target is gone likewise still counts as its source document's citation; its brokenness is `reference_state`'s business (SH-16). Contract home: **SH-22**. |
| **L-8** | **Declared non-normative — serialization beyond the named keys.** Normative: the ordering (`ruleKey` ascending for rules; the waiver list newest-first by `createdAt` when `includeRetired` is on, **E2-5's `retiredAt`-then-identity tie-break**) and the presence rules (SH-40). Extra keys are tolerated (the CRUD rule). |

## 13. Errata E1, 2026-12-19 — precision fixes found by the TestWriter

The TestWriter derived **62 cells** from this record and reported **ten ambiguities
it refused to guess**. Each is closed here **and** in the clause it touches; every
clause keeps its id and carries **(E1)** where edited. Nothing here changes
behaviour beyond pinning what the errata state. **E1-11 is post-landing** — raised
by the U1b adversarial gate, not by the red set — and records the row numbering the
landing put in the tree rather than a wording decision.

| # | Erratum | Closed by |
| --- | --- | --- |
| **E1-1** | **`ruleKey` grammar.** §4.1 cited the ontology registry's grammars (`^[A-Z][A-Za-z0-9]{0,63}$` for types, `^[a-z][a-z0-9_]{0,62}$` for properties), but **every** rule-key example in this record (`fact-grounded-by-3`) has hyphens and matches neither. | **A third, explicit grammar is pinned:** `^[a-z][a-z0-9_-]{0,63}$` — a lowercase letter, then lowercase letters/digits/`_`/`-`, at most 64 characters. It is **deliberately not** the type or property grammar; the key is the **consumer's stable handle**, so it is the only identifier a waiver is addressed by. **§4.1** (the field row), **SH-39** (the grammar bullet), **§5.2** (the example's conformance note). |
| **E1-2** | **`appliesTo.resolvable` on built-ins and the fact arm.** SH-45 defined `false` iff absent or `deprecated`, but a built-in token is never *in* the registry and the fact arm has no type. | **Pinned:** **`true`** for a built-in kind token (enumeration never depends on the registry), **`null`** for the fact arm, and `true`/`false` for a custom type exactly as SH-45 says. **SH-45**, **SH-20**'s item field. |
| **E1-3** | **Defaults are not materialised.** `nonEmpty:false` and `edgeKinds` = all three read as if stored. | **Pinned:** they are **evaluation** defaults; the stored record and its `RuleView` carry **only the keys the caller authored** (so `contentHash` and the idempotency branch compare the authored form, never a default-expanded one). **SH-12**, **§4.2**. |
| **E1-4** | **`counts` semantics on the paged lists.** Whether `includeRetired` changes the counts. | **Pinned:** `counts.total` and `counts.retired` describe **all rows for the wiki**; `includeRetired` filters the returned array **only**; `counts.live` and `counts.cap` are always present (waivers have no `cap`). **§5.3**, **§5.6**. |
| **E1-5** | **No waiver subject-domain validation.** Whether a waiver for a non-live node, a deleted fact, or a mismatched arm is a 400. | **Pinned:** **accepted and inert** (SH-42 governs), **never a 400**; the engine checks neither the subject's existence nor its arm at declare time, because a waiver must be declarable **ahead of** the thing it accepts. **SH-42**. |
| **E1-6** | **Refusal nesting.** Where `code` lives on this surface. | **Pinned:** an **engine** refusal is `payload.error` inside the F2 envelope (the documents/facts/ontology-instance convention), a **transport** refusal is **top-level**, and the batch's root `{failedOp, error, applied}` is **not** used here; a client reads `status` **and** `code` from the place its family puts them. **SH-40**, **§5.7**. |
| **E1-7** | **SH-37's route count.** "All seven routes" is true only once unit 2 lands. | **Pinned:** unit 1 has **six record routes** (rules declare/list/retire; waivers declare/list/retire); the **seventh** (`GET /wikis/:id/incomplete`) is **unit 2**, and its `wiki_not_found` is asserted there. **SH-37**. |
| **E1-8** | **The unreachable `resolvable:false` cases.** | **Stated plainly:** `false` requires a custom type that is absent or `deprecated`, and **v1 exposes no route that produces either** (the hard-remove and rename migrations are store-level, M1/M2); the `false` case arrives **with that path**, no unit-1 cell can cover it, and that is a consequence of the registry's landed surface, **not a coverage gap**. **SH-45**. |
| **E1-9** | **The cap message's two numbers.** At the refusal boundary both are 32. | **Pinned message shape:** `"a wiki may hold at most 32 live rules; this wiki has 32 — retire one before declaring another"`; the two figures diverge **only if the cap is configured lower**, which v1 does not do. **SH-30**. |
| **E1-10** | **The seventh surface and the batch guard.** Whether the "no batch path to a waiver" guard is scaffolding. | **Pinned:** no batch op declares, retires or waives a rule (`BATCH_METHODS` stays **8**), and `sh42_no_batch_path_produces_a_waiver` is a **permanent invariant**, not unit-1 scaffolding. **SH-42**, **§2** non-goal 7. |
| **E1-11** | **§5.1's route numbering is the plan, not the tree.** The table numbers `/incomplete` as **38** and the three waiver rows **39–41**, written before E1-7's unit boundary was applied to the **landing order**. | **In force:** **unit 1 landed rows 35–40** — rules **35/36/37** (declare/list/retire), waivers **38/39/40** (declare/list/retire) — and **unit 2 appends `GET /wikis/:id/incomplete` at row 41.** The **path order** is unchanged (`/rules`, `/rules/:rule_key/retire`, `/waivers`, `/waivers/retire`); only `/incomplete` moves to the end, and §6.2's row/path counts (41 / 35) are unmoved. §5.1 carries the same note at the table. |

### 13.1 Unit boundary (so the split is not inferred)

| Unit | Surfaces | Clauses |
| --- | --- | --- |
| **Unit 1 — the records** | The **six record routes** (`POST`/`GET /wikis/:id/rules`, `POST /wikis/:id/rules/:rule_key/retire`, `POST`/`GET /wikis/:id/waivers`, `POST /wikis/:id/waivers/retire`): storage, validation, idempotency, tombstones, enumerability, resolvability, and the boundary invariants that need only a **declarable** rule. | **SH-1–SH-7**, **SH-11**, **SH-12**, **SH-15**, **SH-30**, **SH-33–SH-40**, **SH-42–SH-45** (23) |
| **Unit 2 — the view and the evaluation** | `GET /wikis/:id/incomplete`: the three predicates, the score, ordering, paging, aggregates, suppression, and the cost bench. **(E5-8)** Every fiat fixture deletes the replaced coordinate in the **same batch** as the `approveFact` — the op refuses a still-resolving home or citation. | **SH-8–SH-10**, **SH-13**, **SH-14**, **SH-16–SH-29**, **SH-31**, **SH-32**, **SH-41**, **SH-46**, **SH-47** (24) |

Every clause is in exactly one unit (**23 + 24 = 47**). A cell that spans both —
"a write is not refused by a should-have" — is written in unit 1 (it needs only a
declared rule) and re-asserted in unit 2 where the evaluation exists.

## 14. Errata E2, 2026-12-19 — readings the blind set had to choose

The blind set `tests/blind_should_have_rules_greens.rs` was authored from this
record alone (no `src/**`, no `tests/should_have_rules.rs`, no
`engine-wire-contract.md` §14.11). It passed **28/28** on its first executed run,
but authoring it forced **eight readings** the record left to inference. This
section pins each one, names the clause it amends, and marks that clause **(E2)**
— no clause id changes and no behaviour changes beyond what the blind set already
observed. Where a reading is a *limit on observability*, it is stated so no later
unit adds a cell that cannot exist.

| # | Erratum (the reading now in force) | Clause amended |
| --- | --- | --- |
| **E2-1** | **The fact arm's `appliesTo` field set is exactly `{subjectKind, resolvable}` — `type` is ABSENT, not present-and-`null`.** SH-40's "present-and-`null` where the record says *none*" applies to the **item** (`type`/`typeResolvable` on a fact subject, SH-20) and to `retiredAt`/`retiredBy`; it does **not** re-introduce `type` on the rule view's fact arm. The arm is `{subjectKind:"fact"}` as authored (§4.1), plus the derived `resolvable`. A present `type: null` on that arm is a **field-set violation**, not a tolerated spelling. | **§4.1** (the `appliesTo` row and the example), **SH-40** |
| **E2-2** | **The list routes' query-param refusals are TOP-LEVEL, not `payload.error`.** A `limit`/`offset`/`includeRetired` refusal on `GET /wikis/:id/rules` or `GET /wikis/:id/waivers` is a **top-level `{code:"validation_error", message}`** — the landed paged-read convention — because those routes serve plain JSON with no F2 envelope to nest in. This is the list-side counterpart of E1-6: the **four write routes** nest an engine refusal at `payload.error`, the **two lists** do not. It is the *route family*, not the error's origin, that decides placement. | **§5.3**/**§5.6** bullets, **§5.7**, **SH-40** |
| **E2-3** | **On a waiver declare, `ruleKey` grammar validation precedes any rule lookup.** A grammar-invalid `ruleKey` is **400 `validation_error` naming `ruleKey`** — never `404 not_found`, whether or not a rule by that (invalid) key exists. The grammar is a shape gate on the request, so it runs before the identity is resolved; the same order holds on the rule declare and both retire paths. | **SH-39**, **§5.6** |
| **E2-4** | **"A waiver on a satisfied subject" is only observable in unit 2.** Unit 1 asserts **acceptance (200) and a live row**; *inertness* — that the waiver suppresses no non-existent violation and is not counted in `waived` — is a property of the evaluation, so it is **unit 2's** observation (SH-17/SH-46). **No unit-1 cell for inertness is added**, and its absence is not a coverage gap. | **SH-42**, **§5.6** |
| **E2-5** | **The waiver list's `createdAt` tie-break: `retiredAt` then row identity.** The list is newest-first (`createdAt` DESC). On a `createdAt` tie the live row leads: **`retiredAt` DESC (NULL first)**, then the row's identity (`ruleKey`, `subjectKind`, `subject_document_id`, `subject_node_id`, `subject_fact_key`). This required **one minimal code change** — the two waiver list queries gained `w.retired_at DESC` after `w.created_at DESC` (`src/relate/store.rs`); the pinned `11 = 4 + 7` census does not move. The rule list's existing `(rule_key, created_at)` order is unchanged. | **§5.6** bullet, **SH-43**, **§12 L-8** |
| **E2-6** | **The closed 21-token `kind` set is not observable from the wire.** A record write emits **no** `/changes` frame and **no** cursor advance (SH-26), so no response reveals a kind. The contract's **testable half** is exactly: (a) a rule write and a waiver write move neither the frame count nor the cursor, and (b) a **control** write's framed `kind` is a member of the contract's 21-token literal. The literal's own length (`21`) is asserted from the constant, not from the feed; a claim that a record write "preserved the set" beyond (a)/(b) is not expressible. | **SH-26**, **§5.1** |
| **E2-7** | **Refusal message wording is non-normative, with one exact exception.** A refusal **names the field/value** it is about (SH-39), but the sentence around it is the implementer's, not the contract's. The **sole** exact string on this surface is **E1-9's cap sentence** (`"a wiki may hold at most 32 live rules; this wiki has 32 — retire one before declaring another"`), which is asserted verbatim. Every other message assertion is on the named field/value, never on the full sentence. | **SH-39**, **§12 L-1** |
| **E2-8** | **The no-op (`applied:false`) payload carries `result` and `applied` only — no `commitToken`, and `resultVersion` is absent.** Stated fully: the payload is `{method, result, applied:false}`; the echoed `method` is the route's, the read-only shape has **no** `resultVersion`, and **no** token is minted (nothing committed). This holds for a rule re-declare, a double retire, a waiver content no-op and a retire-with-history no-op. | **SH-34**, **SH-35**, **SH-43**, **§5.2** |

**The eight are readings, not amendments to intent.** Each was already implied by
the clause it touches; E2 makes the implication explicit so a later reader (or a
unit-2 blind set) does not have to re-derive it. The **only** code consequence is
E2-5's one added `ORDER BY` term; **E2-1/E2-3/E2-4/E2-6/E2-8** describe the
landed tree exactly, **E2-2** is the list/write placement split E1-6 already
pointed at, and **E2-7** restates the message rule L-1 already carried.

## 15. Errata E3, 2026-12-19 — the four readings unit 2 had to choose

Unit 2 (`GET /wikis/:id/incomplete`, row 41) was implemented from this record
plus **E1** and **E2**. Four points were still open to two readings; the
supervisor decided each, and they are pinned here. **No clause id changes and no
intent changes** — each reading closes a gap the clauses left, and the clauses
they touch carry `(E3)`.

| # | Erratum (the reading now in force) | Clause amended |
| --- | --- | --- |
| **E3-1** | **`measuredDocuments` on a non-document predicate is `0`.** `required_property` and `reference_state` have no distinct-citing-document set of their own, so every violation of them carries **`measuredDocuments: 0`** — required and present, because SH-20 has no optional key — and the kind-specific count lives in the **`reason`** text (the property name and its requirement; the number of violating edges and the required `0`). The field's meaning stays exactly "distinct citing documents", never "the predicate's own count". | **SH-20**, **§4.4** item 4 |
| **E3-2** | **The item, component and violation objects are EXACT.** No key beyond those SH-20 and §4.3 list: the item's six (`subject`, `type`, `typeResolvable`, `score`, `components`, `violations`), `components`' four, a violation's four. **L-8's tolerance is an *input* tolerance** — an authored `params` map or envelope may carry extra keys where the record says so — and it does **not** extend to this view's output. | **SH-20**, **§12 L-8** |
| **E3-3** | **The view has NO `cursor`.** The response carries none; a stray `cursor` **query parameter** is **ignored** exactly like any other unknown query param (the U4 unknown-param rule); and a change of `order`/`type`/`subjectKind` simply **re-pages with `200`** — it is never a refusal and never a `resync_required`. There is nothing to fingerprint and nothing to invalidate. | **SH-29**, **§12 L-2** |
| **E3-4** | **An unparseable/non-integer `limit` is `400 validation_error`, consistent with `offset`.** The bounds stay **`1..=100`** with SH-28's documented default (`20`); a value that does not parse is refused by the same rule as one that parses out of range, and the refusal names `limit`. | **SH-28** |

**What E3 is not.** It adds no field, no code, no route and no census row: the
four readings are the contract's meaning applied to the shapes it already
specified. The unit's bench (SH-47) and its numbers live in the wire appendix
(`docs/specs/engine-wire-contract.md` §14.11) and the tracker's DONE row, not
here.

## 16. Errata E4, 2026-12-19 — the readings unit 2's adversarial gate had to correct

Unit 2 landed with **two wrong readings** and one **stale sentence**, found by the
unit's adversarial gate (`PASS-WITH-CONDITIONS`) and cleared in the following fix
pass. Unlike E1–E3 these are **behaviour** changes, not pinned inferences: each
clause they touch carries `(E4)`, and each fix carries a cell named below.

| # | Erratum (the reading now in force) | Clause amended |
| --- | --- | --- |
| **E4-1** | **A node subject's `{attestation-bound}` set is the union over the facts homed on it.** SH-9/SH-10's fiat exclusion had been read fact-arm only (an empty set for `CandidateKey::Node`), but a node's citing set is built from `facts_by_home`, i.e. from `fact.citations`, and after `approveFact` that includes the **attestation coordinate**. A fiat-approved fact therefore **credited its home node**: the node measured 1 and could be judged complete — exactly what SH-9/SH-10 forbid. **In force:** the node arm's bound set is `⋃ { bound(f) : f homed on the node }`, so a fiat approval credits **neither the fact nor the node that hosts it**. Cell: `tests/should_have_view.rs::sh8_fiat_approval_does_not_credit_the_home_node` (the node measures 0, `citationDocuments` 0, and it is still incomplete; the cell reddens on the pre-fix arm). | **§4.4** item 3, **SH-9**, **SH-10**, **§14.11.1** clause 4 |
| **E4-2** | **`required_property` reads the instance map of the RULE's arm type.** The predicate was handed the candidate's **reported** type (`type_name()`, the lexicographically first of its types) as the `instances` key, while the store populates `instances` per **rule arm** type. A node annotated with two declared types was therefore judged against the wrong map: a rule on the non-minimal type read the minimal type's properties and reported "not set" on a node that has it, and the mirror case reported a false **complete**. **In force:** a node rule reads the map of **its own arm type**; the fact arm passes no type. Cell: `tests/should_have_view.rs::sh16_required_property_reads_the_rule_arms_instance_map` (both directions, and the reported-type pin of E4-3). | **§4.2**, **SH-12**, **SH-16**, **§14.11.1** clause 4 |
| **E4-3** | **The multi-type reading, pinned (M-1).** A node that instantiates **two** rule types is **one** subject. It reports the **lexicographically first** enumerated type, is counted **once**, `?type=` selects on that **reported** value (so `?type=Beta` does **not** return a node filed under `Alpha`), `byType` buckets it **once**, and `typeResolvable` is computed on that reported type. The type set is ordered, so the minimum is deterministic; no per-type item is ever produced. | **SH-20**, **§4.3**, **SH-44**, **SH-46**, **§14.11.1** clause 1 |
| **E4-4** | **The fiat exclusion reads the documents' stored binding, not `attestations_at` (M-2).** §4.4 item 3 still said the removal was "resolved through `attestations_at` (`store.rs:7968`)" — a per-fact lookup that can drop a bound document whose node no longer resolves. The landed read is **stronger**: the view's merged `:Doc` scan projects `(attests_wiki, attests_fact)` and builds the set-valued map directly, so a document that is still bound is excluded whether or not its attestation node resolves, and supersession still cannot let a second attestation count. The per-record projection `attestation_of` remains deliberately unused, and the `attestation` tag remains inert. | **§4.4** item 3 |

**What E4 is not.** It adds no field, no code, no route and no census row. E4-1
and E4-2 are *corrections* of the landed behaviour to the meaning SH-9/SH-10 and
SH-12/SH-16 already carried; E4-3 and E4-4 pin readings the adversarial gate had
to reconstruct. The defects they close and the harness debt the same pass found
are recorded in `docs/defects.md` (`SHOULD-P4`, `SHOULD-P5`, `SHOULD-P6`).

## 17. Errata E5, 2026-12-19 — readings the unit-2 blind set had to choose

The blind set `tests/blind_should_have_view_greens.rs` (**24 cells**) was
authored from this record alone (no `src/**`, no `tests/should_have_view.rs`, no
`tests/should_have_view_bench.rs`, no `engine-wire-contract.md` §14.11.1). It
passed **24/24** on its first executed run, but authoring it forced **eight
readings** the record left to inference. This section pins each one, names the
clauses it amends, and marks those clauses **(E5)** — **no clause id changes**
and no behaviour changes beyond what the blind set already observed. Where a
reading is a *limit on observability*, it is stated so a later unit does not add
a cell that cannot exist.

| # | Erratum (the reading now in force) | Clause amended |
| --- | --- | --- |
| **E5-1** | **`components` carries the CAPPED terms, so the raw degree above `C` is unobservable.** SH-20 requires `score` to be exactly the weighted sum of `components`, and SH-21/SH-41 cap `R`, `P` and `M` at `C`; together those force `components` to carry `min(R,C)`, `min(P,C)`, `min(M,C)` — not the raw degree. A subject cited by no document therefore reports **four zero components** however many references, peers or memberships it has, and **no field anywhere in the item reveals the uncapped number**. The normative `(0,30,10,·)` worked case (SH-41) is asserted as **`score 0.0` plus four zero components** while the *fixture* supplies the raw degree 30/10. This is a deliberate observability limit: the score is the contract's rank, and the caps are part of it. | **SH-20**, **SH-21**, **SH-41**, **§4.3**, **§4.5** |
| **E5-2** | **`candidates` on a wiki with no live rule is `0`.** SH-44's candidate set is enumerated **per live rule** (each rule's `appliesTo` arm defines the subjects), so with no live rule there is no candidate set at all — not "every node and fact in the wiki". SH-19's empty answer therefore carries `candidates: 0` beside `total: 0`/`waived: 0`/`{}`/`{node:0,fact:0}`. A consumer must not read `candidates` as the wiki's entity count. | **SH-19**, **SH-44**, **SH-46** |
| **E5-3** | **The `null`/unknown reference state's producer is pinned.** SH-16 makes a `null` state a violation but does not name the route that produces one. **In force:** a **cross-wiki** reference edge to a **live** target reads as the unknown (`null`) state — the derived state pass skips a `cross_wiki` edge, so its state is stored as unknown, and SH-16's predicate violates on it — while a **same-wiki live** target reads `Resolved` (a `link`) or `Fresh`/`Stale` (a value-carrying embed/crosslink). The fixture reading is pinned here so no later TestWriter has to discover which arm produces the unknown state. | **SH-16** |
| **E5-4** | **A fact's minimum `measuredDocuments` is `1`, and the home is not auto-added to `citations`.** `createFact` requires **at least one** citation (`"fact requires at least one citation"`), so a fact's measured distinct-document count can never be below **1**: the *home-only* shape is the floor, and a fact is made **incomplete** only with `minDistinctDocuments >= 2`. Separately, the home document is **not** appended to `citations` by the write: SH-24's "its citations are its home **plus** ten decision documents" is an **authored pair** — the writer passes the home among the eleven pairs — not a shape the engine supplies. Both halves bind the fixtures: an eleven-pair fact measures 11 and scores 10.0; a one-pair fact whose only citation *is* its home measures 1 and scores 0.0. | **SH-13**, **SH-24**, **§4.4** item 2 |
| **E5-5** | **E4-3's "lexicographically first enumerated type" means RULE-enumerated.** The subject's type set is filled only from the **live rules'** node arms (a built-in token the rule names, or a custom type whose instances the rule enumerates); a node's other declared annotations are not in it. **In force:** with **one** rule type among a multi-typed node's declared types, the reported `type` is that **rule** type (the node's own lexicographic minimum across *all* its annotations is not the reported value); with rules on **both** types it is the lexicographically first **of those rule types**; and `?type=` selects on the **reported** value either way. | **SH-20**, **§4.3**, **SH-44**, **SH-46** |
| **E5-6** | **`byType` with no incomplete node subject is `{}` — an empty object.** Never `null`, never a zero-valued key: SH-46 says a type with zero incomplete subjects is **absent**, so the empty map is the only admissible spelling, and `bySubjectKind` still carries **both** keys (`{node:0,fact:0}`). A consumer must decode `byType` as an object and iterate it (no key means no incomplete node subject of any type), not probe a type for a zero. | **SH-46**, **§5.5** |
| **E5-7** | **The view's `watermark` is the change-feed cursor read at evaluation start, and it does not move on a rule/waiver write.** The value is exactly the `/changes` cursor's own opaque decimal string (the committed journal `seq`), taken **once** before any candidate, rule or waiver is read; it is a snapshot token, never a cursor to page with, and the read writes nothing (SH-26). **Consistent with E2-6, now stated for the view:** a rule declare/retire or a waiver declare/retire emits **no** `/changes` frame and **advances no cursor**, so a record write cannot change the view's `watermark` — only a control (document/fact/graph) write can. A consumer that re-reads after a record write sees the **same** watermark and must still re-page from offset 0 if it wants the new rule/waiver reflected in the ranking. | **SH-26**, **SH-29**, **§5.5** |
| **E5-8** | **`approveFact` refuses a still-resolving coordinate, so every fiat cell deletes the replaced node in the same batch.** A fiat approval is only for an **invalidated** coordinate: the `home` form refuses while the home document (or the derived `fact-<key>` home node) still resolves, and the `{citation:{documentId,nodeId}}` form refuses while that node still exists — both **400 `validation_error`** ("… is only for an invalidated coordinate"). A fixture that wants a fiat-approved fact therefore **must** invalidate the coordinate first, and the unit's cells do it in **one** batch (`[deleteDocument \| updateDocument, approveFact]`) so the post-state pass sees a valid transition. This is a **batch-surface rule** (the C4 contract's), recorded here only because it governs the should-have fixtures; it adds no view behaviour. | **§13.1** (the unit-2 fixture note), **§5.5** |

**What E5 is not.** It adds no field, no code, no route, no census row and no
clause id. E5-1/E5-2/E5-5/E5-6 are the contract's own shape applied to what the
blind set had to decide; E5-3/E5-4 pin the two fixture producers the record left
implicit; E5-7 restates E2-6 for the view; and E5-8 records a **pre-existing**
batch rule the should-have fixtures must obey. There is no `src/` consequence:
the landed tree already reads exactly the way every E5 row states, which is why
the blind set passed **24/24** on its first run.
