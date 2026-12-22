# Wiki compilation settings — gate-1 proposal review (docs-only)

*(Gate-1 proposal review. **No code, no route, no `src/`, no `tests/` in this
branch.** This is the Auspicion Suite's *proposal-review gate* artifact
(`AGENTS.md` §Process gates 1–2): it records a refusal in terms, proposes one
additive record family behind that refusal, and specifies the **process** by
which a consumer adds a wiki-specific compilation setting. It is the `D-xx`
input for the user's ruling; nothing here is in force until it is.)*

## 0. Status block

| field | value |
| --- | --- |
| document | gate-1 proposal review — *wiki-specific custom compilation settings for docs* |
| branch | `spec/wiki-compilation-settings`, off `main` @ `20ffcd6` (local, **not pushed**) |
| date | 2026-12-22 |
| shape | docs-only; the justified zero-row `PBT-GATE-MANDATORY` exemption (`engine-wire-contract.md` §14.1's precedent). No red set is owed by **this** branch; the engine unit this review would authorize owes its own (§11). |
| trigger (a) | inbound **`FR-GNOSIS-01`** — Emerald asks Gnosis to compile a stored `emerald-code-graph/1` document graph to text |
| trigger (b) | the user's ruling on that ask: **Option 0 — *"Take 0 for now"*** — the engine adds **no** document→bytes compiler |
| trigger (c) | the user's follow-on ask: *"a process for adding wiki-specific custom compilation settings for docs"* |
| proposed verdict | **PROCEED — with the refusal recorded first** (§3), one additive opaque record family (§4–§5), and a seven-step process (§8) |
| what this branch lands | this file; two `docs/decisions.md` rows (§Appendix A, one of them marked *pending the user's gate-1 approval*); one `docs/HANDOFF.md` consumer notice (§Appendix B) |
| what this branch does **not** land | any route, any wire code, any `StoreError` variant, any `/changes` kind, any `src/` byte, any test |
| census **in this branch** | **nothing moves** (§6 states the figures an approved engine unit *would* move, so the next unit cannot re-derive them by accident) |
| census **on approval** | rows 41 → **44**, distinct paths 35 → **37**, live `router()` 36 → **38**, non-exempt AUTH 40 → **43**; `ENGINE_ENDPOINTS` 11, §11 codes 24, `StoreError` 24, `/changes` kinds 21, `BATCH_METHODS` 8, `INIT_CONSTRAINTS` 7, `registrySchemaVersion` 3 **unmoved** |
| gate state | **GATE 1 OPEN.** Awaiting the user's rulings on **D-1 … D-6** (§10). No code is authorized; the spec gate is not open; no TDD stage has started. |
| authority | `docs/specs/gnosis.md` §4.1.1/§4.1.3, §4.2.1–§4.2.5, §4.2.7.2, §4.2.8, §4.9.2, §5.5; `docs/specs/engine-wire-contract.md` §14.1, §14.2 row 2, §14.11, §14.11.1, §4.6/§4.7, §11; `docs/decisions.md` `GNOSIS-OWNS-ITS-CONTRACT`, `ONTOLOGY-SHOULD-HAVE-U2-LANDED`; `docs/specs/ontology-surface-spec.md` §3.4 |

**One-sentence summary.** The engine refuses to compile anything, and buys its
refusal credibility by instead **storing** the consumer's compilation settings
as an opaque, wiki-scoped, byte-faithful blob it never reads, never validates
for meaning, and never defaults — so that a per-wiki compilation policy has a
single source of truth without the engine learning a single consumer schema.

---

## 1. The problem

**1.1 The ask.** Emerald filed **`FR-GNOSIS-01`**: given a document graph
stored under the consumer schema `emerald-code-graph/1`, emit the corresponding
text. The FR is a *compilation* ask — it is about turning the stored graph back
into the document a human reads, under a schema Emerald owns.

**1.2 Two independent passes recommended refusal.** Two read-only reviews of
the ask were run before this document — an engine-side pass (**20 findings**)
and a consumer-side pass (**16 findings**); both recommended refusal. Both
passes converge on one observation: the artifact the FR asks for is not a
graph read, it is a **second representation whose correctness is defined by a
schema that lives in another repository**. This repo's own contract has no
surface for that — `gnosis.md` §4.2.1–§4.2.3 fix the node kinds at
`content`/`fact`/`reference` and the edge kinds at
`link`/`embed`/`crosslink`/`doc-head`/`next-section`/`doc-end`/`doc-child`,
and **there is no `line` kind**; §4.2.7.2 pins that the graph owns its node and
edge structures and that anything else is a **derived, rebuildable index** over
them — never a second owner and never a second source of truth. A compile
output is neither: it cannot be rebuilt from the graph without the consumer's
schema, so the engine could never establish that it is right.

**1.3 The user ruled Option 0.** *"Take 0 for now."* The engine adds no
document→bytes compiler, for any consumer schema, at any version. §3 records
that refusal in the form a later unit can cite.

**1.4 The second half of the problem — and the actual ask.** Refusing the
compiler leaves a real gap. Text is *rendered under a policy*: which fence
style, which heading-numbering scheme, whether front matter is emitted, which
template wraps the body. Today that policy lives in each consumer's own config
file. That has three consequences:

- **no single source of truth.** The same wiki compiled by two tools (or by the
  same tool on two machines) can differ, and nothing records which policy
  produced which text. §4.2.7.2's single-source-of-truth principle is not a
  principle about indexes only — it is the reason a wiki's own policy should be
  *a record in the store that owns the wiki*, not a file on whichever machine
  happened to run the compiler.
- **drift per machine.** A policy is a deployment artifact, invisible to the
  other consumers of the wiki and to any audit of "what did this document look
  like last month".
- **the refusal looks like a hole.** "Compile it yourself" is a complete
  answer only if the *inputs* to compilation are readable. Emerald can read the
  graph (§3.3); it cannot read "the wiki's compilation policy", because no such
  thing exists.

So the user's follow-on ask is the right one: not "compile for me", but **"let a
wiki hold its compilation settings, and give me a process for adding one."**
That is what §4–§8 specify — under a hard line: **the engine stores the
settings as opaque data and never interprets, validates-for-semantics, or
executes them.**

---

## 2. Goal and non-goals

### 2.1 Goals

- **G1 — the refusal, recorded.** A citable clause set stating that the engine
  does not compile documents to text for any consumer schema, that
  `FR-GNOSIS-01` is **declined with reason**, and that the consumer's compile
  duty is the consumer's (§3, R-1…R-6).
- **G2 — one opaque record family.** A wiki-scoped `(wikiId, settingKey)`
  record holding `{schemaId, schemaVersion, settings}` whose `settings` member
  the engine stores and returns and **never interprets** (§4, WCS-1…WCS-8).
- **G3 — a process.** A numbered, auditable procedure by which a consumer adds
  a setting, and — crucially — the statement that **a new setting implies no
  engine change at all**; only a change to the *surface* does (§8, P1…P7).

### 2.2 Non-goals (each is a refusal, not a deferral)

| # | not doing | why |
| --- | --- | --- |
| N-1 | compiling any document graph to text, for any schema, at any version | §3 R-1; the user's Option 0 |
| N-2 | a template engine, a renderer, a formatter, or a "dry-run compile" | every one of them is N-1 under another name |
| N-3 | a schema registry, or any knowledge of what `schemaId`/`schemaVersion` *mean* | `schemaId` is a consumer string; the engine compares it for equality and nothing else (§4 WCS-4) |
| N-4 | validating, requiring, forbidding or defaulting any key **inside** `settings` | that is the compiler's job and the consumer's schema's business (§4 WCS-4, §7 INV-6) |
| N-5 | per-document settings | the user asked for **wiki**-specific; document-level settings would let a document carry a compiler — the same back door (§9.2) |
| N-6 | executing a setting, reading the host filesystem for one, or fetching anything a setting names | §7 INV-2/INV-3 — "if it can be local, it should be local" (D2) does not license the engine to run a consumer's instruction |
| N-7 | a `/changes` row for a settings write, or a new feed `kind` | §5 W-6; the closed 21-token kind set stays 21 |
| N-8 | moving any existing clause, route, code or census row | §6; the family is additive, the §14.11 pattern |

---

## 3. The refusal, recorded

*(Six clauses. This is the half the user ruled; §4 is the half this review
proposes. Both must be read together: the refusal is what makes the record
safe, and the record is what makes the refusal complete.)*

| # | clause | what it pins | cites |
| --- | --- | --- | --- |
| **R-1** | **THE REFUSAL** | **The engine does not compile a stored document graph to text — for any consumer schema, at any version, under any route, method or configuration name.** There is no compile route, no compile method, no renderer, no template evaluation and no "preview". A compile output is not a graph structure: it cannot be derived from the store without the consumer's schema, so under §4.2.7.2 it can be neither an authoritative structure nor a **rebuildable derived index** over one — the engine could never establish that the artifact it produced is correct. **Any future proposal that makes the engine understand a compilation setting re-opens this clause** (§7.3), and the correct vehicle for it is a new gate-1 review, not a patch to this record. | `gnosis.md` §4.2.7.2 (single source of truth; derived indexes are rebuildable), §4.2.1–§4.2.3 (the closed node/edge kinds), §5.5 (the Emerald edge is graph editing, not rendering); `decisions.md` `GNOSIS-OWNS-ITS-CONTRACT` |
| **R-2** | **`FR-GNOSIS-01` IS DECLINED WITH REASON** | The FR is **declined**, and the reason is recorded — not as policy taste, but as three properties of this backend: **(a) schema-agnostic.** The engine's model is the node/edge/property contract (§4.2.1–§4.2.3). It has **no `line` kind**, so "line nodes" are not an engine concept; a compiler would have to invent one, i.e. change the contract for one consumer's document schema. **(b) Version coupling.** A consumer-schema compiler makes **every revision of that schema a Gnosis unit** — the engine's release cadence becomes a function of another repo's schema history, which is the opposite of a schema-agnostic backend. **(c) The oracle is elsewhere.** Correctness of the emitted text is defined by the consumer's schema, which this repo cannot test against; the engine would ship an artifact whose conformance it cannot judge. The user's ruling: **Option 0 — *"Take 0 for now"***. | §4.2.1–§4.2.3; §4.2.7.2; the FR and its two reviews (engine-side **20** findings, consumer-side **16**; both recommended refusal — consumer-side artifacts are cross-repo and **unverifiable from this role**) |
| **R-3** | **THE CONSUMER'S COMPILE DUTY, DOCUMENTED** | The compile duty is the **consumer's**, and the engine's obligation is **information sufficiency**, not byte fidelity. The sufficient read is **`getDocument`** — `GET /documents/:id` (`engine-wire-contract.md` §14.2 row 2; the `documentId` is read from the envelope body, `p1a-document-crud-wire.md` §4.2) returning the store's `Document` body, whose `graph` carries the document's **nodes and edges** (`gnosis.md` §4.1.1). Cross-document assembly additionally reads the adjacency primitives `edgesForDocument`/`edgesFrom`/`edgesTo`/`edgesByKind`/`docHeadForDocument` (§4.2.5), the fact reads, and the wiki's document list. **Nothing a reader needs is missing from that set; what is missing is the policy — which is what §4 supplies.** | §4.1.1, §4.1.3 (`getDocument → Document`), §4.2.5; `engine-wire-contract.md` §14.2 row 2, §14.8/§14.9 (the fact reads/writes), `p1a-document-crud-wire.md` §4.2 |
| **R-4** | **THE REFUSAL IS RECORDED AS AN ADDITIVE APPENDIX** | The refusal lands in `engine-wire-contract.md` as an **additive §14.12 refusal note** — the §14.1 `REFUSED` precedent: a blockquote stating the refusal in terms, the consumer's duty and its name, with **no route, no §11 code, no `StoreError` variant, no `/changes` kind, no `ENGINE_ENDPOINTS` row, no golden and no clause of §14.1–§14.11 moved.** The text to land is drafted verbatim at §3.4 so the landing pass has nothing to invent. | §14.1 (the `GRQ-8` refusal precedent); §14.7's *"additive only"* preamble convention |
| **R-5** | **THE SETTINGS RECORD IS NOT A PARTIAL COMPILER** | The record in §4 is **not** a compile surface and must not be read as one. It holds consumer-authored bytes; the engine **never reads it during any document operation** (§7 INV-4), never derives anything from it, never reports it as part of a document, and never consults it to decide whether a document is valid, complete, publishable or fresh. A consumer reads its own setting and compiles **in its own process**. If a later proposal wants the engine to *act* on a setting, R-1 is the clause it must re-open. | §4.2.7.2, §4.2.8.4 (a manual declaration is authoritative and is never overwritten by an automatic computation — the record is the *declaration* half and there is no automatic half); §9.2 |
| **R-6** | **WHAT IS NOT REFUSED (the boundary of the refusal)** | The refusal is about **emitting text from a schema the engine does not own**. It refuses nothing else: the structural reads stay (documents, adjacency, facts, triples, the `should`-have view); §4.2.8's manual-override principle stands unchanged; and a consumer remains free to store **any** policy it likes in §4's record. The line is exact: **the engine may hold the policy; it may not hold the meaning.** | §4.2.5, §4.2.7.3, §4.9.2; §4.2.8.4 |

### 3.3 The information-sufficient path, spelled out (what Emerald reads)

For the record's benefit, since R-3 is a consumer obligation:

1. `GET /documents/:id` per document (the `Document` body: `graph.nodes`,
   `graph.edges`, `revision`, `state`, metadata) — the document's own body.
2. `edgesForDocument(documentId)` / `docHeadForDocument(documentId)` when the
   assembly is traversal-shaped rather than array-shaped (§4.2.5).
3. The fact reads when a `reference` node's value must be resolved
   (`§14.8`/`§14.9`); the wiki's document list to enumerate a corpus.
4. `GET /wikis/:id/settings` (this proposal) for the **policy** — the one input
   that is not in the graph.
5. Compile **in Emerald's process**, against Emerald's schema, with Emerald's
   conformance tests. That is what makes `emerald-code-graph/2` a one-repo
   change.

### 3.4 The `§14.12` appendix entry, drafted verbatim

*(Ready to land as an additive subsection after §14.11.1. No route, no code, no
census row moves.)*

> ### 14.12 REFUSED — engine document→text compilation for a consumer schema (inbound `FR-GNOSIS-01`); the compile duty is the CONSUMER's (2026-12-22)
>
> **Authority.** `docs/specs/wiki-compilation-settings-review.md` §3 (clauses
> R-1…R-6, the user's Option-0 ruling *"Take 0 for now"*) and its §4 (the
> settings record this appendix's sibling route family *would* be, at P4).
> **The answer to `FR-GNOSIS-01` is a refusal, in terms** — the justified
> zero-row exemption (`PBT-GATE-MANDATORY`): no rule change, no route, no §11
> row, no register row, no red set, no `src/`/`tests/` change.
>
> > **REFUSED: the engine does NOT compile a stored document graph to text for
> > any consumer schema, at any version, under any route or method name.** The
> > engine's model is the node/edge/property contract (`docs/specs/gnosis.md`
> > §4.2.1–§4.2.3): node kinds are `content`/`fact`/`reference` and edge kinds
> > are `link`/`embed`/`crosslink`/`doc-head`/`next-section`/`doc-end`/`doc-child`
> > — **there is no `line` kind**, so "line nodes" are not an engine concept and
> > a compiler would have to invent one. A compile output is not a graph
> > structure and cannot be a **rebuildable derived index** over one
> > (§4.2.7.2): its correctness is defined by the consumer's schema, so the
> > engine could never establish that what it emitted is right, and **every
> > revision of that schema would become a Gnosis unit**. The consumer already
> > holds the information: `GET /documents/:id` (`§14.2` row 2) serves the
> > document's own graph, the adjacency primitives (§4.2.5) supply the
> > traversal-shaped assembly, and the fact reads (`§14.8`/`§14.9`) resolve
> > references. **The translation duty is the CONSUMER's** and is discharged
> > consumer-side; the engine emits `Document` (and the graph reads it already
> > serves) and nothing else. **No engine behaviour changes and no field is
> > added.** What the engine does owe — and what keeps this refusal from being a
> > hole — is that a wiki's **compilation policy** is readable: the opaque
> > per-wiki settings record (`docs/specs/wiki-compilation-settings-review.md`
> > §4–§5) stores the consumer's own settings and **never interprets** them.
> > Cross-references: `docs/specs/gnosis.md` §5.5 (the Emerald edge is graph
> > editing), §4.2.7.2; the `§14.1` `GRQ-8` refusal precedent; decision row
> > `WIKI-COMPILATION-REFUSED` (`docs/decisions.md`).

---

## 4. The settings record

### 4.1 The shape

```
WikiSetting {
  wikiId:        string          // identity part 1; the owning wiki
  settingKey:    string          // identity part 2; the key grammar (WCS-2)
  schemaId:      string          // the CONSUMER's schema identifier (WCS-2) — opaque to the engine
  schemaVersion: integer >= 1    // the CONSUMER's schema version — opaque to the engine
  settings:      JSON OBJECT     // OPAQUE. Stored, returned, never interpreted (WCS-7)
  authorship:    {source, authority}   // the A1 record, required on declare
  caller:        string          // decode-layer presence check, never arbitrated
  createdAt:     ISO-8601 UTC
  retiredAt:     ISO-8601 UTC | null      // present-and-null before retirement
  retiredBy:     {source, authority} | null
  contentHash:   string          // over (schemaId, schemaVersion, settings) — §4.7
}
```

**WCS-1 — THE RECORD AND ITS IDENTITY.** A setting is a first-class record
scoped to exactly one wiki, identity **`(wikiId, settingKey)`**, and it holds
**at most one live row per identity**. There is **no global settings registry,
no cross-wiki setting, no inheritance and no fallback**: a wiki that holds no
record for a key has **no** setting for that key, and the consumer's own
documented default applies (§8 P6, §7 INV-5/INV-6). This mirrors the `should`-
have record model exactly — wiki-scoped, consumer-authored, no policy engine,
authorization at the transport — `gnosis.md` §4.9.2 and
`engine-wire-contract.md` §14.11 clause 2. *The view carries `caller`,
`retiredBy` and `contentHash` in addition to the fields the ask names, because
the sibling family's `RuleView` carries them and a record family that differed
here would be gratuitously non-uniform (§14.11 clause 2).*

**WCS-2 — THE GRAMMARS.**

| field | grammar | rationale |
| --- | --- | --- |
| `settingKey` | **`^[a-z][a-z0-9_-]{0,63}$`** — byte-identical to §14.11's `ruleKey` grammar (E1-1) | the precedent, deliberately reused: lower-case, ASCII, hyphen and underscore legal, **no dot**, 1–64 bytes. Reusing it means one record-key grammar in the engine, not two. **A dotted namespace is not a key**: `emerald.compile.target` is refused — the namespace belongs in `schemaId`, which is where a consumer's identity already lives |
| `schemaId` | **`^[a-z][a-z0-9._-]{0,63}$`** — dots **legal**, **slash refused** | dots are legal because a consumer schema id is a reverse-domain-shaped identifier (`ai.emerald.codegraph`, `astrographer.doc`); **the slash is refused** because consumer schema ids in the wild carry their version as a slash segment (`emerald-code-graph/1`) — this record **decomposes** that into `schemaId: "emerald-code-graph"` + `schemaVersion: 1` rather than storing a versioned string in the id, so (a) the version is a comparable integer, (b) the identity cannot drift by a caller spelling `1` in the name, and (c) a bump is a version change, not a new schema |
| `schemaVersion` | integer, **≥ 1**, and ≤ 2^31−1 | a **representability** bound, not a meaning: ≥ 1 because a schema version is 1-based, and an i32 ceiling because every store column and every consumer language can carry it. The engine never compares it to a registry, never orders two of them, and never infers "newer" |
| `wikiId` | the store's wiki id (as everywhere) | an unknown wiki is `404 wiki_not_found` (§5 W-3) |

**WCS-3 — WHAT THE ENGINE VALIDATES (structural only; exhaustive).** This list
is **closed**: if a check is not here, the engine does not perform it.

| # | check | refusal |
| --- | --- | --- |
| 1 | `settingKey` matches its grammar (WCS-2) | `400 validation_error`, naming the field |
| 2 | `schemaId` matches its grammar (WCS-2) | `400 validation_error`, naming the field |
| 3 | `schemaVersion` is a JSON integer in `[1, 2^31−1]` (a float, a string, `0`, a negative, or a value past the bound is refused) | `400 validation_error`, naming the field |
| 4 | `settings` **is present** and **is a JSON object** — an array, a string, a number, a boolean, `null`, or an absent member is refused | `400 validation_error`; **`settings` is never defaulted to `{}`** (contrast §14.11 clause 4's `params`, where the family *does* admit `{}` for an omitted `params`; a setting has no such meaning, and defaulting one would be the engine inventing policy — §7 INV-6) |
| 5 | the serialised `settings` object is **≤ 8192 bytes** (the proposed cap, D-2) | `400 validation_error` with a pinned message that names the measured size and the cap |
| 6 | the wiki holds **≤ 16 live** settings (the proposed cap, D-2), checked on declare after the identity lookup | `400 validation_error` with the pinned message *"a wiki may hold at most 16 live settings; this wiki has 16 — retire one before declaring another"* (the §14.11 clause 5 message's shape) |
| 7 | `authorship` is present and well-formed; `caller` is present (decode layer) | `400 invalid_envelope` (the A1/A2 family's rule; §14.3, §14.8 clause 1) |
| 8 | the wiki exists | `404 wiki_not_found` |

*Two consequences worth stating, because they are the only places a caller can
be surprised: (i) a `settings` value whose nesting exceeds the JSON codec's own
recursion limit fails to **decode**, so it is the transport's
`400 invalid_json` — a structural refusal, not a semantic one, and the engine
proposes **no explicit depth cap** (the 8192-byte cap is the bound); (ii) the
cap in row 5 is measured on the **serialised** form the engine stores, so a
caller cannot be refused for whitespace it sent — see WCS-7.*

**WCS-4 — WHAT THE ENGINE DOES NOT VALIDATE (exhaustive).** The engine does not:

1. validate, require, forbid, type-check or order **any key inside `settings`**
   — unknown keys are legal, preserved and returned (WCS-7);
2. know what **any** key means, or that two keys relate (there is no
   cross-key rule, no mutual exclusion, no conditional requirement);
3. know what `schemaId` **is** — no registry, no enumeration, no allowlist, no
   check that it belongs to the caller, and no per-schema behaviour anywhere;
4. compare `schemaVersion` to anything, or order two versions of one schemaId;
5. **default** a setting, in any surface, ever (an absent record is an absent
   setting — WCS-1, §7 INV-6);
6. check a setting against **any other record** — not a document, not a node's
   type, not an ontology declaration, not a `should` rule, not another wiki's
   setting (no cross-record consistency of any kind, §7 INV-9);
7. transform, prune, sort-by-meaning, rename, upgrade or migrate `settings`
   when `schemaVersion` changes — a bump is the **consumer's** migration (§8
   P5), and this record performs none;
8. read the host filesystem, resolve a path, fetch a URL or execute anything a
   setting names (§7 INV-3).

*This is the design line, stated as a closed enumeration so a later unit cannot
widen it by accident: **the engine validates the envelope, never the payload's
meaning.** Any proposal that adds a check to this list is a proposal to learn a
consumer schema, and it must re-open R-1.*

**WCS-5 — THE LIFECYCLE.** Declaring is **idempotent by content** for a **live**
row: same `(wikiId, settingKey)` + same `contentHash` ⇒ **`200 applied:false`**,
no write, no token, the same view. **Changed content under a live key ⇒ `409
conflict`** — reachable **from the wire** and therefore expressible here (see
the note immediately below). Retire is a **tombstone**: it keeps `createdAt` and
`authorship`, adds `retiredAt`/`retiredBy`, never deletes, and retiring twice is
`200 applied:false`. **A retired key is re-declarable**: a declare when only
retired rows exist **creates a new live row**, and the tombstones stay,
newest-first by `createdAt`.

> **The 409 IS expressible here — and that is a deliberate difference from the
> ontology type family.** §14.11 clause 5's rule record gets its 409 from
> `contentHash`; but the *ontology type* family cannot reach that branch from
> the wire at all, because its content hash is **derived from the key**
> (`ontology-surface-spec.md` §3.4: *"Same key + different content is not
> reachable from the wire … the 409 branch is reachable only through the test
> seed"*). **This record's identity is `(wikiId, settingKey)` and the hash is
> NOT part of the key**, so two different contents under one live key are
> two wire-reachable requests: the 409 branch here is **live, wire-reachable
> and must be tested from the wire**, exactly as in the rule/waiver family
> (§14.11 clause 5) and unlike the type family. Pinning this now is what stops
> a later implementer copying the type family's caveat into a record where it
> is false.
>
> **The lifecycle branch taken is the *waiver* branch, not the *rule* branch.**
> §14.11 gives two: a retired **rule key is terminal** (a re-declare is `409`);
> a **waiver identity** is re-declarable once its live row is retired, at most
> one live row at a time. This record takes **the waiver branch**, because the
> user's own P5 requires a `schemaVersion` bump to be a **retire + declare that
> preserves history** — and a terminal key could never be bumped, which would
> make the record unversionable. The cost, stated plainly: `settingKey` is
> **not** a permanently-claimed name, `counts.retired` grows with every bump,
> and the list is newest-first. The terminal alternative and the in-place
> versioned row are priced at **D-5** (§10).

**WCS-6 — THE CAPS.** **Proposed:** `settings` ≤ **8192 bytes** serialised;
**16** live settings per wiki; `settingKey`/`schemaId` ≤ 64 bytes via their
grammars. The implied per-wiki ceiling is `16 × 8192 = 128 KiB` of policy — a
bound the engine enforces only through the two caps, never by a third. A retire
**frees a live slot** (the cap counts live rows, not rows). Both numbers are the
user's to set (**D-2**); the review's recommendation and the reasoning — a
compilation policy is a few hundred bytes of keys and templates, so 8 KiB per
setting is generous by an order of magnitude, and 16 keys covers a
template + numbering + fences + front matter + link policy set with room to
spare — are recorded so a later tightening is a decision, not a drift.

**WCS-7 — THE OPACITY GUARANTEE (the round trip).** Three obligations, and the
exact boundary between them:

1. **Value-faithful.** For every accepted `settings` object, a read returns a
   JSON value **equal** to the one authored — every key including unknown ones,
   every nesting level, every array element, every string byte (unicode,
   escapes, non-BMP, RTL), and every number as a number of the same kind
   (`1` stays an integer, `1.0` stays a fractional number). The engine never
   **rewrites, normalises, coerces, prunes, sorts-by-meaning or upgrades** it.
2. **Key order aside.** The engine does **not** promise to return the caller's
   own bytes: it stores and serves a **canonical serialisation** (keys sorted,
   whitespace removed, escapes normalised as JSON permits). A caller must never
   parse the response to recover *its* formatting, and must never depend on
   member order. This is what "byte-faithful, key order aside" means here, and
   the alternative (store the authored bytes verbatim) is priced at **D-3**.
3. **Read-stable.** Any two reads of one unchanged row return **byte-identical**
   bodies. A consumer may therefore hash what it read and compare it with a
   later read; combined with `contentHash` (§4.7) that is its change-detection
   mechanism (§8 P7), because no feed row exists (§5 W-6).

**WCS-8 — THE AUDIT FIELDS.** `authorship` (`{source, authority}`, the A1
record) is **required** on declare and on retire and is stored verbatim; the
engine records, it never arbitrates who may declare a setting — authorization is
the transport's Bearer token (`engine-wire-contract.md` §14.5, §14.11 clause 7).
`caller` is a decode-layer presence check only. `createdAt`/`retiredAt` are the
lifecycle's timestamps and are never rewritten. `contentHash` is **derived**,
never authored (WCS-7/§4.7).

### 4.7 `contentHash`, precisely

`contentHash` is derived over the **canonical serialisation** of
`(schemaId, schemaVersion, settings)` — all three, because all three are the
declaration. Consequences, each of which a test cell owns (§11):

- a re-declare that changes **only** `settings` content is a 409 (live row);
- a re-declare that changes **only** `schemaVersion` is a 409 (live row) — a
  bump is retire + declare (WCS-5, D-5), so it can never silently change what a
  live row means;
- a re-declare that changes **only** member order or whitespace is
  `applied:false` (the canonical form is what is hashed) — which is why WCS-7's
  "key order aside" and `contentHash` are the same rule seen twice;
- the hash is **not** part of the identity, so the value of the record is what
  makes a row unique, not the hash (contrast the ontology type family,
  `ontology-surface-spec.md` §3.4).

---

## 5. The wire surface

**W-1 — THE ROUTES AND THE PAGING IDIOM.** Three routes over **two paths**,
appended after row 41, following §14.11's record family exactly (the
`.post().get()` chaining style included):

```
POST   /wikis/:id/settings                                (declare; F2 envelope)
GET    /wikis/:id/settings?includeRetired=&limit=&offset=  (plain JSON page)
POST   /wikis/:id/settings/:setting_key/retire             (retire; F2 envelope)
```

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **W-2** | **THE DECLARE** | `payload.method = "declareWikiSetting"`; `payload.args = { caller, wikiId, settingKey, schemaId, schemaVersion, settings, authorship }`. An applied declare returns the F2 envelope with `resultVersion: 2`, a present decimal `commitToken`, and `result` = the `WikiSetting` view of §4.1. **`args.wikiId` is authoritative and the path `:id` is decorative** (the `POST /documents` precedent and §14.11 clause 7's rule), so a path/args mismatch is **not** a refusal — the record goes to the wiki the args name. | §14.11 clause 1/2/7; §14.8 clause 1 |
| **W-3** | **THE REFUSALS AND THEIR PLACEMENT** | An **engine** refusal on the two write routes is `payload.error = {code, message}` inside the F2 envelope; a list-read refusal is **top-level** `{code, message}` (the landed paged-read convention); a **transport** refusal (malformed JSON/envelope, the two schema/id codes) is top-level; an unknown method is the closed `422 unknown_method`. Codes used, **all existing** (the §11 table stays **24**): `validation_error` (WCS-3 rows 1–6), `invalid_envelope` (row 7), `wiki_not_found` (**404**), `not_found` (retire of a key with no row at all), `conflict` (**409**), `persistence_unavailable` (**503**, nothing landed, safe to retry). **No new code and no new `StoreError` variant.** All three routes require the boot's Bearer token (only `GET /engine/status` is exempt); a `401` is the transport's closed outcome, not a §11 row. | §14.11 clauses 1/7; §11; §14.5 |
| **W-4** | **THE LIFECYCLE ON THE WIRE** | identical live content ⇒ **`200 { …, payload: { method, result: <view>, applied: false } }`** — no commit, no token, the same view (§14.11 clause 5's no-op shape). Changed content under a **live** key ⇒ **`409 conflict`**, nothing written, and a read-back proves it. Retire is a tombstone; retiring twice ⇒ **`applied:false`**; a retire of a key with **no row at all** ⇒ **`404 not_found`**; a retire with only retired rows ⇒ **`applied:false`**. **A retired key is re-declarable** (WCS-5) ⇒ a declare after retirement **creates a new live row** — an applied declare, i.e. a committed write carrying a token, with the tombstones intact. | WCS-5; §14.11 clause 5 (shape), §4.9.2 (tombstone, not delete) |
| **W-5** | **THE LIST, THE COUNTS AND `integrity`** | `GET /wikis/:id/settings` returns `settings` ordered **`settingKey` ascending** (one live row per key; retired rows only when `includeRetired` is on, and then within a key the retired rows are **newest-first by `createdAt`**), with `counts {live, retired, cap, total}` — mirroring the rule list — and `integrity.duplicateKeys` counting only rows that **violate** the invariant (a key with more than one **live** row); a retire→re-declare history is conforming and stays **0**. **`counts` describes the wiki, not the page and not `includeRetired`** (the E1-4 rule): `includeRetired` filters only the returned array. `limit` is **1..=100, default 50**; `offset` a non-negative integer, default 0; `offset + limit` past the end is a **200 with an empty array** and both objects present — never 404/416/400; `includeRetired` is exactly `true`/`false` (case-insensitive), anything else `400 validation_error` naming the parameter; an unparseable `limit`/`offset` is the same 400. | §14.11 clause 1/6; `ontology-should-have-review.md` E1-4 |
| **W-6** | **NO `/changes` ROW, AND THE TOKEN CAVEAT** | **A settings write emits NO `/changes` row and advances no cursor**, and the closed `kind` set stays **21**. Justification: a setting is **declaration-bookmark state** (the model §14.11 clause 7 names for the record family, and §14.7 clause 5's rule for an ontology declaration) — it is not a document, node, edge or fact, nothing derived from it is stored, and no read surface of the engine changes because of it (§7 INV-4). A feed consumer would have nothing to invalidate. **The caveat, inherited not introduced:** the `commitToken` on these routes comes from the **relate commit bookmark**, while document/fact tokens come from the change counter — the two value spaces `docs/defects.md` **`SHOULD-P1`** already records; a consumer must not compare a settings token with a document token. The lock coupling (**`SHOULD-P2`**) and the "stored as a serialised JSON column, so no query can filter on it" consequence (**`SHOULD-P3`**, and the reason no route filters on a setting's contents) are inherited by reference; **this review files no new defect row.** | §4.9.2 (*"a rule write emits no `/changes` row and advances no cursor"*), §14.7 clause 5, §14.11 clause 7; `defects.md` `SHOULD-P1`/`P2`/`P3` |
| **W-7** | **WHAT THE SHELL MUST NOT EXPECT (v1)** | no compile route, no render, no preview, no template evaluation (R-1); **no `schemaId` filter** on the list (a wiki holds ≤ 16 keys — one request is the whole page; a filter would be a second query surface for no gain); **no per-document** or per-corpus settings (N-5, §9.2); no setting read on any document route — a document body never carries a setting; no engine-side default, inheritance or fallback when a key is absent; **no meaning-based validation** of any kind (WCS-4); no settings-driven validation of a document; no `/changes` frame (W-6); and no `GET` of a single setting by key in v1 (the list is the read — adding a by-key read later is a route row, i.e. a surface change at P4, §8). | WCS-4, WCS-6; §7 INV-4/INV-6; §9.2 |

---

## 6. Census

**In this branch: nothing moves.** This document is a review; it lands no route
and no test, so it claims §14.1's docs-only justified zero.

**On approval, the engine unit of §8 P4 would move exactly this** (stated now so
the next unit derives it rather than guessing, and pinned against the landed
figures of `ONTOLOGY-SHOULD-HAVE-U2-LANDED`, `decisions.md`, and
`engine-wire-contract.md` §14.11.1):

| figure | now | after | why |
| --- | --- | --- | --- |
| `route_bijection()` rows | **41** | **44** | three rows appended after row 41 |
| distinct paths | **35** | **37** | two new paths (`/wikis/:id/settings` carries two verbs on one registration, §14.11's `.post().get()` idiom; `/wikis/:id/settings/:setting_key/retire` is one) |
| live `router()` registrations | **36** | **38** | one `.route(` per new path — the pinned style |
| non-exempt AUTH rows | **40** | **43** | all three are non-exempt (`/engine/status` stays the single exemption); the two write routes are envelope-encoded, the list is a plain-JSON read — **two further request-encoding classes of the existing kinds, no new class kind** |
| `ENGINE_ENDPOINTS` | **11** | **11** | unmoved — no CRUD path |
| §11 wire codes | **24** | **24** | unmoved — every refusal is an existing code (W-3) |
| `StoreError` variants | **24** | **24** | unmoved |
| `/changes` `kind` set | **21** | **21** | unmoved — **no settings write emits a feed row** (W-6) |
| `BATCH_METHODS` | **8** | **8** | unmoved — no batch method declares a setting (a batch op would be a separate surface decision) |
| `INIT_CONSTRAINTS` | **7** | **7** | unmoved — the one-live-row invariant is enforced by the declaration lock, not an eighth native constraint (§14.11's precedent) |
| `registrySchemaVersion` | **3** | **3** | unmoved — no record-format change |

**Recommended: no `/changes` row and no new `kind`** (W-6). It is the §4.9.2 /
§14.11 / §14.7 precedent, it is what keeps the closed 21-token set closed, and
it is what makes the settings surface cost three rows and no schema. The price
is that a settings write is **not** observable from the feed — the consumer's
change detection is a re-read and a `contentHash` comparison (P7), and the
token caveat is `SHOULD-P1`'s, already recorded.

---

## 7. Invariants

| # | invariant | why / cites |
| --- | --- | --- |
| **INV-1** | **The engine is schema-agnostic.** No engine path knows, enumerates, validates or behaves differently for any `schemaId` or `schemaVersion`. The pair is an opaque (string, integer) tuple that the engine compares for equality and nothing else. | R-1/R-2; §4.2.1–§4.2.3; WCS-4 items 3–4 |
| **INV-2** | **Settings are data, not code.** No setting is evaluated, interpreted, compiled, expanded, interpolated or treated as a template. There is no engine-side evaluator that could read one. | R-1; WCS-4 |
| **INV-3** | **No execution and no host-FS read.** The engine never opens a file, resolves a path, fetches a URL, spawns a process or reads an environment variable because of a setting — not at declare, not at read, not at boot, not in any background pass. | D2 (local-first) does not license execution; R-1; WCS-4 item 8 |
| **INV-4** | **A settings record never affects a document.** Declaring, re-declaring or retiring a setting changes **no** document's `revision`, `state`, `updatedAt`, validity or consistency state, emits **no** `/changes` row, moves **no** cursor and changes **no** `should`-have evaluation or watermark. The record is invisible to every document path. | W-6; §4.2.7.2; §14.11.1 clause 6 (a read writes nothing) |
| **INV-5** | **Per-wiki isolation; no global fallback.** A settings read is scoped to exactly one wiki: no route serves a key across wikis, no declare in wiki A can be observed or refused because of wiki B (the 16-live cap is **per wiki**), there is no global record, no default wiki and no inheritance. A key declared in wiki A does not exist in wiki B. | WCS-1; §4.9.2 (*"no global should-have registry, no cross-wiki rule"*) |
| **INV-6** | **No defaults, ever.** The engine has no default for any key, no default `settings` object, no `{}`-for-absent substitution, no fallback to another row and no synthesised value on any read. An absent record is an absent setting; the **consumer's** documented default applies, and it is the consumer's. | WCS-1, WCS-3 row 4, WCS-4 item 5; the contrast with §14.11 clause 4's `params: {}` is deliberate |
| **INV-7** | **Secrets must not be stored.** A settings record is **not** a secret store: the record is served **in full, to any caller holding the boot's transport token**, and every consumer of that wiki can read every key. A password, token, credential, connection string, private key or capability material must not be put in `settings`; a setting names *how* to compile, never *what to authenticate with*. The engine does not redact a setting (redaction would require understanding it, i.e. re-opening R-1), so the obligation is the consumer's and is stated plainly rather than mitigated. | §14.5 (one Bearer token for the whole instance); WCS-4; §9.1 risk 2 |
| **INV-8** | **Append-only history; no rewrite.** A retired row is never mutated or revived; a re-declare writes a **new** row and leaves the tombstones; and **a settings change never rewrites, re-derives or re-emits a stored document**. What a document looked like under an earlier policy is not reconstructible from the engine's side and is not claimed to be — the document is untouched, which is the strongest form of the guarantee. | WCS-5; §4.9.2 (tombstone, never delete); D-5(A) |
| **INV-9** | **No cross-record consistency.** The engine never relates a settings row to a document, a node, an ontology declaration, a `should` rule, a fact or another wiki's setting. There is no "this setting applies to these documents", no validation of a setting against a document's shape, and no cascade: deleting a document, retiring a rule or dropping a type touches no setting, and retiring a setting touches nothing else. | WCS-4 item 6; §4.2.7.2 (no second source of truth); §9.2 |

---

## 8. The process (the user's actual ask) — a numbered, auditable procedure

*This is the deliverable. The point of the process is that **a new setting costs
the engine nothing**: the engine holds the bytes, the consumer holds the
meaning, and only a change to the **surface** (a route, a family, a validation
rule, a cap) reaches this repo's code at all. Each step names its owner, its
artifact and the gate that closes it.*

### P1 — The consumer proposes

The consumer files an FR (or an addendum to one) that names, **all six**:

1. `settingKey` — the key it will declare, matching WCS-2's grammar;
2. `schemaId` + `schemaVersion` — the schema the key belongs to (the pair, not a
   `/`-joined string);
3. **the setting's semantics** — what the value means and how the consumer
   interprets it (this is documentation for humans and for the consumer's own
   tests; the engine never reads it);
4. **the default when absent** — the consumer's own default, stated in the FR,
   because **the engine has none** (INV-6);
5. **the failure behaviour** — what the consumer does when the value is
   missing, unparseable to *it*, or names a feature its version lacks;
6. an explicit statement of what the consumer reads to get it
   (`GET /wikis/:id/settings`) and that **no engine change is implied**.

> **A new setting implies no engine change. That is the whole point.** If P1 is
> done correctly, P2–P3 close with a decision row and **zero engine code** — the
> setting is live the moment the consumer declares it on a running engine.

### P2 — Gate-1 review here

The suite's proposal-review gate (validity ∥ critique → architecture review →
change-analysis) over the FR, with the artifact recorded as
`docs/specs/<name>-review.md`. **Five checks that matter**, in order:

| # | check | failure means |
| --- | --- | --- |
| 1 | **Does it stay opaque?** Is the setting expressible as a JSON object the engine can store without knowing what is in it? | if the engine must *understand* a key to store it → **refuse** (R-1) |
| 2 | **Does it need a new route, or only a new key?** A new key needs nothing; a new route/family/validation-rule is a **surface change** (P4). | a "new key" that needs a new route is mis-specified — split it |
| 3 | **Does it leak a compile duty into the engine?** Does any part of the FR require the engine to emit, render, validate-for-meaning, default, resolve or fetch anything? | **refuse** (R-1/R-5) |
| 4 | **Does it need cross-record consistency?** Does the value's validity depend on a document, a type, a rule or another wiki? | **refuse or reshape** — INV-9 has no exceptions |
| 5 | **Is a secret involved?** Does the setting carry or name a credential? | **refuse** — INV-7 |

### P3 — Decision

A `D-xx` row in `docs/decisions.md` recording **acceptance or refusal**, the
owner, and the reason. Three admissible outcomes, each complete:

- **accepted as a key** ⇒ P5 is the only work; the engine is unchanged;
- **accepted with a surface change** ⇒ P4 then P5;
- **refused** ⇒ the refusal is a row, with the reason, and the consumer's
  alternative path named (usually "keep it in your config / use an existing
  key").

*A refusal is a successful gate outcome. It is recorded, not negotiated.*

### P4 — The engine unit, **if any**

**Only when the surface changes** — a new route, a new record family, a new
structural validation rule, a cap change, a new list parameter. **A new key
never does** (its grammar already exists; its content is opaque).

What a surface change costs, priced so nobody is surprised:

- **census**: the rows/paths/router/AUTH figures of §6, plus any code/variant/
  kind move the change implies (this proposal: **three rows, two paths, +2
  registrations, +3 AUTH, and nothing else**);
- **codes**: reuse an existing §11 code or justify a new one (a new code is a
  census row and a `StoreError` variant, and both are expensive: the table is
  `24` and closed);
- **tests**: the red set the TestWriter derives from the amended clauses **plus**
  the blind set, the property rows, the conformance golden and the register
  row(s) — every one of which is a gate (`AGENTS.md` §Process gates 2–6);
- **docs**: the appendix (§14.12-style) clause table, the decision row, the
  consumer notice, the tracker rows.

### P5 — The consumer unit (owned by the consumer — they define the meaning)

The consumer lands, in its own repo: the semantics of the value; the parser and
its failure behaviour; **the versioning**; **the migration**; and the vectors.

- **Versioning** is `schemaVersion` + `contentHash` in the record, and the
  consumer's reader must tolerate a version it does not know (its own failure
  behaviour, P1 item 5).
- **Migration on a bump is retire + declare**: the consumer retires the old row
  and declares the new one under the same `settingKey` with the new
  `schemaVersion` (WCS-5, D-5(A)). **History is preserved** — both rows are
  readable with `includeRetired=true` — and the engine performs no migration
  (WCS-4 item 7).
- **The vectors are the consumer's**, because they are the only place the
  setting's meaning is executable. The engine's tests can prove the bytes
  round-trip; only the consumer can prove they mean what they say.

### P6 — Coexistence

Three pinned rules:

1. **A key belongs to exactly one schema at a time.** Because the identity is
   `(wikiId, settingKey)`, two consumers **cannot** both hold a live row for
   `target` in one wiki: the second declare is a **`409 conflict`** (changed
   content under a live key), and the refusal names the key and the **stored**
   `schemaId` so the caller knows what it collided with. Sharing a key is
   therefore **not** a supported mode; **ownership transfer** is retire +
   declare (and the retired row records who held it and when). **The alternative
   — a composite `(wikiId, schemaId, settingKey)` identity — is priced at D-6**
   and is not what this review recommends, because it makes "which of the two
   `target`s did you mean?" a question every consumer must answer on every read.
2. **No record ⇒ no setting.** A wiki with no row for a key has **no** setting
   for that key; the consumer's documented default (P1 item 4) applies. The
   engine never falls back, never inherits from another wiki, never consults a
   global table and never synthesises a value (INV-5, INV-6).
3. **No arbitration between consumers.** The engine does not know that two
   consumers are different (there is one transport token). If two consumers
   *should* differ, they must use different keys — and the `schemaId` in each
   row is how a reader tells which policy it is looking at.

### P7 — Audit and retirement

- **Authorship** is on the row (`authorship`, `caller`) and on the tombstone
  (`retiredBy`, `retiredAt`), so "who set this policy, and who withdrew it" is
  answerable from the record alone.
- **Content hash** is on the row, derived (§4.7), so a reader can tell two
  versions of one key apart without diffing the blob.
- **Tombstone, not delete**: a retired row is readable forever with
  `includeRetired=true`; nothing is recycled and nothing is rewritten (INV-8).
- **Change detection without a feed row.** There is no `/changes` frame for a
  settings write (W-6), so a consumer detects a change by **re-reading**
  `GET /wikis/:id/settings` and comparing `contentHash` per key — **before each
  compile** if it needs the current policy, or on its own cadence if it caches.
  The response is read-stable (WCS-7 item 3), so a comparison of two reads is
  meaningful, and `createdAt`/`retiredAt` tell it *when*. The `commitToken` is
  **not** a change-feed cursor and must not be compared with a document token
  (W-6, `SHOULD-P1`). **Cost, stated:** a consumer that caches a policy must
  poll or re-read; it cannot be pushed. That is the accepted price of keeping
  the closed 21-token feed untouched, and it is the same price the rule/waiver
  family already pays (§4.9.2).

**P1–P7 in one line each:** propose (six fields, no engine change implied) →
review here (five checks) → decide (`D-xx`, owner) → the engine unit **only if
the surface moves** (census, codes, tests) → the consumer unit (semantics,
versioning, retire+declare migration, the vectors) → coexistence (a key belongs
to one schema; absent means no setting; no fallback) → audit (authorship, hash,
tombstone, re-read to detect change).

---

## 9. Risks and alternatives

### 9.1 Risks

1. **The record becomes a de facto schema.** A consumer may start asking the
   engine to "just check" a setting, and the first such check is the compiled
   consumer schema arriving through the back door. *Mitigation:* WCS-4 is a
   **closed** enumeration, R-1 names re-opening as the required vehicle, and
   INV-1/INV-2/INV-3 are the falsifiable form. A test cell asserts the absence
   (§11 T-12).
2. **Secrets migrate in.** A compilation policy naturally acquires "which API
   key the formatter uses" if it is ever allowed to. *Mitigation:* INV-7 states
   it plainly, and the record is served in full to anything holding the token,
   so the failure mode is *visible* rather than latent. The engine cannot redact
   without understanding, so this is a consumer obligation — stated, not
   mitigated.
3. **Blob growth / a store full of policy.** 16 × 8 KiB per wiki is the bound;
   a consumer that wants more is asking for a different surface (a settings
   *document*, which would be a document — and then the consumer compiles its
   own policy out of a graph, which is allowed and needs no new surface).
4. **Key collisions between consumers** (P6). Real, and unavoidable under the
   pinned identity: the second consumer gets a 409 naming the stored
   `schemaId`. *Mitigation:* distinct keys, or D-6's composite identity — and
   the 409 is loud, so the collision surfaces at declare time, not at compile
   time.
5. **No feed row ⇒ a stale cached policy.** A consumer that caches and does not
   re-read compiles under an old policy, silently. *Mitigation:* WCS-7's
   read-stability + P7's read-before-compile rule; the consumer's own tests own
   the caching decision.
6. **The refusal is read as "the engine doesn't care about output".** It is the
   opposite: R-3 pins the information-sufficiency duty and §4 pins the policy
   record, so the engine's obligation is *complete inputs*, and only the byte
   emission is the consumer's.

### 9.2 Alternatives, and why each is refused

| alternative | why not |
| --- | --- |
| **A-1 — consumer-side config only (no record)** | It is today's state, and it is what the user's ask is a reaction to: **no single source of truth** (the policy is not in the store that owns the wiki), **drift per machine** (two deployments of one wiki can compile differently with nothing recording which policy produced which text), and **invisibility** (no other consumer of the wiki can read the policy). It also cannot be audited: "what policy was this document assembled under" has no answer. Refused as insufficient, not as unsafe. |
| **A-2 — a settings *registry* with semantics** (a closed key set the engine understands: `fenceStyle`, `headingNumbers`, …) | **This is the refused compiler again.** The moment the engine knows `fenceStyle`, it owns a piece of the emission format: it would have to validate the value, define its admissible set, document its effect and version it — i.e. learn a schema. The refusal in R-1 would be nominal while the substance was gone. Refused. |
| **A-3 — per-document settings** (each document carries its own compile settings) | **The same back door, one level down.** A document-level setting lets a *document* carry a compiler fragment: the policy would then travel with the content, so a document could require an engine capability, and "compile this document" would become a document-declared operation. It also contradicts the ask (the user asked for **wiki**-specific) and INV-9 (a setting must not relate to a document). Refused. |
| **A-4 — store the settings inside a `should` rule's `params`** | Wrong family, and it changes the record's meaning: `params` is *evaluated* by the engine (§14.11 clause 4, unit 2's evaluation reads rules), so a setting stored there would be **observed by an engine pass** — the engine would have to know whether the params were well-formed for the rule's kind, which is exactly the semantic validation refused here. It would also tie a compile policy to the incomplete view's lifecycle. Refused. |
| **A-5 — an engine-side compile route, gated per wiki** | R-1, in full: schema-agnostic backend, version coupling, the oracle in another repo, no `line` kind. Gating it per wiki changes who may ask, not who owns correctness. Refused (the user's Option 0). |
| **A-6 — a "compile check" route that validates a document against a setting** | Still a semantic read of the setting and a semantic judgement about the document — two engine obligations the refusal exists to prevent, and a new §11 code. Refused. |

---

## 10. Decisions for the user

*Numbered, recommendation first, each with its cost. **D-1 … D-6 are the gate-1
rulings; nothing in §4–§5 is in force until they are given.***

**D-1 — the key and schema grammars.**
*Recommend:* `settingKey` = **`^[a-z][a-z0-9_-]{0,63}$`**, byte-identical to
§14.11's `ruleKey` (E1-1); `schemaId` = **`^[a-z][a-z0-9._-]{0,63}$`** — **dots
legal, slash refused**, with the consumer's `/`-versioned id decomposed into
`schemaId` + `schemaVersion`.
*Cost:* one grammar to implement and one to document; both are 64-byte ASCII
lower-case, so no unicode/case-folding question arises. *Rejected:* a dotted
`settingKey` (it would duplicate `schemaId`'s job and make two namespacing
dimensions); a slashed `schemaId` (it would store a version inside the identity
and make the version uncomparable).

**D-2 — the caps.** *Recommend:* `settings` ≤ **8192 bytes** serialised; **16
live settings per wiki** (implied ceiling 128 KiB); `schemaVersion` in
`[1, 2^31−1]`.
*Cost:* a consumer with a very large policy (a full style sheet) would need a
larger cap or a different surface — and the honest answer there is a settings
**document**, not a bigger blob. *Rejected:* no cap (an unbounded blob in a
row store, and no bound on the list read); 1 KiB (too small for a template +
numbering + fences set, and a cap that forces consumers to split a policy is a
cap that invites key proliferation).

**D-3 — byte-faithful round-trip vs canonical JSON re-serialisation.**
*Recommend:* **canonical serialisation** (sorted keys, no insignificant
whitespace, normalised escapes) with a **value-faithful** guarantee, **key order
aside**, plus **read-stability** (WCS-7). `contentHash` is over the canonical
form.
*Cost:* a caller cannot recover its own bytes or its member order, and must not
try. *Rejected:* storing the authored bytes verbatim — it makes idempotency
order-sensitive (a re-sorted re-declare would `409` instead of `applied:false`),
it makes the hash depend on the caller's formatting, and it would require the
engine to hold a byte slice it also has to parse, i.e. two representations of
one value.

**D-4 — does a settings write emit a `/changes` row?** *Recommend:* **no** — no
feed row, no new `kind` (21 stays 21), no cursor advance (W-6).
*Cost:* a consumer is not pushed a change; it re-reads and compares
`contentHash` (P7). *Rejected:* a `settings_changed` kind — it would move the
closed kind set to 22 and the feed's `kind` vocabulary is a reserved wire
surface (§4.9.2, §14.7 clause 5, §14.11 clause 7 all keep it closed for
declaration-family writes), for a record that no engine read surface observes.

**D-5 — is a `schemaVersion` bump retire+declare, or an in-place versioned row?**
*Recommend:* **retire + declare**, i.e. the **waiver** lifecycle branch: at most
one live row per `(wikiId, settingKey)`, a retired key **re-declarable**, both
rows readable, history append-only.
*Cost:* `settingKey` is not a permanently-claimed name (a retired-then-redeclare
history accumulates, and `counts.retired` grows per bump), and this
**deliberately does not adopt the rule family's "retired key is terminal"** —
which is what makes the record versionable. *Rejected:* the terminal rule
branch — a terminal key could never be bumped, so the user's own P5 migration
would be impossible without inventing a new key per version; *also rejected:* an
in-place versioned row — it is the family's only in-place mutation, it makes the
409 branch conditional on "did the version increase?", and it **destroys the
earlier content**, contradicting INV-8's append-only history.

**D-6 — may two consumers share a `settingKey`?** *Recommend:* **no** — the
identity `(wikiId, settingKey)` is pinned, so a key belongs to exactly one
`schemaId` at a time; a collision is a **`409 conflict`** naming the stored
`schemaId`, and ownership transfer is retire + declare (P6).
*Cost:* two consumers that both want a key called `target` must choose different
keys; the collision is loud at declare time. *Rejected:* a composite
`(wikiId, schemaId, settingKey)` identity — it permits sharing at the price of
making every read a choice ("which `target`?"), of allowing N rows for one
conceptual setting, and of a cap that then has to be per-`(wiki, schema)` to
mean anything; and it contradicts the "one row per key" the brief pins.

---

## 11. Test-shape plan (the red-first cells a TestWriter would derive; no code)

*This branch owes no test (`PBT-GATE-MANDATORY`'s docs-only exemption). The
**approved engine unit** (P4) owes the cells below, derived from §4–§5 **alone**
— the TestWriter must not read this review's rationale cells, only the clauses.*

### 11.1 Red-first cells (behavioural, one clause each)

| # | cell | asserts |
| --- | --- | --- |
| **T-1** | round-trip fidelity — nesting, unicode, empty object | declare an object with nested objects/arrays, a non-BMP string, an RTL string, an escaped quote, an unknown-by-anyone key and an **empty** `{}`; read it back; assert **JSON-value equality** including integer-vs-fractional number kinds, and that no key is pruned |
| **T-2** | `1` vs `1.0` | an integer member comes back an integer and a fractional one fractional; no coercion either way |
| **T-3** | `settingKey` grammar refusals | `Target` (upper), `1target` (digit first), a 65-byte key, an **empty** key, a key with a **dot**, a key with a space, a non-ASCII key ⇒ each `400 validation_error` naming the field |
| **T-4** | `schemaId` grammar refusals | `emerald-code-graph/1` (**slash**) ⇒ 400; `Emerald` ⇒ 400; 65 bytes ⇒ 400; `ai.emerald.codegraph` ⇒ **accepted** (the dot is legal) |
| **T-5** | `settings` is an object | array / string / number / boolean / `null` / **absent** ⇒ each `400 validation_error`, and **no** `{}` substitution (a read-back proves nothing was written) |
| **T-6** | the byte cap | exactly 8192 bytes accepted; 8193 ⇒ `400` with the message naming the measured size; a value refused **without** a write |
| **T-7** | the live cap | 16 live accepted; the 17th ⇒ `400` with the pinned message; retire one ⇒ the same declare now applies |
| **T-8** | idempotency | the same content twice ⇒ the second is `200 applied:false`, **no** token, the same view; a whitespace-only or member-order-only re-declare is also `applied:false` (D-3) |
| **T-9** | changed content under a live key | different `settings` ⇒ `409 conflict`, **nothing written** (read-back = the first content); different `schemaVersion` only ⇒ also `409`; **both from the wire** (the branch §14.11's type family cannot reach — §4.7) |
| **T-10** | retirement | retire sets `retiredAt`/`retiredBy`, keeps `createdAt`/`authorship`; retire twice ⇒ `applied:false`; an unknown key ⇒ `404 not_found`; a declare after retirement ⇒ a **new live row**, tombstones intact and newest-first |
| **T-11** | wiki isolation | the same `settingKey` in two wikis with different content: each read serves its own; the 16-live cap is per wiki (A full, B still declares); no read on B shows A's row |
| **T-12** | the engine never defaults, never interprets | (i) a wiki with no row ⇒ an **empty page**, no synthesised value, on every read surface; (ii) a **source census** proving no path outside the settings module reads the row (the falsifiable form of INV-1/INV-2/INV-3/INV-9: delete the module and the rest of the crate still compiles and passes); (iii) a `settings` object full of keys that look like other records' fields changes no other record's state |
| **T-13** | a settings write moves nothing | snapshot a document's `revision`/`state`/`updatedAt`, the `/changes` feed length and the incomplete view's `watermark`; declare, re-declare, retire; every one is unchanged, and the feed yields **no frame** |
| **T-14** | the list's paging and counts | `limit`/`offset` windows; past-the-end ⇒ 200 with `[]` and both objects; `includeRetired` affects only the array; `counts` describes the wiki (not the page); bad `includeRetired`/`limit` ⇒ 400 naming the parameter; `settingKey` ascending |
| **T-15** | envelope and authorship | a missing/malformed `authorship` ⇒ `400 invalid_envelope`; a missing `caller` ⇒ the same; an unknown method ⇒ `422 unknown_method`; no Bearer token ⇒ `401` (all three routes) |
| **T-16** | refusals leave no trace | every 400/404/409 above is followed by a read proving the store is byte-identical to before |

### 11.2 The property layer (four rows; the shape `PBT-GATE-MANDATORY` wants)

| row | property | why it is the right one |
| --- | --- | --- |
| **PW-1** | **round-trip idempotence** — for arbitrary generated JSON objects within the cap: declare → read ⇒ value-equal; declaring the **served** value again ⇒ `applied:false` | catches every lossy transform at once (pruning, coercion, escape mangling, ordering) without enumerating them |
| **PW-2** | **no default, no synthesis** — for arbitrary `(wiki, key)` pairs with no row, **no** read surface yields a value, on any of the surfaces that could plausibly consult one | the falsifiable form of INV-6; it fails the day a fallback is introduced |
| **PW-3** | **isolation** — for arbitrary interleavings of declares/retires across two wikis, no read ever observes the other wiki's row | INV-5 as a property rather than three examples |
| **PW-4** | **settings writes move no document** — for arbitrary write sequences, no document's `revision`/validity changes and the feed gains no row | INV-4, which no single example can establish |

*Determinism:* fixed ids/bytes for the wire goldens, a deterministic clock for
`createdAt`/`retiredAt`, and the canonical serialisation as the fixture form —
so a fidelity failure is a real failure, never fixture drift. **Caps:** each row
gets its own ≤ 100 case budget and the register row states the sum; the total
must stay ≤ 400 (the repo's standing arithmetic). **The consumer's vectors are
not here** — they are P5's, and they are the only executable statement of what a
setting *means*.

---

## 12. Gate state

- **Gate 1 (proposal review): OPEN.** This document is the validity ∥ critique
  → architecture-review → change-analysis artifact for the *settings surface*
  half; the *refusal* half is already ruled (`Option 0`) and is recorded here
  and in `docs/decisions.md` (§Appendix A).
- **Awaiting:** the user's rulings **D-1 … D-6**. No engine code is authorized.
  The spec gate is **not** open.
- **If the user approves:** the next unit is **P4** (an engine unit whose scope
  is three route rows, two paths, one record family and the four property rows
  of §11.2) — and it must pass the full chain: spec gate (reviewer loop empty) →
  TDD red → green → adversarial → blind-greens → live-scenario → proofreader →
  post-greens doc review → trio → trackers.
- **If the user refuses D-3/D-4/D-5 in a way that changes the record's shape:**
  this review is remanded (a new gate-1 artifact), not patched in flight.
- **A new *setting* never reaches this gate.** It is P1 → P2 → P3 and it costs
  this repo zero code — that is the process the user asked for, and it is the
  reason the record is opaque.
- **What this branch does not claim:** no census row, no wire code, no
  `StoreError` variant, no `/changes` kind, no route, no golden, no test. The
  three residuals it inherits (`SHOULD-P1`/`P2`/`P3`) stay as `docs/defects.md`
  records and are cited, not re-filed.

---

## Appendix A — the `docs/decisions.md` rows (landed in the same commit)

Two rows are added at the head of the Gnosis-local decisions table: **(a)** the
`FR-GNOSIS-01` refusal (ACTIVE — the user ruled Option 0), and **(b)** the
settings surface (marked **pending the user's gate-1 approval**, i.e. not in
force). The wording landed in `docs/decisions.md` is:

- **`WIKI-COMPILATION-REFUSED` (FR-GNOSIS-01, Option 0)** — the engine compiles
  no document graph to text for any consumer schema, at any version, under any
  route; the reasons (schema-agnostic backend, the `line`-kind absence, version
  coupling, the oracle in another repo); the consumer's compile duty documented
  via `getDocument` + the adjacency/fact reads; the additive `§14.12` refusal
  note (no route, no code, no census move); and the boundary — what is not
  refused.
- **`WIKI-COMPILATION-SETTINGS` (the opaque per-wiki settings record)** —
  **pending the user's gate-1 approval**; records the record shape, identity,
  the structural-only validation, the opacity guarantee, the three routes and
  the §6 census delta, the seven-step process, and the decision numbers it waits
  on.

## Appendix B — the `docs/HANDOFF.md` consumer notice (landed in the same commit)

One paragraph, filed as a consumer notice after the `should`-have notices:
`FR-GNOSIS-01` is declined and **compilation stays consumer-side**; the engine
now owes — on approval — an **opaque** per-wiki settings record
(`POST`/`GET /wikis/:id/settings`,
`POST /wikis/:id/settings/:setting_key/retire`) that it stores and returns
byte-faithfully and **never interprets, validates for meaning, defaults or
executes**; a single setting needs no engine change, and the seven-step process
(P1–P7) is the route by which Emerald adds one.
