# T8 — Terminology pinning: "decision model" = bounded chooser over caller-supplied options with calibrated probabilities (not an MDP, not a change-decider)

Run: `2026-09-28-staleness-decision-models` · Topic: `T8` (level 1, no dependencies) ·
Researcher pass date: 2026-09-28 · Residual injection markers: **0**

## 1. Pinned definition (the row's deliverable)

A **decision model** is a model that, in one bounded call, answers each question in a
caller-supplied question set with a value drawn from an **output space the caller declares in
the request**, returning a **probability distribution across that whole space** rather than a
single sample/label, where that probability is **calibrated well enough to set an abstention
threshold on**. Three necessary conditions must hold at once:

| # | Condition | Source |
|---|---|---|
| C1 | **Closed, caller-declared output space** — "the set of valid answers arrives in the request, not in the weights. The model cannot return anything outside it, not because it was asked nicely but because there is nowhere else to go." | [What is a decision model?](https://decisioneval.dev/decision-models/) |
| C2 | **Distribution, not a pick** — probability mass across every option, "so you can see the difference between a model torn between two answers and a model with no idea" (a single label + confidence collapses those two cases). | same |
| C3 | **Calibrated enough to threshold on** — "a confidence number that does not track the real probability of being right is decoration"; the third condition is the one "that gets skipped". | same |

**"Bounded" carries three distinct senses and the pin must name which is meant:**

1. **Bounded output space** — C1: closed, finite, caller-supplied, structurally un-leavable.
2. **Bounded computation per call** — one forward pass, no decoding, no parsing, no chain of
   thought; the three primitives are `choice` (2–255 named options), `score` (a declared bound,
   2–10 described levels), `noul` (yes/no, "the degenerate case of choice").
   ([what is a decision model](https://decisioneval.dev/decision-models/),
   [decider write-up](https://dev.to/mapika/decider-one-forward-pass-typed-decisions-calibrated-probabilities-32c9))
3. **Bounded operationally** — a latency/cost budget per call (this run's downstream rows hold
   that neither Jev at P50 687 ms client-side nor Julia 1 at 33.15 ms median is admissible
   *per dependent inside a commit critical section*; that budget question is T8's consumers'
   row, not this definitional row). Not to be confused with **bounded rationality** (Simon's
   "satisfactory, not optimal" limits on human rationality —
   [Bounded rationality](https://en.wikipedia.org/wiki/Bounded_rationality)); the 2026 usage
   bounds the *answer space and the call*, not the agent's rationality.

## 2. The two explicit "not" clauses — status

Both contrast clauses appear in the topic title as **editorial clarifications**; no source in
this run states either verbatim. They are, however, structurally supported, and the pin should
carry them as *negative definitions with their reasons*, not as quotations.

**"Not an MDP."** A Markov decision process is "a mathematical model for *sequential* decision
making when outcomes are uncertain", solved for a **policy** π (state → action) that maximises
the expected discounted sum of rewards, and it requires a transition model and a reward model
([Markov decision process](https://en.wikipedia.org/wiki/Markov_decision_process)). A decision
model is not sequential: one call, no state-transition model, no reward model, no policy, and
no optimisation over an infinite horizon. An MDP answers "what should an agent do over time
here"; a decision model answers "which member of *this* declared set, with what probability,
*now*". (Note the residual: an MDP is itself a *model of a decision problem*, so the classical
OR sense of "decision model" is broader than the pinned sense — see §4.)

**"Not a change-decider."** Deciding *which downstream artefacts must be regenerated after an
edit* is the change-impact / incremental-recomputation artefact class: change impact analysis
identifies which artefacts a modification affects
([Change impact analysis](https://en.wikipedia.org/wiki/Change_impact_analysis)), and the
deterministic line verifies a dependency's revision before re-executing and applies early
cutoff ([Salsa red-green algorithm](https://salsa-rs.github.io/salsa/reference/algorithm.html)).
That class has no probability distribution over a caller-supplied option set and no calibration;
it is answered by reachability, revision keys and cutoff checks. Conversely, the documented
scope of the 2026 models is typed choices over a caller-supplied option set — no dependency
propagation or staleness capability is documented (ledger `INJ-046`).

## 3. State of the art (as of 2026-09-28)

- **The category is five days old at the time of this run.** The first commercial model of this
  shape shipped **15 September 2026** (one endpoint, three primitives); within four days 334
  billion tokens went through it on OpenRouter; open-weight reproductions appeared "within days",
  from a 151M encoder to a 4B decoder, converging on one shared 2,000-decision benchmark set.
  ([What is a decision model?](https://decisioneval.dev/decision-models/))
- **Directory census (verified this pass):** the directory lists **140 models, updated 28
  September 2026** — 1 benchmarked by a third party (Jev), **139 community cards** carrying only
  what the card/listing says, all open-weight ([Model directory](https://decisioneval.dev/models/)).
  "Nothing that recent has been checked by anyone outside the people who trained it."
- **Reference implementation, measured (the only independent numbers in the wave):** Jev 1.13.0
  on a frozen 2,000-decision split — accuracy 0.740 (95% CI 0.721–0.759), Brier vs the gold
  teacher distribution 0.148, **ECE (10 bins) 0.045**, latency P50 687 ms / P95 777 ms
  client-side at 5 decisions per request; by primitive choice 0.738, score 0.705, noul 0.787.
  The coverage/risk curve is the operational deliverable: threshold none → 100% coverage at
  0.740; ≥0.7 → **57.6% coverage at 0.864**; ≥0.9 → **24.5% coverage at 0.937**
  ([Jev page](https://decisioneval.dev/models/typesafe-jev/),
  [definition page](https://decisioneval.dev/decision-models/)).
- **Honest-label caveat to carry into any spec:** the 0.740 stacks two tasks — where the teacher
  ensemble agreed (n=1,188, accuracy 0.841) and where it disagreed (n=812, accuracy 0.591,
  40.6% of decisions). One ECE figure (0.144) cited by a third-party card could **not** be
  reproduced from its public description, most likely a different binning scheme — published
  ECE without its binning scheme is not checkable ([Jev page](https://decisioneval.dev/models/typesafe-jev/)).
- **The open-weight wave and third-party leaderboards:** `decider` (Mapika) 0.8B / 2B /
  2B-vision / 35B-A3B; on Decision Index (edition 0.1, 22 Sep 2026; 132,422 requests; unattempted
  requests counted **wrong**) `decider-35b-a3b` is 4th at 54.3 behind Jev 59.5, and is the
  best-calibrated entry of 32 at **3.1 points ECE** (mean confidence 0.673 vs accuracy 0.675)
  against Jev 6.5; JevBench ranks it 10th of 36. Stated limits: no chain of thought (multi-step
  arithmetic and multi-hop chains out of reach), weak calibration on hard items (2B 0.30 ECE,
  35B 0.15), weak knowledge-heavy multiple choice at 2B, games unsolved zero-shot, rules written
  into the question not followed at small size, English only, and a small model cannot hold an
  instruction *and* a calibrated distribution at once
  ([decider](https://dev.to/mapika/decider-one-forward-pass-typed-decisions-calibrated-probabilities-32c9)).
- **Open, local-first instance of the class:** `laya-typed-decisions`, 421M ModernBERT-large,
  apache-2.0, 18 September 2026 — the only open card that publishes head-to-head numbers against
  Jev ([laya-typed-decisions](https://decisioneval.dev/models/laya-typed-decisions/)).
- **The discriminator the sources give (four questions that separate a real decision model from
  a wrapper):** Does the option set come from the caller? Does it return the full distribution or
  one label? Is calibration published *with its binning scheme*? Is there a risk-and-coverage
  curve? ([definition page](https://decisioneval.dev/decision-models/)). Adjacent negatives:
  **not a small LLM** (constrained decoding yields a typed value, but a token probability is not
  an estimate that the decision is right) and **not a classifier** (a classifier's label set is
  fixed at training time; a decision model's arrives at call time).

## 4. Classical senses to keep separate (the vocabulary-collision block)

| Term | Classical meaning | Why it is not the pinned sense |
|---|---|---|
| Decision model (OR / decision analysis) | A symbolic, usually mathematical representation of a decision problem — alternatives, states, criteria, probabilities, preferences — built to prescribe a course of action by expected utility ([Decision analysis](https://en.wikipedia.org/wiki/Decision_analysis), [Introduction to Decision Modeling](https://www.lamsade.dauphine.fr/~mayag/Chapitre%200_Intro_DecisionModeling.pdf)) | The classical sense is the *whole representation*, human-built, not a bounded learned chooser returning one distribution per call |
| MCDA / AHP | Alternatives supplied by the decision maker, compared against criteria weights to produce a ranking/score ([MCDA](https://en.wikipedia.org/wiki/Multiple-criteria_decision_analysis)) | Closest classical relative (caller-supplied alternatives!) but its output is a preference ordering/score, not a calibrated probability across the declared set |
| MDP | Sequential decision making under uncertainty, solved for a policy; transition + reward models, expected discounted return ([MDP](https://en.wikipedia.org/wiki/Markov_decision_process)) | Sequential and policy-shaped, not one bounded chooser call |
| Change model / change-decider | Change impact analysis and incremental recomputation: which artefacts a modification affects, verified by revisions and early cutoff ([CIA](https://en.wikipedia.org/wiki/Change_impact_analysis), [Salsa](https://salsa-rs.github.io/salsa/reference/algorithm.html)) | Deterministic dependency verification; no option set, no distribution, no calibration |
| Calibrated classifier | A classifier whose instance-wise probabilities are calibrated post hoc or by training ([Classifier calibration survey](https://export.arxiv.org/abs/2112.10327)) | Same calibration machinery, different interface: label set fixed at training time, no call-time option set |
| Selective prediction / abstention | A classifier allowed to abstain on low-confidence examples; accuracy/coverage–efficiency trade-offs via cascades ([The Art of Abstention](https://aclanthology.org/2021.acl-long.84.pdf)) | Supplies the *thresholding* semantics a calibrated distribution enables, not the decision-model interface |

## 5. Fail-state / interface vocabulary to hand to a spec

- **Primitives:** `choice` (closed set, 2–255 options), `score` (declared bounded number,
  2–10 described levels), `noul` (yes/no — degenerate choice). Output is the whole distribution
  summing to 1 over the declared set, plus the chosen option and a confidence value.
- **Naming:** the models take a **state** (any JSON/document) plus **named questions** typed as
  choice/score/noul with `criteria`/`instructions`; the caller must supply the option descriptions
  (option text, and `not_for`-style negative descriptions where relevant).
- **Fail-states:** an answer outside the declared set is not representable by construction;
  abstention semantics must be pinned explicitly (third-party scoring counts an unanswered
  request **as wrong**); a large option set may be routed through a narrowing step whose group
  result is **not** a global distribution; a single label plus confidence is a weaker contract
  than probability mass across the set; a token probability from a general LLM is not a calibrated
  probability of being right; ECE without its binning scheme is not checkable; determinism of the
  *value* requires pinning model version/checkpoint and sampling parameters (interface
  deterministic, value stochastic).
- **Acceptance questions (source-given, use verbatim as gate checks):** option set from the
  caller without retraining? full distribution returned? calibration published with binning
  scheme? risk-and-coverage curve present?

## 6. Verdict for this row

**PROCEED — pinned as written**, with one recorded amendment to keep the row honest: the
parenthetical *"(not an MDP, not a change-decider)"* is an **editorial exclusion list backed by
definitional contrast**, not a source-verbatim claim; both exclusions hold structurally (§2) and
must be carried as negative definitions with their reasons when this pin is cited downstream.

Injection-marker status: the T8-relevant tagged claims (`INJ-005`, `INJ-046`, `INJ-047`,
`INJ-049`–`INJ-051`) are resolved above; **0 unresolved markers** remain in this report.
