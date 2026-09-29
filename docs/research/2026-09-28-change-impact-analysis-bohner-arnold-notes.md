# Research notes — software change impact analysis (Bohner & Arnold): the field name

## The ask (topic T17, level 1)

Establish the **canonical literature name** for the question *"which other
artefacts must change after an edit?"* — a field-naming row that presupposes no
other topic. Answer: the field is **software change impact analysis (CIA)**,
given its canonical name by the Bohner & Arnold edited volume.

## The canonical citation

- **Bohner, S. A., & Arnold, R. S. (eds.) (1996). _Software Change Impact
  Analysis_. Los Alamitos, CA: IEEE Computer Society Press. ISBN 0-8186-7384-2**
  — the edited collection that named the field (it collects the 1980s–90s
  foundational papers, incl. Arnold & Bohner's framework paper and Bohner's
  ripple-effect work). This is the citation to use whenever the field name is
  being pinned.
- **Arnold, R. S., & Bohner, S. A. (1993). "Impact analysis — towards a
  framework for comparison." _Proc. Conference on Software Maintenance (CSM-93)_,
  IEEE, 292–301.** — the framework that defines impact analysis and its
  comparison criteria (the "framework for comparison" that later taxonomies
  extend).
- **Bohner, S. A. (2002). "Software change impacts — an evolving perspective."
  _Proc. IEEE International Conference on Software Maintenance (ICSM 2002)_,
  263–272.** — the retrospective that re-frames CIA as the field matures.
- **Lehnert, S. (2011). "A taxonomy for software change impact analysis."
  _Proc. 12th IWPSE / 7th ERCIM Workshop on Software Evolution_, ACM, 41–50.**
- **Li, B., Sun, X., Leung, H., & Zhang, S. (2013). "A survey of code-based change
  impact analysis techniques." _Software Testing, Verification and Reliability_
  23(8), 613–646.**
- **A Systematic Mapping Study on Impact Analysis (2024), SCITEPRESS** — recent
  map of the field's technique families and evaluation practice.
- Adjacent/collateral terms to keep distinct: **ripple effect analysis** (Haney/
  Munson; the propagation, not the field), **program slicing** (Weiser; one
  technique family), **change propagation** (requirements/dependency literature),
  **regression test selection** (a CIA *consumer*), **traceability recovery**
  (a CIA *input*).

## Core vocabulary (the naming row this topic exists to pin)

| Term | Meaning |
|---|---|
| **Change impact analysis (CIA)** | The field: determining the potential consequences of a change, i.e. what else must be modified, or what must be re-validated, to keep the system consistent. |
| **Impact set** (of a change) | The set of artefacts affected by a seed change — the closure of a dependency relation over the change set. |
| **Candidate / estimated / actual impact set** | Predicted-before (estimated) vs observed-after (actual) sets — the field's standard evaluation split. |
| **Ripple effect** | The transitive propagation of a change through dependents. |
| **Direct vs transitive (indirect) impact** | Seeds vs closure. |
| **Static vs dynamic analysis** | Static = conservative over-approximation of dependencies (call graphs, slicing); dynamic = per-run precision over observed execution (traces, coverage). |
| **Descriptive (understand) vs prescriptive (predict)** | Whether the impact set is reconstructed for a past change or predicted for a proposed one. |
| **Traceability-based CIA** | Impact computed over requirement↔design↔code↔test links, not only code dependencies. |

## State of the art (as of the 2020s)

1. **Technique families:** dependency/call-graph reachability; program slicing
   (static/dynamic); dynamic trace/dependence analysis (DiaPro, DIVER-style
   pruning); information-retrieval and concept-lattice/latent-semantic methods;
   rule-based analyses over heterogeneous artefacts; and, since ~2020,
   learning-based/LLM-assisted prediction. Recent systematic mapping shows the
   field is technique-rich but still evaluation-poor (few industrial datasets,
   candidate impact sets rarely compared against actual ones).
2. **Granularity:** statement/method/class/component/architecture; artefact type
   (requirement, model, code, test, doc). Modern practice is **multi-artefact**
   — CIA over traceability graphs, not just call graphs.
3. **Cost-precision trade-off is the central engineering axis:** static analyses
   over-approximate (safe, large impact sets); dynamic analyses under-approximate
   (precise, missed impacts). Hybrids and pruning heuristics (DiaPro) target the
   middle.
4. **CIA is the front end of change management:** it feeds regression-test
   selection, change-propaganda ordering/scheduling, review assignment, and
   consistency enforcement. The impact *set* is the datum; the *policy* over it
   (re-run, re-derive, invalidate, or ignore) is separate.
5. **Known hard edges:** cycles in the dependency graph, dynamically dispatched/
   reflective edges, generated/derived artefacts (which must be marked stale, not
   hand-edited), stale or missing traceability links, and incremental/versioned
   re-computation at scale.

## Implementation guidance (technique-agnostic)

1. **Model artefacts as nodes and dependencies as typed, directed edges.** Keep
   the dependency graph a **derived, rebuildable index** — never a second source
   of truth beside the artefacts it describes.
2. **Define the seed → closure computation explicitly.** Given a changed node
   set, the impact set = transitive closure over the dependency relation;
   record **provenance (the path)** per impacted artefact, not only membership —
   path provenance is what makes the set reviewable and explainable.
3. **Pick the direction and the edge vocabulary deliberately:** "who depends on
   me" (impact of a change) vs "what do I depend on" (cause of a change). Both
   are needed; they must not be conflated.
4. **Declare the analysis class.** Static/conservative for safety-critical
   invalidation; dynamic/observed for cheap precision; hybrid when both bounds
   are wanted. State which one the impact set is, and what it can miss.
5. **Decide the policy over the set** (mark stale / recompute now / queue /
   require human review) and make it bounded: cap fan-out, cap depth, cap cost,
   and make the stop condition explicit.
6. **Handle cycles** with a visited set and a fixed-point iteration; never
   recurse unbounded.
7. **Make derived artefacts** (summaries, indexes, caches, embeddings) explicitly
   *derived*: an upstream change marks them stale; a rebuild is the only fix.
8. **Evaluate CIA** with candidate-vs-actual impact sets (precision/recall),
   not with "did it run" — the field's standard criticism is that predicted sets
   are rarely validated against observed ones.
9. **Determinism and explainability matter more than sophistication in a write
   path.** A conservative rule that always yields the same set plus its path
   provenance beats an opaque predictor with a latency tail.

## Application notes (per project)

- **Gnosis (this repo, Rust engine):** the concept already exists here under a
  different name — the `FRESH | STALE | RESOLVED | BROKEN` reference states and
  the three propagator families (facts, links/embeds/crosslinks, communities)
  *are* change impact analysis, statically propagated at write time; the impact
  set is currently coarse (mark-everything-stale + manual override), and the
  dependency graph is derived, never a second source of truth (§4.2.7.2) — the
  field's rule. Naming discipline: call the *field* CIA and the *datum* the
  impact set; do not rename existing contract terms (`STALE`, "propagator") to
  literature terms.
- **Astrographer (Electron shell):** the shell owns the rendered surface, so its
  CIA is *view/tracker invalidation* — a spec/engine change implies which panes,
  trackers and cached projections must re-render or re-fetch. Uses the field's
  traceability variant (UI artefact ↔ engine document/route).
- **Emerald / Firmament / Solomon / Zodiac:** apply CIA as change-driven
  re-indexing / re-embedding / re-validation over the artefacts each owns —
  the impact set answers "what must be reprocessed after this ingest or edit",
  and the field's cost-precision split decides whether the pass is conservative
  or observed.
- **Familiar:** CIA is dual-purpose — an internal invalidation mechanism for its
  knowledge/memory stores, and, since retrieval is its surface, a *service* it
  can answer ("what does this change affect?"), which is the field's
  prescriptive/descriptive distinction made user-visible.
- **Astral:** a hosted/versioned surface makes CIA a deploy-time discipline —
  impact set over pages, assets, rendered caches and dependent deployments,
  with the field's bounded-policy rule (never an unbounded re-render).
- **Suite-wide:** the process gates in this repo are a CIA policy applied to
  documentation (a change to a spec implies which specs, trackers, ledgers and
  tests must be updated) — the same closure computation with a human in the loop.

## Verdict for the naming row

**Name the field "software change impact analysis (CIA)", citing Bohner &
Arnold (1996) as the canonical source**, with Arnold & Bohner (1993) as the
framework paper and Bohner (2002) as the evolving-perspective retrospective; use
"impact set" for the datum, "ripple effect" for the propagation, and reserve
"program slicing" / "regression test selection" for the technique and the
consumer respectively.
