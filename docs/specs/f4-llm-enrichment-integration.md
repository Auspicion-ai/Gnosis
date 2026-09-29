# F4-LLM — Automatic community / manual-enrichment pass via a harnessed LLM — FUTURE-INTEGRATION SPEC

- **Status:** **SPECULATIVE / FUTURE-INTEGRATION** (not a Gnosis-repo code unit; a
  suite-side integration surface). Drafted 2026-09-09 as the forward-looking
  complement to the F4 retrieval re-scope (`docs/specs/f4-community-summaries-review.md`,
  decision `F4-COMMUNITY-RETRIEVAL`).
- **Owner:** a later suite-integration unit (Astrographer shell, Familiar, or
  Emerald) that hosts a **harnessed LLM** (a text-generation provider with a
  controlled prompt/response contract). Gnosis itself has **no text-generation
  provider** (`EmbeddingProvider` is embed-only) and does **not** own this pass.
- ***(DOC AUDIT, 2026-09-27 — the `Status` bullet's SPECULATIVE / FUTURE-INTEGRATION reading STANDS (nothing here is a Gnosis code unit and nothing is un-parked). This dated marker records, in force, the four sentences this file carried that the engine's later landings made stale; each is superseded **in fact** and kept as the dated record: (i) *"once the shell-integration unit lands, over the wire"* (§"The integration contract") — **the wire LANDED** (`A2`, 2026-09-22: `POST /graph/communities`, `POST /graph/communities/:id/summary`, `POST /graph/entities/resolve`, `POST /graph/facts/merge`; `src/server.rs:115-121`, the bin's router `:1066-1072` on the 22-row table), so a host needs no further Gnosis unit for wire access — only the boot's transport token (`AUTH`); (ii) *"The revisit condition"'s third clause — *"If the host needs a wire surface, the shell-integration unit … must land first"* — is **obsolete for the same reason** (the shell-integration unit was itself RE-SCOPED on 2026-09-10 and its remaining items are shell-side); (iii) the authorship section's *"forward-looking"* framing — the property **LANDED** as unit **`A1`** (`Community.authorship`, the `entity_authorship` map, `Fact.authorship`, the required positional `&Authorship` on all seven surfaces; `docs/specs/authorship-provenance-spec.md`), with `InsufficientAuthority` still **RESERVED** exactly as written here; (iv) §"Authorship presentation"'s cross-reference to `docs/specs/authorship-source-review.md` — that design record is superseded in fact by `A1` and carries its own proofreader marker, so a reader should take this file's authority ordering from `docs/specs/authorship-provenance-spec.md` (the landed contract) and treat the review as the pre-landing design record. **Everything else in this file was re-verified this pass and is TRUE of the tree:** the three phases' surfaces all exist as named (`list_communities`/`get_community_context`/`get_community`, `declare_community`/`update_community_summary`, `resolve_entities`/`entity_alias_canonical`, `merge_facts`/`get_fact`, `get_query_audit_log`); `EmbeddingProvider` remains embed-only; and the reserved variants stay **RESERVED** (`EnrichmentBudgetExceeded`/FS-24 and `InsufficientAuthority` are **absent from `src/`**, grep-verified).***)***
- **Revisit condition:** a suite tool with a harnessed LLM (Familiar's light-LLM
  candidate extraction, Astrographer's shell, or Emerald) lands a text-generation
  seam and wants to drive Gnosis's enrichment surfaces automatically.

---

## What this spec asks

When a suite tool that hosts a **harnessed LLM** (Familiar, Astrographer, Emerald)
is wired to Gnosis, it should be able to run an **automatic enrichment pass** that
drives Gnosis's existing manual-override surfaces — community declaration,
entity resolution, fact merging — using the LLM to *propose* enrichments that the
engine then applies through its **authoritative manual-override** paths. The LLM
proposes; Gnosis's manual-override invariants stay authoritative.

This is the **suite-side** half of the enrichment story that the F4/F6 re-scopes
explicitly parked: LLM-generated community summaries, entity-resolution
candidates, and relationship/property enrichment. It is **not** a Gnosis-repo
code unit — it is a contract for how a harnessed-LLM host drives Gnosis's surfaces.

## The core principle: LLM proposes, Gnosis's manual override stays authoritative

Gnosis's enrichment surfaces are all **manual-override-authoritative**:

- **`declareCommunity`** (§4.2.8) — the manual summary is authoritative and never
  overwritten by an automatic computation (§4.2.8.4).
- **`resolveEntities`** (§4.2.9.1) — each call is an **authoritative overwrite**
  (decision `RESOLVE-ENTITIES-AUTHORITATIVE-OVERWRITE`): the durable alias→canonical
  map re-stabilizes to an acyclic, flat alias graph; a later manual call supersedes
  an earlier one.
- **`mergeFacts`** (§4.2.9.1) — merges duplicate facts; the canonical value + union
  of citations; `ConflictError` on conflicting values with no resolution.
- **`updateCommunitySummary`** (§4.2.8.2) — the manual summary override.

The automatic LLM pass therefore **proposes** enrichments and applies them **as if
they were manual declarations** — through the same authoritative-override paths.
The engine cannot tell (and must not need to tell) whether a declaration came from
a human or an LLM host; both are "manual" in the §4.2.8.4 sense (neither is an
automatic computation *inside* the engine). This preserves the invariant by
construction: the LLM host is a *caller*, not an engine-internal automatic pass.

## Authorship presentation (**LANDED** as unit `A1`; decision `AUTHORSHIP-SOURCE-PROPERTY`)

Each enrichment call the host makes (`declareCommunity`/`updateCommunitySummary`/
`resolveEntities`/`mergeFacts`) presents an **authorship provenance**
`{source: LlmHost, authority: LlmHost}` (per-call, like `requester`); the engine
persists it on the record (`Community.authorship`, a new `entity_authorship` map
keyed by canonical, `Fact.authorship`). A future **opt-in engine lock**
(default-OFF) enforces `authority(new) >= authority(prior)` and would reject an
LLM-host override of a human's higher-authority declaration with
`InsufficientAuthority` (RESERVED until the lock lands). This **refines — not
changes** — the §4.2.8.4 invariant: the LLM host is still a manual caller, but a
lower-authority one. The authority ordering is `System < Agent < LlmHost <
HumanJunior < HumanSenior`; `source` is the attribution dimension
(`Human|Agent|LlmHost|System`). **The landed authority is
`docs/specs/authorship-provenance-spec.md`** (unit `A1`, 2026-09-22 — the seven
carriers and the required positional `&Authorship`); `docs/specs/authorship-source-review.md`
is the pre-landing design record and carries its own supersession marker. See both.

## The integration contract (what the harnessed-LLM host does)

A suite tool with a harnessed LLM drives Gnosis's surfaces over the existing
`RagStore` API **or over the wire — which has LANDED** (`A2`'s four enrichment
routes, `src/server.rs:115-121`; the `RagStore`-shaped API remains the lib path
and the two are D4-parity siblings, not alternatives-in-waiting). The pass has
three phases:

### Phase 1 — Community enrichment (the F4 forward path)

1. The host reads the wiki's communities via `listCommunities` + `getCommunityContext`
   (the F4 retrieval accessor) to see what already exists.
2. The host's harnessed LLM **proposes** a community summary for a node set (or a
   new community declaration) from the member node values/snippets.
3. The host applies it via **`declareCommunity`** (new community) or
   **`updateCommunitySummary`** (refresh an existing manual summary) — the
   authoritative manual-override paths.
4. **Guardrail:** the LLM host must NOT call any engine-internal automatic pass
   (there is none); it is a caller. The engine's §4.2.8.4 invariant is preserved
   because the LLM host is a manual caller, not an engine computation.

### Phase 2 — Entity resolution (the graph-enrichments SHOULD)

1. The host's LLM proposes that two `fact`/entity nodes refer to the same
   real-world object (e.g. "license" vs "licence").
2. The host applies it via **`resolveEntities`** — the authoritative-overwrite
   path (decision `RESOLVE-ENTITIES-AUTHORITATIVE-OVERWRITE`): the chosen canonical
   becomes the root, aliases point directly to it, no residual alias, no cycle.
3. **Guardrail:** the LLM host must present a *complete* `entityIds` set + a
   `canonicalId`; the engine validates (empty → `ValidationError`, canonical not in
   set → `ValidationError`, unknown doc → `DocumentNotFound`). The host should
   re-read `entityAliasCanonical` after to confirm convergence.

### Phase 3 — Fact merging (dedup)

1. The host's LLM proposes that two `fact` keys are duplicates.
2. The host applies it via **`mergeFacts`** — the union-citations + canonical-value
   path. A merge with conflicting values and no resolution → `ConflictError`; the
   host must supply a resolution (a canonical value) or skip.

## The harnessed-LLM contract (what the host must provide)

The host's LLM must be **harnessed** — a controlled prompt/response contract, not a
free-form call. The spec pins the minimum:

- **A text-generation provider** with a defined request/response schema (the
  engine's `EmbeddingProvider` is embed-only and does NOT provide this; the host
  owns it).
- **A prompt template** per enrichment type (community-summary, entity-resolution,
  fact-merge) that takes the relevant Gnosis data (member node values, fact values,
  entity keys) and returns a **structured proposal** (JSON) the host can validate
  before applying.
- **A validation gate** in the host: the LLM's proposal must be schema-checked and
  the resulting Gnosis call must be legal (non-empty sets, canonical ∈ set, etc.)
  before it reaches the engine — the engine's `ValidationError`/`ConflictError`
  fail-states are the backstop, not the primary check.
- **A budget** (D2 cost/latency): the pass is ingestion-time and LLM-heavy; the
  host must budget token cost and latency. This is where the parked
  `EnrichmentBudgetExceeded` (FS-24) *would* become a real fail-state — but only in
  the host, not the engine (the engine keeps FS-24 RESERVED).

## What Gnosis provides (the surfaces the host drives)

- `listCommunities` / `getCommunityContext` (F4) / `getCommunity` — read the
  current community state.
- `declareCommunity` / `updateCommunitySummary` — apply community enrichments
  (authoritative manual override).
- `resolveEntities` / `entityAliasCanonical` — apply entity-resolution enrichments
  (authoritative overwrite).
- `mergeFacts` / `getFact` — apply fact-merge enrichments (union citations).
- `getQueryAuditLog` (§4.3.4) — the host can use the audit log to see what queries
  have been run (for enrichment targeting), though the F6 harness re-runs
  `rag_query` for quality measurement.

## The deterministic STUB proposer — the in-repo e2e vehicle (this contract is NOT it)

For **testing** Gnosis's corpus-input → graph → enrichment path without an LLM, the
proposal step can be a **deterministic stub caller**: a test-side (or tooling-side)
driver that emits a `Graph` for `POST /documents` and then the four enrichment calls
with pinned, non-LLM inputs, asserting the engine's own invariants (community state
transitions, resolution overwrite, fact merge/conflict, per-action authorship, and a
retrieval read that reflects the ingested corpus).

- **It needs no engine change, no text-generation provider and no new Gnosis unit** —
  it is the same caller-shaped path this contract describes, with a stub in the
  proposer's seat, which is precisely why the manual-override invariant tolerates it
  (the engine cannot tell a stub from an LLM host, and must not need to).
- **It does NOT satisfy this contract.** This file's contract is about a *harnessed
  LLM*: its prompt templates, its schema-checked structured proposals, its validation
  gate and its budget. A stub asserts the **engine half** (proposal → apply →
  invariants → retrieval), never the host half.
- **Consequence for planning:** a corpus-enrichment e2e is **not blocked on F4-LLM.**
  Blocking on this file would be a category error — the engine path is landed and
  stub-drivable today; only the *real proposer* waits on a suite tool.

## What is explicitly OUT of scope (belted)

- **Not a Gnosis-repo code unit.** Gnosis does not add a text-generation provider,
  an automatic enrichment pass, or a `derived_summary` field. The engine's
  enrichment surfaces stay manual-override-authoritative; the LLM host is a caller.
- **No hierarchical community detection / global retrieval / full GraphRAG
  pipeline** — stays parked for D2 cost/latency (§7.5).
- **No `EnrichmentBudgetExceeded` (FS-24) in the engine** — stays RESERVED; the
  budget lives in the host.
- **No change to `re_derive_community` semantics** — stays "clear the STALE flag";
  the LLM host refreshes a summary via `updateCommunitySummary`, not re-derive.

## D1–D4 compliance

- **D1 (AGPL-3.0):** the enrichment algorithms (entity resolution, relationship
  enrichment, denoising) are well-known; the LLM host is a suite tool. No blocker.
- **D2 (local-first):** the harnessed LLM runs locally (Familiar's light-LLM,
  Astrographer's shell, Emerald); the pass is budgeted against ingestion latency
  and token cost. The community-summarization pass is the heaviest and least
  D2-friendly — the host must scope it (lazy, per-community, budgeted).
- **D3 (interconnection):** enrichment done once in the LLM host benefits the whole
  suite — Zodiac enriches its pre-graphs, Astrographer/Familiar consume enriched
  graphs. This is a clean D3 crossover.
- **D4 (MCP-GUI parity):** any enrichment feature must be reachable through both
  the GUI and the MCP surface. **The engine half of that obligation is already
  exercised:** the shell consumes the four enrichment routes (`A2`'s D4 panes +
  `POST /graph/…`; `docs/specs/engine-wire-contract.md`'s consumer appendices), so
  this is a *landed precedent* rather than a forward projection. For Astrographer
  the remaining MCP-side work is the propose-and-apply tooling (e.g. a
  `resolve_entities` / `enrich_graph` tool) over the routes that exist; for Zodiac,
  whatever its §4.5 set gains. *(The two sentences that named Zodiac's and the
  shell's future tool sets as if unbuilt are this paragraph's dated record.)*
  Enrichment is **not** a security-configuration feature, so it is **not** a D4
  carve-out — it must be exposed on both surfaces.

## Revisit condition / how this unparks

This spec is **SPECULATIVE** until a suite tool with a harnessed LLM (Familiar,
Astrographer, or Emerald) lands a text-generation seam and wants to drive Gnosis's
enrichment surfaces. When that happens:

1. The host tool authors its own integration spec (its prompt templates, its
   validation gate, its budget) referencing this contract.
2. Gnosis's surfaces are already in place (the manual-override paths + the F4
   `getCommunityContext` retrieval accessor); no engine change is required.
3. **Wire access is already available and needs no further Gnosis unit** (this
   clause read *"the shell-integration unit … must land first so the host can drive
   Gnosis over the wire"*; the four enrichment routes landed with `A2` on
   2026-09-22 — `src/server.rs:115-121` — and the boot's transport token is the
   only prerequisite, per `AUTH`). The **shell-side** remainder is the consumer
   half (a fetch-based SSE client and the TLS/bind policy), which is the shell's
   own work and no longer gates this contract.

## Cross-references

- `docs/specs/f4-community-summaries-review.md` + decision `F4-COMMUNITY-RETRIEVAL`
  (the F4 retrieval re-scope this spec complements).
- `docs/specs/6-f6-eval-review.md` + decision `F6-EVAL-RE-SCOPED` (the precedent:
  LLM-judge/answer-generation is suite-side, not Gnosis).
- `docs/research/2026-09-08-graph-rag-when-vectors/reports/graph-enrichments.md`
  (the enrichment SHOULD: entity resolution over `fact` nodes, relationship/property
  enrichment, community summaries parked).
- `docs/specs/gnosis.md` §4.2.8 (community model + manual-override invariant),
  §4.2.9 (entity resolution / dedup / graph enrichment), §4.4.3 (staleness),
  §7.5 (F4), §7.6 (F5).
- `docs/decisions.md` `RESOLVE-ENTITIES-AUTHORITATIVE-OVERWRITE`,
  `RESERVED-ERRVARIANTS-DISCIPLINE`, `AUTHORSHIP-SOURCE-PROPERTY`.
- `docs/specs/authorship-provenance-spec.md` (unit `A1`, LANDED) — the authorship
  carriers this contract presents per call; `docs/specs/a2-override-routes-spec.md`
  (unit `A2`, LANDED) — the four enrichment routes this contract's phases drive.
- `docs/specs/engine-wire-contract.md` §14 (the consumer appendices the shell uses
  to drive those routes).
