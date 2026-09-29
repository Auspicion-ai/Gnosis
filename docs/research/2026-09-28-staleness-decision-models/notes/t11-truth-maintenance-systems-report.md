# T11 — Truth maintenance systems (JTMS justification networks, dependency-directed backtracking; ATMS labels over assumption sets) as the classical propagation cut

- **runId:** 2026-09-28-staleness-decision-models
- **topicId:** T11
- **level:** 1 (no dependencies)
- **completeness:** complete
- **residualInjectionMarkers:** 0

## Summary

VERDICT: the row's claim is SUPPORTED — a truth maintenance system (TMS, also *reason
maintenance*) is the classical machinery for exactly the propagation cut this strand is about,
and it is the literature that supplies the *justification* and *assumption* vocabulary the
propagation-fit row (T24) needs. What a TMS decides is: for every derived datum, whether it is
currently believed, **and** which dependencies must lose support when a premise changes — a
justification-based dependency record plus an incremental algorithm that retracts exactly what
loses support and nothing more. Three historical families must be kept apart, because they
differ in exactly the property a Gnosis-shaped engine cares about (how many states may be held
at once, and what that costs):

| Family | Mechanism | Contexts | Monotonic? | What the "cut" is | Cost |
|---|---|---|---|---|---|
| **JTMS** (justification-based; Doyle 1979, after Stallman & Sussman's EL 1977) | Dependency network of nodes with IN/OUT status; each justification has an in-list and (for non-monotonic reasons) an out-list; statuses must be **well-founded**; a contradiction triggers **dependency-directed backtracking** (DDB) that blames a computed **nogood** and retracts a responsible assumption rather than the most recent choice | **one** current consistent state | no (out-lists / default reasons) | the set of beliefs that lose support + the nogood recording why that combination is forbidden | backtracking search for a consistent labelling; Doyle's original algorithm **did not always terminate** |
| **LTMS** (logic TMS; McAllester 1978/1980) | Nodes carry a three-valued label (`TRUE` / `FALSE` / `UNKNOWN`); justifications are disjunctive clauses maintained by **unit propagation** (Boolean constraint propagation) over a clause set plus a set of assumptions | **one** current assignment | yes | the set of clauses violated and the labels flipped by unit propagation | linear-ish propagation per change, but **incomplete** (unit propagation is not full resolution) |
| **ATMS** (assumption-based; de Kleer 1986) | Every node is labelled with a set of **environments** (sets of assumptions) — the minimal assumption sets under which it holds; a **nogood database** records inconsistent assumption sets; contradictions are *recorded*, never backtracked over | **all** consistent contexts simultaneously | yes (labels grow; inconsistent environments are pruned) | a **label** — the exact family of assumption sets supporting the datum; membership in a context is a subset test | labels are exponential in the assumption count in almost all cases; generating a minimal expression is NP-hard; label update decisions are NP-complete |

The four correctness criteria the ATMS states are the reusable gift to a spec, and they apply to
any TMS-shaped bookkeeping: a **label is consistent** (every environment in it is not a nogood),
**sound** (the datum really is derivable from each environment), **complete** (every consistent
environment that derives the datum is a superset of one in the label) and **minimal** (no
environment in the label is a superset of another). Those four words give a test writer a closed
set of fail-states for "is the propagation record correct?" without any model, probability or
threshold in the picture — which is exactly why this row is the classical anchor for the
propagation-fit row rather than another decision model.

ONE RECORDED AMENDMENT to the row title, in the T8 style: **"propagation cut" is not a term of
art in this literature.** It is this project's editorial shorthand for the thing TMSs compute
(which dependents lose support, and the assumption/justification sets that explain why). The
sources use *justification*, *dependency record*, *IN/OUT status*, *label*, *environment*,
*context*, *nogood*, *dependency-directed backtracking*. A spec must cite those terms and may
use "propagation cut" only as its own gloss, marked as such.

TMS must also not be confused with two neighbours it is adjacent to in this run: it is **not a
decision model** (T8's negative definition — there is no caller-supplied option set, no
distribution, no calibration; the result is a deterministic status/label, not a scored choice),
and it is **not belief revision** in the AGM sense (T12 — AGM is normative vocabulary about
*what* a rational store should change; a TMS is the data-structure machinery for maintaining and
retracting *derived* facts, and its justification records are what AGM has no algorithm for).
The one real overlap with T13–T16 is deliberate: revision keys and early cutoff (Salsa), dynamic
dependency graphs (Adapton), delete-and-rederive (DRed) and provenance semirings are the modern
descendants of the same concern, chosen precisely because the classical TMS label does not
scale.

## State of the art

**Field status: classical and closed, with production residue — not a model-training frontier.**
The core is 1977–1993 and is fully mature: Stallman & Sussman's EL circuit-analysis system
(1977) invented forward reasoning with dependency records and dependency-directed backtracking;
Doyle's TMS (1979, MIT AI-TR-419) formalised justification-based maintenance, IN/OUT nodes, SL
and CP justifications and DDB for non-monotonic reasoning; McAllester's three-valued LTMS
(1978 memo, mature as the 1980 "An Outlook on Truth Maintenance" memo and the Reasoning Utility
Package) recast maintenance as unit propagation over clauses; de Kleer's ATMS (1986) generalised
the whole thing from one context to *all* contexts at once by labelling each datum with the sets
of assumptions that support it; Reiter & de Kleer (AAAI-87) gave the ATMS a logical foundation
(minimal supports, prime implicates); de Kleer & Williams' GDE (1987) showed the ATMS earns its
cost in model-based diagnosis; Reiter's diagnosis theory (1987) recast diagnosis as computing
**minimal hitting sets of conflict sets** — literally ATMS nogoods under another name — and
proved the connection to non-monotonic reasoning; Forbus & de Kleer's *Building Problem Solvers*
(MIT Press, 1993) is the standard textbook, with reference implementations of JTMS/LTMS/ATMS.
The complexity results landed in the same window: Provan (TR 88-11, 1988) showed that generating
a datum's minimal supports (its label) is exponential in the number of assumptions for almost
all Boolean expressions even though satisfiability of the same clauses can be decided in linear
time, that generating a minimal expression (the set of maximal contexts) is NP-hard, that the
label set itself is exponential in the assumption count, and that *incremental* label update is
exponential in the worst case; Furuya & Miyano (1991) showed two further decisions about a newly
added justification — does it yield a consistent environment, and does it yield an environment
not subsumed by any existing label environment — are **NP-complete**. Petrie (AAAI-87) revised
Doyle's DDB so that context switching could be guided by domain knowledge, noting that
alternatives to Doyle's original algorithm were needed because it "did not always terminate";
de Kleer's own 1988 labelling paper removed the ATMS's Horn-clause restriction via negated
assumptions, and he states the cost honestly: ATMS architecture remains practical at n ≈ 1000
assumptions (a lattice of 2^1000) because inconsistencies usually live in small subsets of
assumptions, but directly retracting a justification is "inherently inefficient" (isomorphic to
garbage collection) and requires invalidating and recomputing recursive consequents — and if a
nogood must be removed, "every label of every node is potentially affected."

**Where the field still runs in production:** the triplestore/incremental-reasoning layer. The
Blazegraph database is the clearest documented case: with inference enabled it performs
*incremental truth maintenance* on every add/remove — entailments are written into the statement
indices and marked as inferences versus explicit statements/axioms, the **proof chains are
written into a justifications index**, and on deletion those proof chains decide whether an
inference can still be proven, retracting it if not. Blazegraph also documents the honest
failure modes an adopter must plan for: incremental maintenance is fast for small updates and
"very expensive" for large ones (bulk load must use database-at-once closure instead), and
truth maintenance can be suppressed per operation (`?suppressTruthMaintenance`, or
`DISABLE/ENABLE/CREATE/DROP ENTAILMENTS` in SPARQL UPDATE) at the explicit cost of "an
inconsistent state for the database" that must be repaired by recomputing entailments. Ren & Pan
(CIKM 2011) carried the same idea into ontology **stream** reasoning, wrapping an optimised EL++
reasoner in a TMS to cut memory on large, rapidly updated streams — the most recent
research-shaped use found, and it is 2011. The generic "reason maintenance" overview
(Wikipedia — itself flagged for citation gaps and last-updated 2025) records the standard
taxonomy: single-context (JTMS/LTMS) versus multi-context (ATMS), the reasoner↔reason-maintenance
interface, and multi-agent TMS variants (Mason & Johnson's DATMS; Bridgeland & Huhns' distributed
TMS) — the last of these is the only multi-agent lineage found, and it is second-hand
encyclopedia-level evidence, so it is carried at low confidence.

**Flagged analogy (editorial, not sourced as a lineage):** conflict-driven clause learning in
modern SAT solvers shares the shape "derive a conflict set from the dependency/antecedent
records of the violated clause, then record a blocking clause and retract at the responsible
choice rather than the most recent one" — a nogood learnt is exactly an ATMS nogood. The two
traditions were developed separately (TMS from truth maintenance in problem solvers, CDCL from
DPLL), so this is presented as a structural parallel for intuition, **not** as a citation-backed
ancestry claim.

## Key concepts glossary

- **truth maintenance system (TMS) / reason maintenance** — a knowledge-representation
  subsystem that records, for every *derived* datum, the reasons (justifications) it depends on,
  and re-evaluates belief when base facts (assumptions) change; the reasoner and the TMS
  communicate over an interface (the reasoner supplies inferences and the current assumptions;
  the TMS answers belief/consistency questions).
- **base fact / premise / assumption** — an input belief with no justification (a premise) or a
  belief deliberately *assumed* (an assumption) rather than derived; premises cannot be retracted
  in a JTMS and are the only things an ATMS label can be built from.
- **derived fact / datum / node** — a belief whose belief-state is a function of its
  justifications; TMSs exist because derived facts may need retraction without re-running the
  whole reasoner (the TMS is "an intelligent cache").
- **justification** — the record of one way a datum can be derived from immediately preceding
  antecedents (Horn clause in the ATMS; in a JTMS, an in-list plus an out-list). Justifications
  do not change when the underlying assumptions change.
- **SL justification (support list)** — antecedent nodes that must be IN for the consequent to
  be IN; the monotone part.
- **CP justification (conditional proof)** — a non-monotonic reason ("in unless this is OUT");
  emulated in a JTMS by equivalent support-list justifications requiring continued validity
  checks — Petrie reports this as a significant disadvantage, and it is what makes JTMS support
  non-monotonic and well-foundedness non-trivial.
- **IN / OUT status** — per node: IN iff it has at least one valid justification, OUT otherwise.
  A **valid** justification has all in-list nodes IN and all out-list nodes OUT.
- **well-founded support** — the requirement that the IN/OUT assignment be grounded: no node may
  be IN only because of a cycle of beliefs that depend on it ("no node is in its own believed
  repercussions"). Doyle's original algorithm did not guarantee termination; well-foundedness is
  the property a test asserts.
- **dependency network / dependency record** — the graph of nodes and justifications/arcs, i.e.
  the stored provenance of every derived fact.
- **dependency-directed backtracking (DDB)** — contradiction handling that retracts a **choice
  that actually caused** the inconsistency rather than the most recent choice (avoiding both
  futile state switches and rediscovering known contradictions), using the dependency records and
  previously recorded **nogoods**. Contrast **chronological backtracking**, which simply undoes
  the latest decision.
- **nogood / conflict set** — a set of choices/assumptions that cannot consistently hold
  together. Recorded so the same contradiction is not rediscovered; in the ATMS it is the
  `nogood` database; in Reiter's diagnosis theory the same object is a **conflict set**. A
  nogood is **minimal** if none of its proper subsets is a nogood.
- **alternative set / culprit** — the domain-specific set of choices the DDB machinery may
  retract to resolve a conflict; Petrie's revision makes this domain-guided rather than
  domain-independent ("minimal revision").
- **single-context vs multi-context TMS** — JTMS/LTMS maintain one consistent current state and
  switch it on contradiction; the ATMS holds all consistent contexts at once and never switches.
- **LTMS (logic TMS)** — nodes labelled `TRUE` / `FALSE` / `UNKNOWN`; justifications are
  disjunctive clauses; maintenance is **unit (Boolean constraint) propagation**: a *unit open*
  clause is satisfied by labelling its unknown node with its sign, a *violated* clause signals a
  contradiction, other cases allow no inference. Monotone (assumptions are added/removed, labels
  recomputed) and **incomplete** relative to full resolution.
- **ATMS assumption / environment** — an assumption is a node presumed true absent contrary
  evidence; an **environment** is a *set* of assumptions (a conjunction), and a node *holds* in an
  environment if it is propositionally derivable from that environment plus the justifications.
- **inconsistent environment / nogood** (ATMS) — an environment from which `false` is derivable;
  minimal nogoods are the only ones worth storing (a superset of a nogood is a nogood).
- **context** — an environment's assumptions plus every node derivable from them; every context
  has at least one **characterizing environment** (a set of assumptions from which every node of
  the context is derivable).
- **label (ATMS)** — the set of environments attached to a node, satisfying the four properties:
  **consistent** (no environment is a nogood), **sound** (the node really holds in each),
  **complete** (every consistent environment in which it holds is a superset of some label
  environment), **minimal** (no label environment subsumes another). Context membership is then a
  direct **subset test**; an empty label means "not derivable from any consistent set of
  assumptions". Four derived sets follow: `true` (holds in the empty environment, grows
  monotonically), `in` (some non-empty environment — grows non-monotonically as contexts are
  found inconsistent), `out` (empty label), `false`.
- **minimal support clauses / prime implicates** — the Boolean-algebra reading of an ATMS label:
  a node's minimal supports are the minimal support clauses of the clause set, and generating
  them is equivalent to generating prime implicates — the exponential result's home.
- **label update** — the incremental ATMS operation when a new justification arrives: compute the
  antecedent environments, intersect, remove nogood/superseded environments, propagate to
  consequents. Deciding whether this yields a *consistent* environment, or one not subsumed by
  the existing label, is NP-complete.
- **justification correctness sensitivity** — de Kleer's warning: omitting an antecedent makes
  labels **too general** (nodes hold in contexts they should not; contexts wrongly marked
  inconsistent; exhaustivity violated), adding a spurious antecedent makes labels **too
  specific** (nodes missing from contexts where they belong; contexts wrongly marked consistent).
  Unlike ordinary inference rules, "adding arbitrary antecedents causes serious problems".
- **retraction cost asymmetry** — in the ATMS, retracting a justification is done by conjoining it
  with a defeasibility assumption and contradicting that assumption; *direct* retraction requires
  invalidating and recomputing all recursive consequents, and if a nogood must be removed, every
  label in the database is potentially affected.
- **minimal hitting set / minimal diagnosis** — Reiter's reformulation of diagnosis: a diagnosis is
  a minimal hitting set of the collection of (minimal) conflict sets. This is the candidate-cause
  counterpart of a retraction cut: TMSs compute *what to retract*, hitting sets compute *what
  might be at fault*.
- **suppress truth maintenance** — a production triplestore flag that skips entailment maintenance
  for an operation, explicitly permitting an inconsistent state that a later closure recomputes.
- **derived-projection discipline** — the adopter-side rule this run needs: a label / justification
  / nogood is a derived, rebuildable artifact (a record about existing states), never a second
  source of truth.

## Implementation guide

1. **PICK THE FAMILY BY CONTEXT COUNT, NOT BY PEDIGREE.** One current consistent state that
   switches on contradiction → JTMS/LTMS shape. Several mutually contradictory states held at
   once → ATMS labels. Gnosis-shaped engines almost always want the first in the write path and
   may want the second on a report/diagnosis surface, because the ATMS price is paid per
   assumption. If the engine needs "which dependents must be re-derived and why", that is a
   single-context question; if it needs "under which combinations of assumptions would this
   summary still hold", that is an ATMS question.
2. **MAKE THE JUSTIFICATION A FIRST-CLASS RECORD, NOT DECORATION.** Store, alongside every derived
   datum, the antecedent set(s) that justify it, in the shape Blazegraph ships in production:
   inferred artifacts marked as inferred (versus explicit/axiomatic), with **proof chains in a
   justifications index**. Without the record there is no exact cut — a store that lacks
   dependencies "must be completely rerun to ensure consistency when new data is added"
   (Provan). For Gnosis this is the missing piece next to the existing propagators: the
   `FRESH | STALE | RESOLVED | BROKEN` reference states describe *what* a reference is, the
   justification record supplies *why* it is stale and therefore what may be retracted exactly.
3. **PIN THE SEMANTICS WITH THE FOUR LABEL CRITERIA — AND TEST THEM.** Consistency, soundness,
   completeness, minimality are the acceptance conditions for any label/status structure; they
   are stated over *sets*, so a test can assert them by set operations only (subsets, membership,
   empty label). State explicitly which of the four the implementation guarantees and which it
   deliberately weakens (e.g. a capped/minimal-only approximation must be labelled as such, not
   silently substituted).
4. **SEPARATE "MAINTAIN" FROM "BACKTRACK".** Maintenance is deterministic propagation over
   records: on a change, retract exactly the datums that lose support and nothing else.
   Contradiction handling is a separate, domain-guided step: compute the **nogood** (conflict set)
   from the invariant's justifications, then choose a **culprit** to retract. Doyle's
   domain-independent "minimal revision" was shown insufficient (Petrie) — the culprit choice
   needs domain knowledge, and the recorded alternatives (a set of choices, not one) are the
   honest output to persist.
5. **CANDIDATE CAUSES COME FROM HITTING SETS, NOT FROM THE TMS.** When several things could be at
   fault, a TMS gives the conflict sets; Reiter's result turns them into candidate causes as
   **minimal hitting sets**. That is the correct classical shape for a consistency report: list
   the conflict sets (nogoods) and the minimal culprit combinations, rather than one arbitrary
   retraction. GDE is the worked precedent (diagnosis as minimal sets of violated assumptions
   plus measurement selection).
6. **BOUND THE ASSUMPTION COUNT, NOT JUST THE FAN-OUT.** The exponential is in the number of
   *assumptions*, so the cap that matters is "how many assumptions may one label range over" —
   and the answer must be recorded, because ATMS labels are exponential in almost all Boolean
   cases (Provan's parity example: an n-literal parity problem needs 2^(n-1) minimal supports
   while its satisfiability is decidable in linear time). Also record that generating a minimal
   expression is NP-hard, that the two label-update decisions are NP-complete, and that
   incremental label update is exponential in the worst case. A capped, truncated label set is
   legitimate only if the truncation is recorded and the completeness claim is dropped
   accordingly.
7. **AVOID THE TWO KNOWN COST TRAPS IN THE WRITE PATH.** (a) Do not implement *direct*
   justification retraction (invalidate-and-recompute all recursive consequents; if a nogood must
   be dropped, every label may change) — use the defeasibility-assumption trick or a rebuild
   pass. (b) Do not run label maintenance inside a per-mutation critical section when the
   assumption set is large: production experience (Blazegraph) is "fast for small updates, very
   expensive for large ones", and the mitigation is an explicit closure/rebuild path — never a
   silent suppression of maintenance (suppression is allowed only with a documented inconsistent
   window and a scheduled recomputation).
8. **ENUMERATE THE FAIL-STATES A TEST CAN DERIVE FROM THE SOURCES.** (i) a datum believed with no
   valid justification (IN without support); (ii) a datum whose support is a cycle — not
   well-founded (no node in its own believed repercussions); (iii) a label containing an
   environment from which `false` is derivable (consistency violation); (iv) a label missing a
   consistent environment that derives the datum, or containing a superset of another label
   environment (completeness / minimality violation); (v) an empty label treated as "believed in
   some context" (empty label means not derivable from any consistent set of assumptions);
   (vi) a circular pair of justifications treated as support (the ATMS handles `a→b, b→a` with
   both labels empty — a JTMS must enforce well-foundedness instead); (vii) failure to converge /
   termination failure when non-monotonic (out-list) justifications are used — the historical
   JTMS algorithm is not guaranteed to terminate; (viii) a justification with too few antecedents
   (labels too general, contexts wrongly inconsistent, exhaustivity violated) or too many
   (labels too specific, contexts wrongly consistent); (ix) a contradiction resolved by rolling
   back the most recent change instead of the responsible one (chronological instead of
   dependency-directed); (x) the same contradiction rediscovered because the nogood was not
   recorded; (xi) an entailment left behind after its support was removed (the documented
   suppression failure mode); (xii) a retraction that removes more than the datums that lost
   support ("exactly the result desired from a contradiction — no more, no less"); (xiii) a
   premise or contradiction reported as retractable (in a JTMS they cannot be retracted).
9. **PLACEMENT.** Monotone, single-context maintenance (statuses, revision/justification records,
   unit-propagation-style closure) belongs in or beside the write path because it is bounded by
   the size of the dependency record and the changed cone. Multi-context ATMS labelling,
   minimal-expression computation and direct retraction belong in a background re-derivation pass
   or an on-demand consistency/diagnosis report, behind a deterministic prefilter, with the
   assumption cap and truncation recorded in the report itself.
10. **DO NOT LET TMS ABSORB THE OTHER ROWS' JOBS.** A TMS decides belief status and the
    justification-based cut; it does not score candidates, rank rewrites, estimate confidence or
    call a model (that is T8/T9/T10's territory), does not define *what* a rational store should
    believe (T12's AGM vocabulary), and does not by itself give the cheap incremental computation
    of T13–T16. Cite it for the justification/assumption machinery, and cite T13–T16 for the
    scaling story.
11. **PROPERTY-REGISTER HOOKS.** Register rows should assert: IN iff at least one valid
    justification (and never otherwise); every stored label environment is consistent, and the
    label is sound, minimal, and complete with respect to the stored justifications (or the
    weakened variant is named); retracting a justification removes exactly the consequents that
    lose support, computed from the dependency record, and is idempotent; a nogood is never
    silently traversed (no datum is believed in an environment that is a superset of a nogood);
    a derived label/justification is rebuildable from explicit state and is never treated as a
    second source of truth; suppression of maintenance, if exposed at all, is explicit, bounded
    and followed by recomputation.
12. **TERMINOLOGY FOR THE SPEC.** Adopt the literature's words with their meanings: *assumption*,
    *premise*, *justification* (SL/CP), *IN/OUT*, *well-founded*, *nogood / conflict set*,
    *environment*, *context*, *label* (consistent/sound/complete/minimal), *minimal support*,
    *dependency-directed backtracking*, *culprit / alternative set*, *minimal hitting set*. Avoid
    "propagation cut" (project shorthand) and avoid "decision model" (T8's pin) for anything here.

## Per-project application notes

**Gnosis** (production graph/vector engine — Rust, local-first, headless backend; owns the
document store, knowledge graph, fact/citation tracking, consistency enforcement and the
RAG/agent-memory stack; reference states `FRESH | STALE | RESOLVED | BROKEN`): this row is
Gnosis's native vocabulary. Its three propagators are already a single-context TMS in disguise —
a fact value change invalidates every dependent (antecedent retracted → consequent OUT), a
link/embed whose target is missing/archived is a broken justification, and a community summary is
a *derived projection* with its members as antecedents (member change → label loses an
environment → summary `STALE` until re-derived). Comply: (a) record justifications (proof chains)
for derived artifacts next to the reference states so retraction is exact rather than "mark
everything downstream stale"; (b) implement the cheap monotone JTMS/LTMS-shaped pass in the write
path and keep ATMS-style multi-context labelling and minimal-environment sets behind an
assumption cap on a report surface; (c) never let a label, nogood or derivation index become a
second source of truth (§4.2.7.2) — indexes are derived and rebuildable, so a label must be
rebuildable from explicit facts plus justifications; (d) no MCP/GUI surface exists here, so the
justification output is stored evidence/report data, never a UI affordance; (e) the manual
override (§4.2.8) is exactly the "culprit declared by a user/agent" path — a declared status
change must also record its justification so later retraction stays sound.

**Astrographer** (Electron shell, front-end for Gnosis, graphical RAG engine + document
store/wiki, enforces consistency across cross-linked documents and data embeds): the shell is
where a TMS's explanatory payload becomes user value — "why is this STALE?" is a justification
view, and "what else must change?" is the conflict/culprit report. Comply: render the
justification record (the reasons, the affected dependents, the unresolved conflict sets) on both
the GUI and the MCP surface with D4 parity; never present a retraction as an unexplained state
flip; never let the shell's cached document graph become the authority for the label (Gnosis owns
it); and when the user overrides a state, submit the justification with it so the engine's
records stay complete.

**Zodiac** (backend/remote companion to Astrographer; graphical RAG engine + web crawlers
replying with pre-graphed, vector-embedded crawled data; optional bridge per D2): crawled data is
the textbook case for assumptions — a crawler epoch/source is an assumption, and every derived
graph/embedding is a datum justified by it. Comply: model crawl-source identity as the assumption
so a re-crawl or a vanished source retracts exactly the derived data that depended on it; keep the
label machinery on the remote side (a hosted/remote component is never required for core
function); if it ever exposes freshness, it should expose *which source assumption* a datum
depends on rather than a bare timestamp.

**Solomon-Protocol** (decentralized peer-network search across Zodiac/Astral/Astrographer
instances): the multi-context and multi-agent TMS lineage (Mason & Johnson's DATMS, Bridgeland &
Huhns' distributed TMS — encyclopedia-level evidence, low confidence) is the nearest classical
precedent for reasoning across several peers at once. Comply: treat each peer as its own context
with its own assumption set; never present a peer-local label or retraction as global truth;
record where a cross-instance result's justifications come from, since a remote peer's
justification vocabulary is not guaranteed to be yours; and note that search across peers is not
a TMS problem — only the *consistency/maintenance* of a federated result set is.

**Familiar** (local-first "smart assistant" agent harness; standalone assistant core with
conversation, task state and memory, orchestrating suite tools via MCP/events; D2): agent memory
is the classic TMS application. Comply: store a justification with every memory it derives
(from conversation, from Astrographer retrieval, from a tool result), so a corrected or
superseded fact retracts exactly the memories that depended on it instead of forcing a
re-summarisation of everything; keep the maintenance pass local (no cloud); treat "unknown" as a
first-class LTMS-style label rather than guessing; and if a contradiction arises (two memories
mutually exclusive), record the conflict set and surface the culprit choice to the user rather
than silently dropping one.

**Firmament** (planned backend/remote tool; secure bridge to local Astral/Astrographer
instances): a boundary concern only. Comply: if justifications, conflict sets or labels cross the
bridge, they must be part of the declared request/response contract with a versioned schema —
a bridge that forwards derived state while dropping its dependency records silently makes the
far side's retraction unsound; the bridge must not re-interpret a label or a nogood (it has no
authority to decide consistency); and any "suppress maintenance" style option must be explicit
and rejected by default.

**Emerald** (planned web development app for building pages/apps in the Provident framework;
Astral's design studio, with plugin building/customisation gated on Cordis): built pages are
derived artifacts over source graph nodes, so a TMS-shaped dependency record answers "which
regions of which pages are invalid after this edit" exactly. Comply: keep the record at the graph
level (which source nodes justify which page regions), prefer the cheap content-keyed
invalidation of the T16/T13 rows for the bulk of it, and reserve conflict-set/culprit reporting
for genuine disagreements (e.g. two plugins claiming the same node); when Emerald edits an
existing Astral page it must not silently drop the page's justification record on the way out.

**Astral** (planned locally-runnable webhost for internal network use; receives documentation as
Provident graphs pushed by Astrographer, gives other apps a stable local address): a host that
caches or derives (index pages, navigation, rendered snapshots) gains exact invalidation from
justification records — and loses soundness if it keeps only the derived output. Comply: store
the justification alongside any derived hosting artifact, retract exactly the invalidated
artifacts on a push, keep everything local (D2), and never publish a page whose dependencies were
dropped by an upstream suppression window before recomputation completes.

**Cross-suite rule for all eight:** use TMS vocabulary — *justification*, *assumption/environment*,
*label*, *nogood / conflict set*, *dependency-directed backtracking*, *culprit* — whenever the
suite describes "which derived things lose support and why"; state which family is meant
(single-context JTMS/LTMS versus multi-context ATMS) in every occurrence; never call this
machinery a decision model (T8's pin) or a belief-revision algorithm (T12's vocabulary); and pair
every claim about the classical cut with the modern scaling answer from T13–T16.

## Sources

- Stallman & Sussman, *Forward Reasoning and Dependency-Directed Backtracking in a System for
  Computer-Aided Circuit Analysis* (MIT AI Memo AIM-328 / Artificial Intelligence 9(2), 1977) —
  https://dspace.mit.edu/handle/1721.1/6255?show=full
- Doyle, *A Truth Maintenance System* (MIT AI-TR-419; Artificial Intelligence 12(3):231–272, 1979)
  — https://dspace.mit.edu/handle/1721.1/5733
- de Kleer, *An Assumption-Based TMS* (Artificial Intelligence 28:127–162, 1986) —
  https://dekleer.org/Publications/An%20Assumption-Based%20TMS.pdf
- de Kleer, *Problem Solving with the ATMS* (Artificial Intelligence 28:197–224, 1986) —
  https://dekleer.org/Publications/Problem%20Solving%20with%20the%20ATMS.pdf
- de Kleer, *A General Labeling Algorithm for Assumption-Based Truth Maintenance* (AAAI-88) —
  https://dekleer.org/Publications/Corrected%20AAAI88.pdf
- de Kleer, *Dependency Directed Backtracking* (encyclopedia entry; contrasts DDB with
  chronological backtracking; gives the canonical Doyle citation range 231–272) —
  https://dekleer.org/Publications/Dependency%20directed%20backtracking.pdf
- de Kleer & Williams, *Diagnosing Multiple Faults* (GDE; corrected 2008 reprint of Artificial
  Intelligence 32(1):97–130, 1987) — https://dekleer.org/Publications/gde-2006.pdf
- Reiter, *A Theory of Diagnosis from First Principles* (Artificial Intelligence 32(1):57–95,
  1987; conflict sets and minimal hitting sets) —
  https://cs.ru.nl/~peterl/teaching/KeR/Theorist/reiteraij87.pdf
- Reiter & de Kleer, *Foundations of Assumption-Based Truth Maintenance Systems: Preliminary
  Report* (AAAI-87, pp. 183–188) —
  https://aaai.org/papers/00183-aaai87-033-foundations-of-assumption-based-truth-maintenance-systems-preliminary-report/
- Petrie, *Revised Dependency-Directed Backtracking* (AAAI-87; domain-guided DDB; records that
  alternatives to Doyle's algorithm were needed because it did not always terminate) —
  https://cdn.aaai.org/AAAI/1987/AAAI87-030.pdf
- Forbus, *Truth Maintenance Systems* (Northwestern CS-344 lecture: JTMS justifications,
  in-list/out-list, well-foundedness, DDB, problems with out-lists) —
  https://users.cs.northwestern.edu/~forbus/c44/Lectures/TMS%20Intro.pdf
- Forbus, *Logic-based Truth Maintenance Systems* (LTMS lecture: three-valued labels, disjunctive
  clause justifications, unit/Boolean constraint propagation, incompleteness) —
  https://users.cs.northwestern.edu/~forbus/c44/Lectures/ltms.pdf
- McAllester, *Truth maintenance systems* (author's own account of the 1978 AI Memo 473
  three-valued TMS/LTMS, the 1980 "An Outlook on Truth Maintenance", congruence closure, and RUP)
  — https://home.ttic.edu/~dmcallester/tms.html
- Forbus & de Kleer, *Building Problem Solvers* (MIT Press, 1993; standard TMS textbook and
  reference implementations) — https://www.qrg.northwestern.edu/BPS/readme.html
- Provan, *The Computational Complexity of Assumption-Based Truth Maintenance Systems*
  (UBC TR 88-11, 1988: labels exponential in the number of assumptions; minimal-expression
  generation NP-hard; incremental label update exponential worst case) —
  https://www.cs.ubc.ca/sites/default/files/tr/1988/TR-88-11.pdf
- Furuya & Miyano, *NP-complete Problems on Label Updating Calculation in ATMS* (Bulletin of
  Informatics and Cybernetics 25(1/2):1–5, 1991) —
  https://catalog.lib.kyushu-u.ac.jp/opac_download_md/3146/rifis-tr-39.pdf
- Blazegraph, *Inference and Truth Maintenance* (production triplestore: entailments vs explicit
  statements, proof chains in a justifications index, retraction on delete, bulk-load cost,
  `suppressTruthMaintenance`, `CREATE/DROP ENTAILMENTS`) —
  https://github.com/blazegraph/database/wiki/InferenceAndTruthMaintenance
- Ren & Pan, *Optimising Ontology Stream Reasoning with Truth Maintenance System* (CIKM 2011;
  TMS-wrapped EL++ stream reasoner, memory optimisation, DRed comparison) —
  http://knowledge-representation.org/j.z.pan/pub/RePa2011.pdf
- *Reason maintenance (truth maintenance system)* — overview, taxonomy of single-context versus
  multi-context TMS, multi-agent TMS (DATMS; Bridgeland & Huhns), reference list —
  https://en.wikipedia.org/wiki/Truth_maintenance_system
- Shapiro, *Belief Revision and Truth Maintenance Systems: An Overview and a Proposal* (the
  boundary between reason maintenance and AGM belief revision) —
  https://cse.buffalo.edu/~shapiro/Papers/br-overview.pdf
- de Kleer, *A Perspective on Assumption-Based Truth Maintenance* —
  https://www.dekleer.org/Publications/A%20Perspective%20on%20Assumption-based%20truth%20maintenance.pdf
- *An Algebraic Foundation for Truth Maintenance* (IJCAI-87) —
  https://www.ijcai.org/Proceedings/87-2/Papers/082.pdf
- *Conflict-driven clause learning* (cited only for the flagged structural analogy in the
  state-of-the-art section) — https://en.wikipedia.org/wiki/Conflict_Driven_Clause_Learning

## Completeness

complete — the row's claim (TMS as the classical propagation cut) is verified and delivered with
the three families separated by the properties that matter (contexts, monotonicity, what the cut
is, cost), the four ATMS label criteria recorded as testable acceptance conditions, the full
classical citation chain pinned (Stallman & Sussman 1977 → Doyle 1979 → McAllester 1978/1980
LTMS/RUP → de Kleer 1986 ATMS → Reiter & de Kleer 1987 foundations → de Kleer & Williams 1987 GDE
→ Reiter 1987 conflict sets/hitting sets → Petrie 1987 revised DDB → Provan 1988 and Furuya &
Miyano 1991 complexity → Forbus & de Kleer 1993 textbook), and the scaling verdict grounded in
primary complexity results plus production evidence (Blazegraph's justifications index and its
documented suppression/inconsistency and bulk-load cost; Ren & Pan 2011 as the most recent
research-shaped use). One recorded amendment to the row title: "propagation cut" is this
project's editorial gloss, not a source term — the sources' own vocabulary is carried for the
spec. Two limits are carried explicitly rather than smoothed over: (a) the multi-agent TMS
lineage (DATMS, distributed TMS) rests on encyclopedia-level evidence only (low confidence), and
(b) the CDCL parallel is flagged as an editorial analogy, not a documented lineage. Citation
discrepancy recorded: the canonical Doyle page range is 231–272 (de Kleer's own reference list);
Wikipedia's list gives 251–272 — the canonical range is used, and the discrepancy is noted rather
than silently resolved. T11-relevant ledger claim INJ-031 (JTMS = justification-based TMS
introducing dependency-directed backtracking and justification networks; ATMS = assumption-based
TMS generalising it to labels over assumption sets) is **VERIFIED** and resolved in-line in the
summary and glossary; **0 residual injection markers**. Residual risk: the per-project notes for
Zodiac, Solomon, Emerald, Firmament, Astral and Familiar are written against the suite's planned
roles (Auspicion Suite `docs/architecture-overview.md` and `docs/integration-matrix.md`), so they
state the integration contract those projects must honor rather than observed behaviour in code
that does not exist yet. Report artifact also written to
`docs/research/2026-09-28-staleness-decision-models/notes/t11-truth-maintenance-systems-report.md`.
