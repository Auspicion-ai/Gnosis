# T12 working note — belief revision (AGM) as normative vocabulary without a chunk-level algorithm

- **run:** 2026-09-28-staleness-decision-models
- **topic:** T12 (level 1, no dependencies) — `AGM belief revision expansion contraction entrenchment minimal change`
- **row title:** Belief revision (AGM expansion/revision/contraction, entrenchment, minimal change) as normative vocabulary without a chunk-level algorithm
- **row justification:** "Normative vocabulary entry, independent of implementation technique rows; supplies minimal-change language used by the propagation-fit rows."
- **verdict:** SUPPORTED, with one recorded amendment (the vocabulary list carries an added fence: "minimal change" only with a named, pinned measure).
- **artifacts:** `reports/T12.md`, `reports/T12.json`, this note.

## 1. Ledger claim resolution

| Claim id | Claim (as filed) | State | Resolution |
| --- | --- | --- | --- |
| INJ-032 (high confidence) | "the AGM account of expansion, revision and contraction supplies the vocabulary of entrenchment and minimal change for what a store must revise but prescribes no chunk-level algorithm" | **VERIFIED** | Both halves hold. (a) The vocabulary is exactly AGM's: `K+A = Cn(K ∪ {A})`, `K÷A`, `K*A`, tied by the Levi identity `K*A = (K÷A)+A` and the Harper identity `K÷A = K ∩ (K*¬A)`; entrenchment is the ordering that decides what survives; "minimal change" is the criterion on the result. (b) No chunk-level algorithm: the postulates are stated over an unstructured, deductively closed belief set with no representation, provenance, derived artifacts or cost; algorithmic content is supplied elsewhere (partial meet selection functions over remainders, entrenchment orderings, distance/model-based revision), and the general problem is hard (Eiter & Gottlob 1992; Chomicki & Marcinkowski). |
| INJ-045 (low confidence) | design ruling that deterministic reachability + dirty marking answers most of the ask and a learned model only earns its cost at the ambiguous stop boundary | UNVERIFIED-ESCALATED (architect's) | Not this row's to resolve; T12 does **not** decide it. The row's contribution is that the ambiguous boundary is where "minimal change" language must be used *with a measure*, whether the measure is a deterministic order or a model-produced priority. |

Residual injected markers: **0**.

## 2. The AGM inventory a spec may cite

**Operations.** Expansion (add, close, give up nothing); contraction (remove the contracted sentence while retaining as much as possible); revision (add a sentence consistently, standardly via the Levi identity through contraction of its negation).

**Postulates (as AGM states them, with the standard readings).**

- Expansion: closure; success (`A ∈ K+A`); inclusion (`K ⊆ K+A`); vacuity (if `A ∈ K` then `K+A = K`); extensionality (`A ↔ B` ⟹ same result); minimality (the smallest belief set satisfying the others).
- Contraction — basic: closure; inclusion (`K÷A ⊆ K`); vacuity (if `A ∉ K` then `K÷A = K`); success (if `⊬ A` then `A ∉ K÷A`); extensionality. Supplementary: **recovery** (`K ⊆ (K÷A)+A`), **relevance**, **core-retainment**, uniformity.
- Revision — basic: closure; success; inclusion; vacuity; consistency (if `¬A ∉ Cn(∅)` then `K*A` is consistent); extensionality. Supplementary postulates cover the conjunctive/factoring behaviour.

**The order is the operational content.** Three interchangeable renditions of the same theory:

1. **Partial meet** — `K÷A = ∩γ(K⊥A)`, `γ` a selection function over the remainders `K⊥A` (maximal subsets of `K` not implying `A`); representation theorem pairs partial meet contraction exactly with basic postulates + relevance (or core-retainment). Limits: maxichoice (`γ` returns one remainder) and full meet (`γ` returns all) — both conforming, both pathological, which is the proof that the postulates do not determine an answer.
2. **Epistemic entrenchment** (Gärdenfors & Makinson 1988) — a total preorder `≤` on sentences: EE1 transitivity; EE2 dominance (`A ⊢ B ⟹ A ≤ B`); EE3 conjunctiveness (`A ≤ A∧B` or `B ≤ A∧B`); EE4 minimality (`K ≠ Cn(∅)` ⟹ (`A ∉ K` iff `A ≤ B` for all `B`)); EE5 maximality (if `B ≤ A` for all `B` then `⊢ A`). Contraction definition: `B ∈ K÷A` iff `B ∈ K` and (`A < A∨B` or `⊢ A`).
3. **Sphere semantics** (Grove 1988) — nested spheres around `K`; contraction is taken inside the innermost sphere meeting `¬A`. Geometrically equivalent to the entrenchment ordering.

**Minimal change made measurable.** Katsuno & Mendelzon 1991 (postulates re-expressed over model sets; a preorder on interpretations characterises the revision function); Dalal 1988 (Hamming distance); Winslett (possible-models approach, updating logical databases with incomplete information); systematised as distance semantics by Lehmann, Magidor & Schlechta.

**The distinction this strand must not blur.** Katsuno & Mendelzon 1992, revision versus update: *revision* = new information about a static world (the old belief was wrong); *update* = the world changed (the old belief was right for its state). Gnosis's fact-value change → dependent staleness is an **update**; "revision" is reserved for a stored claim discovered to be wrong.

**What AGM does not give.** No provenance or justification record (Doyle's coherence vs foundations; T11 owns this half). No iterated-change theory (Darwiche & Pearl C1–C4, themselves criticised; distance/ranking-function alternatives). No priority for the incoming claim (semi-revision, selective revision). No consistency-repair procedure — its belief sets are consistent by assumption, so a store that must *repair* an inconsistency is outside the theory and must say so.

**Why "no algorithm" is a result, not a gap in the reading.** Eiter & Gottlob 1992 (revision/update/counterfactuals: complete for the second level of the polynomial hierarchy under the standard semantics); Chomicki & Marcinkowski (minimal-change integrity maintenance by tuple deletions: NP-hard, with non-approximability reported for the general case); Nebel 1989 (knowledge-level analysis: the postulates specify *what* to believe, not *how* to compute); Meyer et al. 2007 (iterated change becomes implementable only on a compiled representation — prime implicates).

**Translation layers consulted.** Databases: Winslett; Abiteboul & Grahne. Ontologies/knowledge graphs: Flouris et al. (ontology change classification and survey — closure unavailable, remainders inexpressible, "change unit" must be declared, revision vs evolution); the CEUR crowd-sourced-KG belief-revision paper (consensus/source authority as the ordering). Bridge to reason maintenance: Doyle's foundations-versus-coherence; Shapiro's belief-revision/TMS overview.

**2026 application layer (title/abstract level only).** Belief-revision semantics for versioned memory architectures (arXiv 2603.17244 / kumiho paper); belief-revising memory for conversational LLM agents (BELIEFMEM); a position paper on doubt, provenance and belief revision as an engineerable stance (arXiv 2609.26035). Useful as the current packaging of this vocabulary for Gnosis-shaped stores; not treated as primary results in the report.

## 3. The recorded amendment

The row title/justification is otherwise accurate and uses the literature's own terms (no editorial coinage needs amending, unlike T11's "propagation cut"). The one amendment: the vocabulary list is admissible only with a fence —

> **"minimal change" may never be written as if a measure were implied.** It is admissible only where the change measure is named and pinned (a declared entrenchment/priority ordering, an explicit distance, or an authority ranking).

Rationale: maxichoice and full meet are both AGM-conforming and give different answers; the postulates are representation theorems over orderings, so an unmeasured minimality claim is unfalsifiable in a spec and untestable in a suite.

## 4. Boundary fences (for the propagation-fit rows that consume this vocabulary)

- **T11 (truth maintenance)** — TMS is the foundations-based, justification-carrying machinery: it says *which derived things lost support and why*. AGM is coherence-based and justification-less: it says *what the store should end up holding and under which priority*. Complementary, never substitutable.
- **T8 (decision model)** — not applicable: no bounded chooser, no caller-supplied option set, no calibrated probabilities.
- **T13–T16 / T29 (incremental computation, IVM, provenance, deterministic baseline)** — they own the ordinary "which dependents must be re-derived" pass; the entrenchment/priority machinery belongs only at the ambiguous boundary (T24/T25/T27).
- **T15/T16 (derived views, content-keyed invalidation)** — derived-artifact discipline is theirs; an entrenchment order that is stored must still obey §4.2.7.2 (authoritative state *or* rebuildable derived artifact — declared, never both).

## 5. Implementation hooks carried into the report

1. Name the operation (expansion / contraction / revision / update) in every change sentence.
2. Measure id required on every "minimal" claim; determinism of the order is testable.
3. Store the order once, with one owner; version it.
4. Where an order is claimed, test EE1/EE2/EE3 over a fixture; declare the EE4/EE5 readings.
5. Claim the computed survivor set, never "AGM compliance".
6. Use update-vs-revision as the default sentence for fact-value change → staleness.
7. Enumerate the fail-states (non-closed store pretending otherwise; inconsistency treated as in-scope; over-removal; no-removal with a surviving contradiction; arbitrary maxichoice; partial/cyclic order; order re-derived per pass; measure-less minimality claim; undefined iterated policy; recovery asserted where nothing is restored).
8. Keep ordering out of the cheap path; bound, cap and report the boundary case.
9. Pair every AGM sentence with its TMS-shaped mechanism (T11).
10. Non-prioritised input is semi-revision/selective revision, never silent expansion.
11. Property hooks: total/transitive/deterministic order; measure id on claims; no removal below the measure; measure recorded per change; survivors recomputable, never a second source of truth.

## 6. Residual risk / open questions

- **Grove 1988 and Hansson 1991** are cited through metadata/repository copies (MaRDI portal record; UNLP repository PDF), not canonical open copies — page-level bibliographic confidence is lower than the rest of the citation set.
- **The 2026 application-layer items** are cited at title/abstract level; if a memory-consistency unit is speced, they should be re-read in full before use.
- **Entrenchment ordering ownership in Gnosis** is a design decision this note does not make: the engine has an *implicit* rank (explicit/cited above derived above model output), and whether that rank becomes declared authoritative state or stays a rebuildable derived ordering is the architect's call (it is the precondition for any "minimal change" sentence in a Gnosis spec).
- **Iterated policy** is likewise unowned: AGM defines no iterated change, so the suite must *choose* one (idempotent re-application? conditional-belief-preserving C1–C4? a declared distance?) and record it before any multi-step repair path is specified.
