# Research notes — decision models for a first-pass staleness check on update

> FILL-IN PASS (bulk-research, 2026-09-28 UTC). Original text preserved verbatim; every
> injected fact is marked `[[INJECTED: claim | confidence: low|medium|high]]` and carries
> its source inline. Verification method: primary sources fetched live with curl on
> 2026-09-28 (HTTP 200 unless stated): `jevtypesafeai.com/jev-ai`, `jevtypesafeai.com/jev/architecture`,
> `jevtypesafeai.com/pricing`, `supersoniclabs.ia.br/julia-1/`,
> `huggingface.co/SupersonicLabs/Julia-1`, `huggingface.co/Meanblock/JEV-CPU`,
> `arxiv.org/abs/2609.22753v1`. NOT retrieved (TLS failure, `wrong version number`):
> `jevtypesafeai.com/docs` — the hosted API reference was therefore not read directly.
>
> RESUME AMENDMENT (2026-09-28, post-P4). The primary sources above were re-fetched live on
> this pass (all HTTP 200) and the verifier's three CORRECTED resolutions are now applied
> inline, in place: INJ-010 (the `Jevons` disposition), INJ-015 (Julia 1's `score` /
> `max_probability` precision) and INJ-033 (the superseded negative "no published system…"),
> plus a delivery-state update in INJ-061. Tag count and order are unchanged (62 tags,
> INJ-001..INJ-062), so the injections ledger's census still holds. Correcting the retrieval
> note above: the hosted Jev API reference IS readable through the CODEFASHION-operated mirror
> `https://www.jevtypesafeai.com/docs` (HTTP 200 on this pass) — the earlier failure is
> domain-specific to the apex host `jevtypesafeai.com/docs`, which still returns no response
> at all (curl status 000). Also re-confirmed on this pass:
> `https://huggingface.co/SupersonicLabs/Julia-1-ONNX` (HTTP 200), the separate ONNX-export +
> JavaScript WebGPU-adapter repository that backs the runtime claim in INJ-018.

## The ask

Run the bulk-research process on the **use of decision models (e.g. Jev, Julia 1, etc.)**
for a **first-pass check for document/graph staleness on update**: when one thing
changes, decide whether **other document chunks in the same community**, or
**related through entity/relationship graph edges**, need to be **updated to conform**
with the new change.

This is a **research/intake pass**, not a unit. Its output feeds a later proposal
gate — no code, no spec contract yet.

## The engine this is being researched FOR (applied context)

- **Gnosis** — the production graph/vector engine of the Auspicion Suite. A Rust
  backend: document store, knowledge graph, fact/citation tracking, consistency
  enforcement, RAG/agent-memory retrieval. Headless (no MCP, no GUI; the
  Astrographer Electron shell is its front-end). AGPL-3.0, local-first (§D2): no
  cloud dependency for core function; the only non-local runtime dependency is an
  optional local embedding/LLM provider (e.g. Ollama).
- **What already exists (the surface a new staleness decision model would have to
  live inside):** a consistency invariant — a `fact`'s canonical `value` is the
  single source of truth, every `embed` snapshotting it must reflect the current
  value, every `link` must resolve to a live non-stale target. Reference states
  are `FRESH | STALE | RESOLVED | BROKEN` (an `embed` whose snapshot differs is
  `STALE`; a `link` whose target is missing/archived is `BROKEN`). Staleness
  **propagates** through three propagator families, all tracked: (a) facts (value
  change → every dependent referencing it goes stale), (b) links/embeds/crosslinks
  (changed/deleted/archived target → edge `STALE` or `BROKEN`; a
  stale/broken reference is never silently traversed), (c) **communities** (a
  cluster of related nodes/edges; when a member node or edge changes the
  community's derived summary/aggregation is marked `STALE` until re-derived).
  Today's derivation is **automatic propagation + a manual override**: an
  agent/user can directly declare a community, a fact, a reference state, a
  segment or a triple. A consistency report surfaces all three propagators.
  There is also a store-side staleness marker (`mark_communities_stale`) and a
  derived-projection notion (community summaries are projections of members).
- **The gap the ask is about:** the current propagation is **coarse** — a change
  marks dependents stale and the work of deciding *which* other chunks/entities
  actually need rewriting (and in what order, and how far to expand) is either
  automatic-but-blunt or handed to a human/agent override. The question is
  whether a **decision model** can make that first pass smarter and cheaper:
  given a change, decide the set of candidate dependents that must conform, rank
  them, and stop early where conformance is not needed.
- **Cost shape that matters:** every mutation already commits inside an existing
  critical section with fsync + rename (a durability contract), so a
  decision-model first pass must be **bounded** (latency, fan-out, deterministic
  and explainable) — an unbounded LLM-per-dependent loop is not obviously
  admissible in the write path.

[[INJECTED: the closest published precedent for exactly this cost shape is a decision model in a live request path — arXiv:2609.22753v1 (19 Sep 2026), "Replacing Large Language Models with Jev Decision Models for Low-Latency Edge Service Orchestration", integrates Jev's decision API into edge service orchestration, extracts four bounded intent fields, and reports median client decision latency −15.9–26.5% and API fees per correct completion −69.0–70.6% versus a short structured-output DeepSeek deployment; the paper's own caveat is that "repeated-request caching largely removes the latency difference", which for Gnosis means any decision-model first pass must be cache-keyed on (inputs hash, model version) to be worth its latency | confidence: high]]
[[INJECTED: that paper also shows the admissible shape of such a call: a fixed, small number of pre-enumerated decision fields evaluated by a shared downstream validator/admission policy, i.e. the model decides inside an already-bounded schema rather than choosing what to look at | confidence: medium]]

## Candidate decision models to characterize (names carried from the ask; the
author is NOT certain of these — `(?)` marks author uncertainty, and a wrong or
non-existent name must be reported as such rather than silently dropped)

- **Jev (?) / Jevons (?) / "Jev" decision model** — reported as a decision-model
  used for exactly this kind of "what else must change?" first pass.

[[INJECTED: "Jev" EXISTS and is the correct spelling — it is TypeSafe AI's first "System One" model, exposed as a hosted decision API at `POST https://jevtypesafeai.com/api/v1/decide`; the `(?)` on the name is resolved: no re-name needed | confidence: high]]
[[INJECTED: Jev exposes exactly three typed decision primitives and cannot return anything else: `choice` (pick one of up to 255 caller-supplied options, returning the chosen key plus per-option probabilities and a confidence), `score` (rate on an ordered level scale, returning a fractional score, a distribution and a confidence), and `noul` (a calibrated yes/no returned as a probability 0..1, with optional true/false criteria descriptions) — i.e. the output is a typed answer plus a distribution, never prose | confidence: high]]
[[INJECTED: the request shape is `{model, state, questions:{id -> typed question}}`; all questions in a call share the one `state` and are evaluated independently in parallel in a single round trip, and the response mirrors the request's shape keyed by caller-supplied ids — caller-defined labels are returned unchanged | confidence: high]]
[[INJECTED: TypeSafe has NOT published Jev's weights, layer counts, parameter count, or internals; the architecture page states plainly that confidence is "how concentrated an answer is, not a correctness guarantee" and advises calibrating thresholds against your own labelled data | confidence: high]]
[[INJECTED: Jev's calibration objective is RLCD (TypeSafe's training method), and the vendor claims roughly 40–200× faster than a frontier LLM with answers around 0.5 s — vendor-reported figures, not independently reproduced here | confidence: medium]]
[[INJECTED: Jev pricing is a hosted-API, pay-per-input-token model: $0.42/M input tokens down to $0.25/M on larger prepaid packs, output free, "<1¢ per decision", 70–500 ms latency, rate limits 250,000 tokens/s and 1,200 requests/min — there is no self-host/offline tier documented on the pricing page, so Jev-as-such is a CLOUD dependency and is NOT admissible for Gnosis core function under §D2 | confidence: high]]
[[INJECTED: the marketing/playground site `jevtypesafeai.com` is operated by CODEFASHION TECH LTD, an independent playground explicitly "not affiliated with or endorsed by TypeSafe AI"; model access is TypeSafe's own service — a naming/provenance nuance a later spec must not blur | confidence: high]]
[[INJECTED: "Jevons" is not a decision-model name in this space as far as this pass found: searching for a Jevons decision model surfaced only Jev sources, and William Stanley Jevons is a 19th-century economist/logician (Jevons paradox), unrelated to staleness triage — treat "Jevons (?)" as a mis-expansion of "Jev" unless the author has a specific source — CORRECTION (verifier-resolved, applied on the resumed pass; the relation is the REVERSE of the mis-expansion claim): "Jevons" is not an independent product name in this space, but it is not an author error either — TypeSafe's launch post says verbatim "We named Jev after William Stanley Jevons", and it frames the Jevons-paradox analogy explicitly ("We expect machine intelligence to follow a similar path to coal, after steam-engine efficiency led to an increase in demand. Every order of magnitude drop in the cost of intelligence unlocks orders of magnitude more use cases"). The correct disposition for "Jevons (?)" is therefore: keep the name as TypeSafe's own, cite the vendor's deliberate economics namesake, and record it as intentional rather than as a mis-expansion; only the search outcome in the original claim stands (searching for a "Jevons decision model" surfaces Jev sources). Source re-read live this pass: https://typesafe.ai/blog/introducing-system-one-models-and-jev | confidence: high]]
[[INJECTED: the D2-legal route to a "Jev-shaped" semantic-if decision does exist, but it is a different artifact: `Meanblock/JEV-CPU` is a MIT-licensed CPU port of SemIf (formerly OpenJev) that reads typed option probabilities straight from a local Qwen3-0.6B's option logits in ~1 s with no decoding loop; the card states it is "not affiliated with or endorsed by SemIf's author, TypeSafe, or Jev", and the upstream `TheoLeeCJ/SemIf` targets a CUDA GPU holding a 4B BF16 model | confidence: high]]
[[INJECTED: JEV-CPU's own framing is directly on-point for this ask — "most agent decisions are small: route this, retry that, does the evidence support X?" — and its engine reads logits for a state plus a set of criteria, which is structurally the same call shape as "given a changed fact and a candidate dependent, is this dependent's conformance required?" | confidence: medium]]

- **Julia 1 (?) / "Julia-1" (?) / a Julia-language decision model (?) /
  "Julia" as a named algorithm (?) (the Julia programming language itself is a
  plausible false lead — distinguish it).**

[[INJECTED: "Julia 1" EXISTS as a decision model and is NOT the Julia programming language — it is Supersonic Labs' first model in the Julia family, released with open weights at `SupersonicLabs/Julia-1` (Apache-2.0); the Julia language is an unrelated false lead and should be recorded as such | confidence: high]]
[[INJECTED: Julia 1 is 144.3M parameters, built from JHU CLSP's `mmBERT-small` (a multilingual ModernBERT encoder): it keeps the encoder + tokenizer and adds a decision head, trained on decision-format examples; the released artifact is weights + inference code, not the training pipeline | confidence: high]]
[[INJECTED: Julia 1's interface is `state + question + 2–20 supplied options → one selected option`, returned with full softmax probabilities, `max_probability`, and per-type answers: `choice` (winning id), `score` (expected zero-based rubric index), `noul` (probability of true) — note it reuses the same `noul` primitive name as Jev — CORRECTION (verifier-resolved, applied on the resumed pass; one confirmation and one substantive fix): (a) the zero-based framing in the original claim is CONFIRMED and must be kept exact — the card documents `score` as an "expected zero-based rubric index" and its reproduction protocol warns "do not round the score API's expected index"; the "fractional score on an ordered level scale" wording belongs to JEV's `score` primitive (the separate claim above), so a later spec must not conflate the two same-named primitives; (b) SUBSTANTIVE FIX — `max_probability` is documented for Choice and Score answers only ("Choice and score also include max_probability"), so it is not a universal per-answer field alongside `probabilities`. Source re-read live this pass: https://huggingface.co/SupersonicLabs/Julia-1/raw/main/README.md | confidence: high]]
[[INJECTED: the native option cap is 2–20; larger choice lists require a hierarchical Router that narrows groups and reranks survivors, and the card warns a grouped result is "not a global probability distribution" — directly relevant, because Gnosis candidate dependents per change can easily exceed 20 | confidence: high]]
[[INJECTED: the runtime defaults to an 8,192-token combined state/question/options limit, strict encoding rejects overflow, the example budgets 512 tokens for question+options with 48 tokens per option, and the card states an 8k CPU smoke test passed but 8k task accuracy is not established | confidence: high]]
[[INJECTED: Julia 1 is genuinely local-runnable — `python -m pip install -e ./Julia-1`, then `load_model("Julia-1", device="cpu", strict_encoding=True, max_length=8192, head_length=512)`, keep the model resident between requests; the card documents ONNX and WebGPU runtimes as well | confidence: high]]
[[INJECTED: measured accuracy (2026-09-24, H200 BF16, strict encoding): typed decisions 73.15% (1,463/2,000) vs a supplied Jev reference of 72.70%; AG News 94/100; DAIR Emotion 86/100; Banking77 64/100 (−23 pp vs 87/100 reference); by type, Choice 71.33%, Noul 80.67%, Score 68.88%; MASSIVE 52-locale macro scenario accuracy 71.50% | confidence: high]]
[[INJECTED: the September 26 CPU FP32 reproduction is materially worse than the CUDA numbers — 426/600 choice, 542/800 score, 483/600 noul — so a CPU-local deployment of Julia 1 should be evaluated on this project's own decision set before any threshold is set | confidence: high]]
[[INJECTED: Julia 1's stated failure modes are the ones that matter here: it compares only the answers you supply (it cannot supply missing facts or carry multi-step reasoning), and "ambiguous wording, unfamiliar domains, and long label lists" cause mistakes — a first-pass staleness triage with many near-identical candidate dependents is exactly the long-similar-label regime it scores worst in, and abstentions count as incorrect | confidence: high]]
[[INJECTED: the Julia card also names a sibling model "Dumont" sharing the same `predict(state=..., questions=...)` named-question interface, so a later pass should check whether a larger Dumont variant changes the accuracy/cost tradeoff | confidence: medium]]

- **Whatever else the field actually calls this** — the general families a
  first-pass staleness/dependency-decision could be drawn from:
  truth-maintenance systems (JTMS/ATMS), belief revision, dependency/impact
  analysis, provenance- and version-based invalidation, change-propagation
  rules, Markov-decision / cost-sensitive decision models, utility-based
  triage, cascade models, "what-if" counterfactual impact scoring, GraphRAG
  community-summarization refresh heuristics, entity-resolution-driven
  propagation, and any published system that answers "which downstream chunks
  must be regenerated after this edit?".

[[INJECTED: the field's oldest and closest name for this is TRUTH MAINTENANCE — Doyle's JTMS ("A Truth Maintenance System", Artificial Intelligence 12(3), 1979) keeps a justification/dependency network over beliefs with IN/OUT labels and dependency-directed backtracking, which is literally "when this fact changes, which beliefs lose support?"; the ATMS (de Kleer, "An Assumption-based TMS", Artificial Intelligence 28(2), 1986) instead labels each derived artifact with the assumption sets (environments) that justify it, answering "in which contexts is this still true" — both are deterministic, cheap, explanation-native, offline, and need no LLM, so both are D2-admissible; see the overview at cse.buffalo.edu/~shapiro/Papers/br-overview.pdf | confidence: high]]
[[INJECTED: BELIEF REVISION (AGM: Alchourrón, Gärdenfors, Makinson 1985) formalises expansion/revision/contraction postulates over a belief set and is the right vocabulary for "must conform" as a revision obligation, but it gives no fan-out control, no cost model, and no locality — it is a semantics to borrow, not an engine to run in a write path | confidence: medium]]
[[INJECTED: the direct name for "which cached derived artifact must be recomputed" is INCREMENTAL VIEW MAINTENANCE / incremental recomputation (Blakeley, Larson & Tompa, "Efficiently updating materialized views", 1986); Gnosis's `mark_communities_stale` plus "summaries are projections of members" already IS a dirty-marking materialized-view scheme, so the honest framing is that the ask is asking for a policy layer on top of IVM, not for a new propagation mechanism | confidence: high]]
[[INJECTED: DEPENDENCY / IMPACT ANALYSIS from software engineering supplies the exact-set primitive: program slicing and change-impact analysis (Podgurski & Clarke 1990; the incremental-build literature — Bazel/Gradle-style target invalidation) computes a backward closure over the dependency graph, i.e. the precise "downstream chunks that must be regenerated after this edit" set; the "propagation cut" the notes ask about is a slice with a depth/fan-out budget | confidence: high]]
[[INJECTED: PROVENANCE / VERSION-KEYING is the cheapest correct answer and is already half-built: if a derived artifact's identity is content-addressed over its inputs (Merkle-style key = hash of the fact values + edge set + summariser version), staleness is an O(1) key comparison with no decision at all — this is exactly what the existing `embed` snapshot-differs ⇒ STALE invariant already is | confidence: high]]
[[INJECTED: COST-SENSITIVE DECISION THEORY gives the principled form of "stop early": Elkan's cost-sensitive learning result (2001) thresholds a calibrated probability by the cost ratio P > C(update)/[C(update)+C(skip)]; applied here, "update this dependent only if expected cost of not-updating exceeds the rewrite cost" is a single deterministic, explainable comparison per candidate, and it is exactly the consumer for Jev's / Julia 1's calibrated probabilities | confidence: high]]
[[INJECTED: a Markov-decision or POMDP framing (Bellman 1957 onward) is what "how far to expand" formally is — a sequential stopping problem over the frontier with a latency/rewrite budget — but it is only worth its cost if expansion has genuine option value (a decision now changes which decision is next); for a mostly-monotone dependency closure it degenerates to a fixed depth cap | confidence: medium]]
[[INJECTED: CASCADE / diffusion models (independent cascade, linear threshold; Kempe, Kleinberg & Tardos 2003) give expected reach over a graph at low cost and are the standard "how far will it spread" tool, but they are stochastic and not per-item explainable, which conflicts with the durability/explainability contract in the write path | confidence: medium]]
[[INJECTED: GraphRAG's refresh practice is the practical prior art closest to the communities propagator: Microsoft GraphRAG (Edge et al., arXiv:2404.16130) builds Leiden hierarchical communities and LLM-written community reports, and downstream projects handle change by caching/rebuilding reports rather than per-member patching — with the important instability caveat that re-running community detection can renumber, split or merge communities, so a re-partition can invalidate many more summaries than the changed members imply | confidence: medium]]
[[INJECTED: ENTITY-RESOLUTION-DRIVEN propagation (Fellegi–Sunter 1969 lineage) is the under-counted case in a graph: a change to a canonical entity can merge or split nodes and thereby rewrite chunks that were never linked by an explicit edge, so a purely edge-walk first pass will under-approximate whenever ER decisions are in play | confidence: medium]]
[[INJECTED: "what-if" / counterfactual impact scoring (simulate the change, re-derive, measure divergence — e.g. cosine delta between the old and new embed) is deterministic given the embeddings but costs O(candidates) derivations, so its honest role is OFFLINE CALIBRATOR for thresholds and for a labelled evaluation set, not the in-path decider | confidence: medium]]
[[INJECTED: no published system was found in this pass that specifically answers "which downstream chunks must be regenerated after this edit?" as a named decision model; the closest real systems are the decision-model APIs above (Jev, Julia 1) and the incremental-KG/GraphRAG refresh literature — a wrong name must therefore be reported as such rather than filled with a plausible-sounding invention — CORRECTION (verifier-resolved, applied on the resumed pass; the evidence-of-absence half is SUPERSEDED): published prior art exists as of Sept 2026 that this pass missed — "Decision 1.0: Towards Open Decision Foundation Models" (Sept 2026, https://vllm-sr.ai/decision-paper.pdf, re-fetched live this pass) releases an open-weight decision-model family with the SAME Choice / Noul / Score typed-distribution interface ("turns textual state and runtime-defined questions into typed probability distributions… Each question produces its candidate distribution without autoregressive text generation"), and its reference list names further decision-model prior art — Mapika "Decider: System One-style decision models" and Jared Palmer "Kev: decision models, training code, and evaluation suites" (both confirmed present in the fetched PDF). What survives of the original claim is narrower and must be stated that way: no named decision model answers the regeneration-set question for Gnosis's chunk/community layer specifically, so the closest real systems remain the decision-model APIs (Jev, Julia 1, the Decision 1.0 family) plus the incremental-KG/GraphRAG refresh literature. The original prohibition stands unchanged: a wrong name is reported as wrong, never filled with an invention | confidence: medium]]

## What the research must settle

1. **Exist / naming.** Do the named models exist, what are their exact names and
   sources, and if a name is wrong, what was meant? (Report a wrong name as a
   finding — do not invent a plausible-sounding system.)

[[INJECTED: SETTLED — both names exist and are distinct products: (1) Jev, TypeSafe AI's first System One model, hosted decision API, `jevtypesafeai.com/api/v1/decide`; (2) Julia 1, Supersonic Labs, `huggingface.co/SupersonicLabs/Julia-1`, Apache-2.0, first model in the Julia family. Neither is a mis-remembering, and no wrong-name finding is owed for these two | confidence: high]]
[[INJECTED: FINDING (naming) — the two are related but not the same lineage: Julia 1's published evaluation uses "Jev reference values" from a pinned comparison protocol, and both expose the same three primitives (`choice`, `score`, `noul`), yet Jev is closed/hosted and Julia 1 is open/CPU-runnable; a later spec must not treat "a decision model" as one interchangeable dependency | confidence: high]]

2. **Mechanism.** For each real candidate: what it decides, what input it needs,
   what it outputs (a boolean? a score? a ranked set? a propagation cut?), and
   whether it is deterministic and explainable.

[[INJECTED: Jev — decides, per caller-declared typed question, one of: a probability (noul), a winning key + full option distribution (choice), or a fractional ordered score + distribution (score); input = one shared `state` string plus a map of questions with caller-supplied criteria/options; output = typed, keyed answers with probabilities and confidences; it CANNOT output anything the caller did not enumerate (no free-form set, no new candidates, no propagation cut) | confidence: high]]
[[INJECTED: Jev determinism/explainability — determinism is not documented (probabilities are the observable; confidence is concentration, not correctness), and explainability is limited to "which option and with what probability"; the vendor explicitly warns to calibrate thresholds on your own labelled data — so Jev is a scored, not an audited, decider | confidence: high]]
[[INJECTED: Julia 1 — decides which ONE of 2–20 supplied options fits the supplied state+question, returning full softmax probabilities, max_probability and a per-type answer; it is a pure ranker over a caller-enumerated candidate set with no ability to add candidates, and it cannot supply missing facts or do multi-step reasoning | confidence: high]]
[[INJECTED: Julia 1 determinism/explainability — the released runtime is plain CPU/CUDA float inference (reproducible per environment, and the repo pins weight hash + dataset revision + SHA-256 for reproduction), but there is no guarantee of bit-identical scores across builds; like Jev it explains itself only as "this option, this probability" | confidence: medium]]
[[INJECTED: both named models output a SCORE or a ranked choice over a caller-enumerated set — neither outputs a boolean "must conform" set nor a propagation cut, so whichever of them is adopted, the candidate enumeration and the cut logic must be built in Gnosis, not delegated to the model | confidence: high]]

3. **Cost.** Complexity, latency, data requirements, whether it can run inside
   or only beside a write path, and whether it needs an LLM/embedding at all
   (§D2 local-first constraint: a cloud call is not admissible for core
   function).

[[INJECTED: Jev — hosted only: 70–500 ms per decision (vendor), "<1¢ per decision", $0.42→$0.25 per M input tokens, output free, 250k tok/s and 1,200 req/min limits; cost scales with input tokens, so a large `state` (e.g. a graph neighbourhood) is the dominant term, and batching questions into one call is the documented lever — but it is a CLOUD call, therefore NOT admissible for Gnosis core function under §D2 | confidence: high]]
[[INJECTED: Julia 1 — open weights, Apache-2.0, 144.3M params, runs on CPU (and ONNX/WebGPU); a local CPU call is the same order as the CPU-ported logits-reading engines (~1 s class in the JEV-CPU PoC), so it is D2-admissible, but it must NOT run inside the fsync-critical mutation section — it belongs beside the write path (background re-derivation pass or on-demand report) | confidence: medium]]
[[INJECTED: data requirements for either model: none beyond the text you supply — no training is needed, but correctness depends entirely on the caller's option wording and on the candidate set being already enumerated and disambiguated, and both models degrade on long lists of similar options (Julia 1's Banking77 64% vs 87% reference is the concrete evidence) | confidence: high]]
[[INJECTED: the deterministic alternatives need no model at all — graph reachability/slicing, dirty-marking, version keying and thresholded cost comparisons are O(edges) or O(1) and can live inside the existing critical section, which is the only family that clearly satisfies "bounded, deterministic, explainable" as stated in the cost shape | confidence: high]]

4. **Fit to the three propagators** above — facts, references, communities — and
   to **document chunks in a community** and **entities related by graph edges**
   specifically.

[[INJECTED: facts — a change to a `fact`'s canonical `value` is exactly a JTMS assumption retraction: the dependent set is the justification closure, computed deterministically from tracked justifications; a decision model adds nothing to FINDING these, and can only help ORDER or PRUNE them, so the honest verdict for the facts propagator is "reachability + version keys, no model" | confidence: high]]
[[INJECTED: references (links/embeds/crosslinks) — `STALE` on an `embed` whose snapshot differs is already a version-key comparison and `BROKEN` on a missing/archived target is already a fact, not an inference; a decision model cannot improve either determination, and the "never silently traverse a stale/broken reference" rule must stay deterministic and model-free because it is a correctness invariant, not a triage preference | confidence: high]]
[[INJECTED: communities — this is the ONE propagator where a model can earn its keep: the community summary is a derived projection whose re-derivation cost is an LLM/embedding cost, so "re-derive the summary" vs "rewrite member chunks to conform" vs "leave it" is a genuine cost-sensitive triage, and "document chunks in a community" is the natural decision unit | confidence: medium]]
[[INJECTED: entities related through graph edges — the candidate set is a bounded graph walk (depth/fan-out capped); the model's only defensible role is to score each already-enumerated candidate edge/chunk for conformance need, and only for candidates that survive the deterministic must-set filter | confidence: medium]]
[[INJECTED: the three propagators should NOT be given one model: facts and references want deterministic closure + version keys (a model would ADD an unverifiable, possibly-nondeterministic step to a durability contract), while only the community/chunk-conformance layer is a legitimate scoring problem | confidence: medium]]

5. **Alternatives worth more than a decision model here** (deterministic graph
   reachability, dirty-marking, dependency DAGs, version keying, thresholded
   scoring) — stated honestly, including "a decision model buys nothing here".

[[INJECTED: VERDICT — for the must-set (the set of dependents that CERTAINLY must conform), a decision model buys nothing: a deterministic backward slice over the tracked dependency edges is exact, cheaper, explainable, and auditable, and any model introduced there converts a provable invariant into a probabilistic one | confidence: high]]
[[INJECTED: VERSION KEYING already covers the `embed`/`fact` propagators end-to-end (content-addressed key over the fact value + summariser/model version ⇒ differs means STALE); adopting a model on top of it would duplicate a mechanism that already has a single-source-of-truth-safe answer | confidence: high]]
[[INJECTED: DIRTY-MARKING plus topological recomputation (incremental view maintenance) is the honest baseline for communities too: mark the summary dirty, rebuild it in topological order in a background/re-derivation pass, and bound the fan-out explicitly — a decision model should be required to BEAT this baseline on measured cost/quality before being adopted | confidence: high]]
[[INJECTED: THRESHOLDED COST-SENSITIVE SCORING is the only "model-shaped" element that is both principled and bounded: a calibrated probability from a small local classifier, compared against a fixed cost ratio, is deterministic per input, explainable ("p=0.83 > threshold 0.62 ⇒ rewrite"), and cache-friendly — this, not a general decision model, is the shape worth evaluating for the community/chunk layer | confidence: medium]]
[[INJECTED: an UNBOUNDED LLM/agent loop is excluded by the notes' own cost shape, and a cloud decision API is excluded by §D2; the surviving candidate space is therefore {deterministic closure + version keys} ∪ {local, bounded, cached, thresholded scorer}, and any proposal that cannot state which of these two it is should be BLOCKED-ON-SEMANTICS rather than specified | confidence: medium]]

6. **Implementation shape** if a model is worth adopting: where it would live
   (write path vs. background/re-derivation pass vs. on-demand report), what it
   would need from the graph, and how it stays a derived artifact rather than a
   second source of truth.

[[INJECTED: recommended shape is a two-tier split: TIER 1 (write path, inside the existing fsync critical section) = deterministic only — version-key comparison, dirty-marking of affected derived artifacts, and enqueueing a worklist item; TIER 2 (background re-derivation pass or on-demand consistency report, never in the critical section) = an optional bounded local scorer that ranks/prunes the already-enumerated candidate worklist | confidence: medium]]
[[INJECTED: the model's graph inputs must be passed as caller-supplied state text and caller-supplied option descriptions (the only interface both Jev and Julia 1 offer), so Gnosis must render each candidate dependent into a compact, disambiguated option description — this rendering is itself a spec surface (option wording is a first-class variable in both models' accuracy) | confidence: medium]]
[[INJECTED: derived-artifact discipline: the decision output is a ranked WORKLIST with a recorded decision record (inputs hash, model id + version, probabilities, chosen threshold, outcome), rebuildable and discardable — it must never set `fact` values, never author `embed` snapshots, and never create `link`s, or it becomes a second source of truth and violates §4.2.7.2 | confidence: high]]
[[INJECTED: precedence order should be explicit and stay user-first: manual override/declaration > deterministic invariant (FRESH/STALE/RESOLVED/BROKEN, never-silently-traverse) > deterministic closure/dirty set > model-ranked worklist — the model can only ever reorder optional work at the bottom of that list, which is what keeps it admissible | confidence: medium]]
[[INJECTED: caching is mandatory, not optional: the edge-orchestration evidence is that caching removes most of the decision-model latency advantage, so the decision record key must include the state hash, the option-set hash and the model/version, and cache hits must be deterministic replays | confidence: medium]]

7. **Vocabulary** a later spec/unit would need — so a TestWriter could later
   derive states and fail-states from it.

[[INJECTED: proposed term set for the eventual spec: `change event` (the mutation that triggers the pass); `candidate set` (dependents enumerated by the propagator, bounded); `must-set` (deterministic closure that certainly must conform); `should-set` (model-scored, optional, ranked); `pruning decision` (values: `must-conform | re-derive-projection | defer | leave`); `decision horizon` / `depth cap` / `fan-out cap` (the bounds that make the pass admissible); `latency budget`; `decision record` (inputs hash + model id/version + probabilities + threshold + outcome); `decision cache key`; `threshold` and `cost ratio`; `tie-break order` (deterministic ordering so equal scores resolve reproducibly); `explain trace` (the justification/edge path that produced a candidate, needed for auditability); `worklist` (the derived, rebuildable output artifact); `staleness epoch`; `projection key` (content-addressed identity of a derived summary) | confidence: medium]]
[[INJECTED: fail-states a TestWriter will need from the same vocabulary: an enumerated candidate that the model scores below threshold but that is in the must-set (must NOT be prunable — an invariant violation to test); a decision-cache hit that must reproduce byte-identical output; a candidate set exceeding the option cap (2–20 for Julia 1) requiring the documented grouping/shortlist path with the caution that grouped scores are not a global distribution; model unavailable / local provider absent (must degrade to the deterministic must-set, never to "nothing is stale"); and a stale-or-broken reference reached during candidate enumeration (must not be silently traversed) | confidence: medium]]

## Deliverable of this run

Level-organized, dependency-ordered research reports persisted as documentation
(one report per leaf topic), each a guide on implementation, plus a run summary.

[[INJECTED: the fill-in pass above resolves the two `(?)` names as real and supplies the mechanism/cost/fit material for both; the leaf-topic reports this run still owes are, in dependency order: (1) decision-model APIs — Jev and Julia 1 (what they decide, interfaces, limits, licensing, §D2 verdict); (2) truth maintenance and dependency tracking (JTMS/ATMS/slicing/impact analysis) as the deterministic must-set core; (3) version keying + dirty-marking + incremental view maintenance for the projections; (4) cost-sensitive thresholded triage as the only admissible model-shaped layer; (5) GraphRAG community-refresh practice and its community-instability caveat; (6) implementation-shape proposal (two-tier write-path vs re-derivation pass) with the vocabulary above drafted as a candidate spec surface — UPDATE (applied on the resumed pass; this list is the P2/P3 topic set as of the fill-in, and the run has moved past it): leaf reports are now persisted for T1, T4, T8, T9, T11–T17, T19–T22 and T29 (with supporting notes/t8-, t11- and t12- reports), T2, T3, T5, T6, T7, T10, T18 and T23–T28 still owe a report, and no run-summary.md exists yet. Recorded for the P6/P7 close-out as a reconciliation item: the persisted topics.json/levels.json still carry only the T1–T10 set while the T11–T29 report headers cite topic rows that are not in those files | confidence: medium]]
[[INJECTED: open items a later gate must close before any of this becomes a unit: (a) whether Gnosis's dependency edges are complete enough for an exact backward slice (an ER-merge/split case may make explicit edges an under-approximation); (b) whether a local scorer is worth its complexity versus pure dirty-marking on real fan-out data; (c) which local runtime (ONNX/WebGPU CPU inference of a 144M-class model) is acceptable given the durability/latency contract; (d) the option-rendering format for candidate dependents, since both models are wording-sensitive | confidence: medium]]
