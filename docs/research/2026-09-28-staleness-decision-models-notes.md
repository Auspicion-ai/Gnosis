# Research notes — decision models for a first-pass staleness check on update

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

## Candidate decision models to characterize (names carried from the ask; the
author is NOT certain of these — `(?)` marks author uncertainty, and a wrong or
non-existent name must be reported as such rather than silently dropped)

- **Jev (?) / Jevons (?) / "Jev" decision model** — reported as a decision-model
  used for exactly this kind of "what else must change?" first pass.
- **Julia 1 (?) / "Julia-1" (?) / a Julia-language decision model (?) /
  "Julia" as a named algorithm (?) (the Julia programming language itself is a
  plausible false lead — distinguish it).**
- **Whatever else the field actually calls this** — the general families a
  first-pass staleness/dependency-decision could be drawn from:
  truth-maintenance systems (JTMS/ATMS), belief revision, dependency/impact
  analysis, provenance- and version-based invalidation, change-propagation
  rules, Markov-decision / cost-sensitive decision models, utility-based
  triage, cascade models, "what-if" counterfactual impact scoring, GraphRAG
  community-summarization refresh heuristics, entity-resolution-driven
  propagation, and any published system that answers "which downstream chunks
  must be regenerated after this edit?".

## What the research must settle

1. **Exist / naming.** Do the named models exist, what are their exact names and
   sources, and if a name is wrong, what was meant? (Report a wrong name as a
   finding — do not invent a plausible-sounding system.)
2. **Mechanism.** For each real candidate: what it decides, what input it needs,
   what it outputs (a boolean? a score? a ranked set? a propagation cut?), and
   whether it is deterministic and explainable.
3. **Cost.** Complexity, latency, data requirements, whether it can run inside
   or only beside a write path, and whether it needs an LLM/embedding at all
   (§D2 local-first constraint: a cloud call is not admissible for core
   function).
4. **Fit to the three propagators** above — facts, references, communities — and
   to **document chunks in a community** and **entities related by graph edges**
   specifically.
5. **Alternatives worth more than a decision model here** (deterministic graph
   reachability, dirty-marking, dependency DAGs, version keying, thresholded
   scoring) — stated honestly, including "a decision model buys nothing here".
6. **Implementation shape** if a model is worth adopting: where it would live
   (write path vs. background/re-derivation pass vs. on-demand report), what it
   would need from the graph, and how it stays a derived artifact rather than a
   second source of truth.
7. **Vocabulary** a later spec/unit would need — so a TestWriter could later
   derive states and fail-states from it.

## Deliverable of this run

Level-organized, dependency-ordered research reports persisted as documentation
(one report per leaf topic), each a guide on implementation, plus a run summary.
