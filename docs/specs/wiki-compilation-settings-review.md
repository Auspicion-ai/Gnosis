# Wiki compilation settings — gate-1 proposal review (docs-only)

*(Gate-1 proposal review. **No code, no route, no `src/`, no `tests/` in this
branch.** This is the Auspicion Suite's *proposal-review gate* artifact
(`AGENTS.md` §Process gates 1–2): it records a refusal in terms, proposes one
additive record family behind that refusal, and specifies the **process** by
which a consumer adds a wiki-specific compilation setting. It is the gate-1
input for the user's ruling; nothing here is in force until it is.)*

## REVISION 2 — the independent review's findings, applied

**What this revision is.** Revision 1 (`394acca`) went to an independent
read-only review and came back **READY-WITH-CONDITIONS** with **0 Blocker /
3 High / 9 Medium / 8 Low**. Every finding is applied below. The two High
findings H-1/H-2 were *underivability* defects (a TestWriter could not have
built the red set from the clauses); H-3 was a *false dichotomy* in a decision
offered to the user. The decision list is restructured as the review
recommended: **two items are settled by this spec and removed from the user's
list**, and the remainder is renumbered to **five** (§10).

**No clause id was removed or renumbered.** Three are **NEW**: **WCS-9**
(the canonical serialisation, the hash preimage and the golden vector — H-1),
**W-8** (the retire route — H-2), **INV-10** (the replace's atomicity — H-3).
Every other clause keeps its id and is amended in place, with the amendment
named.

| # | sev | finding (as filed) | where it is closed | what changed |
| --- | --- | --- | --- | --- |
| **H-1** | High | "canonical serialisation" and the `contentHash` preimage are undefined, so the byte cap is not consumer-computable and the only change-detection signal is unpinned | **WCS-9 (NEW)**, WCS-7, §4.7, §6 (the cap is computed over the canonical form), §11 T-19, PW-6 | names the canonicaliser (`relate::should::canonical_json`, `src/relate/should.rs:809`) and pins: sorted keys, no insignificant whitespace, `serde_json` string escaping (state the `\uXXXX` / solidus / non-BMP rule), numbers by kind, the **exact preimage** `{schemaId}\u{1e}{schemaVersion}\u{1e}{canonical(settings)}` (the sibling family's `\u{1f}`/`\u{1e}` shape, `src/relate/should.rs:844-851`), **FNV-1a 64** rendered as **16 lower-case hex**, **one golden vector** (authored object → canonical bytes → hash), and a **stability clause**: changing the canonicaliser or the preimage is a **record-format change** needing a version decision |
| **H-2** | High | `W-2` pins only the declare, so one of the three routes (retire) is underivable | **W-8 (NEW)**, W-2, W-3, §6 | `payload.method = "retireWikiSetting"`, `args = {caller, wikiId, authorship}`, the key **only** in the path and authoritative there, `:id` decorative, `args.wikiId` authoritative for the wiki, path/args mismatch **not** a refusal (§14.11 clause 7), and **`args.settingKey` is refused** (`400 validation_error`, not ignored — an ignored member would let a caller believe it addressed a key); the family divergence (rule retire = key in path; waiver retire = identity in args) is stated and justified |
| **H-3** | High | the edit-path decision (revision 1's D-5) was a false dichotomy: with a 409 on a changed live declare, retire-then-declare is a two-round-trip edit with an **observable window** in which the wiki has no live setting (the drift §1.4 exists to prevent), and a failed second step strands it | **WCS-5**, W-4, **INV-10 (NEW)**, §9.1 risk 7, §10 **D-4(C)**, §8 P5, §11 T-18, PW-5 | **option C — atomic replace** — is added and recommended: a declare over a live key with changed content writes the tombstone **and** the new live row in **one transaction**, returns the new view and one token; history stays append-only, so the old reason for rejecting an in-place row does not apply. The window is stated for A/B, P5 requires "retire only after the replacement declare validates" if the user picks A/B, and every "per bump" reads **per edit** |
| **M-1** | Medium | `{"a":1,"a":2}` is silently pruned by the parse, so WCS-7's "never prunes" and WCS-3's "closed" are false | WCS-3 row **9**, WCS-4, §11 T-17 | **a duplicate member name is `400 validation_error`** — a structural check (the JSON text is scanned for repeated names at each object level before the object is stored); the closed sentence now says *every* refusal is listed, and pruning can no longer happen silently |
| **M-2** | Medium | §6 under-counted the derived literals (~20 assertions over 12 files, not "~12") | §6 and the new **§6.1** | the enumerated list: `TOTAL_ROWS` 41→44, `DISTINCT_PATHS` 35→37, `ROUTER_ROUTE_CALLS` 36→38, `NON_EXEMPT_ROWS` 40→43, `TWO_VERB_PATHS` `[&str; 6]→[&str; 7]` (two files), **both** `IN_FORCE_ROWS` copies (the composition gaining `SETTINGS_ROW_GROWTH = 3`; the bare `tests/props_a2.rs:329` literal 41→44), `P-IM-44` cases **80→86** / executed **89→95**, `P-IM-48` cases **84→90**, **the cap re-budget** (`P-IM-44` cap →95, `P-IM-48` →90, offset `P-IM-47` 61→49 so `Σ caps` stays 400), `AUTH_EXECUTED_TOTAL` **267→279**, the partition identity gaining **two write + one read** term, and the source-text probe that needs no edit |
| **M-3** | Medium | the closed node/edge census is wrong in R-1, §3.4 and the HANDOFF notice | R-1, §3.4, §3.3, Appendix B, and `docs/HANDOFF.md` | corrected to **four node kinds** (`content`/`fact`/`reference`/`community`) and **nine edge kinds** (the seven structural + `relation` + `member`), per `gnosis.md` §4.2.1–§4.2.3/§4.2.7.2/§4.2.8.3; **the "no `line` kind" argument stands** — it never depended on the census being short |
| **M-4** | Medium | `WIKI-COMPILATION-REFUSED` is marked ACTIVE but describes a `§14.12` note that does not exist; no tracker rows | `docs/decisions.md` (the row's status word), §12, **§6.2**; `docs/next-steps.md` CURRENT WORK; `docs/pending.md` | the row now reads *recorded here; **owes** the §14.12 note at approval*, and the two tracker rows exist (`next-steps` CURRENT WORK: gate 1 open, decisions awaited; `pending.md`: the settings-surface row) |
| **M-5** | Medium | tombstone accumulation is unbounded and uncompactable, and "readable forever" is unqualified | §9.1 risk 8, §10 D-2, §12; **`docs/defects.md` `WCS-P4`** | the growth is stated, qualified ("readable for as long as the rows are retained") and **filed as `WCS-P4`** with its trigger (*the first wiki whose `counts.retired` exceeds 1000*) rather than inventing a retention number here |
| **M-6** | Medium | P6/§9.1 promise the 409 message names the stored `schemaId`, but the family's `message` is unpinned and must not be parsed | P6, §9.1 risk 4, §11 T-9 | the promise is **deleted**; the mitigation is *read `GET /wikis/:id/settings` and inspect `schemaId`*, and the clause states that **no consumer may parse a `message`** |
| **M-7** | Medium | T-12(ii) ("delete the module and the crate still compiles") is impossible — the routes and the bijection reference it | §11 T-12(ii) | restated as a **source census excluding the module, its routes and its registry rows**, over the readers of the settings row, plus the behavioural halves in T-12(i)/(iii) and T-13 |
| **M-8** | Medium | P3's artefact is mis-specified: this repo's decisions are **named kebab rows**, not `D-nn` (which here means a proposal option) | §8 P3, §10 preamble | pinned as **`WIKI-SETTING-<KEY>`**, owner = the **engine supervisor on the consumer's FR**, carrying the consumer spec pointer and the accepted `schemaId`/`schemaVersion`, with the row stating that **Gnosis vouches for none of the semantics** |
| **M-9** | Medium | a **present but unknown** `schemaVersion` could be treated as absent | P1 item 5, P5, P6, §9.1 risk 9 | an unrecognised record is a **loud named failure**, never a silent default — in every consumer rule that reads a setting |
| **L-1** | Low | `invalid_envelope` on `authorship`/`caller` is a **bare top-level** body with no envelope | WCS-3 row 7, W-3, §11 T-15 | says so: `decode_error_response`'s `{code, message}`, no envelope, exactly as §7.1 pins it |
| **L-2** | Low | W-6's "no read surface changes" is false for its own list | W-6 | restated: **no surface but the settings list** changes, and that one changes only because the row was written |
| **L-3** | Low | W-3's code list is incomplete | W-3 | adds `invalid_json`, `unsupported_schema_version`, `unknown_id_format` — the three transport codes the declared body can produce |
| **L-4** | Low | WCS-3's closed sentence must admit the transport codec's own depth limit | WCS-3 (the note after the table), WCS-9 item 1 | the closed list is closed **over the engine's own checks**; the JSON codec's recursion limit is named as a transport decode refusal, not an engine check |
| **L-5** | Low | T-14 must assert newest-first-by-`createdAt` **within a key**, and there is no cell for the path/args mismatch | §11 T-14, T-20 | both added |
| **L-6** | Low | the "settings *document*" escape hatch is a second source of truth for the same policy | §9.1 risk 3, §9.2 **A-7** | the parenthetical is **replaced**: a settings document is refused as a second source of truth for one policy; the record is **the** canonical engine-side policy |
| **L-7** | Low | `GET /documents/:id` decodes the id from `args`, so it is a GET with an F2 body that some proxies drop | R-3, §3.3 step 1 | warned explicitly, with the `§14.2` row-2 citation and the consequence (a proxy that strips a GET body turns the read into `400 invalid_json`) |
| **L-8** | Low | §6's AUTH wording | §6, §6.1 | *two new class constants of two existing encodings*, and the **15-term** sum carrying the 40 → 43 |
| **RV-1** | (instruction) | the decision list must be restructured: the round-trip form (revision 1's D-3) and the `settingKey` half of revision 1's D-1 are settled by the spec, not offered | §10, WCS-2, WCS-9 | settled with their reasons and their consequences kept; the user's list is now **five** numbered decisions |
| **RV-2** | (instruction) | extend INV-2 with the content-risk residual | **INV-2** | the engine states **nothing** about what a settings object may contain — a rule language, a template or a code fragment is stored literally, and that risk is the consumer's, stated plainly beside INV-7's precedent |

**Clause count after this revision: 33** — 6 refusal (R-1…R-6), **9** record
(WCS-1…WCS-8 + **WCS-9 NEW**), **8** wire (W-1…W-7 + **W-8 NEW**), **10**
invariants (INV-1…INV-9 + **INV-10 NEW**), plus the 7-step process (P1…P7), **20**
red-first cells (T-1…T-20), **6** property rows (PW-1…PW-6) and **5** decisions
for the user (D-1…D-5). **Revision 2.1 changes no clause id and no clause
count** — it corrects census arithmetic and adds two clarifying sentences
(N-1…N-5, below).

## REVISION 2.1 — the confirmation pass's census corrections

**What this revision is.** The confirmation pass verified the two golden vectors
reproduce and every revision-2 finding closed, and found the **census arithmetic
wrong in three ways** (N-1), one **missed literal** (N-2) and two **closure
gaps** (N-3, N-4). All five are applied. **The executed total, the cap total and
the matrix derivation are now internally consistent**; no clause id, count or
decision changed.

| # | sev | finding | where it is closed | what changed |
| --- | --- | --- | --- | --- |
| **N-1** | High | §6.1's register totals contradicted its own per-row moves: `AUTH_EXECUTED_TOTAL` was **267 + 6 = 273**, but **both** rows move (+6 each); the cap ceiling was silently exceeded (two cap-equal rows move and nothing was offset); and the matrix was described as `20 × 2 → 23 × 2` when it is **`NON_EXEMPT_ROWS × 2`** | §6.1 (three cells + the re-budget paragraph), the M-2 row above, `docs/next-steps.md` | executed **267 → 279**; cap re-budget `P-IM-44` cap **89 → 95**, `P-IM-48` **84 → 90**, offset `P-IM-47` **61 → 49**, `Σ caps` **400**; derivation **`40 × 2 = 80 → 43 × 2 = 86`**; and the rule that an un-offset cap raise lands a **red register** |
| **N-2** | Medium | the table described `IN_FORCE_ROWS` only as a composition, but `tests/props_a2.rs:329` is a **bare** `const IN_FORCE_ROWS: usize = 41;` | §6.1 (two split rows) | **(a)** the composed constant gains a `SETTINGS_ROW_GROWTH = 3` term; **(b)** the bare literal goes **41 → 44** with its three call sites (`:1241`, `:1586`, `:2979`) |
| **N-3** | Low | `W-8`'s `args.settingKey` refusal is a check outside `WCS-3`'s "closed" sentence | WCS-3 (closing sentence), W-8 | `WCS-3` is closed over the **record's field checks**; the retire route's **args closure is `W-8`'s**; the two together are exhaustive and no check lives outside them |
| **N-4** | Low | the retire's args closure was undecided (closed set, or `settingKey` refused as a one-off exception) | W-8, T-20 | **the args are CLOSED**: any member beyond `caller`/`wikiId`/`authorship` is `400 validation_error`, so `args.settingKey` is **one instance of one rule**, not a special case; justified below, and T-20 now tests **two** members so the boundary has an edge |
| **N-5** | Low | `docs/decisions.md`'s status cell said `D-1…D-6` while the same row's tail said five | `docs/decisions.md` | reads **`D-1…D-5`** |

## 0. Status block

| field | value |
| --- | --- |
| document | gate-1 proposal review — *wiki-specific custom compilation settings for docs* (**REVISION 2.1**) |
| **status** | **APPROVED / GATE 1 CLOSED, 2026-12-22.** The user ruled **all five decisions as recommended** (**D-1…D-5**, recorded verbatim in **§10.2** and in `docs/decisions.md`'s **`WIKI-COMPILATION-SETTINGS`** row — ACTIVE — and the refusal's **`WIKI-COMPILATION-REFUSED`** row, whose §14.12 note **landed** with this closure). **No implementation is authorised by this closure:** §4–§5 are now the **contract** for the settings record, and the **first code unit needs its own go-ahead** from the user (P4, §8). |
| branch | `spec/wiki-compilation-settings`, off `main` @ `20ffcd6` (local, **not pushed** until the close-out commit) |
| date | 2026-12-22 |
| revision | **2.1** — revision 2 applied the independent review's **0 Blocker / 3 High / 9 Medium / 8 Low** in full; **2.1** applies the confirmation pass's **N-1 (High: census arithmetic)** / **N-2 (Medium: a missed literal)** / **N-3, N-4, N-5 (Low)**, with **no clause id or count changed** (REVISION 2.1 block above). Revision 1 was `394acca`; revision 2 was `61b54f1`. **§13 (errata E2, 2026-12-22) records the unit's TestWriter's five rulings (E2-1…E2-5) and applies them in place — again with no clause id, count, census figure or register literal moved; the errata supersedes any earlier sentence it contradicts.** **§14 (errata E3, 2026-12-22) records the unit's blind set's ten readings (E3-1…E3-10) and the supervisor's S1b envelope-duplicate ruling, applied in place on the same terms — no id, count, census figure or literal moves.** **The gate-1 close-out was a status change only.** |
| shape | docs-only; the justified zero-row `PBT-GATE-MANDATORY` exemption (`engine-wire-contract.md` §14.1's precedent). No red set is owed by **this** branch; the engine unit this approval would authorise owes its own (§11). |
| trigger (a) | inbound **`FR-GNOSIS-01`** — Emerald asks Gnosis to compile a stored `emerald-code-graph/1` document graph to text |
| trigger (b) | the user's ruling on that ask: **Option 0 — *"Take 0 for now"*** — the engine adds **no** document→bytes compiler |
| trigger (c) | the user's follow-on ask: *"a process for adding wiki-specific custom compilation settings for docs"* |
| verdict | **APPROVED at gate 1 (2026-12-22)** — the refusal recorded first (§3, landed as `engine-wire-contract.md` **§14.12**), one additive opaque record family (§4–§5, now contract), and a seven-step process (§8) |
| what this branch lands | this file; **two `docs/decisions.md` rows — both now ACTIVE** (`WIKI-COMPILATION-REFUSED`, `WIKI-COMPILATION-SETTINGS`); the **`engine-wire-contract.md` §14.12 refusal note**; one `docs/HANDOFF.md` consumer notice (§Appendix B); **one defect row (`docs/defects.md` `WCS-P4`)** and **two tracker rows** (`next-steps.md` CURRENT WORK, `pending.md`) — M-4/M-5 |
| what this branch does **not** land | any route, any wire code, any `StoreError` variant, any `/changes` kind, any `src/` byte, any test — and **no implementation authority**: approval of the *contract* is not authorisation of a *unit*** |
| census **in this branch** | **nothing moves** (§6 states the figures the approved engine unit *would* move, and §6.1 enumerates **every derived literal**, so that unit re-derives rather than guesses) |
| census **at the close-out** | rows **41**, paths **35**, registrations **36**, AUTH **40**, §11 codes **24**, `StoreError` **24**, kinds **21**, `ENGINE_ENDPOINTS` **11**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**, `registrySchemaVersion` **3** — all **unmoved**, the §14.12 note included |
| census **owed by the unit, when authorised** | rows 41 → **44**, distinct paths 35 → **37**, live `router()` 36 → **38**, non-exempt AUTH 40 → **43**; the rest unmoved; plus the register literals of §6.1 (executed **267 → 279**, caps re-budgeted to stay **400**) |
| gate state | **GATE 1 CLOSED (2026-12-22).** Contract in force; **spec gate not open, no code authorised, no TDD stage started.** The next action is the user's go-ahead for the settings-record unit (P4). |
| authority | `docs/specs/gnosis.md` §4.1.1/§4.1.3, §4.2.1–§4.2.5, §4.2.7.2, §4.2.8, §4.9.2, §5.5; `docs/specs/engine-wire-contract.md` §14.1, §14.2 row 2, **§14.12 (this closure's note)**, §14.11, §14.11.1, §4.6/§4.7, §11; `docs/decisions.md` `GNOSIS-OWNS-ITS-CONTRACT`, `ONTOLOGY-SHOULD-HAVE-U2-LANDED`, **`WIKI-COMPILATION-REFUSED`**, **`WIKI-COMPILATION-SETTINGS`**; `docs/specs/ontology-surface-spec.md` §3.4 |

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
  the engine stores and returns and **never interprets** (§4, WCS-1…WCS-9).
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
| **R-1** | **THE REFUSAL** | **The engine does not compile a stored document graph to text — for any consumer schema, at any version, under any route, method or configuration name.** There is no compile route, no compile method, no renderer, no template evaluation and no "preview". The engine's graph model is **closed at four node kinds** (`content`, `fact`, `reference`, `community` — `gnosis.md` §4.2.1, §4.2.8.3) and **nine edge kinds** (the seven structural `link`/`embed`/`crosslink`/`doc-head`/`next-section`/`doc-end`/`doc-child`, plus the semantic `relation` (§4.2.7.2) and the `member` edge a community is declared with (§4.2.8.3)) — and **none of them is a `line` kind**, so "line nodes" are not an engine concept and a compiler would have to invent one, i.e. change the contract for one consumer's document schema. A compile output is also not a graph structure: it cannot be derived from the store without the consumer's schema, so under §4.2.7.2 it can be neither an authoritative structure nor a **rebuildable derived index** over one — the engine could never establish that the artifact it produced is correct. **Any future proposal that makes the engine understand a compilation setting re-opens this clause** (§9.1 risk 1), and the correct vehicle for it is a new gate-1 review, not a patch to this record. | `gnosis.md` §4.2.7.2 (single source of truth; derived indexes are rebuildable), §4.2.1–§4.2.3 (the node/edge kinds), §4.2.7.2 (the `relation` edge), §4.2.8.3 (the `member` edge), §5.5 (the Emerald edge is graph editing, not rendering); `decisions.md` `GNOSIS-OWNS-ITS-CONTRACT` |
| **R-2** | **`FR-GNOSIS-01` IS DECLINED WITH REASON** | The FR is **declined**, and the reason is recorded — not as policy taste, but as three properties of this backend: **(a) schema-agnostic.** The engine's model is the node/edge/property contract (§4.2.1–§4.2.3). It has **no `line` kind**, so "line nodes" are not an engine concept; a compiler would have to invent one, i.e. change the contract for one consumer's document schema. **(b) Version coupling.** A consumer-schema compiler makes **every revision of that schema a Gnosis unit** — the engine's release cadence becomes a function of another repo's schema history, which is the opposite of a schema-agnostic backend. **(c) The oracle is elsewhere.** Correctness of the emitted text is defined by the consumer's schema, which this repo cannot test against; the engine would ship an artifact whose conformance it cannot judge. The user's ruling: **Option 0 — *"Take 0 for now"***. | §4.2.1–§4.2.3; §4.2.7.2; the FR and its two reviews (engine-side **20** findings, consumer-side **16**; both recommended refusal — consumer-side artifacts are cross-repo and **unverifiable from this role**) |
| **R-3** | **THE CONSUMER'S COMPILE DUTY, DOCUMENTED** | The compile duty is the **consumer's**, and the engine's obligation is **information sufficiency**, not byte fidelity. The sufficient read is **`getDocument`** — `GET /documents/:id` (`engine-wire-contract.md` §14.2 row 2; the `documentId` is read from the envelope body, `p1a-document-crud-wire.md` §4.2) returning the store's `Document` body, whose `graph` carries the document's **nodes and edges** (`gnosis.md` §4.1.1). Cross-document assembly additionally reads the adjacency primitives `edgesForDocument`/`edgesFrom`/`edgesTo`/`edgesByKind`/`docHeadForDocument` (§4.2.5), the fact reads, and the wiki's document list. **Nothing a reader needs is missing from that set; what is missing is the policy — which is what §4 supplies.** **One operational warning, so the consumer is not surprised (L-7):** `getDocument` is a **GET whose identifier lives in the F2 body**, not in the path (§14.2 row 2 — the CRUD family reads no `:id` segment), so a proxy, a fetch wrapper or an HTTP client that strips a GET body turns this read into `400 invalid_json` before the engine sees an id. Send the body; if a hop refuses to, the fallbacks are `GET /documents` (also body-carried) or the adjacency routes, never a path-only GET. | §4.1.1, §4.1.3 (`getDocument → Document`), §4.2.5; `engine-wire-contract.md` §14.2 row 2 (and rows 1–11's *"a body is required on every path"* posture), §14.8/§14.9 (the fact reads/writes), `p1a-document-crud-wire.md` §4.2 |
| **R-4** | **THE REFUSAL IS RECORDED AS AN ADDITIVE APPENDIX** | The refusal lands in `engine-wire-contract.md` as an **additive §14.12 refusal note** — the §14.1 `REFUSED` precedent: a blockquote stating the refusal in terms, the consumer's duty and its name, with **no route, no §11 code, no `StoreError` variant, no `/changes` kind, no `ENGINE_ENDPOINTS` row, no golden and no clause of §14.1–§14.11 moved.** The text to land is drafted verbatim at §3.4 so the landing pass has nothing to invent. | §14.1 (the `GRQ-8` refusal precedent); §14.7's *"additive only"* preamble convention |
| **R-5** | **THE SETTINGS RECORD IS NOT A PARTIAL COMPILER** | The record in §4 is **not** a compile surface and must not be read as one. It holds consumer-authored bytes; the engine **never reads it during any document operation** (§7 INV-4), never derives anything from it, never reports it as part of a document, and never consults it to decide whether a document is valid, complete, publishable or fresh. A consumer reads its own setting and compiles **in its own process**. If a later proposal wants the engine to *act* on a setting, R-1 is the clause it must re-open. | §4.2.7.2, §4.2.8.4 (a manual declaration is authoritative and is never overwritten by an automatic computation — the record is the *declaration* half and there is no automatic half); §9.2 |
| **R-6** | **WHAT IS NOT REFUSED (the boundary of the refusal)** | The refusal is about **emitting text from a schema the engine does not own**. It refuses nothing else: the structural reads stay (documents, adjacency, facts, triples, the `should`-have view); §4.2.8's manual-override principle stands unchanged; and a consumer remains free to store **any** policy it likes in §4's record. The line is exact: **the engine may hold the policy; it may not hold the meaning.** | §4.2.5, §4.2.7.3, §4.9.2; §4.2.8.4 |

### 3.3 The information-sufficient path, spelled out (what Emerald reads)

For the record's benefit, since R-3 is a consumer obligation:

1. `GET /documents/:id` per document (the `Document` body: `graph.nodes`,
   `graph.edges`, `revision`, `state`, metadata) — the document's own body.
   **This is a GET carrying an F2 body** (`documentId` in `payload.args`); see
   R-3's warning before wiring it through a proxy. **(E3-10) This is also the
   reading the settings unit's revision assertion takes:** the snapshot is
   `payload.result.revision` from that body, corroborated by a
   `base_revision`-anchored `updateDocument` that still applies after the
   settings writes — so "a settings write moves no document" is proven through
   the served read and the write precondition, never through a list projection.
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

*(**LANDED 2026-12-22** as an additive subsection after §14.11.1 — the
gate-1 close-out's deliverable. This block is kept as the drafting record; the
landed text in `docs/specs/engine-wire-contract.md` is the source. No route, no
code, no census row moves.)*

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
> > §4.2.1–§4.2.3): **four** node kinds (`content`/`fact`/`reference`/`community`)
> > and **nine** edge kinds (the seven structural
> > `link`/`embed`/`crosslink`/`doc-head`/`next-section`/`doc-end`/`doc-child`
> > plus the semantic `relation`, §4.2.7.2, and the `member` edge a community is
> > declared with, §4.2.8.3) — and **none of them is a `line` kind**, so "line
> > nodes" are not an engine concept and a compiler would have to invent one. A
> > compile output is not a graph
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

**WCS-2 — THE GRAMMARS.** Two of the three are **settled by this spec** (RV-1);
the third is a user decision because it is a naming policy, not a derivable fact.

| field | grammar | status | rationale |
| --- | --- | --- | --- |
| `settingKey` | **`^[a-z][a-z0-9_-]{0,63}$`** — byte-identical to §14.11's `ruleKey` grammar (E1-1) | **SETTLED** (not offered — RV-1) | **(E3-1/E3-2)** the precedent, reused **because** it is the same record-key shape: lower-case, ASCII, hyphen and underscore legal, **no dot**, 1–64 bytes. Two record-key grammars in one engine would be gratuitous, and the §14.11 grammar is already specified, tested and documented. **Consequence, kept in the doc:** a dotted namespace is *not* a key — `emerald.compile.target` is refused, and the namespace belongs in `schemaId`, which is where a consumer's identity already lives. **Dots are therefore legal in `schemaId` alone (E3-1)**, and the tail class admits a **trailing hyphen** (`trailing-` is a well-formed key) — E3-2 pins the position the prose named only as "hyphen and underscore legal" |
| `schemaId` | **`^[a-z][a-z0-9._-]{0,63}$`** — dots **legal**, **slash refused** | **PROPOSED — D-1** | **(E3-1)** dots are legal **here and nowhere else** (a `settingKey` has none: WCS-2 row 1) because a consumer schema id is a reverse-domain-shaped identifier (`ai.emerald.codegraph`, `astrographer.doc`); **the slash is refused** because consumer schema ids in the wild carry their version as a slash segment (`emerald-code-graph/1`) — this record **decomposes** that into `schemaId: "emerald-code-graph"` + `schemaVersion: 1` rather than storing a versioned string in the id, so (a) the version is a comparable integer, (b) the identity cannot drift by a caller spelling `1` in the name, and (c) a bump is a version change, not a new schema. The user's call is dots-or-not; the slash refusal is what the decomposition requires |
| `schemaVersion` | integer, **≥ 1**, and ≤ 2^31−1 | **SETTLED** | a **representability** bound, not a meaning: ≥ 1 because a schema version is 1-based, and an i32 ceiling because every store column and every consumer language can carry it. The engine never compares it to a registry, never orders two of them, and never infers "newer" (WCS-4 items 3–4) |
| `wikiId` | the store's wiki id (as everywhere) | **SETTLED** | an unknown wiki is `404 wiki_not_found` (§5 W-3) |

**WCS-3 — WHAT THE ENGINE VALIDATES (structural only; closed over the engine's own checks).** This list
is **closed**: if a check is not here, the engine does not perform it. It is
closed **over the engine's checks only** — the JSON codec has a recursion limit
of its own, so a `settings` value nested past it is refused by the
**transport** as `400 invalid_json` before any engine check runs (see the note
below, L-4). **Scope of that closure, stated exactly (N-3):** `WCS-3` is closed
over the **record's field checks** — the members of the declaring payload. The
**retire route's `args` closure is `W-8`'s**, not this clause's, because a
retire carries no record fields at all; **`WCS-3` and `W-8` together are
exhaustive**, and no engine check on this family lives outside the two.**

| # | check | refusal |
| --- | --- | --- |
| 1 | `settingKey` matches its grammar (WCS-2) | `400 validation_error`, naming the field |
| 2 | `schemaId` matches its grammar (WCS-2) | `400 validation_error`, naming the field |
| 3 | **(E2-2)** `schemaVersion` — **the two failure shapes are deliberately split by layer.** An **ABSENT** `schemaVersion` is a **transport decode failure** (the field is required in the declaring payload), so it is the **bare top-level `400 invalid_envelope`** with **no envelope** (`decode_error_response`, §7.1) — the transport refuses before an engine validation runs. A **PRESENT** value that is not a JSON integer in `[1, 2^31−1]` (a float, a string, `0`, a negative, or a value past the bound) is an **engine** refusal: `400 validation_error` at **`payload.error`**, naming the field. | absent ⇒ **bare `invalid_envelope`**; present-but-out-of-range ⇒ **`validation_error` at `payload.error`** |
| 4 | **(E3-7)** `settings` **is present** and **is a JSON object** — an array, a string, a number, a boolean, `null`, or an absent member is refused | `400 validation_error`; **`settings` is never defaulted to `{}`** (contrast §14.11 clause 4's `params`, where the family *does* admit `{}` for an omitted `params`; a setting has no such meaning, and defaulting one would be the engine inventing policy — §7 INV-6). **An ABSENT `settings` is this engine refusal at `payload.error`, deliberately NOT the row-3 bare-`invalid_envelope` split** (E3-7): the two absences have different shapes and both are pinned |
| 5 | the **canonical serialisation** of `settings` (WCS-9) is **≤ 8192 bytes** (the proposed cap, D-2) | `400 validation_error` with a pinned message that names the measured size and the cap |
| 6 | the wiki holds **≤ 16 live** settings (the proposed cap, D-2), checked on declare after the identity lookup | `400 validation_error` with the pinned message *"a wiki may hold at most 16 live settings; this wiki has 16 — retire one before declaring another"* (the §14.11 clause 5 message's shape) |
| 7 | `authorship` is present and well-formed; `caller` is present (decode layer) | **`400 invalid_envelope`** — and it is a **bare top-level** `{code, message}`, **no envelope**, rendered by `decode_error_response` (§7.1): the transport refuses before a payload exists (L-1). The A1/A2 family's rule; §14.3, §14.8 clause 1 |
| 8 | the wiki exists | `404 wiki_not_found` |
| **9** | **NEW — no object inside `settings` has a duplicate member name** (`{"a":1,"a":2}` at any level) — **(E3-8): on the DECODED name**, so `{"dup":1,"\u0064up":2}` is the same duplicate | `400 validation_error`, naming the path to the duplicated name. **Why it is a check, not a footnote (M-1):** a JSON parse silently keeps the last value, so without this row the record *would* prune — and WCS-7's "never prunes" would be false. The check is **structural** (a repeated name in the JSON text is a well-formedness question, not a meaning one), it does not read any key's semantics, and it is the only reason WCS-7 can be stated as a guarantee. **E3-8:** "the JSON text" means the member **names the text decodes to** — an escape-spelled repeat (`\u0064up` for `dup`) is the same name and is refused |

*Three consequences worth stating, because they are the only places a caller can
be surprised: (i) a `settings` value whose nesting exceeds the JSON codec's own
recursion limit fails to **decode**, so it is the transport's
`400 invalid_json` — the **codec's** bound, not an engine check, and the engine
proposes **no explicit depth cap** of its own (L-4); (ii) the cap in row 5 is
measured on the **canonical** form (WCS-9) — the very bytes the engine stores
and hashes — so a caller can compute it locally and cannot be refused for
whitespace or key order it sent; (iii) rows 1–3 and 6 refuse **before** any
write, so a refused declare leaves the store byte-identical (§11 T-16).*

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
consumer schema, and it must re-open R-1. One check reaches inside `settings` —
WCS-3 row 9's duplicate-member-name refusal — and it is a **well-formedness**
check on the JSON text (a repeated name is not a value ambiguity the caller may
"mean"), not a semantic one: it reads no key's meaning and refuses no key's
presence, type or value.*

**WCS-5 — THE LIFECYCLE AND THE EDIT PATH.** Declaring is **idempotent by
content** for a **live** row: same `(wikiId, settingKey)` + same `contentHash` ⇒
**`200 applied:false`**, no write, no token, the same view. **(E2-1) `schemaId`
is OWNERSHIP, not content — so the two branches split before the hash is even
compared:** **same `schemaId`, with a changed `schemaVersion` or changed
`settings` ⇒ the ATOMIC REPLACE** (D-4(C): the tombstone and the new live row in
one transaction, one token, §5 W-4/§7 INV-10); **a DIFFERENT `schemaId` under a
live key ⇒ `409 conflict`, the holder unmoved and nothing written** — ownership
does not transfer by declaring, it transfers by **retire then declare**. The
409 therefore never means "content changed" under D-4(C); it means "this key
belongs to another schema". Retire is a **tombstone**: it
keeps `createdAt` and `authorship`, adds `retiredAt`/`retiredBy`, never deletes,
and retiring twice is `200 applied:false`. **A retired key is re-declarable**: a
declare when only retired rows exist **creates a new live row** — and the new
row's `schemaId` may be **any** schema, because a retired key has no holder
(that is the ownership-transfer path, D-5) — and the tombstones stay, newest-first
by `createdAt`.

> **The 409 IS expressible here — and that is a deliberate difference from the
> ontology type family.** §14.11 clause 5's rule record gets its 409 from
> `contentHash`; but the *ontology type* family cannot reach that branch from
> the wire at all, because its content hash is **derived from the key**
> (`ontology-surface-spec.md` §3.4: *"Same key + different content is not
> reachable from the wire … the 409 branch is reachable only through the test
> seed"*). **This record's identity is `(wikiId, settingKey)` and the hash is
> NOT part of the key**, so a declare with a different `schemaId` under a live
> key is a wire-reachable request the engine must answer — and **(E2-1)** that
> is exactly the branch whose answer is **`409`** once D-4(C) is in force: the
> 409 here is **live, wire-reachable and must be tested from the wire**, exactly
> as in the rule/waiver family
> (§14.11 clause 5) and unlike the type family. Pinning this now is what stops
> a later implementer copying the type family's caveat into a record where it
> is false. **(H-3 note:** the 409 is the default *because* the replace path was
> a decision — with D-4(C) taken, the branch that disappears is the
> **same-schemaId, changed-content** 409 (it becomes the replace). **The 409
> branch itself does NOT disappear: it stays wire-reachable through an ordinary
> declare carrying a DIFFERENT `schemaId` (E2-1), and that is the branch a
> TestWriter must drive from the wire.** The same-schemaId-changed-content
> refusal is then asserted only through the test seed, exactly the mirror image
> of the type family's caveat. Either way, **both** readings are pinned: which
> request replaces, and which refuses.)
>
> **The lifecycle branch taken is the *waiver* branch, not the *rule* branch.**
> §14.11 gives two: a retired **rule key is terminal** (a re-declare is `409`);
> a **waiver identity** is re-declarable once its live row is retired, at most
> one live row at a time. This record takes **the waiver branch**, because a
> `schemaVersion` bump — and any content edit — must be a write that **preserves
> history**; a terminal key could never be bumped, which would make the record
> unversionable. The cost, stated plainly: `settingKey` is **not** a
> permanently-claimed name, `counts.retired` grows **per edit** (not per version
> bump — H-3), and the list is newest-first. The terminal rule and the in-place
> versioned row are priced at **D-4** (§10); the third option — **atomic
> replace** — is the recommendation, and its cost is only that the same request
> becomes two rows instead of one.

**WCS-6 — THE CAPS.** **Proposed:** the **canonical** `settings` serialisation
(WCS-9) ≤ **8192 bytes**; **16** live settings per wiki; `settingKey`/`schemaId`
≤ 64 bytes via their grammars. The implied per-wiki ceiling is
`16 × 8192 = 128 KiB` of policy — a bound the engine enforces only through the
two caps, never by a third. A retire **frees a live slot** (the cap counts live
rows, not rows). Both numbers are the user's to set (**D-2**); the review's
recommendation and the reasoning — a compilation policy is a few hundred bytes of
keys and templates, so 8 KiB per setting is generous by an order of magnitude,
and 16 keys covers a template + numbering + fences + front matter + link policy
set with room to spare — are recorded so a later tightening is a decision, not a
drift. **Tombstones are not capped here:** the history grows per edit and is
**not compacted** by any surface (§9.1 risk 8), and the growth is filed as
`docs/defects.md` **`WCS-P4`** with its trigger rather than given an invented
retention number in this pass (M-5).

**WCS-7 — THE OPACITY GUARANTEE (the round trip).** Three obligations, and the
exact boundary between them:

1. **Value-faithful.** For every accepted `settings` object, a read returns a
   JSON value **equal** to the one authored — every key including unknown ones,
   every nesting level, every array element, every string byte (unicode,
   escapes, non-BMP, RTL), and every number as a number of the same kind
   (`1` stays an integer, `1.0` stays a fractional number). The engine never
   **rewrites, normalises, coerces, prunes, sorts-by-meaning or upgrades** it.
   Duplicate member names are refused at the door (WCS-3 row 9) precisely so
   that "never prunes" is true rather than aspirational (M-1).
2. **Key order aside — SETTLED, not offered (RV-1).** The engine does **not**
   promise to return the caller's own bytes: it stores and serves the
   **canonical serialisation pinned in WCS-9** (keys sorted, no insignificant
   whitespace, `serde_json` escaping). A caller must never parse the response to
   recover *its* formatting, and must never depend on member order. **Why this
   is settled rather than a user decision:** the alternative (store the authored
   bytes verbatim) makes idempotency order-sensitive — a re-sorted re-declare
   would `409` instead of `applied:false` — makes the hash depend on the
   caller's formatting, and requires the engine to hold a byte slice it must
   also parse, i.e. two representations of one value. There is no configuration
   under which the alternative is better, so offering it would be a false
   choice; **the consequence is kept visible: a consumer cannot recover its own
   bytes and must not try.**
3. **Read-stable.** Any two reads of one unchanged row return **byte-identical**
   bodies. A consumer may therefore hash what it read and compare it with a
   later read; combined with `contentHash` (§4.7, WCS-9) — **the only
   change-detection signal**, since no feed row exists (§5 W-6) — that is its
   change-detection mechanism (§8 P7).

**WCS-8 — THE AUDIT FIELDS.** `authorship` (`{source, authority}`, the A1
record) is **required** on declare and on retire and is stored verbatim; the
engine records, it never arbitrates who may declare a setting — authorization is
the transport's Bearer token (`engine-wire-contract.md` §14.5, §14.11 clause 7).
`caller` is a decode-layer presence check only. `createdAt`/`retiredAt` are the
lifecycle's timestamps and are never rewritten. `contentHash` is **derived**,
never authored (WCS-9/§4.7).

**WCS-9 — NEW — THE CANONICAL SERIALISATION AND THE HASH PREIMAGE (H-1).**
*Four normative clauses depended on "canonical serialisation" and none defined
it: the byte cap was not consumer-computable, the `contentHash` preimage was
unstated, and the hash is the only change-detection signal. This clause is the
definition, and it names the **existing** canonicaliser rather than inventing a
second one.*

**1. The canonicaliser is the sibling family's, by name.**
`relate::should::canonical_json` (`src/relate/should.rs:809`) — the function
`rule_content_hash` and `waiver_content_hash` already hash through. It is
reused, not reimplemented: one canonical form in the engine, exactly as there is
one record-key grammar (WCS-2).

**2. The canonical form, pinned.** For a JSON value:

- **objects** — member names **sorted by byte order** (`&str` comparison, i.e.
  UTF-8 byte order; the same sort `canonical_json` performs), each rendered as
  `"<name>":<value>`, joined by `,` inside `{}`;
- **arrays** — elements in **authored order**, joined by `,` inside `[]`;
- **no insignificant whitespace** anywhere — no spaces after `:` or `,`, no
  newlines, no indentation;
- **strings** — `serde_json`'s escaping, exactly: `"` → `\"`, `\` → `\\`, the
  five short forms `\n` `\t` `\r` `\b` `\f`, every other C0 control as
  `\u00XX` (lower-case hex digits, four digits). **The solidus `/` is NOT
  escaped.** **Non-ASCII is NOT escaped** — a non-BMP character (e.g. `🚀`)
  is emitted as its **raw UTF-8 bytes**, never as a surrogate pair and never as
  `\uXXXX`; the canonical form is therefore a **byte string in UTF-8**, and the
  cap and the hash are measured over those bytes;
- **numbers by kind** — an integer stays integral (`1`), a float is
  `serde_json`'s shortest round-trip rendering (`0.5`, `1.0`); no coercion
  between the kinds in either direction;
- **`true`/`false`/`null`** — their JSON literals.

**3. The `contentHash` preimage and function, pinned.**

```
preimage = schemaId + "\u{1e}" + decimal(schemaVersion) + "\u{1e}" + canonical(settings)
contentHash = fnv1a(preimage.bytes())                 // FNV-1a, 64-bit
            // offset basis 0xcbf29ce484222325, prime 0x00000100000001b3
            // rendered as 16 LOWER-CASE hex digits, zero-padded
```

`\u{1e}` (RECORD SEPARATOR) between terms is the sibling family's separator
(`src/relate/should.rs:844-851`, where `rule_content_hash` composes
`{arm}\u{1e}{kind}\u{1e}{params}\u{1e}{severity}` and the arm's own composite
uses `\u{1f}`, UNIT SEPARATOR). Settings needs no `\u{1f}` term, and the
separator is **unambiguous by construction**: two of its three parts are
grammar-constrained ASCII strings (WCS-2, whose grammars exclude every control
character), and the third is the canonical JSON text, in which `serde_json`
**escapes every C0 control** — U+001E included, as `\u001e` — so a raw `0x1E`
byte can never appear inside a canonical string. `decimal(schemaVersion)` is
ASCII decimal, no sign, no padding, no leading zero. `schemaId` is emitted as
its literal bytes (its grammar is ASCII, so no escaping question arises). The
hash function and its rendering are the family's `fnv1a`
(`src/relate/should.rs:798`).

**4. The golden vector (a TestWriter pins this byte-exactly).**

```
schemaId      = "emerald-code-graph"
schemaVersion = 1
settings (as authored, unsorted) =
  {"template":"# {{title}}","path":"a/b","heading_start":2,"ratio":0.5,"sigil":"🚀"}

canonical(settings) =
  {"heading_start":2,"path":"a/b","ratio":0.5,"sigil":"🚀","template":"# {{title}}"}
  (84 UTF-8 bytes — keys sorted: heading_start < path < ratio < sigil < template;
   the solidus in "a/b" NOT escaped, the emoji as its raw 4-byte UTF-8 sequence,
   0.5 as a float, 2 as an integer)

preimage    = emerald-code-graph \x1e 1 \x1e {the 84 canonical bytes}
contentHash = b0fcf23a292b85d9
```

A second, degenerate vector for the empty object: `schemaId =
"emerald-code-graph"`, `schemaVersion = 1`, `settings = {}` ⇒
`canonical = {}` (2 bytes) ⇒ `contentHash = d4fd71564a2ea637`. Both values are
FNV-1a 64-bit over the stated bytes and are reproducible by any implementation;
they exist so the TestWriter has something to be **red** against before the code
exists, and so a consumer can validate its own local implementation.

**5. Stability — this is a record-format change if it moves.** The canonical
form, the preimage's term order and separators, and the hash function's
parameters are **part of the stored format**, not an implementation detail: two
of them are what `contentHash` *is*, and the third is what the byte cap measures.
**Changing any of the three is a record-format change** — it requires its own
version decision (the store's record-format version, `registrySchemaVersion` if
it applies, and a migration story for rows hashed under the old rule), and it
must re-open this clause. It is **not** a refactor.

### 4.7 `contentHash`, precisely

The preimage, the canonicaliser and the hash function are pinned in **WCS-9**;
this subsection states only what the hash **means**. It is derived over
`(schemaId, schemaVersion, settings)` — all three, because all three are the
declaration. Consequences, each of which a test cell owns (§11):

- a re-declare that changes **only** `settings` content is a 409 (live row) — or
  an atomic replace, under D-4(C);
- a re-declare that changes **only** `schemaVersion` is a 409 (live row) — a
  bump is a replace (WCS-5, D-4), so it can never silently change what a live
  row means;
- a re-declare that changes **only** member order or whitespace is
  `applied:false` (the canonical form is what is hashed) — which is why WCS-7's
  "key order aside" and `contentHash` are the same rule seen twice;
- a re-declare that changes **only a duplicate member name's order** is refused
  outright (WCS-3 row 9) — the hash never sees an ambiguous object;
- **(E2-1) the hash is compared only WITHIN one owner.** `schemaId` is ownership
  (WCS-5): a declare carrying a different `schemaId` under a live key is refused
  **before** any hash comparison, so the preimage's `schemaId` term never
  decides a transfer — it only makes one owner's declaration distinct from
  another's. `contentHash` therefore answers "is this the same declaration by
  this owner?", never "may this owner be replaced?";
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

**(E2-4) The list read defines exactly three query parameters — `limit`,
`offset`, `includeRetired` — and any OTHER parameter is IGNORED, never refused:**
`?schemaId=emerald-code-graph` on the list is the **unfiltered page** with a
`200` (there is no `schemaId` filter in v1, W-7), a stray `?cursor=` is ignored
alike, and no unknown-parameter refusal exists. This is the §14.11 family's own
tolerance (its list reads ignore a stray parameter), applied literally.

| # | clause | what the shell may rely on | cites |
| --- | --- | --- | --- |
| **W-2** | **THE DECLARE** | `payload.method = "declareWikiSetting"`; `payload.args = { caller, wikiId, settingKey, schemaId, schemaVersion, settings, authorship }`. **(E2-5) `args` IS A CLOSED SET on this route too** — exactly those seven members, and **any other member, `contentHash` included, is `400 validation_error` naming it** (the same rule as the retire route's closed args, W-8/N-4): a caller cannot author the hash (**it is derived, never authored — WCS-8/WCS-9**), and a silently ignored member is the failure mode the closure exists to prevent. **A duplicate member name *in the envelope* (the `args` object itself) is collapsed by the decoder — last-wins — exactly as on every other route, and is OUTSIDE `WCS-3`'s closed field checks (the supervisor's S1b ruling, 2026-12-22); no check is added for it.** An applied declare returns the F2 envelope with `resultVersion: 2`, a present decimal `commitToken`, and `result` = the `WikiSetting` view of §4.1. **`args.wikiId` is authoritative and the path `:id` is decorative** (the `POST /documents` precedent and §14.11 clause 7's rule), so a path/args mismatch is **not** a refusal — the record goes to the wiki the args name. **The retire route is `W-8`; this clause covers the declare only (H-2).** A missing `authorship` or `caller` — and **an absent `schemaVersion` (E2-2)** — is a **bare top-level** `400 invalid_envelope` (`decode_error_response`'s `{code, message}`, **no envelope**), because the transport refuses before a payload exists (§7.1, L-1); a **present** but out-of-range `schemaVersion` is the engine's `validation_error` at `payload.error` instead. | §14.11 clause 1/2/7; §14.8 clause 1; §7.1; WCS-8 |
| **W-3** | **THE REFUSALS AND THEIR PLACEMENT** | An **engine** refusal on the two write routes is `payload.error = {code, message}` inside the F2 envelope; a list-read refusal is **top-level** `{code, message}` (the landed paged-read convention); an unknown method is the closed `422 unknown_method`. **Transport** refusals are **always bare top-level** `{code, message}` with `Content-Type: application/json` and **no envelope**, rendered by the one `decode_error_response` (§7.1): `invalid_json`, `invalid_envelope` — **which is also the shape of an ABSENT required declaring member, `schemaVersion` included (E2-2; a *present* but out-of-range `schemaVersion` is an engine `validation_error` at `payload.error`, never a bare body)** — **`unsupported_schema_version`**, **`unknown_id_format`**, and the `422 unknown_method` for a well-formed body naming no known method (L-1/L-3). Codes used, **all existing** (the §11 table stays **24**): `validation_error` (WCS-3 rows 1–6 and 9, plus the **closed `args`** of both write routes — the declare's (W-2/E2-5) and the retire's (W-8/N-4)), `invalid_envelope` (row 7 — bare, see above), `wiki_not_found` (**404**), `not_found` (retire of a key with no row at all), `conflict` (**409** — reachable from the wire through a **different `schemaId`** under a live key (E2-1), not through a changed content of the same owner), `persistence_unavailable` (**503**, nothing landed, safe to retry). **No new code and no new `StoreError` variant.** All three routes require the boot's Bearer token (only `GET /engine/status` is exempt); a `401` is the transport's closed outcome, not a §11 row. **No consumer may parse a `message`** (M-6): the family's `message` is unpinned. | §14.11 clauses 1/7; §11; §14.5; §7.1 |
| **W-4** | **THE LIFECYCLE ON THE WIRE** | identical live content ⇒ **`200 { …, payload: { method, result: <view>, applied: false } }`** — no commit, no token, the same view (§14.11 clause 5's no-op shape). **A changed declare splits by what changed (E2-1, WCS-5):** **same `schemaId`** with a changed `schemaVersion` or `settings` ⇒ **an ATOMIC REPLACE** — the tombstone and the new live row in one transaction, the response is the new view with one token, no observable window (D-4(C), §7 INV-10, §11 T-18); **a DIFFERENT `schemaId`** under a live key ⇒ **`409 conflict`**, nothing written, the holder unmoved — **ownership does not transfer by declaring** (retire then declare, D-5), and **this is the 409 a TestWriter drives from the wire** (E2-1; the same-schemaId-changed-content 409 exists only under D-4(A)/(B), and under D-4(C) it is the test-seed branch). Retire is a tombstone; retiring twice ⇒ **`applied:false`**; a retire of a key with **no row at all** ⇒ **`404 not_found`**; a retire with only retired rows ⇒ **`applied:false`**. **A retired key is re-declarable** (WCS-5) ⇒ a declare after retirement **creates a new live row — under ANY `schemaId`, since a retired key has no holder —** an applied declare, i.e. a committed write carrying a token, with the tombstones intact. **(E3-3) On an APPLIED write, `applied` is ABSENT or `true`** — the sibling record family omits it — while `resultVersion: 2`, a present token and the view are required; only the NO-OP shape pins exactly `applied:false` with no token. **Every edit — replace, retire, re-declare — adds exactly one tombstone**, so `counts.retired` grows **per edit**. | WCS-5; §14.11 clause 5 (shape), §4.9.2 (tombstone, not delete) |
| **W-5** | **THE LIST, THE COUNTS AND `integrity`** | `GET /wikis/:id/settings` returns `settings` ordered **`settingKey` ascending**, and **(E2-3) WITHIN one `settingKey` the LIVE row comes FIRST, then its retired rows newest-first — the sort key is `createdAt` descending, then `retiredAt` descending, then the content hash** (one live row per key; retired rows only when `includeRetired` is on) — so a key's current value is the first row a consumer sees, and its history follows it, never precedes it. **(E2-3, amended 2026-12-23 — the third term is the CONTENT HASH, not "row identity": identity is a function of `createdAt` and would be degenerate on the tie it exists to break, and a `createdAt` tie is UNREACHABLE at nanosecond resolution, so the term is a total-order guarantee, not an exercised branch, and no test fakes one.)** **(E2-4)** exactly three query parameters are defined (`limit`, `offset`, `includeRetired`, W-1); **any other parameter is ignored, not refused** (`?schemaId=` is the unfiltered page, `200`). Response: `counts {live, retired, cap, total}` — mirroring the rule list — **(E3-4) `total` is present and numeric; the `total = live + retired` identity is NOT claimed for this family**, and page independence is pinned through `live`/`retired` only — and `integrity.duplicateKeys` counting only rows that **violate** the invariant (a key with more than one **live** row); a retire→re-declare history is conforming and stays **0**. **(E3-5) Ordering is asserted by the CONTENT-HASH SEQUENCE of a known declare order, not by timestamp comparison:** E2-3's third term is a total-order guarantee that is unreachable in practice, so a test that parsed timestamps would assert a precision the clause does not promise, and **no test manufactures a tie**. **`counts` describes the wiki, not the page and not `includeRetired`** (the E1-4 rule): `includeRetired` filters only the returned array. `limit` is **1..=100, default 50**; `offset` a non-negative integer, default 0; `offset + limit` past the end is a **200 with an empty array** and both objects present — never 404/416/400; **(E3-9) `includeRetired` is case-insensitive** (`TRUE`/`True`/`false` all accepted), anything else `400 validation_error` naming the parameter; an unparseable `limit`/`offset` is the same 400. | §14.11 clause 1/6; `ontology-should-have-review.md` E1-4 |
| **W-6** | **NO `/changes` ROW, AND THE TOKEN CAVEAT** | **A settings write emits NO `/changes` row and advances no cursor**, and the closed `kind` set stays **21**. Justification: a setting is **declaration-bookmark state** (the model §14.11 clause 7 names for the record family, and §14.7 clause 5's rule for an ontology declaration) — it is not a document, node, edge or fact, nothing derived from it is stored, and **no engine read surface changes because of it — except the settings list read itself, which changes precisely because the row was written** (L-2: that is the only surface whose answer moves, and that is what "no feed row" costs). A feed consumer would have nothing to invalidate. **(E3-6) The token-≠-cursor claim is asserted in its falsifiable form:** the feed head is **unchanged** across the writes (so a settings write occupies **no** feed position) **and** the write's token is **not `head + 1`** — i.e. it is not the next feed position — and the two value spaces are compared only where a shared counter would differ. **The caveat, inherited not introduced:** the `commitToken` on these routes comes from the **relate commit bookmark**, while document/fact tokens come from the change counter — the two value spaces `docs/defects.md` **`SHOULD-P1`** already records; a consumer must not compare a settings token with a document token, and **must not use it as a change-feed cursor**. The lock coupling (**`SHOULD-P2`**) and the "stored as a serialised JSON column, so no query can filter on it" consequence (**`SHOULD-P3`**, and the reason no route filters on a setting's contents) are inherited by reference; **this review files no new defect row for them** (it files `WCS-P4` for tombstone growth, M-5). | §4.9.2 (*"a rule write emits no `/changes` row and advances no cursor"*), §14.7 clause 5, §14.11 clause 7; `defects.md` `SHOULD-P1`/`P2`/`P3`, `WCS-P4` |
| **W-7** | **WHAT THE SHELL MUST NOT EXPECT (v1)** | no compile route, no render, no preview, no template evaluation (R-1); **no `schemaId` filter** on the list (a wiki holds ≤ 16 keys — one request is the whole page; a filter would be a second query surface for no gain) — **and therefore `?schemaId=` is IGNORED, not refused (E2-4/W-1): it returns the unfiltered page with a `200`**; **no per-document** or per-corpus settings (N-5, §9.2); no setting read on any document route — a document body never carries a setting; no engine-side default, inheritance or fallback when a key is absent; **no meaning-based validation** of any kind (WCS-4); no settings-driven validation of a document; no `/changes` frame (W-6); no by-key `GET` in v1 (the list is the read — a by-key read later is a route row, i.e. a surface change at P4, §8); **no authored `contentHash`** (E2-5 — the declare's args are closed and the hash is derived, WCS-8); and **no `schemaId` in a refusal message you may parse** (M-6). **(E3-10)** the document revision a settings cell compares is read through §3.3 item 1's GET-with-body (`payload.result.revision`) and corroborated by a `base_revision` update, never through a list projection. | WCS-4, WCS-6; §7 INV-4/INV-6; §9.2 |
| **W-8** | **NEW — THE RETIRE ROUTE (H-2)** | `POST /wikis/:id/settings/:setting_key/retire`, `payload.method = "retireWikiSetting"`, `payload.args = { caller, wikiId, authorship }`. **The key is the path segment and the path segment is authoritative.** **`args` IS A CLOSED SET (N-4):** any member beyond `caller`, `wikiId` and `authorship` — `settingKey` included — is **`400 validation_error` naming the offending member**. `args.settingKey` is therefore **one instance of one rule, not a special case**: an ignored member would let a caller believe it had addressed a key it did not, and a *silently dropped address member* is precisely the failure mode this record exists to prevent. **Why closed rather than "refuse the identity, ignore the rest":** an exception list makes the boundary untestable at its edge (every unknown member is a new judgement) and gives one member a privilege the others lack for no reason a reader can see; the family's record writes already refuse on their declared members (`caller`/`authorship` presence is a refusal, not a default), so *closed* is the family's posture applied literally. **`args.wikiId` is authoritative for the wiki and the path `:id` is decorative** (§14.11 clause 7's rule), so a path/args mismatch is **not** a refusal: the tombstone lands in the wiki the args name. The response is the F2 envelope carrying the retired view with `resultVersion: 2` and a token on an applied retire, or `applied:false` with no token when there is nothing to retire (§14.11 clause 5's shape). `authorship` is required (WCS-8). **The family divergence, stated and justified:** the **rule** retire takes its key from the **path** (`/rules/:rule_key/retire`) and the **waiver** retire carries its identity in **args** (`/waivers/retire`), because a waiver identity is three terms and no path segment can express it. Settings has a **two-term** identity whose second term is a single grammar-constrained token, so it takes the **rule** shape: one segment, authoritative, and no redundant args copy that could disagree with it — which is also why the closed set admits only three members. | §14.11 clause 1 (the rule retire's path form) and clause 5 (the waiver retire's args form) and clause 7 (path vs args authority); WCS-8; WCS-3's closure scope (N-3) |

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
| non-exempt AUTH rows | **40** | **43** | all three are non-exempt (`/engine/status` stays the single exemption); the two write routes are envelope-encoded, the list is a plain-JSON read — **two new class constants of two existing encodings**, so the **15-term** sum carries `40 → 43` while no class kind is invented (L-8; §6.1) |
| `ENGINE_ENDPOINTS` | **11** | **11** | unmoved — no CRUD path |
| §11 wire codes | **24** | **24** | unmoved — every refusal is an existing code (W-3) |
| `StoreError` variants | **24** | **24** | unmoved |
| `/changes` `kind` set | **21** | **21** | unmoved — **no settings write emits a feed row** (W-6) |
| `BATCH_METHODS` | **8** | **8** | unmoved — no batch method declares a setting (a batch op would be a separate surface decision) |
| `INIT_CONSTRAINTS` | **7** | **7** | unmoved — the one-live-row invariant is enforced by the declaration lock, not an eighth native constraint (§14.11's precedent) |
| `registrySchemaVersion` | **3** | **3** | unmoved — **no record-format change** (and WCS-9 says why a canonicaliser change *would* be one) |

**Recommended: no `/changes` row and no new `kind`** (W-6). It is the §4.9.2 /
§14.11 / §14.7 precedent, it is what keeps the closed 21-token set closed, and
it is what makes the settings surface cost three rows and no schema. The price
is that a settings write is **not** observable from the feed — the consumer's
change detection is a re-read and a `contentHash` comparison (P7), and the
token caveat is `SHOULD-P1`'s, already recorded.

### 6.1 The derived literals the unit actually moves (M-2, L-8)

**This is the list the first draft under-counted — and the confirmation pass
found it had *still* under-counted by one site (N-2).** The surface change is
not "three docs figures": the route census is asserted **in code and in tests**
in some **two dozen** places across a dozen-plus files, and each one is a literal
that goes red when the routes land. The figures below are re-derived from the
tree (not from prose): `src/server.rs::route_bijection()`'s row count (`41`
today, counted), the four `tests/auth_transport_conformance.rs` /
`tests/props_auth.rs` count constants, **both** copies of `IN_FORCE_ROWS` (the
composed one and the bare one), and the register's own case/executed/cap totals.
**Two names are deliberately listed twice because two *different* constants
carry them** — a composition-only note would have missed the bare literal, which
is exactly the kind of miss that reaches green and then reddens a later unit.

| site / literal | now | after | where |
| --- | --- | --- | --- |
| `route_bijection()` rows (`TOTAL_ROWS`) | **41** | **44** | `src/server.rs:149` (the table); `tests/auth_transport_conformance.rs:183`, `tests/props_auth.rs:459` |
| `DISTINCT_PATHS` | **35** | **37** | `tests/auth_transport_conformance.rs:206`, `tests/props_auth.rs:473` |
| `ROUTER_ROUTE_CALLS` | **36** | **38** | `tests/auth_transport_conformance.rs:196`, `tests/props_auth.rs:467` (the bin's `.route(` count; `tests/props_gnosis_server.rs:947` **parses** it from source, so it needs no edit) |
| `NON_EXEMPT_ROWS` | **40** | **43** | `tests/auth_transport_conformance.rs:186`, `tests/props_auth.rs` (the same constant) |
| `TWO_VERB_PATHS: [&str; 6]` | **6** | **`[&str; 7]`** | `tests/auth_transport_conformance.rs:211`, `tests/props_auth.rs:476` — `/wikis/:id/settings` is the **seventh** two-verb path (the pinned `.post().get()` registration) |
| **`IN_FORCE_ROWS` — (a) the composed constant** | composition | **+ a `SETTINGS_ROW_GROWTH = 3` term** | `tests/a2_override_routes_conformance.rs:243`, whose `IN_FORCE_ROWS = LANDED_ROWS + A2_ROW_GROWTH + …_ROW_GROWTH + …` — the unit **adds its own term**; it does not edit the sum by hand, so the composition stays readable (N-2a) |
| **`IN_FORCE_ROWS` — (b) the BARE literal** | **41** | **44** | `tests/props_a2.rs:329` — `const IN_FORCE_ROWS: usize = 41;`, a **second, independent** copy of the same name that a composition-only note would have missed; asserted at its three call sites **`:1241`, `:1586`, `:2979`** (N-2b) |
| the partition identity's term list | 13 terms **= 40** | **15 terms = 43** | `tests/auth_transport_conformance.rs`'s `CLASS_*` constants and the `11 + 4 + 1 + …` identity comments — **two** write-class term and **one** read-class term (L-8) |
| `P-IM-44` cases | **80** | **86** | the matrix is **`NON_EXEMPT_ROWS × 2`**: **40 × 2 = 80 → 43 × 2 = 86** (+6) — exactly what the landed message prints (*"80 cases (40 non-exempt rows × 2)"*). **Its cap equals its executed count**, so the cap moves with it: **89 → 95** (N-1.3) |
| `P-IM-48` cases | **84** | **90** | the seam/corpus row's case count, `+6`; **cap 84 → 90** (same reason — the row is cap-equal, N-1.2) |
| `P-IM-47` cap (**the offset**) | **61** | **49** | `tests/props_auth.rs`'s `pinned_caps` — its executed count is **12**, so a 49-cap still leaves 37 cases of headroom; this is the named offset that keeps `Σ caps` at **400** (N-1.2) |
| `AUTH_EXECUTED_TOTAL` | **267** | **279** | `tests/props_auth.rs:350` — **`267 + 6 + 6 = 279`**: *both* register rows move, so the layer's total gains **12**, not 6 (N-1.1) |
| §14.11.1's AUTH class sum | `… = 40` | `… = 43` | the prose identity in `engine-wire-contract.md` §14.11.1 and this review's §6 row |
| the docs' own census cells | 41/35/36/40 | 44/37/38/43 | `decisions.md`'s new ACTIVE row, `engine-wire-contract.md`'s new §14.12-adjacent appendix, `docs/HANDOFF.md`'s notice |

**The re-budget, stated as a rule (N-1.2).** Two cap-equal register rows move
(`P-IM-44` 89 → **95**, `P-IM-48` 84 → **90**), adding **12** cases; the
partition's own ceiling is **`Σ caps ≤ 400`** (§11.2, and the repo's standing
arithmetic), so the move is **offset**, not absorbed: **`P-IM-47`'s cap goes
61 → 49** (executed 12, so still 37 of headroom) and `Σ caps` lands **on 400**,
not over it. **A unit that raises a cap without naming its offset lands a RED
register** — the PBT audit reads the sum, and a register whose caps sum past 400
is a red set, not a judgement call. The executed total and the cap total are
therefore *different* numbers that move for *different* reasons: executed
**267 → 279** (+12), caps **400 → 400** (re-budgeted).

**What does *not* move, and is therefore not on this list:** `ENGINE_ENDPOINTS`
(11), §11's code table (24), `StoreError` (24), the `/changes` kind set (21),
`BATCH_METHODS` (8), `INIT_CONSTRAINTS` (7), `registrySchemaVersion` (3) — and
every register row whose scope is not the route table. **The TestWriter
re-derives this table at red time** rather than trusting it: the point of
enumerating it here is that a *missing* site is a defect the plan can see, not a
surprise at green.

### 6.2 Where this review's own rows live (M-4)

This branch lands the review, two `docs/decisions.md` rows (**both ACTIVE** as of
the 2026-12-22 close-out — `WIKI-COMPILATION-REFUSED` and
`WIKI-COMPILATION-SETTINGS`), the **`engine-wire-contract.md` §14.12** refusal
note, the `HANDOFF` notice, **`docs/defects.md` `WCS-P4`** (tombstone growth —
M-5) and **two tracker rows**: `docs/next-steps.md`'s CURRENT WORK (gate 1
**closed** 2026-12-22; the five rulings recorded; **no code authorised**) and
`docs/pending.md` (approved, implementation pending authorisation — the
`WCS-P4` trigger stays). The §14.12 note is **landed**, so M-4's debt is
discharged; §3.4's drafted text is kept as the pass's record of what landed and
is not a second source.

---

## 7. Invariants

| # | invariant | why / cites |
| --- | --- | --- |
| **INV-1** | **The engine is schema-agnostic.** No engine path knows, enumerates, validates or behaves differently for any `schemaId` or `schemaVersion`. The pair is an opaque (string, integer) tuple that the engine compares for equality and nothing else. | R-1/R-2; §4.2.1–§4.2.3; WCS-4 items 3–4 |
| **INV-2** | **Settings are data, not code — and the engine says nothing about their content.** No setting is evaluated, interpreted, compiled, expanded, interpolated or treated as a template. There is no engine-side evaluator that could read one. **The content-risk residual (RV-2), stated plainly rather than mitigated:** the engine makes **no statement whatsoever** about what a `settings` object may contain — a rule language, a template syntax, a shell fragment, a SQL snippet or a chunk of code is stored **literally** and returned **unchanged**, and any risk that arises from *acting on* it is the **consumer's**, because acting is the consumer's step (R-1/R-5). This is the same posture as INV-7: an obligation the engine cannot discharge is **stated**, not hidden behind a validator it would have to invent. | R-1; WCS-4; the INV-7 precedent |
| **INV-3** | **No execution and no host-FS read.** The engine never opens a file, resolves a path, fetches a URL, spawns a process or reads an environment variable because of a setting — not at declare, not at read, not at boot, not in any background pass. | D2 (local-first) does not license execution; R-1; WCS-4 item 8 |
| **INV-4** | **A settings record never affects a document.** Declaring, re-declaring or retiring a setting changes **no** document's `revision`, `state`, `updatedAt`, validity or consistency state, emits **no** `/changes` row, moves **no** cursor and changes **no** `should`-have evaluation or watermark. The record is invisible to every document path. | W-6; §4.2.7.2; §14.11.1 clause 6 (a read writes nothing) |
| **INV-5** | **Per-wiki isolation; no global fallback.** A settings read is scoped to exactly one wiki: no route serves a key across wikis, no declare in wiki A can be observed or refused because of wiki B (the 16-live cap is **per wiki**), there is no global record, no default wiki and no inheritance. A key declared in wiki A does not exist in wiki B. | WCS-1; §4.9.2 (*"no global should-have registry, no cross-wiki rule"*) |
| **INV-6** | **No defaults, ever.** The engine has no default for any key, no default `settings` object, no `{}`-for-absent substitution, no fallback to another row and no synthesised value on any read. An absent record is an absent setting; the **consumer's** documented default applies, and it is the consumer's. | WCS-1, WCS-3 row 4, WCS-4 item 5; the contrast with §14.11 clause 4's `params: {}` is deliberate |
| **INV-7** | **Secrets must not be stored.** A settings record is **not** a secret store: the record is served **in full, to any caller holding the boot's transport token**, and every consumer of that wiki can read every key. A password, token, credential, connection string, private key or capability material must not be put in `settings`; a setting names *how* to compile, never *what to authenticate with*. The engine does not redact a setting (redaction would require understanding it, i.e. re-opening R-1), so the obligation is the consumer's and is stated plainly rather than mitigated. | §14.5 (one Bearer token for the whole instance); WCS-4; §9.1 risk 2 |
| **INV-8** | **Append-only history; no rewrite.** A retired row is never mutated or revived; a re-declare writes a **new** row and leaves the tombstones; and **a settings change never rewrites, re-derives or re-emits a stored document**. What a document looked like under an earlier policy is not reconstructible from the engine's side and is not claimed to be — the document is untouched, which is the strongest form of the guarantee. | WCS-5; §4.9.2 (tombstone, never delete); D-4 (the edit-path ruling) |
| **INV-9** | **No cross-record consistency.** The engine never relates a settings row to a document, a node, an ontology declaration, a `should` rule, a fact or another wiki's setting. There is no "this setting applies to these documents", no validation of a setting against a document's shape, and no cascade: deleting a document, retiring a rule or dropping a type touches no setting, and retiring a setting touches nothing else. | WCS-4 item 6; §4.2.7.2 (no second source of truth); §9.2 |
| **INV-10** | **NEW — a replace is atomic, and no read ever sees the window (H-3).** Under **D-4(C)** (the recommended edit path) a declare over a live key with changed content commits the **tombstone and the new live row in one transaction**: either both rows are durable or neither is, and **no reader can observe the wiki with no live row for that key** — the read-isolation consequence of a single commit, not a timing claim. A failure in the replace (including a validation failure on the would-be replacement) leaves the **old live row exactly as it was**, so a consumer never falls back to its own default because an edit half-landed. Under D-4(A)/(B) this invariant does **not** hold, and §9.1 risk 7 states the window instead. | WCS-5; W-4; the durable commit's own atomicity (the store's "a failed commit moves nothing" discipline, `docs/specs/durable-store-spec.md` §8A.1) |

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
   missing, unparseable to *it*, **present under a `schemaVersion` it does not
   recognise**, or names a feature its version lacks. **M-9, pinned:** an
   unrecognised-but-present version is a **loud, named failure** — never treated
   as absent, never silently defaulted, and never "best-effort" parsed. The
   distinction is the whole point of storing a version: *absent* means "the
   consumer's default applies"; *present and unknown* means "this wiki was
   compiled under a policy I do not implement", and silently falling back would
   be exactly the drift §1.4 exists to prevent;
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

A **named, kebab-case `docs/decisions.md` row** recording **acceptance or
refusal**, the owner, and the reason. **The artefact's spelling is pinned
(M-8):** this repo's decisions are named rows (`A2-RESIDUAL-CLEANUP-LANDED`,
`WIKI-COMPILATION-REFUSED`, …), **not `D-nn`** — in this document `D-nn` means *a
proposal option offered to the user*, which is a different thing. A setting's
row is therefore **`WIKI-SETTING-<KEY>`** with `<KEY>` upper-cased and
hyphenated (`target` ⇒ `WIKI-SETTING-TARGET`).

**The row must carry, at minimum:**

- the **consumer spec pointer** (the FR and the consumer document that defines
  the semantics);
- the **accepted `schemaId` and `schemaVersion`**;
- the consumer's **absent-default** and its **unknown-version failure
  behaviour** (P1 items 4–5), quoted from the FR;
- an explicit sentence that **Gnosis vouches for none of the semantics** — it
  stores bytes — so a later reader cannot mistake the row for an engine
  guarantee;
- **owner** = the **engine supervisor, acting on the consumer's FR** (the engine
  side of the pair; the consumer's own unit is P5 and its owner is the
  consumer).

Three admissible outcomes, each complete:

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

- **Versioning** is `schemaVersion` + `contentHash` in the record. **M-9:** the
  consumer's reader must treat a **present but unrecognised `schemaVersion`** as
  a **loud, named failure** — never as an absent record, never as "use the
  default", and never as "parse it anyway and hope". *Absent* and *present under
  a version I do not implement* are two different states and must produce two
  different outcomes.
- **Migration on a bump is a replace** (WCS-5): under **D-4(C)** one declare
  writes the tombstone and the new live row atomically (§7 INV-10); under
  **D-4(A)/(B)** the consumer **retires only after the replacement declare has
  validated** — declare first, retire second, so a failed declare cannot leave
  the wiki settingless (§9.1 risk 7). Either way: **history is preserved** —
  both rows are readable with `includeRetired=true` — and the engine performs no
  migration (WCS-4 item 7).
- **The vectors are the consumer's**, because they are the only place the
  setting's meaning is executable. The engine's tests can prove the bytes
  round-trip and hash to the pinned value (WCS-9); only the consumer can prove
  they mean what they say.
- **The canonical form is shared, not re-invented:** a consumer that wants to
  compare policies locally implements WCS-9 exactly (sorted keys, no
  insignificant whitespace, `serde_json` escaping, FNV-1a 64 / 16 lower-case
  hex) and validates against the golden vector; the engine's byte cap is
  measured on the same bytes.

### P6 — Coexistence

Three pinned rules:

1. **A key belongs to exactly one schema at a time.** Because the identity is
   `(wikiId, settingKey)`, two consumers **cannot** both hold a live row for
   `target` in one wiki: the second declare is a **`409 conflict`** (changed
   content under a live key) — or, under D-4(C), it would be a **replace**, so a
   *different* consumer's declare must first read and notice the collision.
   **M-6, corrected:** the engine does **not** promise that the `409`'s
   `message` names the stored `schemaId` — the family's `message` is unpinned
   and **no consumer may parse it**. The way to find out who holds the key is to
   **read `GET /wikis/:id/settings` and inspect `schemaId`**. Sharing a key is
   therefore **not** a supported mode; **ownership transfer** is retire +
   declare (and the retired row records who held it and when). **The alternative
   — a composite `(wikiId, schemaId, settingKey)` identity — is priced at D-5**
   and is not what this review recommends, because it makes "which of the two
   `target`s did you mean?" a question every consumer must answer on every read.
2. **No record ⇒ no setting; a record under an unknown version ⇒ a loud
   failure.** A wiki with no row for a key has **no** setting for that key and
   the consumer's documented default (P1 item 4) applies; the engine never falls
   back, never inherits from another wiki, never consults a global table and
   never synthesises a value (INV-5, INV-6). A row that **is** present but whose
   `schemaVersion` the consumer does not implement is **not** "no setting" — the
   consumer fails loudly, by name (M-9).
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
- **Tombstone, not delete**: a retired row is readable with
  `includeRetired=true` **for as long as the rows are retained** — nothing is
  recycled and nothing is rewritten (INV-8) — **and the retention is qualified,
  not promised forever (M-5):** the history grows **per edit** and is **not
  compacted** by any surface in v1; the growth, its bound and its trigger are
  filed as `docs/defects.md` **`WCS-P4`** (§9.1 risk 8), so "readable forever"
  is not left as an unqualified promise about an unbounded table.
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
review here (five checks) → decide (**a named `WIKI-SETTING-<KEY>` row**, owner,
reason) → the engine unit **only if the surface moves** (census, codes, tests) →
the consumer unit (semantics, versioning, the replace migration, the vectors) →
coexistence (a key belongs to one schema; absent means no setting; an unknown
version is a loud failure) → audit (authorship, hash, tombstone, re-read to
detect change).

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
3. **Blob growth / a store full of policy.** 16 × 8 KiB per wiki is the bound,
   and the **tombstones are the unbounded part** (risk 8). A consumer that wants
   more than 8 KiB is asking for a different surface — and the answer is **not**
   a "settings document" (**L-6, corrected**): a document carrying the same
   policy would be a **second source of truth for one policy**, and the engine's
   record would then be a decoy. **The record is *the* canonical engine-side
   policy**; a consumer that wants its policy in a document must not also keep it
   in the record, and §9.2 **A-7** refuses the document form as an alternative.
4. **Key collisions between consumers** (P6). Real, and unavoidable under the
   pinned identity: the second consumer gets a 409 — **and the 409's `message`
   will not tell it who holds the key** (M-6: the family's `message` is unpinned
   and must not be parsed). *Mitigation:* distinct keys, or D-5's composite
   identity; and **read `GET /wikis/:id/settings` to see the stored `schemaId`**
   — a read, not a message parse. The collision still surfaces at declare time,
   not at compile time.
5. **No feed row ⇒ a stale cached policy.** A consumer that caches and does not
   re-read compiles under an old policy, silently. *Mitigation:* WCS-7's
   read-stability + P7's read-before-compile rule; the consumer's own tests own
   the caching decision.
6. **The refusal is read as "the engine doesn't care about output".** It is the
   opposite: R-3 pins the information-sufficiency duty and §4 pins the policy
   record, so the engine's obligation is *complete inputs*, and only the byte
   emission is the consumer's.
7. **The edit window (H-3) — the reason the edit path is a decision.** Under
   **D-4(A)** (retire + declare) and **D-4(B)** (in-place versioned row) an edit
   is not atomic: A is **two round-trips**, and between them the wiki has **no
   live row for that key** — a window in which every consumer *correctly* falls
   back to its own default, i.e. the per-machine drift §1.4 exists to prevent,
   now inside one wiki; and a failed second step (an over-cap replacement, a
   transport drop) **strands the wiki settingless silently**. B avoids the
   window by mutating in place, at the price of the family's only in-place write
   and of **destroying the earlier content** (contradicting INV-8). **D-4(C) —
   atomic replace — is the recommendation**, because it removes the window
   *and* keeps history append-only. Whatever is chosen, **P5 requires the
   declare-before-retire order** under A/B, and **INV-10 holds only under C**.
8. **Tombstone accumulation (M-5).** `counts.retired` grows **per edit** — every
   replace, every ownership transfer, every bump — and **nothing compacts it**:
   the rows are retained, the list read serves them when asked, and no surface
   deletes one. At 1 000 edits of one key the wiki carries 1 000 tombstones for
   it. **Filed as `docs/defects.md` `WCS-P4`** with its trigger (*the first wiki
   whose `counts.retired` exceeds 1 000*) rather than bounded here, because a
   retention number is a product decision this review should not invent; **the
   honest statement now is "retained, not promised forever"**, and §8 P7 says
   so.
9. **An unknown `schemaVersion` silently defaulted (M-9).** The most likely
   consumer bug: a reader that treats "I don't know version 3" as "no setting"
   and compiles under its own default. *Mitigation:* P1 item 5 and P5 make it a
   **loud named failure**, and P6 rule 2 states that a present-but-unknown record
   is **not** an absent record. The engine cannot detect this (it does not know
   versions — INV-1); only the consumer's tests can, which is why it is stated as
   a consumer obligation with its own words rather than as a hope.

### 9.2 Alternatives, and why each is refused

| alternative | why not |
| --- | --- |
| **A-1 — consumer-side config only (no record)** | It is today's state, and it is what the user's ask is a reaction to: **no single source of truth** (the policy is not in the store that owns the wiki), **drift per machine** (two deployments of one wiki can compile differently with nothing recording which policy produced which text), and **invisibility** (no other consumer of the wiki can read the policy). It also cannot be audited: "what policy was this document assembled under" has no answer. Refused as insufficient, not as unsafe. |
| **A-2 — a settings *registry* with semantics** (a closed key set the engine understands: `fenceStyle`, `headingNumbers`, …) | **This is the refused compiler again.** The moment the engine knows `fenceStyle`, it owns a piece of the emission format: it would have to validate the value, define its admissible set, document its effect and version it — i.e. learn a schema. The refusal in R-1 would be nominal while the substance was gone. Refused. |
| **A-3 — per-document settings** (each document carries its own compile settings) | **The same back door, one level down.** A document-level setting lets a *document* carry a compiler fragment: the policy would then travel with the content, so a document could require an engine capability, and "compile this document" would become a document-declared operation. It also contradicts the ask (the user asked for **wiki**-specific) and INV-9 (a setting must not relate to a document). Refused. |
| **A-4 — store the settings inside a `should` rule's `params`** | Wrong family, and it changes the record's meaning: `params` is *evaluated* by the engine (§14.11 clause 4, unit 2's evaluation reads rules), so a setting stored there would be **observed by an engine pass** — the engine would have to know whether the params were well-formed for the rule's kind, which is exactly the semantic validation refused here. It would also tie a compile policy to the incomplete view's lifecycle. Refused. |
| **A-5 — an engine-side compile route, gated per wiki** | R-1, in full: schema-agnostic backend, version coupling, the oracle in another repo, no `line` kind. Gating it per wiki changes who may ask, not who owns correctness. Refused (the user's Option 0). |
| **A-6 — a "compile check" route that validates a document against a setting** | Still a semantic read of the setting and a semantic judgement about the document — two engine obligations the refusal exists to prevent, and a new §11 code. Refused. |
| **A-7 — a "settings document"** (the policy stored as an ordinary document, read back and used *instead of* the record) | **A second source of truth for one policy (L-6).** Two homes for the same settings mean a reader must decide which is canonical, the record becomes a decoy, and an edit to one silently diverges from the other — the exact failure §4.2.7.2's single-source-of-truth principle exists to prevent. It is *allowed* for a consumer to keep its policy in a document **if it does not also use the record** (that is simply a consumer compiling its own corpus); what is refused is **both**, and what this spec pins is that **the record is *the* canonical engine-side policy** whenever it is used at all. |

---

## 10. Decisions for the user — **RULED 2026-12-22 (all five, as recommended)**

*Approved at gate 1. **The five rulings are recorded verbatim in §10.2 and in
`docs/decisions.md`'s `WIKI-COMPILATION-SETTINGS` row (ACTIVE)** — neither can be
read without the other. Nothing in §4–§5 is a proposal any longer: it is the
**contract**. **No implementation is authorised by this approval** — the first
code unit needs its own go-ahead (§8 P4, §12).*

*Two items from the first draft are **settled by this spec** and were never
offered — offering them would have been a false choice (RV-1).*

### 10.1 Settled here, not offered to the user (RV-1)

| item | settled as | why it is not a decision | where it is pinned |
| --- | --- | --- | --- |
| the `settingKey` grammar | **`^[a-z][a-z0-9_-]{0,63}$`** — byte-identical to §14.11's `ruleKey` | the sibling record family's grammar already exists, is specified, tested and documented; a second record-key grammar in one engine would be gratuitous, and there is no reading under which a *different* key grammar is better | **WCS-2** (status: SETTLED) |
| the round-trip form (canonical vs byte-echo) | **canonical serialisation, value-faithful, key order aside, read-stable** — the canonicaliser and the hash preimage are named and given a golden vector | the rejection of byte-echo is conclusive: it makes idempotency order-sensitive (a re-sorted re-declare `409`s instead of `applied:false`), makes the hash depend on the caller's formatting, and forces the engine to hold a byte slice it must also parse. **The consequence is kept in the doc:** a consumer cannot recover its own bytes and must not try | **WCS-9** (NEW), **WCS-7** item 2, §4.7 |

*Both were D-1's `settingKey` half and the old D-3 in revision 1. Nothing else
was decided unilaterally: the five below are genuinely the user's, because each
is a policy choice about the wire, the store's growth or a consumer's naming.*

### 10.2 The five decisions — **as ruled**

**RULED 2026-12-22, all five as recommended.** The table is the ruling of record
(and is repeated, word for word, in `docs/decisions.md`'s
`WIKI-COMPILATION-SETTINGS` row); the paragraphs below it are the reasoned
record, and where one says *Recommend*, read ***Ruled***.

| # | **the ruling, as given** |
| --- | --- |
| **D-1** | `schemaId` = **`^[a-z][a-z0-9._-]{0,63}$`** — dots legal, **slash refused**, the version decomposed into `schemaVersion` |
| **D-2** | canonical `settings` ≤ **8192 bytes**; **16 live keys per wiki**; `schemaVersion ∈ [1, 2^31−1]` |
| **D-3** | **no** `/changes` row, no new `kind` (21 stays 21), no cursor advance |
| **D-4** | **atomic replace (option C)** — one transaction writes the tombstone and the new live row, **one token**, append-only history, **no observable settingless window** (INV-10) |
| **D-5** | **no `schemaId` sharing** — `(wikiId, settingKey)` is the identity, one `schemaId` per key at a time; a collision is a **409 that does not name the holder** (read `GET /wikis/:id/settings` and inspect `schemaId`) |

*The consequence of D-4(C) is the in-force reading of WCS-5/W-4 — **(E2-1) corrected:** the changed declare is the **replace** only when the `schemaId` is **unchanged**; a declare carrying a **different `schemaId`** under a live key is a **`409 conflict`** and is the branch a TestWriter drives **from the wire**. The old sentence — *"the 409 branch is reachable only through the test seed"* — was **wrong** and is superseded here: only the **same-schemaId, changed-content** 409 is test-seed-only under D-4(C). **`schemaId` is ownership, not content.***

**D-1 — the `schemaId` grammar (dots, or not).**
*Recommend:* **`^[a-z][a-z0-9._-]{0,63}$`** — dots **legal**, **slash
refused**, with the consumer's `/`-versioned id decomposed into `schemaId` +
`schemaVersion` (`emerald-code-graph/1` ⇒ `emerald-code-graph` + `1`).
*Cost:* a permissive id is a consumer's own spelling, so two consumers can pick
look-alikes (`emerald.codegraph` vs `emerald.codegraph.v2`); the engine cannot
help (it does not know what an id *is* — INV-1), so this is a governance cost,
not a capability one. *Rejected:* refusing dots (a reverse-domain id is the
natural consumer spelling and the record already has a separate version field);
allowing the slash (it would store a version inside the identity and make
`schemaVersion` uncomparable).

**D-2 — the caps.** *Recommend:* the **canonical** `settings` serialisation ≤
**8192 bytes**; **16 live settings per wiki** (implied ceiling 128 KiB);
`schemaVersion` in `[1, 2^31−1]` (settled, WCS-2).
*Cost:* a consumer with a very large policy (a full style sheet) needs a bigger
cap — and the honest answer there is *not* a bigger blob and **not** a settings
document (**A-7**): it is "split the policy, or do not use the record". The
tombstone history is **not** capped (`WCS-P4`, M-5) — a retention number is a
separate decision with its own trigger. *Rejected:* no cap (an unbounded blob in
a row store, and no bound on the list read); 1 KiB (too small for a template +
numbering + fences set, and a cap that forces consumers to split a policy invites
key proliferation).

**D-3 — does a settings write emit a `/changes` row?** *Recommend:* **no** — no
feed row, no new `kind` (21 stays 21), no cursor advance (W-6).
*Cost:* a consumer is not pushed a change; it re-reads and compares
`contentHash` (P7), and a caching consumer can go stale (risk 5). *Rejected:* a
`settings_changed` kind — it would move the closed kind set to 22, and the
feed's `kind` vocabulary is a reserved wire surface (§4.9.2, §14.7 clause 5,
§14.11 clause 7 all keep it closed for declaration-family writes), for a record
that no engine read surface but its own list observes.

**D-4 — the edit path: three options, not two (H-3).**

| option | what a changed declare does | verdict |
| --- | --- | --- |
| **(A) retire + declare** | two round-trips; a **window** in which the wiki has **no live row** for that key (every consumer correctly falls back to its own default — the drift §1.4 exists to prevent), and a failed second step **strands the wiki settingless** | workable but the worst of the three |
| **(B) in-place versioned row** | one request, no window — but it is the family's **only in-place write**, the 409 branch becomes conditional on "did the version increase?", and it **destroys the earlier content**, contradicting INV-8 | refused on the design line |
| **(C) atomic replace — RECOMMENDED** | one request, one transaction: the **tombstone and the new live row are written together**, the response is the new view with one token, history stays **append-only** (so B's fatal objection does not apply), and **no reader can observe the window** (INV-10) | **recommended** |

*Cost of C:* a changed declare becomes **two rows instead of one**, so
`counts.retired` grows **per edit** (M-5's `WCS-P4` trigger is the same either
way), and **the same-schemaId-changed-content 409** stops being wire-reachable
— it becomes the **test seed** branch, exactly the mirror image of the ontology
type family's caveat (WCS-5). **(E2-1) The 409 as such does NOT go away:** a
declare with a **different `schemaId`** under a live key still answers `409`
from the wire, because `schemaId` is ownership — that branch is D-5's, and it is
the one to test end-to-end. *Cost of A/B, stated so it is not a surprise:* the
window and the stranding are **real and silent**, and P5 must then require
**declare-before-retire** on the consumer side. **If A or B is chosen, INV-10
does not hold and §9.1 risk 7 applies in full.**

**D-5 — may two consumers share a `settingKey`?** *Recommend:* **no** — the
identity `(wikiId, settingKey)` is pinned, so a key belongs to exactly one
`schemaId` at a time; **the mechanism is WCS-5's split (E2-1): the same
`schemaId` edits the row (the atomic replace), a DIFFERENT `schemaId` under a
live key is a `409`, and ownership transfer is retire + declare** (P6) — a
retired key has no holder, so the declare after retirement may carry any
`schemaId`.
*Cost:* two consumers that both want a key called `target` must choose different
keys; the collision is loud at declare time, but **the engine will not tell you
who holds the key** — you read the list and look at `schemaId` (M-6).
*Rejected:* a composite `(wikiId, schemaId, settingKey)` identity — it permits
sharing at the price of making every read a choice ("which `target`?"), of
allowing N rows for one conceptual setting, and of a cap that then has to be
per-`(wiki, schema)` to mean anything; and it contradicts the "one row per key"
the brief pins.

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
| **T-8** | idempotency | the same content twice ⇒ the second is `200 applied:false`, **no** token, the same view; a whitespace-only or member-order-only re-declare is also `applied:false` (WCS-9's canonical form is what is hashed) |
| **T-9** | changed content under a live key — **(E2-1) the ownership/content split** | **same `schemaId`**, different `settings` or `schemaVersion` ⇒ **under D-4(C) the ATOMIC REPLACE** (T-18) and **under D-4(A)/(B) a `409` with nothing written** (read-back = the first content) — and under D-4(C) that same-schemaId 409 is asserted **only via the test seed**, because it is no longer wire-reachable. **different `schemaId` under a live key ⇒ `409`, nothing written, holder unmoved — FROM THE WIRE, on every option.** The cell pins all three branches, so it cannot silently pass on the wrong one |
| **T-10** | retirement | retire sets `retiredAt`/`retiredBy`, keeps `createdAt`/`authorship`; retire twice ⇒ `applied:false`; an unknown key ⇒ `404 not_found`; a declare after retirement ⇒ a **new live row** (**any `schemaId` — a retired key has no holder, E2-1**), tombstones intact and **after the live row, newest-first (`createdAt` desc, `retiredAt` desc, content hash — E2-3 as amended 2026-12-23; a total-order term, not an exercised branch)** |
| **T-11** | wiki isolation | the same `settingKey` in two wikis with different content: each read serves its own; the 16-live cap is per wiki (A full, B still declares); no read on B shows A's row |
| **T-12** | the engine never defaults, never interprets | (i) a wiki with no row ⇒ an **empty page**, no synthesised value, on every read surface; (ii) **a source census over the readers of the settings row, excluding the settings module itself and its own route/registry registrations** — the routes and the bijection necessarily reference it, so the falsifiable form is: **no path outside the settings module and its declared registrations reads, writes or names the settings row**, asserted on the comment-stripped text (the `P-TP-9`/`P-IM-44` source-text precedent); the "delete the module and the crate still compiles" form is **not** used — it is impossible (M-7); (iii) a `settings` object full of keys that look like other records' fields changes no other record's state; (iv) **T-13** carries the behavioural half |
| **T-13** | a settings write moves nothing | snapshot a document's `revision`/`state`/`updatedAt`, the `/changes` feed length and the incomplete view's `watermark`; declare, re-declare, retire, **replace**; every one is unchanged, and the feed yields **no frame** |
| **T-14** | the list's paging, counts and ordering | `limit`/`offset` windows; past-the-end ⇒ 200 with `[]` and both objects; `includeRetired` affects only the array; `counts` describes the wiki (not the page); bad `includeRetired`/`limit` ⇒ 400 naming the parameter; `settingKey` **ascending across keys**; **within one key the LIVE row comes first, then its retired rows newest-first — `createdAt` desc, then `retiredAt` desc, then the content hash (E2-3 as amended 2026-12-23: the third term is a total-order guarantee, not an exercised branch, and a `createdAt` tie is unreachable at nanosecond resolution)** — driven by three tombstones with distinct, deliberately **out-of-order** clock readings and a tie on `createdAt` so the second key is exercised, not just the first; **and (E2-4) `?schemaId=…` and `?cursor=…` are IGNORED: `200` with the unfiltered page, never a 400** |
| **T-15** | envelope, authorship, the bare body, and the closed declare args | a missing/malformed `authorship` ⇒ `400 invalid_envelope` **and the body is a bare top-level `{code, message}` with no envelope** (L-1, asserted byte-wise like the §7.1 goldens); a missing `caller` ⇒ the same; **an ABSENT `schemaVersion` ⇒ the same bare `invalid_envelope` (E2-2), while a PRESENT out-of-range one ⇒ `validation_error` at `payload.error`** (two cells, so the layer split is pinned); **an extra declaring member — `contentHash`, and one other — ⇒ `400 validation_error` naming it (E2-5), with a read-back proving nothing was written**; an unknown method ⇒ `422 unknown_method`; a malformed JSON body ⇒ `400 invalid_json`; a wrong `schemaVersion`/`idFormat` **in the envelope** ⇒ `400 unsupported_schema_version`/`unknown_id_format` (L-3); no Bearer token ⇒ `401` (all three routes) |
| **T-16** | refusals leave no trace | every 400/404/409 above is followed by a read proving the store is byte-identical to before |
| **T-17** | NEW — duplicate member names (M-1) | `{"a":1,"a":2}` at the top level ⇒ `400 validation_error`; the same **nested** (`{"o":{"a":1,"a":2}}`) ⇒ `400`, naming the path; the same object with the duplicate written as `{"a":1}` ⇒ accepted; and a read-back proves the refused one wrote nothing. **Without this cell, "never prunes" is untested** |
| **T-18** | NEW — the replace is atomic and windowless (H-3, INV-10), and ownership is not content (E2-1) | **under D-4(C), SAME `schemaId`:** a changed declare over a live key ⇒ `200` with **one** token, the wiki ends with exactly **one live row (the new one) and one new tombstone**, and history grows by one; a **failed** replace (over the byte cap) ⇒ the **old live row is unchanged and still live**, no tombstone added, no token; and a **concurrent reader** (a second handle reading while the replace commits) **never observes zero live rows for the key** — the falsifiable form of "no window". **DIFFERENT `schemaId` under the live key ⇒ `409`, the holder row byte-identical, no tombstone, no token (E2-1)** — the replace must never be reachable across owners. **Under D-4(A)/(B)** the cell instead asserts the *window exists* (a read between the two calls returns no live row), which is why P5 then mandates declare-before-retire |
| **T-19** | NEW — the golden vector and the canonical form (H-1, WCS-9) | the pinned vector (§4 WCS-9): the authored object ⇒ the **exact canonical bytes** (`{"heading_start":2,"path":"a/b",…}`, 84 bytes, keys sorted, `a/b` unslashed, the emoji raw, `0.5` a float, `2` an integer) and `contentHash == b0fcf23a292b85d9`; the empty object ⇒ `d4fd71564a2ea637`; a **non-BMP** and an **RTL** string and a **solidus** (`a/b`) each round-trip without `\u` escaping and without a `\/`; and a re-declaration of the served value is `applied:false` (canonicalisation is a fixed point) |
| **T-20** | NEW — the retire route's shape and authority (H-2, W-8) | `retireWikiSetting` with exactly `{caller, wikiId, authorship}` ⇒ `200` and the tombstone; the **key in the path** decides; **the args set is closed (N-4): `args.settingKey` ⇒ `400`, and so does a second, non-identity member — `args.schemaVersion` ⇒ `400`** (two members, so the boundary has an edge rather than one exception); the refusal **names the offending member**; a **path/args wiki mismatch** ⇒ the tombstone lands in the **args** wiki, not the path wiki, and **no refusal** (§14.11 clause 7); an unknown path key with a valid args wiki ⇒ `404 not_found` in the **args** wiki |

### 11.2 The property layer (six rows; the shape `PBT-GATE-MANDATORY` wants)

| row | property | why it is the right one |
| --- | --- | --- |
| **PW-1** | **round-trip idempotence** — for arbitrary generated JSON objects within the cap: declare → read ⇒ value-equal; declaring the **served** value again ⇒ `applied:false` | catches every lossy transform at once (pruning, coercion, escape mangling, ordering) without enumerating them |
| **PW-2** | **no default, no synthesis** — for arbitrary `(wiki, key)` pairs with no row, **no** read surface yields a value, on any of the surfaces that could plausibly consult one | the falsifiable form of INV-6; it fails the day a fallback is introduced |
| **PW-3** | **isolation** — for arbitrary interleavings of declares/retires across two wikis, no read ever observes the other wiki's row | INV-5 as a property rather than three examples |
| **PW-4** | **settings writes move no document** — for arbitrary write sequences, no document's `revision`/validity changes and the feed gains no row | INV-4, which no single example can establish |
| **PW-5** | **NEW — no settingless window** (H-3) | INV-10 cannot be established by one example: it needs arbitrary interleavings of a replace against reader snapshots. Dropped (and replaced by T-18's window assertion) if D-4(A)/(B) is chosen, with the register row saying so |
| **PW-6** | **NEW — canonicalisation is a fixed point and value-preserving** (H-1) | the two halves that make the byte cap computable and the hash meaningful; a single golden vector cannot catch a subtlety in escaping or number kind across the generator's domain |

*Determinism:* fixed ids/bytes for the wire goldens (WCS-9's vector is one),
a deterministic clock for `createdAt`/`retiredAt` **including the deliberately
out-of-order readings T-14 needs**, and the canonical serialisation as the
fixture form — so a fidelity failure is a real failure, never fixture drift.
**Caps:** each row gets its own ≤ 100 case budget and the register row states the
sum; the total must stay ≤ 400 (the repo's standing arithmetic). **The
consumer's vectors are not here** — they are P5's, and they are the only
executable statement of what a setting *means*.

---

## 12. Gate state

- **Gate 1 (proposal review): CLOSED — APPROVED, 2026-12-22.** The user ruled
  **all five decisions as recommended** (§10.2, recorded verbatim there and in
  `docs/decisions.md`'s `WIKI-COMPILATION-SETTINGS` row, now **ACTIVE**). The
  *refusal* half stays as ruled (`Option 0`) and its **`§14.12` note has
  LANDED** in `docs/specs/engine-wire-contract.md` with this closure (M-4's
  debt is discharged; the note is additive, no route, no code, census unmoved).
- **What is in force:** §4–§5 are the **contract** for the wiki settings record;
  §8's P1–P7 is **the process** for adding a setting; §3's R-1…R-6 is the
  refusal; §7's invariants (INV-1…INV-10, INV-10 in force under D-4(C)).
- **What is NOT in force, and this is the load-bearing sentence:**
  **no implementation is authorised by this closure.** There is no route, no
  codec, no store column, no register row and no test; the settings record is
  **approved and unimplemented**. The **first code unit needs its own
  go-ahead** from the user.
- **The next action, when that go-ahead is given:** **P4**, the settings-record
  engine unit (three route rows, two paths, one record family, the
  canonicaliser reuse/hash of WCS-9 and the **six** property rows of §11.2),
  through the full chain: spec gate (reviewer loop empty) → TDD red → green →
  adversarial → blind-greens → live-scenario → proofreader → post-greens doc
  review → trio → trackers. Its census work is **§6.1's list**, re-derived at
  red time: rows **41 → 44**, paths **35 → 37**, registrations **36 → 38**,
  AUTH **40 → 43**, executed **267 → 279**, caps re-budgeted to stay **400**.
- **Revision 2 / 2.1 / E2 state:** the independent review's **0 Blocker / 3 High
  / 9 Medium / 8 Low**, the confirmation pass's **N-1…N-5**, and the unit's
  **errata E2-1…E2-5** (§13) are all applied (the tables at the head and at
  §13); nothing was left as a condition. **The errata changed no clause id, no
  count and no census figure** — it settled the D-4(C)/D-5 split, the two
  `schemaVersion` failure shapes, the list's within-key order, the unknown-query-
  parameter tolerance, and the declare's closed `args`. **Errata E3** (§14,
  2026-12-22) adds the blind set's ten readings (E3-1…E3-10) and the supervisor's
  S1b ruling on an envelope-level duplicate — **also with no clause id, count,
  census figure or literal moved**, and with the unit's H1 (the escaped-spelling
  scan bypass) recorded as found red-first and fixed.
- **A new *setting* never reaches this gate.** It is P1 → P2 → P3 and it costs
  this repo zero code — that is the process the user asked for, and it is the
  reason the record is opaque.
- **What this branch claims, and what it does not:** it lands the review, the
  two decision rows, the **§14.12** note, the `HANDOFF` notice, `WCS-P4` and the
  two tracker rows — and **no** census row, wire code, `StoreError` variant,
  `/changes` kind, route, golden or test. The three residuals it inherits
  (`SHOULD-P1`/`P2`/`P3`) stay as `docs/defects.md` records and are cited, not
  re-filed; **the one row it files is `WCS-P4`** (tombstone growth, M-5), whose
  trigger is the first wiki whose `counts.retired` exceeds 1 000.

---

## 13. Errata E2, 2026-12-22 — rulings from the unit's TestWriter

*(The `feat/settings-record` unit's TestWriter derived **63 cells** from this
document and reported **five genuinely underivable points**. The supervisor
ruled all five; the rulings are recorded here and applied **in place** above,
each edited clause marked **(E2-n)**. **No clause id, clause count, census
figure or register literal changes**: this is an errata pass on wording and on
the meaning of two branches, not a scope change. Where an errata item contradicts
an earlier sentence, **the errata wins** and the earlier sentence is corrected
in place rather than left standing.)*

**E2-1 — `schemaId` is OWNERSHIP, not content (the important one).** Revision 2
left a real conflict: D-4(C) says a changed declare *replaces*, D-5 says a
`schemaId` collision is a `409`. **The ruling resolves it by splitting on what
changed, before any content comparison:**
- **same `schemaId`**, changed `schemaVersion` or changed `settings` ⇒ **atomic
  replace** (D-4(C)): one transaction, tombstone + new live row, one token;
- **different `schemaId`** under a live key ⇒ **`409 conflict`**, the holder
  unmoved and nothing written; **ownership transfers only by retire then
  declare** (a retired key has no holder, so the re-declare may carry any
  `schemaId`).

The consequence is that revision 2's sentence *"under D-4(C) the 409 branch is
reachable only through the test seed"* is **wrong** and is corrected in §10.2,
WCS-5, W-4 and §11 T-9/T-18: the **different-`schemaId`** 409 is an ordinary
wire-reachable request, while only the **same-schemaId, changed-content** 409
becomes the test-seed branch. **WCS-9/§4.7 is unchanged** (its stability clause
forbids moving the preimage) and gains one sentence: the hash is compared **only
within one owner**, because the ownership check runs first.

**E2-2 — an absent `schemaVersion` is a transport failure, not an engine one.**
The two failure shapes are split by layer: **absent ⇒ the transport's bare
`invalid_envelope`** (the member is required in the declaring payload, so the
decode fails before any engine validation); **present but outside
`[1, 2^31−1]` ⇒ the engine's `validation_error` at `payload.error`, naming the
field**. Applied in **WCS-3 row 3**, and in the failure-shape list of **W-3**
(plus W-2 and §11 T-15), so a consumer can tell from the *shape* of the body
which layer refused.

**E2-3 — the live row comes first within its key.** The list's within-key order
was underivable: retired rows were "newest-first" and the live row's position was
unstated. **Ruled: within one `settingKey`, the live row is FIRST, then its
retired rows newest-first — `createdAt` descending, then `retiredAt` descending,
then the content hash.** A consumer's "current value" is therefore the first row of
its key, and its history follows it. Applied in **W-5** (and T-10/T-14).

> **E2-3 AMENDMENT (2026-12-23, the code review's `H4` — words fixed, code kept).**
> The third sort term as ruled read "row identity", which is **a function of
> `createdAt`** and therefore **degenerate on exactly the tie it exists to break**;
> the landed comparator's third term is the **content hash**, and this amendment
> names it. It is a **total-order guarantee, not an exercised branch**: the clock is
> **nanosecond** resolution, so two rows of one key never share a `createdAt` and the
> term is unreachable — and no test fakes a tie to reach it. The landed cell
> (`w5_5_…`) is correct and unchanged: it asserts live-first plus a strictly
> descending tombstone sequence; it does **not** manufacture a tie.

**E2-4 — unknown query parameters on the list are ignored.** Exactly three
parameters are defined (`limit`, `offset`, `includeRetired`); **any other is
ignored, never refused** — `?schemaId=emerald-code-graph` is the unfiltered page
with a `200`, and a stray `?cursor=` likewise. There is **no unknown-parameter
refusal**, the same tolerance the §14.11 family's list reads have. Applied in
**W-1** and **W-5** (and reconciled in W-7, which had said "no `schemaId` filter"
without saying what a `schemaId` parameter *does*).

**E2-5 — the declare's `args` are a closed set.** The retire route's closure
(N-4/W-8) had no counterpart on the declare, so an authored `contentHash` — or a
typo'd member — was underivable. **Ruled: the declare's `args` are closed to
`caller`, `wikiId`, `settingKey`, `schemaId`, `schemaVersion`, `settings`,
`authorship`; any other member, `contentHash` included, is `400 validation_error`
naming it.** The hash stays **derived, never authored** (WCS-8/WCS-9). Applied in
**W-2** (and §11 T-15).

**Census — untouched by E2, restated so it cannot drift:** rows **41 → 44**,
distinct paths **35 → 37**, registrations **36 → 38**, non-exempt AUTH
**40 → 43**; executed **267 → 279**; `Σ caps` **400** via the `P-IM-47` **49**
offset. No E2 ruling adds, removes or re-shapes a route, a code, a kind, a
variant or a register literal.

---

## 14. Errata E3, 2026-12-22 — readings the unit's blind set had to choose

*(The `feat/settings-record` unit's **blind** set — `tests/blind_should_have_settings_greens.rs`,
**26 cells**, authored from this document alone — reported **ten readings** it had to
choose. The supervisor pinned all ten; each is recorded here with the clause it amends
and is marked **(E3-n)** in place above. **No clause id, clause count, census figure,
register literal, route or code changes**: this is a wording-and-reading errata, and
where an item contradicts an earlier sentence, **the errata wins**. The set's other
reported reading — E2-3's third sort term — is already pinned by the **E2-3 amendment
of 2026-12-23** and is not re-opened here.)*

| # | reading, as pinned | amends | why it was underivable |
| --- | --- | --- | --- |
| **E3-1** | **Dots are legal in `schemaId` ONLY.** `settingKey` has none, so `emerald.compile.target` is refused as a key and `ai.emerald.codegraph` is accepted as a schema id. | **WCS-2** (both rows) | the unit brief's shorthand ("`settingKey` and `schemaId` grammars — dots legal, slash refused") reads as if dots were legal in both; the two grammars differ and only WCS-2's table says so |
| **E3-2** | **A trailing hyphen in `settingKey` is LEGAL** — `^[a-z][a-z0-9_-]{0,63}$` puts `-` in the tail class, so `trailing-` is a well-formed 9-byte key. | **WCS-2** row 1 | the prose says only "hyphen and underscore legal" and never names the **position**; the regex is the authority and admits a trailing `-` |
| **E3-3** | **`applied` on an APPLIED write is absent or `true`.** The applied shape requires `resultVersion: 2`, a present decimal token and the view; only the **no-op** shape pins exactly `applied:false` with no token. | **W-4** | W-4 spells the no-op shape and the token shape but never says whether an applied write carries `applied:true`; the sibling record family omits it, so either spelling must pass |
| **E3-4** | **`counts.total` is present and numeric; the `total = live + retired` identity is NOT claimed for this family.** Page independence is pinned through `live`/`retired`. | **W-5** | W-5 names the four members but does not spell the identity E1-4 states for the `should` family; a blind cell may not assert an unstated identity |
| **E3-5** | **Ordering is asserted by the CONTENT-HASH SEQUENCE of a known declare order**, not by timestamp comparison. E2-3's third term is a **total-order guarantee that is unreachable**, and no test manufactures a tie. | **W-5** (with the **E2-3 amendment**) | parsing `createdAt` would assert a precision and a lexicographic order the clause does not promise; the hash sequence proves newest-first without either |
| **E3-6** | **The token-≠-cursor claim in its falsifiable form:** the feed head is **unchanged** across the settings writes (the write occupies no feed position) **and** the write's token is **not `head + 1`**. | **W-6** | the clause says the two value spaces must not be compared but does not give a comparison that can fail; "head unchanged + token ≠ next position" is that comparison |
| **E3-7** | **An ABSENT `settings` is the ENGINE's `validation_error` at `payload.error`**, deliberately **not** the row-3 bare-`invalid_envelope` split. Both absences are pinned and their shapes differ. | **WCS-3** rows 3/4 | row 4 lists "an absent member" among the refusals but does not say which layer; row 3's E2-2 split invites the wrong inference that every absent member is transport-level |
| **E3-8** | **A duplicate member is refused on the DECODED name:** `{"dup":1,"\u0064up":2}` is a duplicate, exactly like `{"dup":1,"dup":2}`. | **WCS-3** row 9 | the row says "a repeated name in the JSON text"; it does not say that the comparison is on the **decoded** name, which is what the landed scanner does (and what stops the escaped-spelling bypass found red-first as the unit's H1) |
| **E3-9** | **`includeRetired` is case-insensitive** (`TRUE`/`True`/`false` accepted); any other value is a top-level `validation_error` naming it. | **W-5** | the clause says "exactly `true`/`false` (case-insensitive)", which reads two ways; the pinned form is *case-insensitive tokens*, not *exact lower-case spellings* |
| **E3-10** | **The revision assertion's snapshot is read via `GET /documents/:id` with the id in the F2 body** (`payload.result.revision`), corroborated by a `base_revision`-anchored `updateDocument` that still applies after the settings writes. | **§3.3** item 1, **W-7** | "a settings write moves no document" names no read; the served document body plus the write precondition is the pair that makes the claim falsifiable |

**Supervisor's S1b ruling (2026-12-22) — a duplicate in the ENVELOPE is the decoder's.**
A duplicate `settings` member **in the envelope** (i.e. inside `args`, outside the
`settings` value) is collapsed by the decoder — **last-wins** — exactly as on every other
route, and is **outside `WCS-3`'s closed field checks**. Recorded in **W-2**; **no check
is added** (adding one would be a new engine check outside the closed list, which WCS-3's
closure forbids without re-opening R-1).

**Census — untouched by E3:** rows **44**, distinct paths **37**, registrations **38**,
non-exempt AUTH **43**; `P-IM-44` executed **95**; `P-IM-48` **90**; `AUTH_EXECUTED_TOTAL`
**279**; `Σ caps` **400** via the `P-IM-47` **49** offset; `ENGINE_ENDPOINTS` **11**, the
§11 table **24**, `StoreError` **24**, `/changes` kinds **21**, `BATCH_METHODS` **8**,
`INIT_CONSTRAINTS` **7**, `registrySchemaVersion` **3**. E3 adds no cell, no route and no
literal.

---

## Appendix A — the `docs/decisions.md` rows (landed in the same commit)

Two rows are added at the head of the Gnosis-local decisions table, and **both
became ACTIVE at the 2026-12-22 gate-1 close-out.** The landed wording is:

- **`WIKI-COMPILATION-REFUSED` (FR-GNOSIS-01, the user's Option 0)** — the ruling
  is **in force**, and the row now records that the additive
  `engine-wire-contract.md` **§14.12 refusal note LANDED** with the closure
  (additive, no route, no code, census unmoved). It records the engine compiles
  no document graph to text for any consumer schema at any version; the reasons
  (schema-agnostic backend, **no `line` kind** among the four node kinds / nine
  edge kinds — M-3, version coupling, the oracle in another repo); the
  consumer's compile duty documented via `getDocument` (with R-3's GET-with-body
  warning) plus the adjacency/fact reads; and the boundary — what is **not**
  refused.
- **`WIKI-COMPILATION-SETTINGS` (the opaque per-wiki settings record)** —
  **ACTIVE**: approved at gate 1 on 2026-12-22 with **the five rulings recorded
  verbatim in the row itself** (D-1…D-5, §10.2). It carries the record shape,
  identity, the structural-only validation (**nine closed checks**, including
  the duplicate-member refusal), the opacity guarantee **with the canonicaliser
  and the hash preimage pinned (WCS-9)**, the three routes (including the
  retire's own shape and closed args, W-8), the §6/§6.1 census delta, the
  seven-step process, and the sentence that **no code is authorised**.

## Appendix B — the `docs/HANDOFF.md` consumer notice (landed in the same commit)

One paragraph, filed as a consumer notice after the `should`-have notices:
`FR-GNOSIS-01` is declined and **compilation stays consumer-side**; the engine
now owes — on approval — an **opaque** per-wiki settings record
(`POST`/`GET /wikis/:id/settings`,
`POST /wikis/:id/settings/:setting_key/retire`) that it stores and returns
byte-faithfully (**canonical form, key order aside**) and **never interprets,
validates for meaning, defaults or executes**; a single setting needs no engine
change, and the seven-step process (P1–P7) is the route by which Emerald adds
one. **Revision 2 corrected its node/edge census (M-3)** and added the two
consumer hazards it must not learn the hard way: a **present-but-unknown
`schemaVersion` is a loud failure, never a default** (M-9), and a collision's
`schemaId` is found by **reading the list**, never by parsing a `message` (M-6).
