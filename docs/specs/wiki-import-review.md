# Per-wiki graph import (restore) — gate-1 proposal review (docs-only)

*(Gate-1 proposal review (`AGENTS.md` §Process gates 1–2). **No code, no route, no
`src/`, no `tests/`, no implementation commit.** **GATE 1 IS CLOSED — APPROVED
2026-12-23.** All **nine** decisions are ruled (§8.1; `D-WI-4` with a correction, and
`D-WI-5` deciding a new architectural question, §8.4), and **§3–§6 are the contract**.
**No implementation is authorised by this closure**: the import unit needs its own
go-ahead, and **`ONTOLOGY-WIKI-SCOPED` is a contract change that needs its own gate-1
review before any code.** The export's *"portable copy, not a restorable backup"*
language (`docs/specs/wiki-export-review.md` §2.3, WX-12, D-EX-7) **stays in force**
until an import unit lands green.)*

*(**REVISION 5, 2026-12-24** — the `ONTOLOGY-WIKI-SCOPED` stage-3 amendment: the
import **restores** the artifact's ontology block (the declarations, the custom
constraints, the version and the bounded log) **and** its `instance` items; `WI-9`,
`INV-WI-7`, `INV-WI-4`'s last clause, `N-WI-5` and §10.1's projection are superseded in
place, each with a dated marker. The revision block is below §0's predecessors, before
§0. **The `OW-S3b` fix pass (2026-12-24)** then cleared that unit's independent review
(**2 HIGH / 6 MEDIUM / 8 LOW**); its record is dated `OW-S3b` markers **inside** this
revision — §3's **WI-12** (the duplicate instance identity, the distinct
`counts.instances`, the `setting` note), REVISION 5's **refusal list** and its three
appended readings, the `valid` rule, the `dropped` reach limit, the log's kept hash, and
the amended-cell table — plus `engine-wire-contract.md` **§14.15 clause 10**.)*

---

## REVISION 2 — the independent review's findings, applied

**What this revision is.** Revision 1 (`b3b05f0`) went to an independent read-only
review and came back **REVISION REQUIRED** — **2 Blocker / 6 High / 9 Medium / 4
Low**. **Everything the brief reproduces is applied below**, in place. **No clause
id, invariant id, cell id, decision id or census figure was added, removed or
renumbered**: the clause set is **15** (`WI-1…WI-15`), the invariants **9**, the cells
**22 → 28** (six appended: `T-WI-23…28`), the decisions **eight → nine** with
**`D-WI-9` deliberately left for the user**, and §5's figures are **unmoved**
(`46 / 39 / 40 / 45`; `99 / 94 / 287 / 400`; 15 terms `= 45`).

**One finding is not reproduced in the brief, and this pass does not claim it.** The
review's summary counts **2 Blocker**; the brief details **B-2** only. **B-1 is
therefore recorded as *un-reproduced* in §11** and **must be re-stated before gate 1
can close** — inventing a blocker to make a count work is exactly the dishonesty this
document's own `WI-13` argument forbids.

| # | sev | finding (as filed) | where it is closed | what changed |
| --- | --- | --- | --- | --- |
| **B-2** | **Blocker** | WI-3's "advances the counter to at least `max(N)+1`" is satisfied by `SET m.next = $maxPlus1`, which **lowers** a store whose counter is already higher — the next allocation then re-issues an imported (or a **deleted, burned**) id: a unique-constraint failure, or worse, a live record under a recycled id | **WI-3** (rewritten), **INV-WI-2**, **P-WI-1**, **T-WI-23**, §4.4 | the counter write is pinned **literally** as a monotone maximum — `SET m.next = max(m.next, $maxPlus1)`, spelled `CASE WHEN m.next < $n THEN $n ELSE m.next END` where the engine has no scalar `max` — and **"the counter never decreases"** is a clause, an invariant half and a property conjunct. **`T-WI-23`** imports under a **higher** counter (three documents created then deleted, so `m.next` is 3 and the ids are free): the import must leave `m.next ≥ 3`, the imported ids must land, and the next `createDocument` must be **`doc-3`** — never a re-issued `doc-2` |
| **H-1** | High | the id suffix is unbounded: an artifact carrying `doc-9223372036854775807` would set the counter at `i64::MAX`, from which `+1` overflows | **WI-3**, **WI-12**, **T-WI-23** | the suffix is bounded by a **named constant, `ID_SUFFIX_MAX = 2^63 − 2`** (`i64::MAX − 1`, because `m.next` is a relate `Int` and the written value is `N+1`), the suffix must be a **canonical decimal** (no sign, no leading zero, ≤ 19 digits), and an id whose suffix falls outside `0 ≤ N ≤ ID_SUFFIX_MAX` is **400 `validation_error` naming the id** — not "treated as a non-scheme id", because then the import could not state its own identity guarantee. **`0` is inside the bound** and must be: the landed allocator's **first** id is `doc-0` (`src/relate/mod.rs:306-311` returns `m.next − 1` after `ON CREATE SET m.next = 0`; `tests/batched_writes.rs:3751` and `tests/props_community_context.rs:613` pin `doc-0`), so a `1 ≤ N` bound would refuse a legal engine id |
| **H-2** | High | the request was a **re-nested** artifact (`payload.{format, wiki, items}`) rather than the export's body, so "the export's consumer is the import's producer" was aspirational: the export is **top-level plain JSON**, and a consumer would have to restructure it | **§3's wire block**, **§4.2**, **WI-1**, **WI-12**, **S-WI-11**, **T-WI-25** | **the import's `payload` IS the export's body verbatim** — `{format, format_version, wiki_id, wiki, watermark, counts, ontology?, items}` — **plus exactly three members the export does not carry** (`caller`, `authorship`, `dryRun?`). **No re-nesting, no field renamed, nothing deleted.** The paging members (`limit`, `cursor`, `complete`, `retry`) are **accepted and ignored** — they describe the page, not the wiki. The assembly transform is stated as one sentence: **"send the export body, add three members, delete nothing"**, and **`T-WI-25`** posts a **real single-page export body** (produced by the export route) and expects `200` |
| **H-3** | High | edge `state` was to be derived **per document**, so a reference to a document written **later** in the artifact could be derived `BROKEN` on a wiki whose reference is live — a forward reference silently downgraded | **WI-11**, **WI-12**, **INV-WI-5**, **T-WI-24** | the import is a **two-phase write**: phase 1 writes every `:Doc`, `:N` and `:Edge` with `state = NULL`; phase 2 derives **every** reference edge's state **once, after the whole wiki is in the transaction** (one pass of `derive_edge_state`, `store.rs:12728`), so derivation sees the completed store, not a prefix. **`T-WI-24`** is the forward-reference cell: a wiki where `doc-2` links to `doc-10` and the export's string order puts **`doc-10` first** (`"doc-10" < "doc-2"`), with the edge `Resolved` after the import — a per-document pass would store `Broken` |
| **H-4** | High | the transaction's **plumbing** was asserted ("one transaction") but not pinned: which locks, in which order, how N contiguous `seq`s are reserved, and how often the retention trim runs | **WI-4** (rewritten), §4.4 | pinned to the batch's **landed** discipline, which is the one shipped example of an N-record transaction: **the three locks in the batch's fixed order — `change_lock` → `fact_home_lock` → `ontology_lock`** (`apply_batch_mode`, `store.rs:8319-8325`); **the `change_epoch` load-once / reserve-N-contiguous-seqs / store-last-at-the-end** pattern (`store.rs:8327`, `:8458-8460`); and **one** `trim_changes_on` call, **after the last row** (`store.rs:8440`). The import takes the ontology lock **even though it writes no annotation**, because a lock order with a hole is how the next additive item family re-orders it |
| **H-5** | High | the attestation loss was priced as "inert record" and nothing more, but it is **bigger**: dropping the binding flips the **`should have` fiat exclusion**, so a fact that was correctly **incomplete** on the source reads **complete** after a restore; and it **cannot be repaired**, because `approveFact` refuses a coordinate that still resolves | **WI-10**, **§10.1**, **§10.3**, **R-WI-7**, **D-WI-4** (accepted cost), **T-WI-10** | both consequences are stated where they bite: the incomplete view's `attestations` map (`src/relate/incomplete.rs:271-273`, `:441-490`) is built from documents carrying `(attests_wiki, attests_fact)`, and its `citation_counts` **subtracts** the bound set from the cited set — with the binding gone, the restored **attestation document itself counts as independent grounding**, so a fact that measured 2 against a `should have 3` rule now measures 3 and **reads complete when it is not**; and **the repair path is closed** (`approveFact` requires the coordinate to be **invalid**, `§14.10` clause 8). **The operator remedy is named:** keep the **source artifact** as the audit record, and do not read a restored wiki's completeness as the source's |
| **H-6** | High | WI-14 claimed `GET /changes?since=<prior>` "frames exactly the creates the import performed". **False:** `since` is a **resync guard** and the feed **replays from the retention floor** — a presented cursor **at or above** the floor is discarded and replaced by the floor (`changes_feed_handler`, `gnosis_server.rs:1260-1272`), so there is no delta selector at all; `cursor` is a high-water mark for the shell to **file and de-duplicate against**, not a delta request | **WI-14** (rewritten), **R-WI-3**, **T-WI-17** (re-shaped) | restated as what the code does: the feed **replays `(floor, head]`** and the import's rows are in that window (or already trimmed past it, which is what moves the floor); a consumer detects the import by **comparing its filed cursor with the head** and then de-duplicates the replay. **`T-WI-17`** is rebuilt against a fixture with a **pre-existing retained row** and asserts (i) the replay starts at the **floor** and contains both that row and the import's rows, (ii) a `since` **above** the floor is **ignored** (the body still starts at the floor), and (iii) a `since` **below** the floor is `400 resync_required` |
| **M-1** | Medium | the success body was a bare object; an import is a **write**, and the write families answer in the F2 envelope | **§3's wire block**, **§4.2**, **WI-1**, **WI-13**, **T-WI-16** | the `200` is `{schemaVersion, idFormat, payload:{…}}`; the §11 refusals nest at **`payload.error`** (the write families' rule, which the export review itself names), while the two **transport-level** refusals stay top-level: `invalid_envelope` (the frame's own decode code) and — if **D-WI-9** is ruled A — `payload_too_large` |
| **M-2** | Medium | the import created a wiki and wrote **no row for it**, so the feed did not report the wiki's creation and `rows` undercounted | **WI-14**, **§4.2**, **T-WI-17** | the import emits a **`create_wiki`** row (the kind is already in the closed 21 — `create_wiki_changed`, `store.rs:5034-5037`), so **`rows = 1 + documents + facts`** and the response's example reads `53` for a 12-document, 40-fact wiki |
| **M-3** | Medium | the precondition was "no wiki with `:id` exists" plus "a store that already holds some wikis is fine", but **`Doc.doc_id` is globally unique**: two aged stores both mint `doc-1…`, so a restore into a warm store collides on a **document** id, not only on a wiki | **WI-2**, **WI-3**, **§10.2 step 3**, **T-WI-3** | the precondition is stated as the **set** it is: **the wiki does not exist _and_ no `doc_id`, `wiki_id` or `(wiki_id, fact_key)` in the artifact exists in the store**; any one of them is **409 `conflict` naming the id**. §10.2 step 3 stops promising that "a store that already holds some wikis is fine": it holds **only for the ids the artifacts do not use**, so a partial recovery into a used store is a **collision**, and the clean path is an empty store |
| **M-4** | Medium | `state_report` was described as if it were durable and as if a consistency read would show it; there is **no `/consistency` route**, and the community term cannot be reproduced because **communities are not exported** | **WI-6** (rewritten), **§4.5**, **T-WI-28**, **U-WI-5** (retired in place) | **`state_report` is ephemeral** — a one-response report, not a stored record; the **in-store trace** is `GET /wikis/:id/edges` (its rows carry the stored `state`), and a later reader must use that route, not a memory of the import's response. **The report covers the two reference terms only** — a stored `BROKEN`/`STALE` reference edge, and a non-cross-wiki reference whose target is not live — and the **community term is out of scope**: communities are derived and are not in the artifact, so a restored wiki has none and the term has no input. Saying "unknown" was the alternative; dropping the claim is the honest one |
| **M-5** | Medium | a citation was only checked for **resolution**; nothing required it to resolve into the **wiki the artifact names**, so a `wiki_id` disagreement (a hand-edited or spliced artifact) would land a citation pointing into the wrong wiki and read as a legitimate intra-wiki reference | **WI-7**, **WI-8**, **INV-WI-4**, **T-WI-26** | every citation is checked against **both** the artifact's `wiki_id` and the **target document's actual wiki**: an intra-wiki citation must name a document whose stored `wiki_id` **is** the artifact's wiki (else **400 naming the citation and both wikis**), and a `cross_wiki: true` citation must name a document whose stored wiki **is not** it (else the same refusal, naming both). **`T-WI-26`** is the wrong-wiki cell |
| **M-6** | Medium | the lexical sidecar was said to be "rebuilt inside the import's transaction", which is not how the one landed multi-record write works, and the response had no way to say "the graph landed, a derived step did not" | **WI-11** (rewritten), **WI-13**, **§4.2**, **T-WI-16** | the store's **derived** steps run **after** the commit, in op order, exactly as the batch's post-commit effect loop does (`store.rs:8472-8500`), and a failure there is reported with **`applied: true`** naming the effect — the batch's C4b/M4 semantics. The **boot rebuild** remains the backstop (a corrupt sidecar costs a rebuild, never a refused boot), so a post-commit lexical failure degrades search, never the restored wiki |
| **M-7** | Medium | §1.3 item 3 and D-WI-6's price overclaimed: `update_document_tx` takes **`bump_revision: bool`** and **`defer_fact_gate`**, and `approveFact` **already** writes a full graph at revision 0 with `change: None` — the born-at-0-with-a-graph composition **exists**; only `create_document_tx`'s **allocator** (and its `now()` timestamps and `'Draft'` literal) must be factored | **§1.3 item 3** (rewritten), **D-WI-6** (price), **R-WI-1** | the correction is stated where it changes a decision: the restore path is a **thin variant** of code that exists (`store.rs:7782`'s `approve_fact_tx` → `create_document_tx` → `update_document_tx(…, base_revision 0, change: None, defer_fact_gate: true, bump_revision: false)`), **not** a writer from scratch. What the **public route** cannot do is unchanged (it forces `revision + 1` and takes vectors from its caller), which is why D-WI-6 still prefers a store-level path — but its price is now honest |
| **M-8** | Medium | four `file:line` cites were wrong (they were read from `main`, not from the export unit's tree) | **throughout**, **§5.2**'s "readings at the base" note | re-read at `feat/wiki-export-unit` @ `1f36e73`: `derive_edge_state` **`store.rs:12728`**; `approve_fact_tx` **`store.rs:7782`**; `try_publish_document` **`store.rs:6185`**, `transition_mutation` **`store.rs:6311`**; the registry `:Meta` node is created in **`init_schema`** (`src/relate/mod.rs:272`), not in a comment above `ontology_registry`; `ontology_registry` is **`store.rs:1405`**; `store_error`'s 503 mapping is **`port.rs:1603-1608`**; the `Published` transition call is **`store.rs:6237`**; the node key is **`store.rs:5567`**; the `attests_*` fields are **`src/store/mod.rs:217-242`** |
| **M-9** | Medium | six cells were missing and four were weak | **§9.1/§9.2** | **added `T-WI-23`** (counter never decreases, id bound), **`T-WI-24`** (forward reference), **`T-WI-25`** (a real export body), **`T-WI-26`** (wrong-wiki citation), **`T-WI-27`** (item order is not relied on: a fact listed **before** its home document), **`T-WI-28`** (read-after-import: `GET /documents/:id` + `GET /wikis/:id/edges`). **Fixed:** `T-WI-14`/`T-WI-19` now refuse on a **validation** failure at the **last record** (not the `fail_next_commit` seam, which fences the engine at commit and never exercises the validation rollback); `T-WI-17` is re-shaped (H-6); `T-WI-11`'s vector half **seeds an embedded document in another wiki**, so "the restored wiki's vector leg is empty" is a statement about the wiki, not about an empty index |
| **L-1** | Low | Appendix B duplicated its heading: the section's `##` heading was quoted **inside** the blockquote, one line under the document's own `## Appendix B` | **Appendix B** | the heading is given **once**, as a labelled line **outside** the quote; the blockquote carries the section body only |
| **L-2** | Low | `invalid_envelope` was listed among the outcomes as if it were a §11 row | **WI-13**, **§3's wire block** | the set is stated as **four §11 rows + one decode code + the transport `401`** (and, if D-WI-9 = A, one **route-level transport** code), which is exactly what §11's 24 rows mean |
| **L-3** | Low | the seven `TWO_VERB_PATHS` were listed in an order the landed array does not have | **§5.1** | listed in the array's own order (`tests/auth_transport_conformance.rs:216-224`): `/documents`, `/documents/:id`, `/ontology/instances`, `/wikis`, `/wikis/:id/rules`, **`/wikis/:id/settings`**, `/wikis/:id/waivers` |
| **L-4** | Low | the wiki **name** was never validated on the import path | **WI-2**, **WI-12**, **T-WI-3** | the name must be **non-empty and at most 100 characters** — `createWiki`'s own rule (`gnosis.md` §4.1.3) — and a violation is **400 `validation_error`** naming the field; an import may not create a wiki the `POST /wikis` route would refuse |
| — | — | **`CROSS-WIKI-CITATION-LABEL` was drafted as an OPEN defect in revision 1** | **Appendix D** (re-homed), **§10.1**, **Appendix C clause 11** | **it is not a defect**: the projection behaves as written and documented. It is re-homed as a **consumer obligation** on the export's reader — "a citation with `wiki_id: null` and `cross_wiki: false` means *the cited document is not in this store*, never *this citation is intra-wiki*" — and the **edge** half is explicitly fine, because **`Edge.cross_wiki` is a stored field**, not a derivation. The obligation text is drafted in Appendix D and lands **with the unit** (the next pass that touches both files) |

**What did *not* change:** the route, its verb, its position (**row 46**), the census
delta (§5.1), the no-new-code rule, the no-new-kind rule, the whole-wiki atomicity,
the id-preserving identity, the inert-attestation answer, the annotation gap, and the
round-trip/recovery analysis — **no census figure moves**, and **no clause or cell id
is retired**.

---

## REVISION 3 — THE D-WI-9 RULING (2026-12-23)

**The user has ruled, and the last open question is closed.** **D-WI-9 = option A.**
The import route configures **its own** route-scoped `DefaultBodyLimit` at a pinned
**`IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB)** — on `POST /wikis/:id/import` **only**
— and an over-limit body is answered by the route's **own transport refusal
`413 {code:"payload_too_large", message:…}`** (JSON, bare, the `resync_required`
precedent), with **no §11 row, no `StoreError` variant and no `ENGINE_ENDPOINTS` row**.
**No clause, invariant, decision id or census figure was added, removed or
renumbered**: the cells go **28 → 29** (one appended, **`T-WI-29`**, for the cap), and
§5's figures are **unmoved** (`46 / 39 / 40 / 45`; `99 / 94 / 287 / 400`; 15 terms
`= 45`).

| what moved | from | **in force (the ruling)** |
| --- | --- | --- |
| **D-WI-9** | undecided — three options with prices | **DECIDED — OPTION A** (§8.1): a route-scoped `DefaultBodyLimit` at **`IMPORT_BODY_MAX_BYTES = 67_108_864`** (64 MiB, this path only) and a classified **`413 payload_too_large`** (JSON, top-level, no §11 row, no `StoreError` variant); **B and C are REJECTED by the ruling** |
| **the outcome set** | four §11 rows + one decode code + the transport `401`, *plus a conditional 413* | **four §11 rows + one decode code + two transport codes** — `400 invalid_envelope`, `401 unauthenticated`, and the route's own **`413 payload_too_large`**, all top-level, none a §11 row (**WI-13**) |
| **the wire block** | `413` printed with an "only if D-WI-9 = A" comment | **`413` unconditional**, with the pinned constant and the cap stated once (§3, §4.2) |
| **the assembly transform** | "send the export body, add three members, delete nothing" | **unchanged** — the cap changes **no payload member**; it bounds the **transport**, not the artifact |
| **R-WI-13** | the risk that the framework's 2 MiB bound breaks the primary consumer | **the bound is decided and classified**, and carries its own price: it is a **promise to revisit**, and a 64 MiB body is a **64 MiB allocation per request** |
| **A-WI-11** | "a route-scoped body limit with no refusal code" — refused *if* D-WI-9 = A | **REJECTED by the ruling**: a framework 413 is plain text and outside the outcome set; the import's refusal must be the classified JSON one |
| **B-1** | recorded as *un-reproduced* (revision 2) | **CLOSED by the ruling, not by a clause**: B-1's substance is that **the request cannot carry a wiki** — true under a 2 MiB unclassified cap, false once the route carries its own bound and classifies the refusal. No clause changed; the revision-2 note is retired |
| **`docs/defects.md` `P-1`** | "the only bound today is the OS/process limit (no per-route or per-server cap, no over-cap fail-state)" | **corrected in this pass**: the **content** bound is still absent (its finding survives), the **transport** bound exists and is **2 MiB by default** (a real, plain-text 413 before any handler), and the import route **raises its own to 64 MiB with a classified refusal** |
| **the status line** | "Nine decisions are the user's; D-WI-9 deliberately undecided" | **`GATE 1 — D-WI-9 DECIDED; D-WI-1…D-WI-8 AWAIT THE USER`** — no implementation is authorised by the ruling |

**What this revision does *not* do:** it adds no route, no code, no `§14.15` appendix,
and no authority to implement. **`D-WI-1…D-WI-8` remain the user's**, and the unit
still needs its own go-ahead (§11).

***(SUPERSEDED IN FACT by REVISION 4, immediately below: the remaining eight rulings
arrived before this pass was pushed, so the two blocks land in one commit and this
paragraph is the dated record of what was true between them. Nothing here is
withdrawn — the `D-WI-9` ruling stands exactly as recorded.)***

---

## REVISION 4 — THE USER'S RULINGS (2026-12-23): GATE 1 CLOSED

**The user has ruled every remaining question, and gate 1 is closed.** **Six are
DECIDED as recommended** (`D-WI-1`, `D-WI-2`, `D-WI-3`, `D-WI-6`, `D-WI-7`, `D-WI-8`);
**one is DECIDED with a correction to the recommendation** (`D-WI-4`: the approval is
**reconstructed**, not dropped); and **one DECIDES A NEW ARCHITECTURAL QUESTION**
(`D-WI-5`: **custom ontologies are wiki-scoped**), which is recorded as
**`ONTOLOGY-WIKI-SCOPED`** — **decided in principle, with its own gate-1 proposal
required before any code** (§8.4). **Revision 3 and revision 4 land in one commit**
(no push happened between them), and the two dated blocks are kept separate so the
record shows which ruling closed what.

| what moved | from | **in force (the rulings)** |
| --- | --- | --- |
| **D-WI-1** | recommended: preserve ids, `max(m.next, maxSuffix+1)`, bounded suffix | **DECIDED** as recommended (§8.1) |
| **D-WI-2** | recommended: state as an initial condition + an ephemeral report | **DECIDED** as recommended |
| **D-WI-3** | recommended: one transaction, the batch's plumbing, no cursor | **DECIDED** as recommended |
| **D-WI-4** | recommended: the binding is **not** written (inert record) | **DECIDED WITH A CORRECTION — THE APPROVAL IS RECONSTRUCTED.** The binding is restored **verbatim** when the artifact is self-consistent (exactly one cited document binds this wiki and this fact key), and **not** otherwise (reported per fact); the import is a **second writer of the binding**, guarded by binding ⇔ citation; **the event chain is still not reproduced**, and `H-5`'s two consequences now apply **only** to the no-binding case (WI-10, INV-WI-6, T-WI-10, T-WI-30) |
| **D-WI-5** | recommended: nothing travels; the registry stays store-global | **DECIDED — AND IT CHANGES THE ONTOLOGY MODEL: custom ontologies are WIKI-SCOPED**, recorded as **`ONTOLOGY-WIKI-SCOPED`** (**decided in principle; its own gate-1 proposal required**, §8.4). v1 still restores no annotations; **`D-EX-5`/`D-EX-6` are REOPENED** (a dated note is on `docs/specs/wiki-export-review.md`) |
| **D-WI-6** | recommended: a store-level transactional path, priced as a thin variant | **DECIDED** as recommended |
| **D-WI-7** | recommended: one POST, batch frame, the export body + three members | **DECIDED** as recommended |
| **D-WI-8** | recommended: cross-wiki citations must resolve in the named wiki | **DECIDED** as recommended |
| **the cells** | **29** | **30** (one appended, **`T-WI-30`**: the incomplete-view exclusion surviving a restore — *the test the D-WI-4 ruling implies*) |
| **the decisions** | nine | **nine decided** + **one new architectural decision recorded** (`ONTOLOGY-WIKI-SCOPED`, §8.4) |

**What this closure does *not* authorise — the load-bearing sentence:**
**no implementation is authorised by this approval.** The import unit still needs
**its own go-ahead** from the user (§11), exactly as the export unit did after
`D-EX-7` closed gate 1. And **`ONTOLOGY-WIKI-SCOPED` authorises nothing at all**: it is
a **contract change that requires its own gate-1 review** (a proposal, an adversarial
pass and a census re-derivation) **before any code** — it is recorded here so the
import's dependency is visible, **not** so it can be built as a side effect.

**Census untouched:** `46 / 39 / 40 / 45`; `99 / 94 / 287 / 400`; fifteen terms `= 45`.
**No clause, invariant, decision id or census figure is renumbered**; the only
additions are `T-WI-30` and the two recorded decisions of §8.4.

---

## I1c — THE E5 ERRATA (2026-12-24): THE BLIND SET'S READINGS, RECORDED

**What this block is.** The unit's blind-greens set
(`tests/blind_wiki_import_greens.rs`, **22** cells) was authored without reading
`src/**`, `tests/wiki_import.rs` or `§14.15`, from this contract and the export's.
Its one red cell found a **cross-unit gap** — no engine-produced artifact carrying
a fact was importable, because `createFact` homes a fact at the virtual
`fact-<fact_key>` coordinate, which the export's `Document` body cannot carry —
and the **I1c** pass makes the import accept exactly that shape (WI-7's
carve-out). The readings the blind writer had to choose are recorded here as
**(E5)** errata. **No clause, invariant, decision id, cell id or census figure is
added, removed or renumbered**; (E5.1) is a process note and (E5.2)–(E5.8) are
readings the contract left open and the implementation settles.

| # | reading | in force |
| --- | --- | --- |
| **(E5.1)** | **fixture shapes were learned by black-box probing** | The blind set declared every fixture through the landed routes (or from a body the export produced) and probed the accepted shapes — a fact home, the minimal graph, the binding fields — black-box. **A process note, not a contract rule:** the unit's own cells may use store-level facts; a blind set may not read them, so it probes. |
| **(E5.2)** | **`dropped.attestation_bindings` counts bindings, not facts** | The number is the count of **artifact documents that carry a binding field and were not restored** (I1b/M-1), so an artifact with two candidate documents reports one fact row but counts **two** bindings, and a binding named by no fact is counted and its fact key reported. |
| **(E5.3)** | **`state_report` carries two row shapes in one array** | `{document_id, state, unresolved}` for a restored document whose stored reference edges the publish gate would refuse, and `{fact_key, attestation: "not-bound"}` for a fact whose approval was not reconstructed. A consumer must branch on the members present; there is no `type` discriminator. |
| **(E5.4)** | **the incomplete view lists violations only** | `GET /wikis/:id/incomplete` serves the **violating** subjects; a satisfied `should have` rule is observable as the **absence** of a row (and as an empty `violations` array where the subject is listed for another rule). The import's response is not the vehicle for that check. |
| **(E5.5)** | **`dryRun` reports `applied: false`** | A preview runs the whole executor and rolls back, so `cursor` is `null` and `applied` is `false`; `valid` is the post-state verdict. A preview/real comparison excludes `cursor` and `applied` (I1b/L-5 records the field; this reading records the comparison rule). ***(OW-S3b/M-1, 2026-12-24 — refined, not withdrawn: on the real path `valid` is now the verdict the post-commit ontology sweep **wrote** (the per-wiki finding set the read serves), and a preview returns before that sweep, so a preview's `valid` is the graph post-state's answer. The two agree on any reachable artifact — a block-carrying restore is valid by construction — so the comparison rule above still holds; see `wiki-import-review.md` REVISION 5's `dryRun` note.)*** |
| **(E5.6)** | **the framework 2 MiB probe may ride `GET /documents`** | `GET /documents` takes an F2 body on this engine, so an oversized body there proves the framework's default cap. Its answer is the framework's **plain-text 413**; on a large write the connection may close mid-body, and **every answered attempt** must be that plain-text 413 (an unanswered/closed attempt is not a counter-example — the route never sees the body). |
| **(E5.7)** | **the counter folds the wiki id** | Since I1b/C1 the allocator's maximum includes the artifact's **wiki** id as well as its document ids. A cell measuring "the counter is never lowered" must therefore account for the artifact's own wiki suffix; the re-fixtured `T-WI-23` pins both halves (`doc-89`, `wiki-90`) rather than the pre-I1b `doc-11`. |
| **(E5.8)** | **`GET /documents/:id` without its F2 body is a `400`, not a `404`** | The read is a body-carrying CRUD call: a missing body is the decode family's `400`, and only a decode-valid request can name a document that is `404`. A probe that wants the not-found outcome must send the envelope. |

---

## REVISION 5 — THE `ONTOLOGY-WIKI-SCOPED` STAGE-3 AMENDMENT (2026-12-24)

**What this is.** Stage 3 of `ONTOLOGY-WIKI-SCOPED` — the import's restore of the
artifact's ontology **and** its `instance` items — landed. This revision records the
dated supersessions that stage 3 owes, per the proposal's §5.7: **`WI-9`**, **`INV-WI-7`**,
**`N-WI-5`**, `INV-WI-4`'s last sentence, and **§10.1**'s projection. **No clause id,
invariant id, decision id, cell id or census figure is renumbered or removed**; the
superseded sentences stay where they are as the dated record, each carrying a marker
that names this revision.

**The contract, in one paragraph.** In the import's **one transaction** (WI-4, the batch's
`change_lock → fact_home_lock → ontology_lock` order, unchanged), the artifact's
`ontology` block is **restored into the target wiki**: for each type/property/constraint
the **ordinary declaration semantics** (grammar, reserved-name check, the target's
**recomputed** content hash) and, for each constraint, the ordinary `CREATE CONSTRAINT`
— so the compiled native schema is **actually created**, never assumed; then each
`instance` item is the **ordinary instance write** (the type declared in this wiki, the
identity resolved on the target, every supplied property declared and type-checked,
absent values defaulted or refused, the restored constraints checked), and the wiki's
`version` is written **once, from the block**. Nothing else moves: the same wiki row,
document rows, fact rows, feed order, counter maximum, one trim, no new item kind, no new
`/changes` kind, no new §11 code, and **no settings record**.

**The dated supersessions this revision makes (each in place, marked, not deleted).**

| item | was | in force from stage 3 |
| --- | --- | --- |
| **`WI-9`** | the import writes **nothing** to the ontology; the artifact's block is provenance, echoed as `source.ontology`; the gap ("no instance rows") is the contract | the import restores the block's declarations **and** the `instance` items; the block is **both** provenance (`source.ontology`, echoed unchanged) and the restore's **input** |
| **`INV-WI-7`** | "the ontology is untouched"; the registry before and after is identical | the **artifact's** wiki registry is **created** from the block; **no other wiki's** registry moves (the registry is per wiki — `INV-WI-7`'s premise was stage 1's store-global carriage) |
| **`INV-WI-4`** (last clause) | "nothing in the ontology registry changed" | the registry's **own wiki** record is written; every other wiki's is not. The invariant's substance — no gate is skipped by being "a restore" — is **strengthened**, not weakened: the validation set gains the **custom** constraints the restore creates |
| **`N-WI-5`** | restoring ontology instances/annotations is out of scope; a named dependency (`ONTOLOGY-WIKI-SCOPED`, then the export's definitions + instances) | **RESOLVED** (both dependencies landed: stage 1's per-wiki registry, stage 2's block + `instance` item kind). The restore is in scope and implemented |
| **§10.1** | the projection excludes ontology rows and instance rows; the re-export's block "is the target's registry summary, so it differs" | the projection **includes** the block's canonical declarations/version/log **and** the instance rows; the only ontology-side projection difference left is an **inert** constraint (below) |

**The `dropped` shape (retired literals).** `dropped.annotations` and
`dropped.instances` are no longer the stage-2 strings (`"skipped-not-restored"`, and
`"not-exported"` before them): each is now a **count of rows the import could not
restore**, the same shape `dropped.attestation_bindings` already has in the same object —
`0` on a clean restore. An annotation has **no item family of its own** (OW-14 carries it
as an `instance`), so `annotations` **tracks** `instances`: the two are always the same
number. A row the import cannot restore is a **refusal**, so a `200` answers `0 / 0` by
construction, and the field states the number instead of asserting the word. A consumer
that reads a `dropped` member as a string is reading a stage-2 artifact's report.

**A non-zero count is unreachable in this build, and that is stated rather than
implied (OW-S3b/L-4).** Every row the import cannot restore is a **refusal**, so `0 / 0`
is the only value a `200` can carry: the member is the **shape** a travel-and-flag arm
would fill, and such an arm needs a new field on the row or the report (the orphan
paragraph above prices it and refuses it). Until an amendment chooses that arm, a
non-zero `dropped` is not a state this contract can produce — a consumer must not read
the member's presence as evidence that skipping is possible.

**The orphan decision — the arm chosen: REFUSE.** OW-S2b/AR2-08 leaves the case open —
an `instance` item whose identity no longer exists **refuses or re-points** — and this
unit **refuses**: `400 validation_error`, nothing written. The reason is mechanical: a
**re-point has no contract target** (nothing in this contract names where an orphan
would be moved to), while a refusal needs no new field, no new wire member and no
guessed coordinate. The wire-reachable form is an artifact whose `instance` item names a
document the artifact does not carry (a genuine export with that document item removed);
the **travel-and-flag** arm would need a new field on the row or the report and is **not
implementable** under this contract, and it is recorded here as the arm **not** taken.
If a later amendment chooses it, this paragraph and the import's `orphan` cell are the two
places to change, together.

**The version-from-block rule (re-pinned).** The restored `ontology.version` is the
artifact's `version`, **taken from the block and never recomputed from `versions`**
(OW-S2b/AR2-11: an applied annotation write advances the version and appends **no** log
entry, so `version ≥ versions.len()` and the two are different instruments). The
restored `versions` log is the artifact's, bounded at `MAX_VERSION_ENTRIES` (the most
recent entries, the producer's own bound); each entry's **content hash is recomputed**
against the target wiki (a hash in an artifact is provenance, not authority) and a
constraint entry's derived compiled **name** is recompiled against the target's term. A
restore that answered `version == versions.len()` would be dropping exactly the
annotation writes — and would read **4**, not the artifact's **6**, on the pinned
fixture.

**An entry that names nothing restorable keeps the artifact's hash, and the log is
validated rather than carried (OW-S3b/M-3).** A `tombstone` for a type the block no
longer carries (or a property the block does not declare) has no declaration on the
target to recompute against, so its `content_hash` is kept **verbatim** from the artifact
as provenance — the `or_else(type_hash(…))` fallback is gone, because borrowing another
declaration's hash would fabricate a content identity for a declaration the log names
and the block does not. The log is also checked **at decode, before any write**: every
entry's `op` is §6.1's closed `add`/`tombstone` pair (`ONTOLOGY_VERSION_OPS`) and every
entry's `version` is at or below the block's own `version` (the log is the wiki's
declaration history, so it cannot post-date the content token), and either violation is
`400 validation_error` **naming the entry**.

**The refusals, each with nothing written (INV-WI-1).** All are `400 validation_error` at
`payload.error` (WI-13's nesting), never a new code:

- a **duplicate declaration inside the artifact** — two declarations of one natural key
  (`(entity, name)`; `(entity, type, name)`; `(entity, type, property, kind)`). The
  in-artifact duplicate is a **malformed artifact**, never the store's `409`;
- a **reserved name** (the store-global reservation of §3.5/`INIT_CONSTRAINTS`/the storage
  labels and indexes) — the declaration surface's own refusal, applied before any write;
- a **wiki-term collision**: the term is **recomputed on the target** from the restored
  wiki id; if a live wiki already holds it the import refuses **naming both** (and the
  shared term), before any write — it is a precondition, never a rename;
- an `instance` item whose **`type` is absent from the block** — the import's declaration
  set is exactly the block's, so a type the block does not carry cannot be declared;
- an `instance` item whose **`wikiId` disagrees** with the imported wiki — a foreign
  annotation, which OW-6 says cannot be expressed;
- an `instance` item whose **identity does not resolve on the target** — the document is
  not in the artifact (the **orphan** case above) or the graph does not carry the node
  (and, for an edge identity, an edge the restore pruned under I1b/M-4). Never a silent
  skip (which would drop a row the artifact carried) and never a re-point (which would
  change what the row annotates).

**The three refusals `OW-S3b` added (2026-12-24), each `400 validation_error` at
`payload.error` with nothing written.** They are the review's two HIGH conditions and
its M-3, and each closes a silent-collapse or silent-re-base path:

- a **repeated `(entity, type, identity)` among the `instance` items** — the annotation
  family's in-artifact duplicate guard (**H-1**). The refusal **names all three**: the
  entity (`node`/`relationship`), the type and the identity (`(documentId, nodeId)` or
  the six-term `edgeKey`). It exists because the document (`document_id`) and fact
  (`(wiki_id, fact_key)`) families already had this guard and the instance family did
  not: the restore `MERGE`s by identity, so a repeat wrote **one** row where the
  artifact carried two — the second row's property values replacing the first's — and
  `dropped.instances` still answered **`0`**. `counts.instances` is consequently
  verified against the **distinct** identities, not the item count;
- the block's **`wiki_id`/`wiki_term` disagreeing with the path wiki** (**H-2**). The
  block is **this wiki's registry** (OW-14), not provenance to re-base: `wiki_id` must
  equal the path's wiki and `wiki_term` must equal the term **recomputed** from it, and
  the refusal names **both** values. Before the fix a block lifted from another wiki
  was silently re-based onto the target — which then broke the projection, because
  §10.1 now **includes** those two members;
- the **declaration log** naming a third `op` or an entry above the block's own
  `version` (**M-3**). `op` is §6.1's closed `add`/`tombstone` pair
  (`ONTOLOGY_VERSION_OPS`) and the log is the wiki's **history**, so an entry cannot
  post-date the wiki's content token; both refusals name the entry's version and op.

**The unreachable `409` arm, stated.** OW-15's first refusal arm — a declaration that
collides with a **different** declaration already in the target wiki — is **not reachable
from the wire**: WI-2 refuses an import into a wiki that already exists, and the only
id-distinct wiki that could hold the same wiki's declarations is a different wiki, whose
term collides first (the `400` above). The contract itself says the branch needs a
**test seed**; no cell fakes it.

**`imported` is unchanged.** The success payload's `imported` stays
`{wiki, documents, facts}` (§4.2). The restore adds **no** `instances` member: an
additive member would be a wire change no clause asks for, and the counts a consumer
needs are already in the artifact it posted and in the re-export's `counts.instances`.

**§10.1's projection, as reopened — the guarantee now includes the ontology and the
instances.** After restoring artifact `A` into an empty store and re-exporting as `A′`,
the two agree **exactly** on §10.1's document/node/edge/fact sets **plus**:

- the **canonical declaration set** — the same keys, names, labels, properties, value
  types and kinds, compared as a **set** (declaration order is the block's, and a set is
  what the clause claims);
- the block's **`version`**, **`definitions`** (`"own"`/`"inherited"`, **recomputed** from
  the restored `forked` flags — never trusted from the block), **`valid`**/**`errors`**
  (a self-consistent artifact restores a valid wiki; the two members are **recomputed,
  never copied** — see the `valid` rule below) and the four **custom counts**;
- the **declaration log** — the artifact's entries with the same `version`, `op`,
  `entity`, `name`, `type`, `property`, `kind` and `at` (the **content hash** is excluded:
  it is recomputed on the target, and its spelling differs between the block and the
  landed read);
- the **instance rows** — `entity`, `type`, identity, `properties` and `wikiId`, in the
  **pinned** `(entity, type, documentId, nodeId|edgeKey)` order. The pin is the
  **read's and the re-export's** (the export sorts the family in Rust, AR2-16); the
  **restore's write** is **order-independent** — each row is a `MERGE` by identity — so a
  hand-assembled artifact whose `instance` items are out of order restores the same rows
  (OW-S3b/L-3).

**`valid`/`errors`: recomputed, never copied — and `payload.valid` is the post-state
verdict (OW-S3b/M-1/M-2).** The restore does not trust the block's verdict: a
hand-assembled block carrying `valid:false` with an `errors` entry over a
self-consistent instance set is **accepted**, and the restored wiki reads
`valid:true`/`errors:[]` — the source finding names a state the artifact's own rows
cannot reproduce, and copying it would assert a finding about rows this store does not
hold (a consumer that needs the source's finding preserved needs a new response member,
which is a contract ruling, not an implementation choice). The response's
`payload.valid` is therefore **the verdict the post-commit sweep wrote**, read from the
same per-wiki finding set the read serves (`ontology_error_messages_for`): `true` when
that set is empty, `false` only in the one state where no verdict could be computed —
the registry reload failed, which answers `applied:true` with `failed:"ontology"` and
`valid:false` rather than a constant `true` the read would contradict. With **no**
`ontology` block there is no ontology claim to make and `valid` keeps the graph
post-state's answer.

**One `failed` member, two post-commit effects (stated).** The registry reload (step 8b)
and the lexical rebuild (step 9) share the response's single `failed` member, and the
lexical step runs **after** the reload — so if **both** fail, `failed` names `"lexical"`
while `valid` is still `false`. A consumer must therefore read `valid:false` beside *any*
`failed` as "the ontology verdict was not computed", not only beside
`failed:"ontology"`. The pairing the reviewer's M-1 asks for — `failed:"ontology"` with
`valid:false` — is the reload-fails-alone case, which is the reachable one; naming both
effects would need a second member, which is a wire change no clause asks for.

**`dryRun`'s `valid` — the one place the verdict is not the sweep's (OW-S3b/M-1's reach
limit, stated).** A preview returns **before** the post-commit section (the sweep is a
post-commit effect, and running it would mutate the shared caches for a transaction that
rolls back), so a preview's `valid` is the graph post-state's answer, `true`. The two
cannot disagree on a reachable artifact: a block-carrying import is **valid by
construction** (its rows are the block's own, written by the ordinary instance write, and
the constraints are created rather than assumed), so the sweep can only answer `true`
unless the reload itself failed — a state a preview cannot observe because it never
reloads. A consumer comparing a preview with a real run must therefore exclude `cursor` and
`applied` (E5.5) — and **may include `valid`**, because the contract's artifacts make the
two the same.

**What still may differ, and why (the five allowed differences).** `watermark` (the
source store's committed sequence; echoed only as `source.watermark`), `revision`
(restored at 0; the artifact's maximum travels as `source.revision_max`), `last_seq` (the
target's own row seq; `FactView` carries none), edge `state` (re-derived once over the
completed wiki), and the **enforced schema where a constraint was `inert`** — a
constraint relate refused to drop/recreate on the source may create cleanly on the
target, and vice versa. The **inert-constraint case is not producible from the wire**
(the declaration path either creates or refuses; "inert" is a relate policy outcome of
the drop/recreate arms), so it is **named here and in the cell that would show it, never
faked**. `forked:true`/`definitions:"inherited"` and the OW-16/N-1 provenance write are
likewise unreachable from the wire: a pre-fork store comes only from an old build's
format ≤ 3 record, so a fresh restore is `definitions:"own"` with no `forked:true`
declaration.

**Stage 3's readings, pinned (the nine the test set had to choose).**

1. **`dropped` is counts** — `annotations`/`instances` are numbers (0 on a clean restore),
   the `attestation_bindings` shape; the strings are retired.
2. **The orphan arm is `refuse`** (above: `400`, nothing written).
3. **The `409` "different declaration already in the target wiki" arm is unreachable**
   from the wire (stated, not faked).
4. **`dropped.annotations` has no separate family**: annotations travel as `instance`
   items, so the member tracks `instances` (stated rather than retired, because a
   consumer's shape is the landed one).
5. **The log's content hashes are recomputed** on the target (excluded from the
   projection comparison; a constraint entry's compiled name is recompiled too).
6. **The collision message names both ids** — and, when two ids normalise to one term,
   the shared term as well (a case-insensitive "names both" test cannot tell `wiki.1`
   from `wiki-1`; both are named, and the term is `wiki_1`).
7. **`imported` gains no `instances` member** (§4.2's success table is unchanged).
8. **The inert-constraint difference is named, not faked** (above).
9. **`forked`/`inherited` are unreachable from a fresh store** (above).

**OW-S3b's appended readings (the review's fix pass, 2026-12-24).** The nine above keep
their number and wording; these three are recorded the same way, because each is a
reading the implementation had to make and a consumer could otherwise infer wrongly.

10. **A present `null` property value is normalised to absent** (L-8). The export emits
    a key for **every** declared property, `null` when the column is absent, so an
    artifact's `properties` map cannot distinguish "absent" from "present null" without a
    second source; the import therefore reads a present `null` as **absent** and the
    ordinary write materialises defaults or removes the column exactly as for an omitted
    key. **This is a rule about the artifact, not a relaxation for callers**: the
    instance **write route** still refuses a present `null` ("omit it to mean absent",
    §4.1/§4.3), and the divergence is stated here rather than discovered by a consumer
    comparing the two surfaces.
11. **The block's member set is open-and-ignored** (L-7). A member outside OW-14's
    closed 13 is **accepted and ignored** — symmetrically with the item stream's
    open-`kind` rule — because a member a later producer adds is not a refusal; a
    **known** member carrying the wrong JSON type is the artifact's `400`.
12. **The declaration log is validated, not carried** (M-3): the closed `op` pair, every
    entry at or below the block's `version`, and an unrestorable entry keeping the
    artifact's hash (the paragraphs above are the record).

**Verification.** The unit's cells are `tests/ontology_import.rs` (**19** at the
`OW-S3b` close-out: the stage-3 fourteen plus five the review's fix pass added — the
duplicate instance identity (H-1), the block from another wiki (H-2), the recomputed
`valid`/`errors` (M-1/M-2), the validated log and the kept hash (M-3), and the refusal
inside the transaction (M-5)); the fourteen were authored from the stage-3 contract
alone, the five from the review's conditions checked against the same contract. The
stage-2 gaps that
`tests/wiki_import.rs` and the blind import set recorded as **dated assertions** are
**five statements across six cells**, amended in place (no cell removed):

| cell | the statement stage 3 makes false |
| --- | --- |
| `wi1_a_success_is_the_write_envelope_with_the_difference_report` (blind) | `dropped.annotations`/`dropped.instances` are `"skipped-not-restored"` |
| `wi1_the_success_body_is_the_f2_envelope_with_the_report_members` (`wiki_import`) | the same retired string |
| `wi9_a_restored_wiki_carries_its_instance_rows_and_no_other_wikis_registry_moves` (blind) | the restored wiki carries no instance rows, and the registry is untouched |
| `wi9_the_annotations_and_the_declarations_travel_and_the_constraint_is_created` (`wiki_import`) | the same two ("no instance rows", the store-level registry byte-identical) |
| `wi9_a_genuine_stage2_artifact_carries_instances_and_the_import_restores_them` (blind) | the `instance` kind is skipped and named |
| `wi12_an_unknown_item_kind_is_skipped_and_named` (`wiki_import`) | its fixture used a real `instance` as the unknown kind |

**The three amended cell names (OW-S3b/M-6).** Three of those cells asserted the
**negation** of what they now check — a name is the one part of a cell a diff cannot
make true again, so each was renamed and the old name is recorded here:
`wi9_a_restored_wiki_carries_no_instance_rows_and_the_registry_is_untouched` →
`wi9_a_restored_wiki_carries_its_instance_rows_and_no_other_wikis_registry_moves`;
`wi9_a_genuine_stage2_artifact_carries_instances_and_the_import_states_the_skip` →
`wi9_a_genuine_stage2_artifact_carries_instances_and_the_import_restores_them`; and
`wi9_no_annotation_instance_rows_travel_and_a_custom_constraint_is_vacuous` →
`wi9_the_annotations_and_the_declarations_travel_and_the_constraint_is_created`. No cell
count moved in either suite.

**One fixture consequence of H-2, recorded where it bit.** Six stage-3 cells rebrand a
**real export body** to another wiki before importing it (`rewrite_wiki_id`). The block
travels with the artifact, so the rebrand now rewrites the block's **`wiki_id` and
`wiki_term`** as well — the artifact is rebranded whole, and a block still naming the old
wiki is exactly the "block from another wiki" H-2 refuses. No assertion changed; the
helper did. A cell that wants to *prove* the refusal (H-2's own cell) deliberately
leaves the block behind.

---

## 0. Status block

| field | value |
| --- | --- |
| document | gate-1 proposal review — *a per-wiki restore of an exported graph* |
| **status** | **GATE 1 CLOSED — APPROVED 2026-12-23.** All nine decisions are ruled (§8.1): six as recommended, **D-WI-4 with a correction** (the approval is reconstructed), and **D-WI-5 deciding a new architectural question** (`ONTOLOGY-WIKI-SCOPED`, §8.4 — decided in principle, **its own gate-1 proposal required**). §3–§6 are the **contract**. **No implementation is authorised by this approval**: there is still no route, no handler, no store accessor, no test and no `§14.15` appendix on any branch, and the import unit needs its own go-ahead. |
| branch | `spec/wiki-import`, off `main` @ `44e4857` |
| **base for the census** | **the export unit's landed tree**, `feat/wiki-export-unit` @ `1f36e73`: `route_bijection()` **45** rows / **38** distinct paths / live `router()` **39** / non-exempt AUTH **44** / §11 codes **24** / `StoreError` **24** / closed `kind` set **21** / `ENGINE_ENDPOINTS` **11** / `BATCH_METHODS` **8** / `INIT_CONSTRAINTS` **7** / `registrySchemaVersion` **3** / AUTH executed **283** / AUTH caps **400** as `[97,40,31,45,92,40,55]`. **`main` is not that base** (`main` still carries 41/35/36/40 — the settings and export *units* are unmerged); the derived figures below are stated against the export unit's tree and every literal is re-derived at red time (§5.2). **Every `file:line` in this document is a reading at that tree** (M-8). |
| date | 2026-12-23 |
| revision | **5** — revision 1 was `b3b05f0`; **2 applied the independent review's findings in full**; **3 recorded the `D-WI-9 = A` ruling** (appending `T-WI-29`, making the `413` unconditional, closing **B-1**, correcting **`P-1`**); **4 records the remaining eight rulings and closes gate 1** (appending `T-WI-30`, rewriting **WI-10** around the approval's reconstruction, and recording **`ONTOLOGY-WIKI-SCOPED`**); **5 is the `ONTOLOGY-WIKI-SCOPED` stage-3 amendment** (the import's restore of the block and the `instance` items, dated 2026-12-24), **and carries the `OW-S3b` fix pass's dated markers of the same day** (the duplicate-instance-identity and block-identity refusals, the recomputed `valid`, the validated log). **No clause, invariant, decision id or census figure was renumbered by 3, 4 or 5**; 5 adds no cell here (stage 3's cells are `tests/ontology_import.rs`, **14 → 19** with the fix pass) and supersedes five statements in place, each marked. |
| author-role | spec_writer |
| shape | docs-only. This branch lands **this file**, one `docs/decisions.md` row marked **PENDING GATE 1** (Appendix A) and one `docs/pending.md` row (Appendix B). It lands **no** route, **no** wire code, **no** `StoreError` variant, **no** `/changes` `kind`, **no** `src/` byte and **no** test. |
| trigger | the user's ruling **`D-EX-7`** (`wiki-export-review.md` §8.1): the **primary consumer of the export is BACKUP**, and *"a backup whose artifact cannot be restored is only half a backup"* — so **import is the required follow-up unit**, and `WX-12` lists, in nine reasons, why it is its own contract. |
| contract cross-refs | **the export's contract** `docs/specs/wiki-export-review.md` §3 (WX-1…WX-13), §5, §6 (INV-EX-1…9), §8 (D-EX-1…D-EX-7), §9 — **and, from branch `feat/wiki-export-unit` @ `1f36e73`, REVISION 5's E1b errata and §15's errata E4** (that file's REVISION 5 does **not** exist on this branch's `main`; see §7.3 U-WI-7); `docs/specs/engine-wire-contract.md` §14.14 (the export appendix) and §14.8/§14.9 (the fact write surface and its preconditions), §14.10/§14.11 (the batch and the record family — the two shapes `§14.15` would mirror), §11 (the 24-code map); `docs/specs/gnosis.md` §4.1.1–§4.1.4 (document identity, revision, state machine, optimistic concurrency), §4.2.1–§4.2.3 (node/edge kinds, the `doc-head`/`doc-end` invariant), §4.3.1–§4.3.2 (fact identity, citations, the minimum-citation rule), §4.4.1–§4.4.5 (consistency, reference states, the publish gate); `docs/specs/er-01-fact-write-review.md` §3/§8/§10 and `docs/specs/er-02-fact-lifecycle-review.md` §3/§7/§9 (the fact create/update/delete preconditions); `docs/specs/ontology-surface-spec.md` §1.4/§3/§5/§6 (the seven init constraints, the annotation layer, constraints are label-scoped, tombstones, the registry's store-global scope); `docs/specs/ontology-should-have-review.md` (the fiat exclusion — its in-force reading is `src/relate/incomplete.rs:271-273`, `:441-490`); `docs/specs/commit-batched-writes-review.md` §3 (the post-state discipline) and §12 (the fiat approval, its audit record, and the batch's allowlist); `docs/specs/durable-store-spec.md` §2.4/§2.5/§2.6/§2.13/§2.15 (atomic commit, `open` = recover-or-refuse, revision vs commit-token, retention). |
| authority for the base figures | `src/server.rs::route_bijection` (45 rows, counted), `src/bin/gnosis_server.rs`'s `fn router` (39 `.route(`), `tests/auth_transport_conformance.rs` (`TOTAL_ROWS` 45, `NON_EXEMPT_ROWS` 44, `ROUTER_ROUTE_CALLS` 39, `DISTINCT_PATHS` 38, `TWO_VERB_PATHS` 7, the fourteen `CLASS_*` terms), `tests/props_auth.rs` (`B_AUTH_IM44` 97, `B_AUTH_IM48` 92, `AUTH_EXECUTED_TOTAL` 283, `AUTH_CAP_TOTAL` 400, `pinned_caps`). |
| census **in this branch** | **nothing moves** — this branch is docs-only and sits on `main`, whose table is 41 rows. |
| **census owed by the unit, if authorised** | **at the export unit's base:** rows **45 ⇒ 46**, distinct paths **38 ⇒ 39**, live `router()` **39 ⇒ 40**, non-exempt AUTH **44 ⇒ 45**; §11 **24**, `StoreError` **24**, closed `kind` set **21**, `ENGINE_ENDPOINTS` **11**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**, `registrySchemaVersion` **3** — all **unmoved**; AUTH executed **283 ⇒ 287**, caps re-budgeted to stay **400** via `P-IM-47` **45 ⇒ 41** (§5.3). **Verified correct in revision 2, not re-derived**: `46 / 39 / 40 / 45`, `99 / 94 / 287 / 400`, and the fifteen-term partition summing **45**. |

**One-sentence summary (the proposed contract).** The engine can hand out *one wiki*
as a portable artifact, but it cannot load one back; this proposal adds **one
POST-only route** (`POST /wikis/:id/import`, **row 46**) that takes **the export's own
body** — unchanged, with three members added — and reconstructs the wiki **in one
transaction, under the artifact's own ids, into a store that does not already hold
them** — reproducing the *state* (documents with their graphs, states, metadata and
tags; facts with their values, citations and authorship) while refusing to invent the
*history* the artifact never carried (revisions land at 0, `last_seq` is regenerated,
edge states are derived once after the whole wiki is written, embeddings are absent,
ontology annotations do not travel, and an imported fiat approval's binding is
**reconstructed** from the attestation document the fact cites — restored verbatim when
the artifact is self-consistent, reported when it is not) — with **no new
§11 code, no new `StoreError` variant and no new `/changes` kind**, and with a response
that **names every difference** between the artifact and what landed.

**The word, fixed once.** `docs/specs/gnosis.md` and the export call the bytes a
*portable copy*. This document calls the write **a restore** and the route **an
import**, and the distinction it turns on is: **a restore reproduces state, never
history.** Every clause below is an instance of that sentence.

---

## 1. The problem

**1.1 What exists today, measured at the base.**

- **The export exists and is green.** `GET /wikis/:id/export` is **row 45** on
  `feat/wiki-export-unit` (`849d4e7`, E1b `05ff34b`), with `engine-wire-contract.md`
  **§14.14** as its consumer half and `tests/wiki_export.rs` its cells. It serves a
  wiki as an ordered, item-bounded sequence of pages whose items are **the
  `result` member of `GET /documents/:id`** and **the E1 `FactView` verbatim**
  (WX-5) — **top-level plain JSON, with no envelope** (`WX-10`).
- **Nothing loads one back.** `route_bijection()` carries **45** rows and no import
  among them; there is no store accessor that creates a wiki, a document or a fact
  from an artifact; and the only restore the engine has is **whole-store**
  (`docs/specs/durable-store-spec.md` §2.5: `open` = recover-or-refuse). A
  per-wiki artifact therefore has **no consumer** that can put it back.
- **The gap is the user's, not a suggestion.** `D-EX-7` ruled the **primary
  consumer is BACKUP**, corrected its own recommendation, and made import *"the
  required follow-up unit for the backup story — not a speculative feature and not
  'optionally later'"* (`wiki-export-review.md` §8.1, §10). `WX-12` lists the nine
  reasons it is a contract of its own: **(a)** id allocation, **(b)** revision and
  precondition semantics, **(c)** fact-key and annotation collisions, **(d)**
  constraint validation, **(e)** the store-global registry, **(f)** feed and
  token meaning, **(g)** document **state** transitions, **(h)** the fiat
  attestation's **event chain**, **(i)** **cross-wiki citations dangling by
  design**.

**1.2 The nine reasons, and which this proposal closes, prices or refuses.** A
proposal that silently answered six of nine would be the half-backup `D-EX-7`
refused, so each is accounted for by clause:

| WX-12 | the reason | what this proposal does |
| --- | --- | --- |
| **(a)** | id allocation — the receiver's `documentId`/`wikiId` come from a store-local monotonic counter (`ID-SCHEME-RECONCILE-MONOTONIC`), so a restored document either keeps a foreign id (colliding with `next_id` after a reopen) or is re-allocated, breaking citations and `attests_replaced_*` | **WI-3**: ids are **preserved**, the store's `id` counter is raised to a **monotone maximum** — `max(m.next, maxSuffix+1)`, never lowered (B-2) — and any collision is a **409 with nothing written**. Remap is a *parked mode*, priced in D-WI-1. |
| **(b)** | revision and precondition semantics — what `revision` a restored document lands at, and what `base_revision` means across a restore | **WI-5**: a restored document is **born at revision 0 with its graph**, via the shape `approveFact` already uses (`update_document_tx` with `bump_revision: false` and `change: None`, `store.rs:7782` → `:5403`), and the artifact's `revision` is **history, echoed as `source.revision_max`**, never restored. No precondition applies to an import; a precondition **after** an import is the ordinary single-write rule. |
| **(c)** | fact-key and annotation collisions — `(wikiId, factKey)` is unique per wiki; the annotation is `Ont_<entity>_<type>` | **WI-3/WI-7**: the wiki id is preserved, so `(wikiId, factKey)` is the artifact's own pair; a duplicate **inside the artifact** is a 400 and a collision **in the store** is the 409 of WI-2. **Annotations do not travel at all** (**WI-9**, D-WI-5): the export omits instances (`D-EX-6`), so there is nothing to collide with. |
| **(d)** | constraint validation — the receiver's native constraints and `INIT_CONSTRAINTS` (7) must hold over the imported rows | **WI-12**: the seven native constraints are satisfied by the id/counter rule and the fact pair; **custom ontology constraints are label-scoped to annotations** (`ontology-surface-spec.md` §5.1/§5.6, `store.rs:3566`'s doc block), so a graph alone cannot violate one — and no annotation is written. The graph shape is validated per document, exactly as `updateDocument` does (`store.rs:5484`). |
| **(e)** | the store-global registry — imported types may not exist on the receiver, and declaring them mutates **other wikis'** vocabulary | **WI-9**: the import writes **nothing** to the registry — no declaration, no migration, no tombstone, no `:Ont_*` row, no dirty-flag move. The artifact's `ontology` summary is **provenance** (echoed as `source.ontology`), never applied. |
| **(f)** | feed and token meaning — would an import write `:Change` rows, with which `seq`, and what does a `commitToken` mean across a restore | **WI-14**: **one `create_wiki` row and one row per imported record**, reusing the landed `create_wiki` / `create_document` / `create_fact` kinds (**no new kind**), each with its own `seq` reserved contiguously (H-4); the response's `cursor` is the **last row's seq**. No token travels **in** the artifact (`WX-4`: `FactView` has no `last_seq`), so nothing is imported *as* a token. |
| **(g)** | document **state** — `publish`/`archive` are transitions with preconditions, so a recorded `state` is not a recorded *transition* | **WI-6** + **D-WI-2**: state lands as an **initial condition** (no transition replayed, no `revision` bump, no `updated_at` move) and the response's **ephemeral** `state_report` names every restored document whose stored references the publish gate would now refuse. Replay is priced and refused; all-`DRAFT` is priced and refused. |
| **(h)** | the fiat attestation's **event chain** — the approval's op/caller/order is not in the artifact, and `attests_replaced_*` may name re-allocated documents | **WI-10** + **D-WI-4** (ruled, **with a correction**): the approval is **reconstructed** — the binding (`attests_*`) is **restored verbatim** iff, within the artifact, **exactly one** document that the fact cites (or homes at) carries the binding for **this wiki and this fact key**; otherwise **no binding** is written and the fact is reported. **The import is therefore a second writer of the binding**, guarded by the artifact's own **binding ⇔ citation self-consistency**, and the **event chain is still not reproduced** (no row, no caller, no order). **H-5's two consequences now apply only to the no-binding case** — the `should have` exclusion **keeps working when the binding is restored** (T-WI-30), and in the no-binding case a fact may read complete when it was not and `approveFact` cannot repair it (the coordinate resolves). |
| **(i)** | cross-wiki citations dangle by design — a restored wiki points at documents that do not exist on the receiver, and the receiver's `UnresolvedReference` gate would refuse what the source answered `200` for | **WI-8** + **D-WI-8**: a citation marked `cross_wiki: true` is **never remapped and never followed**; the import requires the cited coordinate to **resolve on the target**, into **the wiki the citation names** (M-5), or refuses (400, naming the citation and both wikis), because the read's projection *cannot express* "known-external" once the document is absent (§1.3, item 6). |

**1.3 The structural readings that decide the design.** These are readings of the
landed tree at `feat/wiki-export-unit` (`1f36e73`), not preferences; each one
removes an option a plausible design would have taken.

1. **A created document's graph is empty.** `create_document_tx`
   (`src/relate/store.rs:5167`) writes the `:Doc` row and **no node or edge**; the
   accepted-shape note in `durable-store-spec.md` pins the same thing from the
   fixture side: *"a freshly created document's own graph is EMPTY"*. The
   `doc-head`/`doc-end` rule is enforced on the update path
   (`store.rs:5484`), not on create.
2. **A graph at revision 0 is already a landed shape.** `approve_fact_tx`
   (`store.rs:7782`) calls `create_document_tx` and then `update_document_tx` with
   `base_revision: 0`, **`change: None`** and **`bump_revision: false`**, so the
   attestation document is born at revision 0 **with its full graph** and takes
   `create_document` + `update_fact` rows — no `update_document` row (§12 decision
   2's C4b/L4). **That composition is the restore's, not a new writer's** (M-7).
3. **The *public* update route cannot do it, which is not the same thing.**
   `update_document` (`store.rs:5235`) is the wire route: it takes
   `vectors: &[(NodeId, Vec<f32>)]` from its caller and always bumps the revision.
   The **transaction-aware** `update_document_tx` (`store.rs:5403`) takes
   **`bump_revision: bool`** and **`defer_fact_gate: bool`**, which is how §1.3
   item 2 works. **So the missing piece is not "a restore writer" but three
   narrow facts the allocator and the create path own**: `create_document_tx`'s
   **`next_id_on` allocation**, its `created_at`/`updated_at = now()`, and its
   `state: 'Draft'` literal. Correcting revision 1's overclaim: there is **no
   revision loss and no new composition to invent**; the empty vector set is the
   only content loss on this path, and it is the same one WI-11 states.
4. **A presented edge `state` is stored verbatim.** `derive_edge_state`
   (`store.rs:12728`) returns `edge.state` unchanged when it is `Some`; only a
   `None` is derived from the target. An artifact therefore carries a **derived
   field** in its bytes, and importing it verbatim would let a restore assert
   `Resolved` over a coordinate that is not live — the exact class `§4.4.2`/`§4.4.3`
   are about.
5. **Derivation needs the completed store.** For a cross-document target,
   `derive_edge_state` asks the store (`target_is_live_on`) whether the target
   document and node exist; for a same-document target it reads the in-memory node
   map. A per-document pass therefore judges a **forward reference** against a wiki
   that is not fully written yet (H-3) — hence the two-phase write of **WI-11**.
6. **The read cannot say "known external" — but the *edge* can.** `FactCitationView
   .cross_wiki` is computed as `cited_wiki.map(|w| w != wiki).unwrap_or(false)`
   (`src/facts/mod.rs:362-371`): when the cited document is **absent**, the cell is
   `wiki_id: null, cross_wiki: false` — i.e. a dangling external citation would be
   *misread as intra-wiki*. **`Edge.cross_wiki` is a different thing: it is a stored
   field** (`src/store/mod.rs:178`), written by the writer and read back verbatim,
   so an edge's cross-wiki marking is exact even on a restored store. There is no
   stored flag on a citation to fix the read without a record-format change, so
   **the only honest v1 rule is to require the coordinate to resolve** (WI-8), and
   the read's limitation is re-homed as a **consumer obligation**, not a defect
   (Appendix D).
7. **Only `approveFact` writes `attests_*` today.** The ten binding/audit fields on
   `Document` (`src/store/mod.rs:217-242`) are written by `approve_fact_tx` alone, and
   the C4b/H1 rule — *the record is bound, not tagged* — is what makes the block
   trustworthy; no ordinary write route accepts them. **An import that wrote them
   verbatim would therefore be a second writer of an approval's binding** — a forgeable,
   eventless assertion — **unless it is guarded by a predicate stronger than "the bytes
   say so".** The user's `D-WI-4` ruling (2026-12-23) **accepts the second writer and
   supplies exactly that predicate**: the artifact's own **binding ⇔ citation
   self-consistency** (WI-10, `D-WI-RECONSTRUCT`), which a spliced or hand-edited artifact
   cannot satisfy for a fact the approval does not actually ground.
8. **The store already has the post-state discipline import needs.** `POST /batch`
   (`commit-batched-writes-review.md` §3) commits many ops in **one** relate
   transaction, validates the **final** state once, **reports** (never blocks) the
   reference states, and rolls everything back on a violation. An import is the
   same shape with a different input; it does not need a new discipline, it needs
   the existing one — **including its plumbing** (§1.3 item 8a below).
   **8a.** The plumbing is `apply_batch_mode` (`store.rs:8311`): the three locks in
   one fixed order (`change_lock` → `fact_home_lock` → `ontology_lock`,
   `:8319-8325`), the change epoch loaded once and **N contiguous seqs reserved**
   (`:8327`), the single commit, **one** retention trim after the last row
   (`:8440`), and the derived/lexical effects **after** the commit with
   `applied: true` on their failure (`:8472-8500`). **WI-4 and WI-11 adopt it
   wholesale** (H-4, M-6).
9. **The change feed replays from the floor; `since` is a resync guard.** In
   `changes_feed_handler` (`src/bin/gnosis_server.rs:1260-1272`) a presented
   `since` **below the floor** is `400 resync_required`, and **every other value —
   including one at or above the floor — is replaced by `floor`**. So the feed is
   "replay the retained window, then tail", and the cursor is a **de-dup anchor**
   the consumer files, not a delta selector (H-6, WI-14).
10. **The request body has a real bound the handlers never see.** Every handler
    takes `body: String` (`gnosis_server.rs:157`, `:659`, `:864`, …), and **axum 0.7's
    `DefaultBodyLimit` defaults to 2 MiB**; an over-limit request is answered by the
    framework with a **plain-text 413 before the handler runs**, i.e. **outside** this
    contract's outcome set. The export bounds **items, not bytes**, and a
    500-document wiki's artifact is comfortably **over** 2 MiB. This is **D-WI-9**, **ruled
    option A on 2026-12-23** (REVISION 3): the route configures its own
    `IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB) limit and answers an over-limit body
    with the route's own `413 payload_too_large`.

**1.4 Why "run the export backwards" is not a design.** Three tempting
short-circuits and what each costs:

- **Loop the public single-write routes** (`createDocument` → `updateDocument` →
  `publish` → `createFact`). It cannot express a faithful restore: the create
  allocates its own id and writes an empty graph (`:5167`), the **public** update
  takes vectors the artifact does not carry (`:5235`), the fact create refuses a
  cross-wiki citation (`:7087`), no route writes `attests_*` or a non-now
  `created_at`/`updated_at`, and a `publish` replay refuses a document the *source*
  had published with a reference that has since broken. Each of those is a loss or
  a refusal; together they are a **reconstruction with a different identity**
  wearing the artifact's name. D-WI-6 prices the choice between this and a
  store-level path.
- **Post the artifact as a `/batch`** of `createDocument`/`updateDocument`/`createFact`
  ops. The batch is an **editing** surface: its allowlist is eight methods with
  their single-write args (§14.10 clause 2), it is capped at **100 ops / 1 MiB**
  (clause 6), and its per-op preconditions are compared against the pre-batch state
  (clause 5) — a restore has no pre-batch state to compare against. A 300-document
  wiki is three batches, and the first one that succeeds leaves a **partially
  restored wiki**, which is the one state a restore must not produce (D-WI-3).
- **Restore the whole-store checkpoint instead.** That is `open`
  (`durable-store-spec.md` §2.5): it restores **everything** — every wiki, the
  journal, the meta head — and it is **not portable** across stores or versions,
  and not a wire surface. It stays the *first* recovery path (it is the only one
  that restores history) and is **not** this contract (N-WI-3, §10.2 step 2).

---

## 2. Goal and non-goals

### 2.1 Goals

- **G1 — one wiki, put back, once.** An artifact the export produced becomes a
  wiki whose documents, facts, graphs, metadata and states are the artifact's, in
  **one transaction**, or nothing happens at all (**WI-2**, **WI-4**).
- **G2 — identity preserved, so references still mean what they meant.** The
  artifact's `wiki_id`, `document_id`, `node_id` and `(wiki_id, fact_key)` are the
  restored wiki's; `NextSection` edges, `doc-head`/`doc-end`, fact citations and
  `attests_replaced_*` therefore need **no rewrite table**, and the store's id
  counter is raised to a **monotone maximum over what was imported** — it can never
  move down, so a later allocation can neither collide with an imported id nor
  re-issue a burned one (**WI-3**, INV-WI-2).
- **G3 — state, not history.** Every field the artifact actually carries lands;
  every field the engine *derives* is re-derived on the target **once the whole
  wiki is written**; every field that exists only as an event (a revision, a
  `last_seq`, an approval's row) is **not fabricated** and is **named** in the
  response (**WI-5**, **WI-7**, **WI-10**, **WI-11**, INV-WI-5).
- **G4 — a refusal writes nothing, and a retry is safe.** One transaction under the
  batch's plumbing; a violation rolls back the wiki, its documents, its facts, its
  rows, its counter move and its retention trim; a retry after a failure is a clean
  first attempt, and a retry after success is a **409** rather than a duplicate
  (**WI-4**, INV-WI-1, INV-WI-9).
- **G5 — the artifact is validated, not trusted.** `format`/`format_version`, the
  path/wiki agreement (both spellings of the wiki id), the wiki name, the
  **required `counts` cross-check** (the truncated-artifact refusal), the id bound,
  duplicate ids/keys inside the artifact, the citation wiki agreement and the graph
  shape are checked before anything is written (**WI-12**).
- **G6 — the response tells the operator what did not travel.** `skipped`,
  `derived`, `dropped`, `source`, `state_report` and the `applied` outcome of any
  post-commit derived step are members of the success envelope, so "restored" never
  has to be read as "identical" (**WI-13**, §4.2).
- **G7 — no new surface beside the route.** No §11 code, no `StoreError` variant,
  no `/changes` kind, no `ENGINE_ENDPOINTS` row, no method family, no golden vector
  (**WI-1**, **WI-13**, **WI-14**, §5.4).
- **G8 — read-only in the ways a write must still be.** No registry write, no
  annotation write, no authorship invention, no policy decision (**WI-9**,
  **WI-15**, INV-WI-7).

### 2.2 Non-goals (each is a refusal, not a deferral)

| # | not doing | why |
| --- | --- | --- |
| **N-WI-1** | **merging an artifact into a wiki that already holds content** | A merge is a conflict-resolution contract: duplicate `(wikiId, factKey)` with different values, two documents claiming one id, two revisions of one document, and a state that is neither the source's nor the target's. v1's precondition is the opposite — **neither the wiki nor any of the artifact's ids exists** (**WI-2**) — and a merge needs its own gate. |
| **N-WI-2** | **re-allocating ids ("remap") to import into a warm store** | It is the coherent mode for a *mirror pull*, not for a *restore*: every citation, every `NextSection` endpoint and every `attests_replaced_*` coordinate must be rewritten, `Fact.uid` changes, and a re-export can never be compared to the artifact again. **Parked as a second `id_mode`** (D-WI-1's alternative, SP-WI-2), not refused forever. |
| **N-WI-3** | **a whole-store restore, a checkpoint loader, or an "import the durable artifact" route** | That is `open` (`durable-store-spec.md` §2.5), restores **everything**, is not portable across stores or versions, and hands a consumer the on-disk format — which is not a wire contract (the export refused the same thing as A-EX-6). |
| **N-WI-4** | **declaring, migrating or importing ontology types** | §1.3 item 7 and `WX-6(e)`: the registry is **store-global** and keyed with no wiki term (`init_schema`'s `MERGE (m:Meta {name:'…'})`, `src/relate/mod.rs:272`; `ontology_registry`, `store.rs:1405`), so an import that declared a type would mutate **other wikis'** vocabulary. Annotations do not travel (**WI-9**, D-WI-5). |
| **N-WI-5** | **restoring ontology instances/annotations** | They are not in the artifact (`D-EX-6`: the accessor is type-scoped and wiki-blind) and writing an `:Ont_*` row requires the type to exist **and** the identity to exist, i.e. a declaration first — which N-WI-4 refuses. **The gap is stated, not papered over, and it now has a named dependency:** the user's `D-WI-5` ruling makes custom ontologies **wiki-scoped** (`ONTOLOGY-WIKI-SCOPED`, decided in principle, **its own gate-1 proposal required**, §8.4), which is **necessary** for a per-wiki annotation restore and **not sufficient** — the export must also carry the wiki's definitions **and** instances (`D-EX-5`/`D-EX-6`, both reopened). v1 restores none. **RESOLVED — REVISION 5 (2026-12-24).** Both dependencies landed (stage 1's per-wiki registry; stage 2's block and `instance` item kind), and stage 3 restores both in the import's one transaction. This row is the dated out-of-scope record, not a current limit. |
| **N-WI-6** | **restoring rules, waivers or the wiki's settings record** | None is in the artifact: rules/waivers are excluded by `WX-6` (§4.9 policy records), and the settings record (`:WikiSetting`, rows 42–44, landed **after** `WX-6` was written) is a `:WikiSetting` node, not a document, so the item stream does not carry it. **A restored wiki has no compilation settings until the shell re-applies them** — named in §10.2 and SP-WI-1. |
| **N-WI-7** | **re-deriving an approval's event chain, or re-running `approveFact`** | The op, the caller, the order and the replaced row's provenance *as an event* are not in the artifact (`WX-12(h)`); and re-running an approval on the target **cannot** repair the restored fact, because `approveFact` requires the coordinate to be **invalid at that op's point** and a restored coordinate resolves (§14.10 clause 8; H-5). **WI-10** (as ruled by `D-WI-4`): the **binding is reconstructed** when the artifact is self-consistent, and **the event is not** — the record is the document, never the operation — so the event chain is still out of scope, and the only thing `approveFact` can never do here is *repair* a fact whose binding did not survive (its coordinate resolves). |
| **N-WI-8** | **restoring document history or a revision log** | The store keeps the current revision only (`N-EX-8`); the artifact carries one revision per document. A restore is a snapshot restore, never a history restore (**WI-5**). |
| **N-WI-9** | **importing embeddings, or calling an embedding provider** | Embeddings are derived and are not exported (`WX-6`); making an import depend on a provider would make restore fail exactly when a provider is missing (FS-13). **WI-11**: the vector leg is empty for a restored wiki until a later re-embed pass; the lexical sidecar **is** rebuilt for the restored documents, after the commit, with the boot rebuild as the backstop. |
| **N-WI-10** | **a per-item or per-document byte bound inside the artifact** | The artifact's items are the export's items, and the export's bound is **item-count only**; a content-level byte cap is the write-side per-document cap the export review named (`P-1`'s follow-up), and it is not smuggled in here. **The *request's* byte bound is a different thing and is D-WI-9 — RULED A (2026-12-23):** a route-scoped `DefaultBodyLimit` at **`IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB)** with a **`413 payload_too_large`** refusal. It bounds the **transport**, never a per-item content rule, and no other route's limit moves. |
| **N-WI-11** | **paging, a resumable cursor, or a staged upload session** | A transaction cannot span requests, so a resumable import either gives up atomicity or invents a staging area — a second source of truth. **WI-4**, D-WI-3 (and D-WI-9's option C). |
| **N-WI-12** | **deciding who may import, or storing the importer** | The engine holds no user credentials and does no authorization (`gnosis.md` §4.6; the A1/C5 posture; the export's N-EX-10). It requires the boot's transport token and the family's `caller`/`authorship` **shape**, records the artifact's own per-record `author`/`authorship`, and **stores no importer identity** — a gap stated in **WI-15** and owed to the shell's audit. |
| **N-WI-13** | **repairing the artifact** | An import that "fixes" a dangling citation, a duplicate key or a missing `doc-head` would silently mutate the evidence. A malformed artifact is a **400** naming the field, and the operator's remedy is a better artifact (**WI-12**). |

### 2.3 What this is for — the missing half of the backup, and what it is *not*

- **The primary use is disaster recovery.** With import, a user who loses a store
  *and its checkpoint* can rebuild each wiki from its artifact, in
  citation-dependency order, and verify the result by re-exporting and comparing
  content (§10.2). **Without import, an artifact is a copy nobody can load**, which
  is exactly the half-backup `D-EX-7` refused.
- **The secondary use is an engine-served mirror**, which `D-EX-7` named as
  *upgradable* by import: a local instance pulls a published wiki's artifact and
  restores it, and the shell renders from **its own engine** instead of from the
  JSON. That mode is legal in v1 **only into an empty store** (WI-2's id
  precondition); a warm store needs the parked remap mode (N-WI-2).
- **What it is not.** Not a merge, not a sync, not a two-way reconciliation, not a
  migration between record formats, not a re-approval, not a repair, and **not a
  byte-for-byte copy**: it reproduces **state**, and it names every field it could
  not reproduce (§10.1). It is also **not a replacement for the durable
  checkpoint**, which remains the only restore that brings back history.

---

## 3. The contract clauses

**The wire shape, stated once.** The request's `payload` **is the export's body** —
verbatim — with **three members the export does not carry** (H-2). Nothing is
re-nested and nothing is renamed.

```
POST /wikis/:id/import                                    (route_bijection() row 46, POST-only)

{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": {
    // ─── the export's body, UNCHANGED ──────────────────────────────────────
    "format": "provident-graph/1", "format_version": 1,
    "wiki_id": "wiki-1",
    "wiki": { "wiki_id": "wiki-1", "name": "Field notes" },
    "watermark": "1234",                                       // provenance only
    "counts": { "documents": 12, "facts": 40 },                // REQUIRED, verified
    "ontology": { …this wiki's block (OW-14)… },              // optional; echoed AND restored
    "items": [ { "kind": "document", "document": { … } },
               { "kind": "fact",     "fact":     { … } } ],    // open by kind
    "limit": 50, "cursor": null, "complete": true, "retry": false,  // accepted, IGNORED
    // ─── the three members the export does not carry ──────────────────────
    "caller": "alice",                                         // the import's own
    "authorship": { "source": "…", "authority": "…" },          //  provenance
    "dryRun": false } }

→ 200 { "schemaVersion": 1, "idFormat": "opaque-string-v1",
        "payload": {
          "imported": { "wiki": {wiki_id, name}, "documents": 12, "facts": 40 },
          "by":       { "caller": "alice", "authorship": {…echoed…} },
          "skipped":  { "items": 0, "kinds": [] },
          "derived":  { "edge_states": 34, "revision": 0 },
          "dropped":  { "attestation_bindings": 0,
                        "annotations": 0, "instances": 0 },   // counts, not strings (REVISION 5)
          "source":   { "watermark": "1234", "revision_max": 7,
                        "ontology": {…echoed, or null…} },
          "state_report": [ { "document_id": "doc-3", "state": "Published",
                              "unresolved": 2 } ],
          "rows": 53, "cursor": "1287", "valid": true, "applied": true } }

→ 200 (post-commit step failed) { …, "payload": { …, "valid": true, "applied": true,
        "failed": "lexical" } }                   // the graph landed; a DERIVED step did not
→ 200 (dryRun) { …, "payload": { …, "cursor": null, "valid": true } }     // nothing written
→ 4xx { "schemaVersion": 1, "idFormat": "opaque-string-v1",
        "payload": { "error": { "code", "message" } } }   // validation_error|conflict|engine_error|persistence_unavailable
→ 400 top-level { "code": "invalid_envelope", "message": … }   // the frame's own decode code
→ 401 top-level { "code": "unauthenticated", "message": … }    // transport, not a §11 row
→ 413 top-level { "code": "payload_too_large", "message": … }  // the ROUTE's own transport
                                                               // refusal: body > IMPORT_BODY_MAX_BYTES
                                                               // (67_108_864 = 64 MiB, D-WI-9 = A)
```

| # | clause | what the consumer may rely on | cites |
| --- | --- | --- | --- |
| **WI-1** | **THE ROUTE, ITS POSITION AND ITS FRAME** | `POST /wikis/:id/import` is **one** row, appended **after row 45** as **row 46**, over **one** new distinct path, with **one** `.route(` registration in the bin's `router()`. It is **POST-only** and is **not** an eighth two-verb path (`TWO_VERB_PATHS` stays `[&str; 7]`), so the identity is **`46 rows = 39 paths + 7`**. `:id` is the wiki and is **authoritative**: `payload.wiki_id` (the export's head) **and** `payload.wiki.wiki_id` (the export's record) must **both** equal it, and any disagreement is **400 `validation_error`** naming the three values. **The frame is the batch's, not a method family's** (§14.10 clause 1): the two F2 header fields (`schemaVersion`, `idFormat`) plus a **bespoke `payload`** — **no `method` token, no `args`, no decoder family, no `ENGINE_ENDPOINTS` row, no golden vector**. A method token would buy a `wire/import.rs`, a one-variant `ImportMethod` enum with its `FromStr`/`Display` bijection and unknown-method arm, and a conformance cell — for a route with one shape. **The response is the same envelope** (M-1): a write answers in the write families' frame, and its §11 refusals nest at **`payload.error`**; the frame's own decode failure (`invalid_envelope`) and the route's **`payload_too_large`** stay **top-level**, like `resync_required` (`gnosis_server.rs:970-984`). **The route carries its own byte bound** (**D-WI-9 = A, 2026-12-23**): a route-scoped `DefaultBodyLimit` at **`IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB)** on this path **only** — no other route's limit moves — and an over-limit body is the route's own **`413 payload_too_large`**, not the framework's plain-text 413. | §14.10 clause 1; §14.11.1's append discipline; `src/server.rs::route_bijection`; §5.1 |
| **WI-2** | **WHAT AN IMPORT IS — AND ITS TWO PRECONDITIONS** | An import **reconstructs one whole wiki, under the artifact's own identity, into a store that does not already hold it or anything it names.** The preconditions are facts the request can check, and both are refusals with nothing written: **(i) the wiki does not exist — and the artifact's wiki name is legal** (`non-empty`, `≤ 100 chars`: `createWiki`'s own rule, `gnosis.md` §4.1.3; a violation is **400 `validation_error`** naming the field); **(ii) no id in the artifact already exists in the store** — not just the wiki: **`Doc.doc_id` is globally unique**, so a store that minted `doc-1…` for another wiki collides with the artifact's `doc-1` and the import is **409 `conflict` naming the id** (M-3). *No merge, no append, no "resume"* (N-WI-1). The artifact must be **whole-wiki**: every document the wiki had and every fact, as the export serves them; a caller that holds only some pages of an export does not hold an artifact (**WI-12**'s `counts` check is what catches it). The wiki record is created by the import (`{wiki_id, name}` from `payload.wiki`), so a caller never needs a prior `POST /wikis`. | §14.14 clause 5; `WX-5`; §4.1.2/§4.1.3; `ontology-surface-spec.md` §1.4 |
| **WI-3** | **IDENTITY IS PRESERVED, AND THE STORE'S COUNTER IS RAISED, NEVER LOWERED** | The restored wiki keeps the artifact's **`wiki_id`**, every **`document_id`** and **`node_id`**, and every **`(wiki_id, fact_key)`** — **no id is re-allocated and no reference is rewritten**: `NextSection`/`doc-head`/`doc-end` endpoints, fact citations and `attests_replaced_*` coordinates all still name what they named. **The counter write is a monotone maximum, stated literally:** the allocator hands out `m.next − 1` after incrementing (`src/relate/mod.rs:306-311`), so after importing ids with maximum scheme suffix `N` the import must set **`m.next = max(m.next, N + 1)`** — spelled `SET m.next = CASE WHEN m.next < $n THEN $n ELSE m.next END` where the engine has no scalar `max` — **inside the same transaction**. **It may never lower the counter** (B-2): a store whose counter is already higher keeps it, so the next allocation can neither re-issue an imported id nor **re-issue a burned (deleted) one**. **The suffix is bounded** (H-1): a scheme-matching id must be a **canonical decimal** (`^(doc\|wiki)-[0-9]{1,19}$`, no sign, no leading zero) whose value is `0 ≤ N ≤ ID_SUFFIX_MAX`, with **`ID_SUFFIX_MAX = 2^63 − 3`** (`i64::MAX − 2`, corrected by I1b/M-2: the written value is `N + 1 ≤ i64::MAX − 1` so the allocator's **own next** `m.next + 1` still fits an `Int`); `0` is inside the bound because the allocator's **first** id is `doc-0`. **The maximum folds the artifact's wiki id and every document id** (I1b/C1): the allocator is one counter, so a document-less artifact still raises it and a later `createWiki` cannot re-mint the imported `wiki-N`. An id outside the bound is **400 `validation_error` naming the id** — it is *not* "treated as a non-scheme id", because then the import could not state its own identity guarantee. Any id that **is already present** in the store is the **409** of WI-2(ii); an id that does not match the scheme at all needs no counter move, because the allocator can never produce it. | `ID-SCHEME-RECONCILE-MONOTONIC`; `store.rs:5167`/`:5028`; `src/relate/mod.rs:303-311`; `ontology-surface-spec.md` §1.4; B-2/H-1 |
| **WI-4** | **ONE TRANSACTION, WHOLE WIKI, ON THE BATCH'S PLUMBING, NO CURSOR** | The import is **one** relate transaction over **one** request: the wiki, every document, every fact, every `:Change` row, the counter raise and **one** retention trim commit together or **none of them does**. **The plumbing is the batch's, adopted wholesale** (H-4, `apply_batch_mode`, `store.rs:8311`): the **three locks in the batch's fixed order** — `change_lock` → `fact_home_lock` → **`ontology_lock`** (`:8319-8325`; the import writes no annotation and takes the ontology lock anyway, because a lock order with a hole is how the next additive item family re-orders it); the change epoch **loaded once** and **N contiguous `seq`s reserved** (`:8327`), with the epoch stored to the last row's `seq` after the commit (`:8458-8460`); **one** `trim_changes_on` call, **after the last row** (`:8440`). A refusal leaves **no wiki, no document, no fact, no row, no cursor move, no floor move, no counter move** (INV-WI-1). **There is no resumable cursor and no staging area** (N-WI-11). **Retry is therefore simple and must be stated**: after a *failed* import a retry is a clean first attempt (nothing persisted); after a *successful* one a retry is **409 `conflict`** (WI-2), never a duplicate (INV-WI-9). **The costs are named, not hidden:** the write path is held for the length of one transaction, the import writes one row per record (WI-14), and the request body's byte bound is the **route's own** (`IMPORT_BODY_MAX_BYTES` = 64 MiB, WI-13/D-WI-9) — the unit owes a bench (§9.3). | `durable-store-spec.md` §2.4 (atomic commit); `commit-batched-writes-review.md` §3 item 1; §14.10 clauses 3/4; `store.rs:8311-8500` |
| **WI-5** | **REVISION IS HISTORY, NOT STATE** | A restored document is **born at revision 0 with its graph** — the shape `approveFact` already uses (`create_document_tx` then `update_document_tx(…, base_revision 0, change: None, bump_revision: false)`, `store.rs:7782` → `:5403`) — and takes **one** `create_document` row, **no** `update_document` row and **no** revision bump. The artifact's `revision` is **not restored**: it counts the source's committed changes, which the import did not replay, so writing it would assert a history that does not exist here. It is **echoed once** as `source.revision_max` (the largest `revision` in the artifact) for provenance. **Consequences, stated:** a re-export of the restored wiki shows `revision: 0` for every document (§10.1); no `base_revision` precondition applies **to** an import, and a precondition **after** it is the ordinary `§4.1.4` rule against the restored revision. A restored **fact** has a **fresh `last_seq`** — the `seq` of its own import row, never a value the artifact carried (`FactView` has no such field, `WX-4`/F-16) — so a consumer chains its first `updateFact` precondition on the **import's** token, not on anything from the source. | `gnosis.md` §4.1.1/§4.1.4; `durable-store-spec.md` §2.6; `store.rs:5403` (`bump_revision`), `:7782` (the born-at-0 precedent); `WX-4`; `SHOULD-P1` |
| **WI-6** | **STATE IS AN INITIAL CONDITION, NOT A TRANSITION — AND THE REPORT IS EPHEMERAL** | A document's `state` (`Draft`/`Published`/`Archived`) lands **as the artifact records it**, on the created row, with **no `publish`/`unpublish`/`archive` replay**: no `InvalidState` can arise from the artifact's own state, no `UnresolvedReference` can refuse the import, and `revision`/`updated_at` are not moved by a transition that never ran. This is legal because a restore is **not** a transition — the state machine governs *edges between* states (`gnosis.md` §4.1.1), and a restored row's state is its **initial condition**, the same argument the attestation document's birth uses. **What the import owes instead of a gate** is a report with **two reference terms and one attestation term**: two terms about **stored reference edges** — a `link`/`embed`/`crosslink` edge stored `BROKEN`/`STALE`, and a non-cross-wiki reference whose target is not live (`try_publish_document`, `store.rs:6185-6206`) — counted per document; and, since **D-WI-4**'s ruling, **one term per fact whose binding could not be reconstructed** (`attestation: "not-bound"`, WI-10), so the operator can see exactly which approvals survived the restore. **The report is EPHEMERAL (M-4):** it is a member of that one response, **not a stored record**, and there is **no `/consistency` route**; the in-store trace a later reader must use is **`GET /wikis/:id/edges`**, whose rows carry the stored `state`. **The community term is out of scope:** the publish gate also blocks on a `STALE` community containing the document's nodes (`store.rs:6208-6233`), but **communities are derived and are not in the artifact**, so a restored wiki has none and the term has no input — the report does not claim it. A `PUBLISHED` restored document can therefore legitimately carry an unresolved reference **exactly as it did on the source instance**; the engine reports it rather than pretending the wiki is consistent. **`ARCHIVED` is terminal after import** exactly as anywhere else: a later `publish` is `409 invalid_state`, and no unpublish is offered. | `gnosis.md` §4.1.1, §4.4.3; `store.rs:6185` (the gate), `:6311` (the transition); `commit-batched-writes-review.md` §3 item 3 (report, not block); D-WI-2; M-4 |
| **WI-7** | **FACTS: THE PAIR, THE VALUE, THE GROUNDING, AND A FRESH TOKEN** | A fact lands under the artifact's own identity — **`(wiki_id, fact_key)`** is the store's natural key and its `Fact.uid` (`store.rs:7173`), so no key is re-derived and no collision is possible once WI-2 holds. Its **`value`, `citations` (order and dedup preserved), `authorship`, `document_id`/`node_id` (the home) and `updated_at`** land verbatim; `citations` must be **non-empty** (the minimum-citation invariant, `gnosis.md` §4.3.2) and **every citation must resolve, into the wiki it names** — the home document and node inside the wiki, and every cited `(document, node)` **whose stored `wiki_id` agrees with the citation's** (M-5): an intra-wiki citation into a document of another wiki is **400 naming the citation and both wikis**, and a `cross_wiki: true` citation into a document of **this** wiki is the same refusal (WI-8). A duplicate `(wiki_id, fact_key)` **inside the artifact** is **400 `validation_error`** naming the key. **The home coordinate resolves iff** either the fact's document's graph carries that node, **or** it is the fact's **virtual home** — `document_id` equals the fact's `document_id` **and** `node_id == format!("fact-{fact_key}")` — because `createFact` with no explicit home mints exactly that coordinate, and the artifact carries the fact, not that node (**I1c**); any *other* absent home coordinate is the same 400. This is **not** a general allowance for an absent node: an ordinary citation, a document node and every other absent coordinate stay refusals. `last_seq` is **regenerated** as the `seq` of the fact's own row (WI-5). **`updated_at` is the artifact's**, not `now()`: it is a stored value, it is what the source's read served, and the store's own "non-decreasing" rule for fact updates is a rule about *updates*, not about a restore. | `gnosis.md` §4.3.1/§4.3.2; `er-01-fact-write-review.md` §3/§8/§10.1; `er-02-fact-lifecycle-review.md` C1/C4; `store.rs:7087`/`:7173`; M-5 |
| **WI-8** | **CROSS-WIKI CITATIONS ARE NOT FOLLOWED, NOT REMAPPED, AND MUST RESOLVE IN THE WIKI THEY NAME** | A citation the artifact marks **`cross_wiki: true`** names a coordinate **outside this wiki**; the import **never remaps it** (WI-3 makes that unnecessary) and **never inlines or creates** the other wiki's content. It is restorable **iff the cited `(document_id, node_id)` resolves on the target store _and_ that document's stored wiki is the one the citation names** — i.e. the other wiki has already been restored — and otherwise the import is **400 `validation_error` naming the citation, the named wiki and the found one (or the absence)**, with nothing written. **The reason is mechanical, not cautious:** the fact read computes `cross_wiki` by looking the cited document's wiki up, and an **absent** document yields `wiki_id: null, cross_wiki: false` (`src/facts/mod.rs:362-371`) — so a dangling external citation would be **mislabelled as intra-wiki**, which is worse than a refusal. *(The **edge** half of this class is fine and is not a gap: `Edge.cross_wiki` is a **stored** field, `src/store/mod.rs:178`, so an edge's marking is exact on a restored store — §1.3 item 6.)* **The operational consequence is stated in §10.2:** a complete disaster recovery restores wikis in **citation-dependency order**, and a 400 naming a missing wiki is the signal to restore that one first. | `src/facts/mod.rs:362-371`; `src/store/mod.rs:178`; `store.rs:7087` (the citation gate); `WX-12(i)`; D-WI-8; M-5 |
| **WI-9** | **ANNOTATIONS, INSTANCES AND THE REGISTRY DO NOT TRAVEL** | The import writes **nothing** to the ontology: no type/property/constraint declaration, no migration, no tombstone, no version bump, no `:Ont_*` annotation row, no dirty-flag move, and **no revalidation**. The artifact's `ontology` summary (WX-5/v) is **provenance** and is echoed as `source.ontology`; it is never applied, because the registry is **store-global** with **no wiki term** (`init_schema`'s `MERGE (m:Meta {name:'…'})`, `src/relate/mod.rs:272`; `ontology_registry`, `store.rs:1405`; `WX-6`) and a declaration would mutate **other wikis'** vocabulary. **The gap, stated plainly:** a restored wiki has **no node-type annotations and no instance rows** — the export cannot carry them (`D-EX-6`), so a mirror of a wiki renders without instance properties, and an imported document's identity is not typed. A consumer that needs them re-applies them through the ontology surface after declaring any missing type (§10.2 step 8). **The ruling that changes the frame (D-WI-5, 2026-12-23):** custom ontologies are **wiki-scoped** — recorded as **`ONTOLOGY-WIKI-SCOPED`**, **decided in principle, with its own gate-1 proposal required before any code** (§8.4). **This clause implements none of it**: v1 still restores **no annotations**, for two reasons that survive the ruling — the artifact carries a **store-scoped summary** and **no instances** (`D-EX-5`/`D-EX-6`), so there is nothing to restore, and **both of those export decisions are REOPENED by the ruling** (the dated note is on `docs/specs/wiki-export-review.md`). **Annotations therefore become restorable in principle, and only after both** (a) the ontology is wiki-scoped **and** (b) the export carries the wiki's definitions **and** its instances (SP-WI-1 plus the `ONTOLOGY-WIKI-SCOPED` proposal). Until then the gap stated above is the contract. **Custom constraints are not a restore risk:** they are label-scoped to annotations (`ontology-surface-spec.md` §5.1/§5.6), and the import writes none — so the closed validation set for an import is the **seven native constraints** (`INIT_CONSTRAINTS`, satisfied by WI-3) plus the graph shape and the fact rules. ***(OW-S2b dated marker, 2026-12-24 — stage 2 landed the carriage half: the artifact now carries the wiki's definitions and its `instance` items, and `counts.instances` may be `>= 1`. This clause's "the artifact carries no instances" premise is the SUPERSEDED record. In force: the import still restores none — it skips the unknown kind, names it in `skipped.kinds`, and reports `dropped.instances: "skipped-not-restored"`. Stage 3's obligation is to restore the block's declarations and the items in the one transaction, and to refuse an unresolved identity `400` with nothing written.)*** ***(REVISION 5 dated marker, 2026-12-24 — stage 3 LANDED: the import restores the block's declarations (ordinary declare semantics, content hashes recomputed against the target wiki, custom constraints actually created) and the `instance` items (the ordinary instance write); `ontology.version` is the block's and is never recomputed from `versions`; the log is restored and bounded; and the two `"skipped-not-restored"` strings are retired for counts. The whole body of this clause above is the SUPERSEDED record — see REVISION 5 and §10.1's amendment.)*** | `WX-6`; `D-EX-6`; `ontology-surface-spec.md` §1.4, §3.1, §5, §6.4; `src/relate/mod.rs:272`; `store.rs:1405`, `:3566`; **OW-S2b/AR2-02** |
| **WI-10** | **THE APPROVAL IS RECONSTRUCTED — THE BINDING IS RESTORED WHEN THE ARTIFACT IS SELF-CONSISTENT** | A fiat attestation arrives as an **ordinary document** (WX-5(ii): `approveFact` writes a real `:Doc`) that **carries its ten `attests_*` binding/audit fields**, and the fact it attests cites it. **The rule (the user's ruling, 2026-12-23):** the import writes the binding **verbatim** **iff, within the artifact, the fact's citation set resolves to a document whose `attests_wiki` names this wiki and whose `attests_fact` names this fact key — and exactly one such document exists**. In that case the document's fields are written as the artifact stored them, the fact's coordinate is the artifact's, and a read of the fact serves the **same `attestation` block** the source served. **Otherwise — no such citation, a binding naming another wiki or another fact, a binding with no resolving citation, or more than one candidate — no binding is written**: the document lands as an ordinary document, the fact reads without a block, and the per-fact **`state_report`** names it (`attestation: "not-bound"`). **The guard is the artifact's own self-consistency (binding ⇔ citation), not an `approveFact` event**, and the clause must be read with its limit: the check proves the record agrees with the fact's grounding, **not** that an approval operation ever ran — **the event chain is still not reproduced** (WX-12(h)); the record is the **document**, not the operation. **The import is therefore a second writer of the binding** — the cost the review priced for the "verbatim" alternative — and it is accepted because the ruling's premise is that **the approval _is_ the cited source**, and dropping it would lose the audit record the backup exists to keep. The second writer is deliberately narrow: it writes the fields **only on a document it is creating**, **only from the artifact's bytes**, and **only under the consistency predicate above**; it can never touch an existing document, and it cannot invent a binding the artifact did not carry. **What this changes about `H-5`:** the two consequences the review added apply **only to the no-binding case** — **with** the binding restored the `should have` fiat exclusion keeps subtracting the attestation document (`incomplete.rs`'s `attestations` map is built from exactly these fields, so the exclusion **keeps working after a restore**, which is **`T-WI-30`**) and the fact's completeness reads as the source's; **without** it the attestation document counts as independent grounding (a fact can read *more complete* than it was) and `approveFact` **cannot repair** it, because the coordinate resolves (§14.10 clause 8). The operator remedy in that case is unchanged: keep the **source artifact** as the audit record, and never read a restored wiki's completeness as the source's. | `commit-batched-writes-review.md` §12 decision 2 (C4b H1/L4/M2/M3); `engine-wire-contract.md` §14.10 clause 8; `store.rs:7782`; `src/store/mod.rs:217-242`; `src/relate/incomplete.rs:441-490`; **D-WI-4 (ruled, with correction)**; `H-5` |
| **WI-11** | **DERIVED FIELDS ARE RE-DERIVED — EDGE STATES ONCE, AFTER THE WHOLE WIKI; THE SIDECAR AFTER THE COMMIT** | Three fields are **derived**, and the import **drops what the artifact says** and lets the store produce its own. **(i) Edge `state`, in two phases (H-3):** phase 1 writes every `:Doc`, `:N` and `:Edge` with `state = NULL`; **phase 2 derives every reference edge's state once, after the last node and edge of the wiki is in the transaction**, through the store's own rule (`derive_edge_state`, `store.rs:12728`; `gnosis.md` §4.4.2) — so a **forward reference** (a document that sorts earlier linking into one that sorts later) is judged against the **completed** wiki. A per-document pass would store `Broken` for a live reference; **importing the artifact's `Resolved` verbatim** would assert liveness nobody checked. **(ii) Embeddings:** not exported and not imported (N-WI-9) — a restored node has **no vector**, so the vector leg returns nothing for the restored wiki until a re-embed pass. **(iii) The lexical sidecar:** the store's own derived index, updated for the restored documents **after** the commit, in effect order, exactly as the batch's post-commit loop does (M-6, `store.rs:8472-8500`) — a failure there answers **`applied: true`** naming the effect (the graph landed — `§14.10` clause 5's rule) and **does not undo the restore**, because the graph already landed; the **boot rebuild** is the backstop, so a lost sidecar costs a rebuild, never a refused boot. | `gnosis.md` §4.2.3, §4.4.2, §4.2.7.2; `store.rs:12728`, `:8472-8500`; `WX-6`; H-3/M-6 |
| **WI-12** | **THE ARTIFACT IS VALIDATED, NOT TRUSTED** | Before anything is written, and inside the transaction: **`format` must be `"provident-graph/1"` and `format_version` `1`** (anything else is 400 `validation_error` naming the pair — there is no `unsupported_format_version` code and none is invented); **`payload.wiki_id`, `payload.wiki.wiki_id` and `:id` must all agree** (WI-1) and **every document's `wiki_id`** must equal it (a foreign document is the same 400); **the wiki name must be non-empty and ≤ 100 chars** (WI-2); **`counts` is required and verified** — `counts.documents` must equal the number of `document` items and `counts.facts` the number of `fact` items, and a mismatch is **400** naming both numbers, which is **the truncated-artifact refusal** and the only integrity check the format affords; when `counts.instances` is present it must equal the number of **distinct `(entity, type, identity)`** rows the `instance` items carry (**OW-S3b/H-1**, 2026-12-24 — the item count and the distinct count agree only because a repeat is itself the refusal below, and checking the identities is what stops a collapse passing as a clean restore); **duplicate `document_id`s or `(wiki, fact_key)`s inside the artifact are 400**; **a repeated `(entity, type, identity)` among the `instance` items is the same 400, naming all three members** (**OW-S3b/H-1** — the annotation family's in-artifact duplicate guard, the third `seen_*` set: the restore `MERGE`s by identity, so a repeat would write one row where the artifact carried two, the second row's values replacing the first's, while `dropped.instances` reported `0`); **an `attests_*` binding is written only under WI-10's consistency predicate** (a binding with no resolving citation, or naming another wiki or fact, is **not** a 400 — it is the *no-binding* case, reported; a binding whose fields are malformed is a 400); **every scheme-matching id's suffix must be canonical and inside `0 ≤ N ≤ ID_SUFFIX_MAX`** (WI-3, H-1); **each document's graph must satisfy the store's shape rule** — *exactly one `doc-head` and one `doc-end`* — **unless it is empty**, which is the legal state of a freshly created document (§1.3 item 1), and an empty graph lands empty. **The item stream is open by `kind`**, symmetrically with the export's consumer rule (WX-11(e)): an item whose `kind` the import does not recognise is **skipped and named in `skipped.kinds`**, never a refusal — which is what lets a later item family be additive (the `instance` family arrived that way; **`setting` is the next family the seam names and is not a landed kind**, so an artifact carrying one is skipped and named, and a restored wiki still cannot state its consumer `schemaId` — OW-S3b/L-2, `OW-17`). **The caller's item order is not relied on** (M-9): documents are written before facts whatever order the array is in, so a fact listed **ahead of** its home document still lands. **Paging members are ignored if present** (`limit`, `cursor`, `complete`, `retry`), so a single-page export body is postable **as it is**. | `WX-5`, `WX-11(e)`, `WX-8`; `store.rs:5484`; `durable-store-spec.md` (the empty-create note); §4.3; H-1/H-2/M-9 |
| **WI-13** | **THE OUTCOME SET IS FOUR §11 ROWS + ONE DECODE CODE + TWO TRANSPORT CODES, AND `dryRun` IS THE PREVIEW** | The §11 table **stays 24 rows** and `StoreError` **24 variants**. **Four §11 rows:** **`400 validation_error`** (the artifact's shape, the format pair, the id/name/count/key/graph/citation checks) and, nested at `payload.error`; **`409 conflict`** (the wiki or an id already exists, or the store's own commit rejects the write); **`502 engine_error`** (an item that cannot be decoded into a `Document`/`FactView`); **`503 persistence_unavailable`** (the fenced handle). **One decode code:** **`400 invalid_envelope`**, top-level, for the F2 frame itself — **including** a wrong `schemaVersion`/`idFormat` (I1b/M-6: this route **diverges** from the other write families, which answer `unsupported_schema_version`/`unknown_id_format`; the divergence is deliberate and recorded, because WI-13's outcome set is closed at `4 + 1 + 2` and those two codes are not in it). **The transport `401 unauthenticated`**, top-level. **That is `4 + 1 + 1` and no new row** (L-2). **`invalid_state` and `unresolved_reference` are deliberately absent** — no transition runs (WI-6) — and **`engine_unavailable` (FS-8) is absent** because the route never gates on READY. **`dryRun: true`** runs the whole executor and the post-state pass and then **rolls back**: the body is the same modulo `cursor: null`, nothing persists, and a preview's ids are the ids the real import will use (they are the artifact's — WI-3 — so unlike the batch's preview this one is byte-meaningful). **`applied`** is `true` when the graph landed (including when a post-commit derived step failed, which names the step in `failed`), `false` on a refusal — the batch's C4b/M4 rule. **And, by the user's ruling (D-WI-9 = A, 2026-12-23), the route's own transport code:** **`413 payload_too_large`, top-level, beside `resync_required`** — JSON `{code, message}`, **no §11 row, no `StoreError` variant, no `ENGINE_ENDPOINTS` row** — raised when the body exceeds the route-scoped **`IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB)** limit that this route — and **only** this route — configures. **It is the route's own code, documented beside `400 invalid_envelope` and `401 unauthenticated`:** none of the three is a §11 row, and none of them may be produced for an *artifact* defect (a malformed artifact is `validation_error`/`conflict` at `payload.error`; the 413 is about the **transport**, and it is raised **before** the body is parsed). | §11; §14.5; `port.rs:1603-1608` (`store_error`); `gnosis_server.rs:970-984` (the `resync_required` precedent); §14.10 clauses 1/3/5/6; `RESERVED-ERRVARIANTS-DISCIPLINE`; L-2; **D-WI-9 = A** |
| **WI-14** | **THE ROWS, THE FEED, AND WHAT A CURSOR IS** | The import writes **one row per record, reusing the landed kinds — no new `kind`, the closed set stays 21**: **one `create_wiki`** for the wiki (`create_wiki_changed`, `store.rs:5034-5037`), **one `create_document` per document**, **one `create_fact` per fact**, in the import's own write order (documents, then facts), each with its own **contiguously reserved `seq`** and the same row shape the equivalent single write produces (a `create_document` row names no nodes; a `create_fact` row names the fact's home). **`rows = 1 + documents + facts`**, and the response's **`cursor` is the last row's `seq`**. **What the feed does with them, stated as the code does it (H-6):** `GET /changes` **replays the retained window from the retention floor** and then tails; a presented `since` **below** the floor is `400 resync_required`, and **any other value is replaced by the floor** (`changes_feed_handler`, `gnosis_server.rs:1260-1272`). **So there is no delta selector.** The import's rows are in that window (or the import wrote enough to move the floor past some of them — which is the same `resync_required` a burst of writes always produces). A consumer detects the import by **comparing its filed cursor with the head** and then **de-duplicating** the replay against what it has already seen; the response's `cursor` is what it files. | `store.rs:4850` (`write_change_on`), `:5034`; `gnosis_server.rs:1260-1272`; `durable-store-spec.md` §2.15; `WX-2`'s row-vocabulary; H-6/M-2 |
| **WI-15** | **AUTHORIZATION, ATTRIBUTION, AND WHAT THE ENGINE DOES NOT DECIDE** | The route requires the boot's **Bearer token** like every non-exempt row (only `GET /engine/status` is exempt); a token-less request is the closed **`401 unauthenticated`** and **not** a policy decision. **The import takes the family's provenance shape:** `payload.caller` and the A1 `payload.authorship` (`{source, authority}`) are **required**, and a missing or malformed one is **400 `invalid_envelope`** — the same posture `createFact`/`approveFact` take (§14.8 clause 1, §14.10 clause 8), so an import is not the one write that can be issued anonymously. **The engine records what the artifact said and nothing about who imported it:** a document's `author` and a fact's `authorship` are the artifact's own values (restored verbatim, WI-3/WI-7); the `:Change` rows carry no caller field; and the import's `caller`/`authorship` are **shape-checked and echoed back** in the response's `payload.by` member **but written to no row** — like the CRUD family's `caller`, which is accepted and not persisted. **So "who imported this wiki, and when" is a shell-side audit obligation** — the export's `WX-2` residual, in the write direction — and the one place a future unit could add a stored field if the shell needs it (SP-WI-3). **Nothing in this contract implies the engine decides who may import**, and nothing may read the restored `author`/`authorship` as the importer's. | `gnosis.md` §4.6; `engine-wire-contract.md` §14.5, §14.8 clause 1, §14.10 clause 8; `WX-2`'s residual; `commit-batched-writes-review.md` §3 item 4 |

---

## 4. The wire surface (the design's questions, answered)

### 4.1 Why this route, and why the request is the export's own body

**The route is `POST /wikis/:id/import`, with the wiki in the path, and the body is
the export's body plus three members.** Three alternatives were real and each is
refused for a reason the codebase supplies:

- **An `importWiki` op on `POST /batch`.** The batch is the **editing** surface:
  eight methods, each with its single-write args, per-op preconditions compared to
  the **pre-batch** state, ≤ 100 ops / 1 MiB (`§14.10` clauses 2/5/6). A restore has
  no pre-batch state, cannot express "create at revision 0 with a graph" or "state
  as an initial condition", and a 300-document wiki would span three batches — the
  first of which leaves a partially restored wiki (D-WI-3). **And the batch would
  not save a census row:** it is already row 34; adding the op widens `BATCH_METHODS`
  (8 → 9), a contract change of its own, for a semantics the batch cannot hold.
- **A method token / a `wire/import.rs` family.** A family costs an enum with a
  `FromStr`/`Display` bijection, an unknown-method arm, a codec and conformance
  cells — the export refused the same cost for a read (§4.1 there). Here the
  *frame* (an F2 envelope's two header fields) is worth having — and the **response**
  needs it too, because this is a write (M-1) — and the *method token* is not, and
  `POST /batch` is the landed proof that the frame alone is legal:
  `{schemaVersion, idFormat, payload:{…}}` with a bespoke `payload`.
- **`POST /wikis/import` (a static path beside `/wikis/:id`).** A static segment
  next to a parameter segment is a routing hazard with no benefit, and it loses the
  property the family has everywhere else: **the path names the resource, and the
  body must agree with it** (WI-1's triple check).

**Why the body is not re-shaped (H-2).** The export is **top-level plain JSON**
(`WX-10`: no F2 envelope), and its consumer is the import's producer. A re-nested
request would mean a consumer had to **restructure** the artifact to post it —
which is exactly the kind of transform that silently drops a member (the failure
`WX-11(a)` warns about for decoders). So the import's `payload` **is** the export's
head and items, key for key, and the three additions are the only delta:

| the export's body | the import's `payload` | why |
| --- | --- | --- |
| `format`, `format_version`, `wiki_id`, `wiki`, `watermark`, `counts`, `ontology?`, `items` | **identical** | the artifact is the request; a second serialisation on either side is the thing `D-EX-1` refuses |
| `limit`, `cursor`, `complete`, `retry` | **accepted, ignored** | they describe **the page**, not the wiki; the artifact is the concatenation |
| — | **`caller`, `authorship`** | the import is a write and takes the family's provenance shape (WI-15) |
| — | **`dryRun?`** | the preview (WI-13, S-WI-7) |

**One path, one registration, one row, one AUTH row** — the census arithmetic of
§5.1 is the mechanical form of "one POST route", not a preference.

### 4.2 The request and the response

**The assembly transform, in one sentence: send the export body, add three members,
delete nothing.** A caller holding an export's pages concatenates the **items** into
one array, keeps the head of the **first** page (`format`, `format_version`,
`wiki_id`, `wiki`, `watermark`, `counts`, `ontology?`), leaves the paging members as
they are (they are ignored), and adds `caller`, `authorship` and (optionally)
`dryRun`. A **single-page** export body is therefore postable **byte-for-byte** as
`payload` — which is the compatibility claim, and `T-WI-25` is the cell that proves
it against a body the export route actually produced.

**`counts` is required, and it is the one integrity check the format affords.**
`counts.documents`/`counts.facts` are the **wiki's** numbers, computed in the export's
own window (`WX-5(iv)`, the E1-4 rule), so comparing them to the assembled items
catches the failure that matters in a backup path — a **truncated artifact**, one
page missing — at the cost of one integer comparison. It cannot catch a corrupted
*body* (there is no checksum; that is `N-EX-9`'s canonicaliser decision and is not
this contract), and the document says so.

**The response is the write families' envelope** (M-1) — `{schemaVersion, idFormat,
payload}` — with six difference-reporting members plus the token pair:

| member | what it says |
| --- | --- |
| `imported` | the wiki (`wiki_id`, `name`) and the counts that landed — equal to the verified `counts`. |
| `by` | the import's own `caller`/`authorship`, **echoed back for the shell's audit** and stored nowhere (WI-15). |
| `skipped` | items whose `kind` the import does not know (WI-12) and their kinds — the additive-family seam, made visible. |
| `derived` | how many edge states the store re-derived (WI-11) and the `revision` every document landed at (**0**). |
| `dropped` | **three counts of what the import could not restore**, one shape and one rule: `attestation_bindings` (WI-10 — bindings not reconstructed), and `annotations`/`instances` (**REVISION 5, stage 3, 2026-12-24** — the two `"skipped-not-restored"` strings are retired; each is the **count of annotation rows that could not be restored**, `0` on a clean restore, and `annotations` **tracks** `instances` because an annotation has no item family of its own). A row the import cannot restore is a **refusal**, so a `200` answers `0 / 0` by construction. The stage-2 strings remain the dated record, and **OW-S2c/NEW-B**'s rule — treat an unrecognised `dropped` **string** as "not restored, reason unknown" — still governs a stage-2 artifact's report. |
| `source` | the artifact's `watermark`, its largest `revision` (`revision_max`) and its `ontology` block — **provenance**, echoed so a consumer can file the artifact against its restore, **and (since stage 3, REVISION 5) also the restore's input**. |
| `state_report` | one row per restored document whose **stored reference edges** the publish gate would refuse (WI-6), with the unresolved count — **ephemeral**, and the community term is out of scope (M-4). |
| `rows`, `cursor`, `valid`, `applied` | the row count (`1 + documents + facts`), the last row's `seq`, the post-state pass's verdict, and whether the graph landed when a **post-commit** derived step failed (`failed` names it). |

### 4.3 The artifact as the input, and what is not a promise

**The input is the export's output, minus the paging.** That is the whole
compatibility claim, and it has four consequences worth pinning:

1. **The item bodies are the export's bodies.** A document item is the **`result`
   member of `GET /documents/:id`** (the C4b `attests_*` fields included — which is
   *how* WI-10 can see them and drop them); a fact item is the **E1 `FactView`**
   (`FactView` has no `last_seq`, which is why WI-5 regenerates one). No second
   serialisation exists on either side — the import decodes what the export
   encoded, with the same decoders (`D-EX-1`'s argument, in the other direction).
2. **`kind` is open on both sides.** The export tells consumers to ignore an
   unknown kind (`WX-11(e)`, `T-EX-18`); the import **skips** one and names it. A
   later `instance` or `settings` item family therefore ships **additively on both
   halves at once** (SP-WI-1).
3. **The artifact is not authoritative about anything derived.** `state` on an
   edge, `last_seq`, embeddings, annotations and the ontology body are all excluded
   or re-derived (WI-11). A consumer that treats the artifact as a store dump will
   be wrong in exactly those five places — which is the same sentence as `INV-EX-7`
   (*no second source of truth*) read from the write side.
4. **The caller's item order is not part of the contract** (M-9). Documents are
   written before facts whatever order the array is in, and edge states are derived
   once at the end, so a hand-assembled artifact that lists a fact ahead of its home
   document, or a link ahead of its target, restores the same wiki the export's own
   order would have.

### 4.4 Identity, the counter, and the transaction's plumbing

**Nothing is rewritten, because nothing is re-allocated** (WI-3). Stated per
reference class, because "no rewrite table" is a claim that must be checkable:

| reference | what a restore does | why nothing can break |
| --- | --- | --- |
| `doc-head` / `doc-end` edges | restored as the artifact's edges, with their endpoints | both endpoints are nodes of the **same** document, which lands whole; the shape rule is validated (WI-12) |
| `NextSection` (and every intra-document edge) | restored verbatim | the document id and node ids are unchanged, and `N.key` is `doc_id/node_id` (`store.rs:5567`), so the key is the artifact's |
| fact **home** (`Fact.document_id`/`node_id`) | restored verbatim | the document is in the artifact and the node is either a node of its graph **or** the fact's virtual `fact-<key>` home (I1c); any other home is a 400 (WI-7) |
| fact **citations** (intra-wiki) | restored verbatim, order and dedup preserved | the cited `(doc, node)` is in the artifact **and its stored wiki is the artifact's** (M-5); any miss is a 400 |
| fact **citations** (`cross_wiki: true`) | restored verbatim, **never followed, never remapped** | the coordinate must resolve **in the wiki it names** or the import refuses (WI-8) |
| `attests_replaced_document`/`_node` | **written verbatim under WI-10's predicate**, together with the other `attests_*` fields (I1b/M-7: the earlier "not written at all" contradicted the ruling) | the binding is reconstructed only when exactly one named document binds this wiki and this fact key; `dropped.attestation_bindings` counts the facts whose binding was **not** reconstructed, and `state_report` names them `attestation: "not-bound"` |
| `Fact.uid` (`wiki\u{1f}fact_key`) | the artifact's own pair (WI-3) | the wiki id and the key are preserved, so the uid is unchanged |
| `Doc.doc_id` / `Wiki.wiki_id` | the artifact's own ids (WI-3) | the **global** `doc_id`/`wiki_id` unique constraints are checked against the whole store (WI-2(ii)) |

**The counter, precisely (B-2/H-1).** The allocator is
`MERGE (m:Meta {name:'id'}) ON CREATE SET m.next = 0 SET m.next = m.next + 1 RETURN
m.next − 1` (`src/relate/mod.rs:306-311`), so `m.next` is **the next suffix to issue**
and the first id is `doc-0`. After importing, `m.next` must be
**`max(m.next, N + 1)`** where `N` is the largest imported scheme suffix — a
**maximum**, never an assignment, so a store that had already issued 500 ids keeps
`m.next ≥ 500` and the next allocation is above **both** the store's history and the
artifact's. The requirement is the **max**, not the spelling: `SET m.next = CASE WHEN
m.next < $n THEN $n ELSE m.next END` is the portable form. An imported id whose
suffix is not a canonical decimal inside `0 ≤ N ≤ ID_SUFFIX_MAX` is **refused**
(WI-3), because the guarantee — "the next allocation is above everything imported" —
cannot be stated for a suffix from which `+1` is not representable. **I1b corrections,
recorded in force:** **(a)** the allocator is **one counter for both halves** of the
scheme (`doc-N` and `wiki-N`), so `N` is the maximum over the artifact's **wiki** id
**and** every **document** id — a **document-less** artifact still moves the counter,
otherwise a later `createWiki` could re-mint its `wiki-N`; **(b)** the bound is
**`ID_SUFFIX_MAX = 2^63 − 3`** (`i64::MAX − 2`), not `2^63 − 2`: the written value is
`N + 1 ≤ i64::MAX − 1`, and the allocator's **own next increment** (`m.next + 1`) must
still fit an `i64`, so a stored `i64::MAX` would overflow on the following allocation.
A 20-digit body is "not a scheme id" and contributes nothing (it is never parsed and
clamped into `m.next`).

**The plumbing is the batch's (H-4).** One transaction, the three locks in the fixed
order (`change_lock` → `fact_home_lock` → `ontology_lock`), the epoch loaded once
with **N contiguous seqs** reserved, **one** retention trim after the last row, and
the derived/lexical effects after the commit with **`applied: true`** on their failure (the graph already landed — the batch's C4b/M4 rule).
This is `apply_batch_mode`'s body (`store.rs:8311-8500`), and it is adopted rather
than re-derived because a second N-record transaction with its own lock order is a
deadlock waiting for the first unit that adds a fifth writer.

### 4.5 State, the report, and what the store's own gate would say

**Landed as recorded, reported where the gate would object** (WI-6). The reason is
not convenience: `publish`'s gate reads the **stored** reference states
(`try_publish_document`), and a source instance can hold a `PUBLISHED` document
whose `link` has since gone `BROKEN` (delete the target, the edge flips, the
document stays published — `§4.4.3`). **A replay would make exactly those wikis
unrestorable**, i.e. the backup would fail for the state that most needs recovering.
So the import lands the state and reports the objection, and the operator sees a
`state_report` they can act on (fix the reference, unpublish, or accept that the
restored wiki reproduces the source's own inconsistency). **Two limits are stated
rather than implied (M-4):** the report is **ephemeral** — a member of the response,
never a stored record, and there is **no `/consistency` route** on this engine, so
the durable trace a later reader uses is **`GET /wikis/:id/edges`** (its rows carry
the stored `state`); and the **community term is out of scope**, because communities
are derived and are not in the artifact, so a restored wiki has none to be stale.
The two rejected alternatives are priced in D-WI-2.

### 4.6 Facts, and the two things a restore must not invent

**A restored fact's `last_seq` is its own import row's `seq`** (WI-5) — a **fresh
token** in the target's value space. The artifact cannot carry one (`FactView` has
no such field) and `SHOULD-P1` says why it must not: `last_seq` and a `commitToken`
live in two value spaces, and a token that travelled between stores would let a
precondition "succeed" against a row it never observed. **A restored fact's
`updated_at` is the artifact's**, which is the one timestamp a restore *can* keep
(it is a stored field, and the store's non-decreasing rule is an update rule). The
same holds for a document's `created_at`/`updated_at`: the restore writes the
artifact's values, because they are content-adjacent provenance and nothing in the
engine derives them from a clock it must re-read.

**Citations are the grounding set, and a restore may not thin it.** WI-7 keeps the
set and its order; **M-5 adds the wiki agreement** — a citation must resolve into the
wiki the artifact names, so a spliced or hand-edited artifact cannot land a citation
pointing into a foreign wiki and reading as a legitimate intra-wiki reference; WI-8
refuses rather than dropping a cross-wiki entry. The alternative — restore the fact
without the unresolvable citation — would silently change the fact's grounding
evidence, which is a **value change**, and a restore that changes values is not a
restore.

### 4.7 `dryRun`, and why a preview is meaningful here

The batch's `dryRun` (§14.10 clause 6) validates, rolls back and returns zero
tokens; the import's is the same, **and more useful**, because the ids are the
artifact's (WI-3): a preview's `imported`/`state_report` are the ones the real call
will produce, so an operator can see the state report, the skipped kinds and the
dropped bindings **before** committing a destructive whole-wiki write. The preview
carries `cursor: null` (there is no row) and the same `rows` count it *would* write.

---

## 5. Census delta and the pinned assertion sites

### 5.1 The delta at the import unit's own base (the export unit's tree)

**The base is the export unit's landed tree, not `main`.** `feat/wiki-export-unit`
@ `1f36e73` carries **45 rows / 38 distinct paths / 39 live registrations / 44
non-exempt AUTH**, executed **283**, caps **400** as `[97,40,31,45,92,40,55]`. The
settings unit's rows 42–44 and the export's row 45 are **in that tree**, so this
route is **row 46** and the figures below are stated against it. *(If the landing
order changes — e.g. this unit is authorised before the export merges — the unit
re-derives every figure from its own base; §5.2's site list is the durable artifact,
the numbers are a dated reading.)* **These figures were re-verified in revision 2 and
are unmoved** (`46 / 39 / 40 / 45`; `99 / 94 / 287 / 400`; fifteen terms `= 45`).

| figure | at base | after | derivation |
| --- | --- | --- | --- |
| `route_bijection()` rows | **45** | **46** | one row appended after row 45 (`POST /wikis/:id/import`). **The row count is the authority.** |
| distinct paths | **38** | **39** | one new path; the route is POST-only, so it is **not** an eighth two-verb path — `TWO_VERB_PATHS` stays `[&str; 7]`, and `46 − 39 = 7` holds. |
| live `router()` registrations | **39** | **40** | one `.route(` per new path; the pre-growth `+1` "one legacy path registered twice" term is unmoved. |
| non-exempt AUTH rows | **44** | **45** | rows − 1 (`GET /engine/status` stays the single exemption). |
| `ENGINE_ENDPOINTS` | **11** | **11** | CRUD table only; no CRUD path is added (WI-1). |
| §11 wire codes / `code_table()` | **24** | **24** | WI-13's argument; every outcome is an existing row, a decode code or the transport. |
| `StoreError` variants | **24** | **24** | same. |
| closed `/changes` `kind` set | **21** | **21** | WI-14 reuses `create_wiki`/`create_document`/`create_fact`; no kind is added. |
| `BATCH_METHODS` | **8** | **8** | the batch allowlist is untouched; import is not an op (D-WI-7's refused alternative). |
| `INIT_CONSTRAINTS` | **7** | **7** | no eighth constraint. |
| `registrySchemaVersion` | **3** | **3** | no record-format change (WI-9 writes no registry state). |
| `P-IM-44` cases / executed / cap | **97** / **97** / **97** | **99** / **99** / **99** | the matrix is `NON_EXEMPT_ROWS × 2` plus its near-miss corpus; one new row is **one more column**, i.e. `+2`; the row is **cap-equal**, so its cap follows its executed count (§5.3). |
| `P-IM-48` cases / executed / cap | **92** / **92** / **92** | **94** / **94** / **94** | `+2` on the seam/corpus row; cap-equal again. |
| `AUTH_EXECUTED_TOTAL` | **283** | **287** | `+2 +2` in the capped layer (`283 + 4`), plus the conformance target's uncapped `+2` ⇒ **`+6` across the instruments** (§5.3). |
| `AUTH_CAP_TOTAL` / `pinned_caps` | **400** / `[97,40,31,45,92,40,55]` | **400** / `[99,40,31,41,94,40,55]` | the two cap-equal rows move and `P-IM-47` is the offset: `99+40+31+41+94+40+55 = **400**` (§5.3). |

**The arithmetic, checked rather than invented:** **`rows 46 = paths 39 + 7`**
two-verb paths, listed in the landed array's own order
(`tests/auth_transport_conformance.rs:216-224`, L-3): `/documents`,
`/documents/:id`, `/ontology/instances`, `/wikis`, `/wikis/:id/rules`,
`/wikis/:id/settings`, `/wikis/:id/waivers`. Import adds **one POST-only path**, so
the difference stays **7**; then **`registrations 40 = paths 39 + 1`** (the one
legacy path registered twice) and **`AUTH 45 = rows 46 − 1`**.

### 5.2 The pinned assertion sites the unit must re-pin

**This is the list a unit actually goes red on**, modelled on
`wiki-export-review.md` §5.2 (which is itself modelled on the settings review's
§6.1). It is **not** "three docs figures": the route census is asserted in code and
in tests across the files below, and **a name can appear twice for two different
constants** — which is how a composition-only note misses a bare literal. **Line
numbers are this pass's readings at the base** (the export unit's tree, `1f36e73`,
M-8); the *symbol* is the durable anchor and the Implementer re-derives the number.

| site / literal | now | after | where (reading at the base) |
| --- | --- | --- | --- |
| `route_bijection()`'s table | 45 rows | **46** | `src/server.rs::route_bijection` (the table) **and** its own doc block above it (which states 45/38/39/44 and the unmoved set) |
| the bin's `router()` | 39 `.route(` | **40** | **`fn router`, `src/bin/gnosis_server.rs`** (the counted registration span; the export's own append comment is the last one today) |
| `TOTAL_ROWS` | **45** | **46** | `tests/auth_transport_conformance.rs:183`, `tests/props_auth.rs:459` (**two** independent copies) |
| `NON_EXEMPT_ROWS` | **44** | **45** | `tests/auth_transport_conformance.rs:187`, `tests/props_auth.rs:462` |
| `NON_EXEMPT_ROWS`, **parsed from source** | **44** | **45** | `tests/props_gnosis_server.rs:942-945` (the census probe asserts the literal for **both** AUTH files) |
| `ROUTER_ROUTE_CALLS` | **39** | **40** | `tests/auth_transport_conformance.rs:198`, `tests/props_auth.rs:467` (`props_gnosis_server.rs` **parses** it from source, so it needs no edit) |
| `DISTINCT_PATHS` | **38** | **39** | `tests/auth_transport_conformance.rs:210`, `tests/props_auth.rs:473` |
| `TWO_VERB_PATHS` | `[&str; 7]` | **unmoved** | `tests/auth_transport_conformance.rs:216`, `tests/props_auth.rs:476` — **the import is POST-only and must not be added here**; a unit that adds it has mis-modelled the route |
| the request-encoding partition | 14 terms `= 44` (`… + CLASS_EXPORT_READ = 1`) | **15 terms `= 45`**, one new class **`CLASS_IMPORT_WRITE = 1`** | `tests/auth_transport_conformance.rs`'s `CLASS_*` constants and the identity assertion (a bespoke-payload **write** is not a CRUD envelope, a batch or a record write; the batch has its own class, so an import does too) |
| `P-IM-44` cases | **97** | **99** | `tests/props_auth.rs`'s corpus-size message; the matrix is `NON_EXEMPT_ROWS × 2` plus the near-miss corpus, and its cap equals its executed count |
| `P-IM-44` cap / `B_AUTH_IM44` | **97** | **99** | `tests/props_auth.rs:313`, and `pinned_caps[0]` at `:3846` |
| `P-IM-48` cases / cap | **92** | **94** | `tests/props_auth.rs:317` (`B_AUTH_IM48`), `:356` (`AUTH_EXECUTED_IM48`), `pinned_caps[4]`, and `tests/auth_transport_conformance.rs`'s message |
| `AUTH_EXECUTED_TOTAL` | **283** | **287** | `tests/props_auth.rs:376` — the sum reads `97 + 35 + 8 + 12 + 92 + 26 + 13 = 283`; the two matrix rows move, so the total gains **4** |
| `AUTH_CAP_TOTAL` / `pinned_caps` | **400** / `[97,40,31,45,92,40,55]` | **400** / `[99,40,31,41,94,40,55]` | `tests/props_auth.rs:387`, `:3846` |
| the **offset** cap that holds `Σ caps = 400` | `P-IM-47` **45** | **41** | `pinned_caps[3]` — executed `12`, so a 41-cap leaves 29 cases of headroom; **a unit that raises a cap without naming its offset lands a red register** (§5.3) |
| `IN_FORCE_ROWS` — the **composed** constant | composition, `= 45` after `EXPORT_ROW_GROWTH` | **`+ IMPORT_ROW_GROWTH = 1`** | `tests/a2_override_routes_conformance.rs:243-258` — the unit **adds its own term** (`IMPORT_ROW_GROWTH`), it does not hand-edit the sum |
| `IN_FORCE_ROWS` — the **bare** literal | **45** | **46** | `tests/props_a2.rs:331` (a **second, independent** constant of the same name; asserted at `:1261`, `:1606`, and in the message text that also reads the path count) |
| the 405-class message | `(44 − 4 − 11 = 29)` | `(45 − 4 − 11 = 30)` | `tests/a2_override_routes_conformance.rs:951-959`'s assertion message |
| `p_im_3`'s bare literals | `45` / `38` / `7` / `39` | `46` / `39` / `7` / `40` | `tests/props_gnosis_server.rs`'s route-bijection probe |
| `table.len() == 45` | **45** | **46** | `tests/gnosis_server_conformance.rs`, `tests/ontology_live.rs`, `tests/blind_p2_gnosis_server_greens.rs`, `tests/batched_writes.rs`, `tests/blind_batch_greens.rs`, `tests/blind_a2_override_routes_greens.rs`, `tests/blind_auth_transport_greens.rs`, `tests/blind_wiki_export_greens.rs` |
| the **derived-sum** site | expression `… + 1` (after `WIKI-EXPORT`) | **the expression gains `+ 1`** and the message reads `46` | `tests/ontology_surface_conformance.rs:3888-3896` — the expected value is a **sum**, so **only the expression gains this unit's term and only the message text is stale**; it is **not** a pinned row count and must not be "fixed" as one |
| the other row **sum messages** | `… = 45` | `… + 1 = 46` | `tests/blind_a2_override_routes_greens.rs:265`, `tests/blind_batch_greens.rs:416`, `tests/blind_auth_transport_greens.rs:1434-1477`, `tests/blind_ontology_facts_greens.rs:4133-4144` |
| the **`wiki_import` row-count literal** | `IN_FORCE_ROWS - 1 == 45` | `46 − 1 == 45` (unmoved; the local `IN_FORCE_ROWS` moves to **46**) | `tests/wiki_import.rs`'s `wi1_route_row_46_is_appended_after_the_export_and_is_post_only` (a **third** independent local constant; `IN_FORCE_ROWS - 1 == 45` is the non-exempt count) |
| the docs' own census cells | 45/38/39/44 | 46/39/40/45 | `docs/decisions.md` (this unit's row), `engine-wire-contract.md`'s **new `§14.15` appendix**, `docs/HANDOFF.md`'s notice |

**Two names are deliberately listed twice** (`IN_FORCE_ROWS` composed *and* bare;
`TOTAL_ROWS`/`NON_EXEMPT_ROWS`/`DISTINCT_PATHS`/`ROUTER_ROUTE_CALLS` in **both** AUTH
files) because **two different constants carry each name**, and `NON_EXEMPT_ROWS`
appears **three** times once the parsed probe is counted. A composition-only note
reaches green and reddens a later unit — which is exactly what happened to the
export's E1b pass (§5.2 there).

### 5.3 The AUTH registers: **+4 in the capped layer, +6 across the instruments**

The base is the **export unit's** vector, so this unit's move is the same size the
export's was:

| instrument | row | cases at base | after | capped? |
| --- | --- | --- | --- | --- |
| `tests/props_auth.rs` | `P-IM-44` (the on-path matrix, `NON_EXEMPT_ROWS × 2` + corpus) | **97** | **99** | **yes** — cap `97 ⇒ 99` |
| `tests/props_auth.rs` | `P-IM-48` (the seam/corpus row) | **92** | **94** | **yes** — cap `92 ⇒ 94` |
| `tests/auth_transport_conformance.rs` | the on-path probe (`401` + `200`, one pair per non-exempt row) | 44 pairs | **45 pairs** | **no** — the target carries no cap |

So: **`AUTH_EXECUTED_TOTAL` `283 ⇒ 287`** in the capped layer (`+2 +2`), and
**`+2`** in the conformance target — **`+6` executed across the AUTH instruments**,
of which **four** are inside the ≤ 400 budget.

**The re-budget, as a rule and as arithmetic.** Two cap-equal register rows move
(`P-IM-44` `97 ⇒ 99`, `P-IM-48` `92 ⇒ 94`), adding **4** to `Σ caps`; the layer's
ceiling is `Σ caps = 400` (with `AUTH_CAP_TOTAL` pinned at exactly 400), so the move
is **offset, not absorbed**: **`P-IM-47`'s cap goes `45 ⇒ 41`** (executed `12`, so 29
cases of headroom remain) and the vector lands **on 400** — checked, term by term:

`99 + 40 + 31 + 41 + 94 + 40 + 55 = 400` ✔

The executed total and the cap total therefore move for **different** reasons:
executed `283 ⇒ 287`, caps `400 ⇒ 400`. **A unit that raises a cap without naming
its offset lands a RED register** — the PBT audit reads the sum.

**The AUTH class sum** (`§14.11.1`'s identity, as the export's E1b errata restated
it) becomes **fifteen terms `= 45`** — one new term, **`CLASS_IMPORT_WRITE = 1`**,
written out:

`11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 + 1 = 45`

The docs identity in `engine-wire-contract.md` `§14.11.1` and in the new `§14.15`
must be restated with it; **that prose is a site**, not a comment.

### 5.4 What does not move, and why (the no-new-code argument, restated as a census)

`ENGINE_ENDPOINTS` **11** (no CRUD method, WI-1) · §11 codes **24** and `code_table()`
**24** and `StoreError` **24** (WI-13: every outcome has a row, a decode code or the
transport — the four the import uses, plus the envelope's own `invalid_envelope`,
plus the `401`, plus the route's own `payload_too_large` — **D-WI-9 = A**) · the closed `kind`
set **21** (WI-14 reuses three landed kinds) · `BATCH_METHODS` **8** (the allowlist is
untouched) · `INIT_CONSTRAINTS` **7** · `registrySchemaVersion` **3** ·
`OVERRIDE_ENDPOINTS`/`OverrideMethod` **4 / 4** · the golden vectors (§12 of the
wire contract) — **no new literal**, because this route has **no method token and no
codec**, so V-1…V-8 are untouched and no new vector is owed.

---

## 6. Invariants

| # | invariant | why / cites |
| --- | --- | --- |
| **INV-WI-1** | **A refused import writes nothing at all.** For any refusal, the entire observable set — the wiki list, every document, every fact, the `/changes` length, `change_cursor()`, `retention_floor()`, the ontology's `version`/counts/`valid`/`errors`, and the lexical leg — is **bit-identical** to the pre-request state, and **no id counter moved and no retention trim ran**. | WI-4; `durable-store-spec.md` §2.4; T-WI-14, T-WI-19; P-WI-3 |
| **INV-WI-2** | **Identity is the artifact's, the counter is raised and never lowered, and no later allocation can collide.** After a successful import, every `wiki_id`/`document_id`/`node_id`/`(wiki_id, fact_key)` is the artifact's; `Meta{name:"id"}` is **`≥ max(pre-import value, maxSuffix+1)`** — **the counter never decreases** (B-2) — every imported scheme suffix is a canonical decimal inside `0 ≤ N ≤ ID_SUFFIX_MAX` (H-1), and no allocation that happens afterwards can produce an imported **or a previously burned** id. | WI-3; `ID-SCHEME-RECONCILE-MONOTONIC`; `src/relate/mod.rs:303-311`; T-WI-4, T-WI-23; P-WI-1 |
| **INV-WI-3** | **State is restored; history is not.** A restored document sits at `revision 0`; a restored fact's `last_seq` is its own row's `seq`; the artifact's `revision` and any token exist only as echoed provenance (`source.revision_max`). | WI-5; §4.1.4; T-WI-5; P-WI-2 |
| **INV-WI-4** | **No gate is skipped by being "a restore".** Every document satisfies the store's graph shape (or is empty by creation); every fact's home and **every citation resolves into the wiki it names** (M-5); every cross-wiki citation either resolves in its named wiki or the import refused; the seven native constraints hold; nothing in the ontology registry changed *(**REVISION 5, 2026-12-24** — stage 3: the **artifact's own wiki's** record is written by the restore and every other wiki's is not; the seven native constraints still hold (WI-3 is unchanged), and the import's validation set **gains** the custom constraints it creates)*. | WI-7/WI-8/WI-9/WI-12; `commit-batched-writes-review.md` §3 item 3; T-WI-8, T-WI-9, T-WI-18, T-WI-26 |
| **INV-WI-5** | **Derived fields are re-derived — once, at the end; stored fields are restored.** Edge `state`, embeddings and the lexical sidecar are the **target's** (the states derived **after the whole wiki is written**, H-3); `created_at`, `updated_at`, `title`, `tags`, `author`, `state`, the graph (nodes **and their order**), a fact's `value`/`citations`/`authorship`/home are the **artifact's**. A field in neither list is a **defect in this contract**, not a judgement call for the Implementer. | WI-5/WI-11; §4.2.7.2; T-WI-11, T-WI-24; P-WI-5 |
| **INV-WI-6** | **An imported approval is a reconstructed record, never a re-run operation.** The `attests_*` fields are written **iff** the artifact is self-consistent about them (WI-10's predicate: exactly one cited document binds this wiki and this fact key); a restored fact then serves the **same `attestation` block** the source did, and the **`should have` fiat exclusion keeps working**; otherwise **no** binding is written, the report says which fact, and that fact's completeness may read stronger than its source's and cannot be repaired (H-5's no-binding case). **In both cases the event chain is not reproduced** — there is no `approveFact` row, no caller, no order. | WI-10; §12 decision 2 (C4b/H1); `incomplete.rs:441-490`; **D-WI-4 (ruled, with correction)**; T-WI-10, T-WI-30 |
| **INV-WI-7** | **The ontology is untouched.** No declaration, migration, tombstone, annotation write, version bump or dirty-flag move; the registry before and after is identical. ***(OW-S2b dated marker, 2026-12-24: the invariant's premise is stage 1's store-global carriage. A stage-2 artifact now carries the wiki's definitions and its `instance` items; the stage-3 import still writes none, skips the unknown kind and reports `dropped.instances: "skipped-not-restored"`. The registry-before/after-identical assertion remains true for the stage-3-pending import — see WI-9's marker.)*** ***(REVISION 5 dated marker, 2026-12-24 — stage 3 LANDED: the **artifact's own wiki's** registry record is created from the block (declarations, recomputed hashes, the log, the version) and the restored constraints' native schema is created; **no other wiki's registry moves**. The invariant's store-global premise is the dated record; in force the read is "the restore touches exactly one wiki's registry", and the import's validation set gains the custom constraints it creates — stated in OW-15, not discovered.)*** | WI-9; `src/relate/mod.rs:272`; T-WI-18; P-WI-5; **OW-S2b/AR2-02** |
| **INV-WI-8** | **Attribution is the artifact's; the importer's identity is not stored.** A restored document's `author` and a fact's `authorship` are the source's values; the import's own `caller`/`authorship` are **required, shape-checked and echoed**, and written to **no** row; the engine makes **no** policy decision. | WI-15; `gnosis.md` §4.6; T-WI-20 |
| **INV-WI-9** | **Idempotence by refusal.** A second import of the same artifact into the same store is `409 conflict` with nothing written; a retry after a **failed** import is a clean first attempt. There is no path by which one artifact produces two wikis or a duplicated record. | WI-2/WI-4; T-WI-22 |

---

## 7. Risks and alternatives

### 7.1 Risks

| # | risk | mitigation / status |
| --- | --- | --- |
| **R-WI-1** | **The restore path is a store-level writer**, so it can produce a state the public routes would refuse (a `PUBLISHED` document with a broken reference; a revision-0 document with a full graph). **Revision 2 corrects the size of this** (M-7): it is a **thin variant** of code that already exists (`approveFact`'s `create_document_tx` → `update_document_tx(bump_revision: false)`), not a writer from scratch. | The state is **reachable today** (`approveFact` births a revision-0 document with its graph; a published document goes `BROKEN` when its target is deleted), so the writer is not inventing a state class — it is reproducing one. It reuses the transaction-aware helpers for the shape/home/citation checks and runs the batch's plumbing and post-state pass; the states the gates would object to are **reported** (WI-6). What must be factored is only `create_document_tx`'s **allocator**, its `now()` timestamps and its `'Draft'` literal (H-1/§1.3 item 3). If a later unit finds a state the engine cannot represent, the import must refuse rather than extend the range. |
| **R-WI-2** | **A long import blocks the store's write path.** One transaction over a large wiki holds the write path for its duration, and WI-14 writes one row per record. | Named, not mitigated: the unit owes a bench (§9.3). The alternative is non-atomic (refused, D-WI-3) or a staging area (a second source of truth, refused). An operator restoring a 10 000-document wiki should expect a pause and a floor jump. |
| **R-WI-3** | **Retention churn, and a feed that cannot be asked for a delta.** An import of *n* records writes *n+1* rows; with retention 256, the floor can jump past every live cursor, and `GET /changes` **always replays from the floor** (H-6) — so a connected shell re-reads the retained window and must de-duplicate. | Correct behaviour for a burst of writes (`durable-store-spec.md` §2.15), and the reason a shell must be told an import happened. Stated in WI-14: the response's `cursor` is what the shell **files**; the replay is de-duplicated against it; a cursor below the floor is the ordinary `400 resync_required`. |
| **R-WI-4** | **The truncated artifact.** A caller assembles pages by hand; a missing page is a wiki with a hole. | WI-12's **required `counts` check** is the only defence the format affords, and it catches exactly this class. It cannot catch a corrupted body (no checksum; that is `N-EX-9`'s canonicaliser decision, out of scope). The recovery story (§10.2) makes "verify `counts`" a step. |
| **R-WI-5** | **The artifact is not authoritative about derived fields, and a consumer may treat it as a dump.** | §4.3 item 3 + WI-11: every field the artifact is **not** authoritative about is named (edge `state`, `last_seq`, embeddings, annotations, the ontology body), the response lists what it re-derived or could not apply, and the consumer obligation in the drafted appendix (§14.15) says so. |
| **R-WI-6** | **Cross-wiki restore order is a dependency the operator must discover.** | WI-8 makes the failure **loud and nameable** (400 naming the citation, the named wiki and the found one) rather than silent (a mislabelled citation), and §10.2 gives the order as a step. The alternative — accepting a dangling citation — is refused because the read cannot represent it honestly (§1.3 item 6) and because the **edge** half shows what an honest representation would need (a stored field). |
| **R-WI-7** | **A restored approval is a record without an event, and a fact whose binding did not survive can read _more complete_ than its source.** By **D-WI-4**'s ruling the binding is restored whenever the artifact is self-consistent, so the common case keeps the read and the exclusion; the **residual** is the no-binding case — a binding that named another wiki/fact, a citation set that does not resolve to the binding document, or two candidates — where the attestation document becomes ordinary grounding and `approveFact` cannot repair it (the coordinate resolves). | **Partly mitigated by the ruling, and the remainder is named.** The guard is the artifact's own **binding ⇔ citation** agreement (WI-10), which is what lets the incomplete view keep subtracting the attestation document (**T-WI-30**) in the normal case. In the no-binding case the per-fact `state_report` names it (`attestation: "not-bound"`), §10.1/§10.3 say the fact may read stronger than its source, and the operator remedy is to keep the **source artifact** as the audit record. **The event chain stays unreproduced in both cases** — the record is the document, not the operation (SP-WI-3 is the future shape of an `imported` marker). |
| **R-WI-8** | **The vector leg is empty after a restore**, so a hybrid query silently loses its dense half for that wiki. | N-WI-9/WI-11: stated in the response, in §10.1 and in the recovery story; the lexical and graph legs work immediately (the sidecar is updated after the commit, with the boot rebuild as the backstop). A re-embed unit is the follow-up, and it is **not** this one (a provider dependency in a restore path would fail exactly when a provider is missing). |
| **R-WI-9** | **The wiki's settings, rules and waivers are not in the artifact**, so a restored wiki has none. | N-WI-6 states it; §10.2 step 8 makes re-applying them a step; SP-WI-1 records the additive fix (a `settings` item kind, legal now that the item stream is open). **This is a gap this proposal found, not one it creates** — `WX-6` predates the settings unit's landing. |
| **R-WI-10** | **Id preservation makes the import unusable in a warm store.** | That is the **stated precondition** (WI-2/WI-3), not a surprise: a warm-store import needs the parked remap mode (N-WI-2, SP-WI-2). The disaster case — the primary consumer — is always a cold store, and M-3 sharpened the reason: **`Doc.doc_id` is globally unique**, so even a different wiki's documents collide. |
| **R-WI-11** | **A caller can mint arbitrary documents and facts** through the import (it is a write with a bearer token). | True of every write route and unchanged: the engine records, the shell authorizes (WI-15). What the import **does** add, now that `D-WI-4` is ruled, is a **second writer of an approval's binding** — narrow by construction (a document it is creating, the artifact's bytes, under the binding ⇔ citation predicate) but real: a caller can import an artifact whose fact cites a document that binds it, and the read will show an `attestation` block. **What it still does not add** is an **ontology declaration** (WI-9), i.e. the ability to change another wiki's vocabulary, and it cannot mint an approval for a fact the artifact does **not** ground — there the predicate fails and the case is reported. |
| **R-WI-12** | **`revision: 0` on every restored document may surprise a consumer** that used `revision` as "how edited this is". | Stated in WI-5/§10.1 and echoed in the response (`derived.revision`). `revision` was never a content metric — it is the optimistic-concurrency token (§4.1.4) — and a restore is not an edit history. |
| **R-WI-13** | **The request body's byte bound is the framework's, and it is small.** Every handler takes `body: String`; axum's default limit is **2 MiB**; an over-limit request is a **plain-text 413** the handler never sees, which is **outside** this contract's outcome set. A 500-document wiki's artifact is comfortably **over** 2 MiB, so "the primary consumer" can fail on exactly the wikis worth backing up. | **RESOLVED by the user's ruling (D-WI-9 = A, 2026-12-23).** The import route now carries its own bound — **`IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB)**, on this path only — and answers an over-limit body with the route's own **`413 payload_too_large`**, so the artifacts that matter (a real wiki's) can be posted and the one that cannot is refused in the contract's own shape. **The risk that remains is the ruling's own price, stated and accepted:** the bound is a **promise to revisit** (a wiki past 64 MiB needs a dated amendment or option C), and a 64 MiB body is a **64 MiB allocation per request** — the same class `P-1` already accepts everywhere, at a larger size. **The related correction is made in this pass, not deferred:** `docs/defects.md`'s **`P-1`** said there was no per-route or per-server cap and no over-cap fail-state; **the second half was false** (axum's default is a real 2 MiB cap with a plain-text 413 before any handler), and the row now states the transport bound exactly while keeping its finding (no **content** bound). |

### 7.2 Alternatives, and why each is refused or parked

| # | alternative | disposition |
| --- | --- | --- |
| **A-WI-1** | **Replay the public single-write routes** (`createDocument` → `updateDocument` → `publish` → `createFact`) inside one transaction | **Refused as v1's mechanism** (D-WI-6): it cannot preserve ids, timestamps, state-as-initial-condition or `author`/`authorship` beyond what the routes accept; its **public** update route takes vectors the artifact does not carry; its fact route **refuses** a cross-wiki citation; and a `publish` replay makes a published-but-broken source wiki **unrestorable**. *(Revision 2's correction: it **can** be made to preserve the revision, by the transaction-aware path — which is the point: the path is store-level either way.)* It remains the honest *reconstruction* mode if the user prefers "no store-level writer" over fidelity — which is exactly the trade D-WI-6 asks about. |
| **A-WI-2** | **An `importWiki` op on `POST /batch`** | **Refused.** The batch is an editing surface: 8-method allowlist, ≤ 100 ops / 1 MiB, preconditions against pre-batch state. A restore has no pre-batch state, and > 100 records needs several batches → a partially restored wiki (§4.1). |
| **A-WI-3** | **A paged upload with a staging area or a resumable cursor** | **Refused for v1.** A transaction cannot span requests; a staging area is a second source of truth; a per-document cursor gives up atomicity (D-WI-3). Parked, not refused forever, if a wiki is ever too large for one body (SP-WI-4) — which is D-WI-9's option C. |
| **A-WI-4** | **Stream the artifact in as SSE or chunked frames** | **Parked.** It is a transport for the *same* body and would add a frame family for a write — a bigger contract than this one, and the export's own SSE stream is parked for the same reason (A-EX-2). |
| **A-WI-5** | **Import into an existing wiki, merging** | **Refused** (N-WI-1). A merge is a conflict-resolution contract: duplicate keys with different values, two revisions of one document, a state that is neither side's. |
| **A-WI-6** | **Remap ids so the import works in any store** | **Parked as a second `id_mode`** (D-WI-1, SP-WI-2). It is the coherent mode for a mirror pull into a warm store, and it is a different contract: a bijection table, a rewrite of every internal reference, and a re-export that can never be byte-compared. |
| **A-WI-7** | **Import the artifact's edge `state`, `last_seq`, embeddings and annotations verbatim ("the artifact is the truth")** | **Refused** (WI-11). Those fields are derived on the exporter, and the export itself says they are not part of the wiki's authoritative structure (`WX-6`, §4.2.7.2). Writing them would assert liveness, freshness and grounding nobody checked on the target. |
| **A-WI-8** | **Refuse any wiki whose artifact contains an attestation document** | **Refused** (D-WI-4's third option). It makes exactly the wikis that carry a fiat approval — i.e. the ones with an audit trail worth keeping — **unrestorable**, which is the worst possible gap for a backup. |
| **A-WI-9** | **A container (zip/tar + a manifest + a checksum) as the import's input** | **Parked with the export's A-EX-8.** A container is a canonicaliser decision of its own cost (`WCS-9`) and a restore-format decision; the paged artifact is the contract, and a consumer may wrap it. |
| **A-WI-10** | **Serve the import as a `POST /wikis/:id/restore`**, on the theory that "restore" is the honest word | **Refused on a census and a habit, not on taste:** the wire family's verbs are its own vocabulary (`import` is what the artifact's consumers say, and `D-EX-7` named the unit "import"); a second path for a synonym would cost a row and a path for nothing. The document uses "restore" for the **operation** and "import" for the **route**, and says so once (§0). |
| **A-WI-11** | **A route-scoped body limit with no refusal code** (let the framework's 413 through) | **REJECTED by the ruling (D-WI-9 = A).** A framework 413 is **plain text** and outside the outcome set, so a consumer cannot classify it and no contract cell can assert it; the export's own precedent is that a route-level transport refusal is a **JSON `{code, message}`** (`resync_required`, `gnosis_server.rs:970-984`). The import's over-cap answer is therefore the classified `413 payload_too_large`, and a route that raises its limit without classifying its refusal is a defect in that route. |

### 7.3 Unverified in this pass (marked, not assumed)

| # | item | why it could not be verified here |
| --- | --- | --- |
| **U-WI-1** | **That the restore path can reuse the transaction-aware helpers as-is** (`create_fact_tx`'s home/citation resolution, `update_document_tx`'s `bump_revision: false`, `derive_edge_state`) rather than reimplementing them | a code reading of `store.rs:5403`, `:7087`, `:7782`, `:12728` says the helpers take a `&mut Connection` and are callable inside the import's transaction; this pass **did not write or run** the composition. `create_document_tx` **must** be factored for the explicit id, the timestamps and the state (§1.3 item 3) — that part is no longer open, only its shape is. |
| **U-WI-2** | **The cost of one transaction with *n* `write_change_on` calls and *one* trim** | not measured; the bench is owed (§9.3). The batch's plumbing (H-4) makes the trim **one** call, but the row writes still scale with *n*, and 1 000 of them in one transaction is the number the unit must produce before any "the import is slow" claim is answered. |
| **U-WI-3** | **Whether the counter's `CASE WHEN` form is accepted by the vendored relate inside a transaction** | `next_id_on` uses a plain `SET m.next = m.next + 1` (`src/relate/mod.rs:306-311`); the max form is a read-then-set in one statement, which relate should accept (it accepts a `MATCH`/`MERGE` with `SET` and a `RETURN`), but this pass did not run it. If it does not, the equivalent is two statements in the same transaction (read `m.next`, then set the greater) — still one transaction, still monotone, but the unit must prove **monotonicity under a concurrent reader**, which is what T-WI-23 measures after a reopen. |
| **U-WI-4** | **Whether a lexical-sidecar write after the commit is visible after a crash-reopen** | the sidecar is rebuilt at open (the relate cutover's `RELATE-CUTOVER-D-3-LANDED`), so the *backstop* is a rebuild, not a restore guarantee; the cell can only assert the immediate in-process read. |
| **U-WI-5** | **(RESOLVED in REVISION 2 — kept so no id is reused) the `state_report`'s third term** | revision 1 left open whether the **community** term could be reported. **In force (WI-6): it is out of scope** — communities are derived and are not in the artifact, so a restored wiki has none and the term has no input. The id is kept as a tombstone so a later unit cannot silently reuse it for a different question. |
| **U-WI-6** | **That `updated_at` on a restored fact can be older than `created_at` on its document** | the store never compares the two; a source instance can already produce that ordering (a fact created before its home document was last updated). Stated so a test does not invent an ordering invariant the engine does not have. |
| **U-WI-7** | **The export's contract text at this branch's `main`** | `docs/specs/wiki-export-review.md` on `main` is **revision 4**; **REVISION 5** (the E1b fix pass and errata **E4**, §15) exists only on `feat/wiki-export-unit` @ `1f36e73`. This proposal cites the clause ids (stable) and reads the errata from that branch, the same way the export review read the settings review from `spec/wiki-compilation-settings` at `6fa2a1d` (its U-6). |

---

## 8. Decisions for the user

**Nine decisions are the owner's. `D-WI-9` is DECIDED (option A, 2026-12-23); the other
eight were stated as the question, the **recommended** answer first, and **the cost of
the alternative** — because a recommendation without its price is not a decision aid.
The items this document settles itself are listed in §8.2 so the list above is not
padded.

### 8.1 The nine

| # | question | **DECIDED (2026-12-23)** | the alternative, and its cost |
| --- | --- | --- | --- |
| **D-WI-1** | **Identity: preserve the artifact's ids, or re-allocate them?** (And with it: does an import target an **absent** wiki or an **existing** one?) | **DECIDED 2026-12-23 — as recommended.** **Preserve.** `wiki_id`, `document_id`, `node_id` and `(wiki_id, fact_key)` land unchanged; the store's `id` counter is raised to a **monotone maximum** over them; the target wiki must **not exist** and **no id in the artifact may exist in the store**; any collision is a 409 (WI-2/WI-3). **Why:** a restore's job is to make the artifact's references mean the same thing, and preservation is what lets `NextSection`, `doc-head`/`doc-end`, citations and `attests_replaced_*` survive with **no rewrite table** and no provenance loss. It is also the only mode that lets a consumer **verify** a restore by re-exporting and comparing (§10.1). **Cost accepted:** the import cannot be used in a warm store (R-WI-10), and **`Doc.doc_id` is globally unique**, so "warm" includes a store holding other wikis that have minted the same ids (M-3). | **Remap.** Every reference is rewritten through a bijection (edge endpoints, citations, `Fact.uid`, and `attests_replaced_*` — which may name a document that is not in the artifact and must then dangle). **The price:** the engine must either **store** the mapping (a second identity = a second source of truth, `§4.2.7.2`) or return it and let the consumer hold it; a re-export can never be compared to the artifact again (every id differs), so the drift oracle and the round-trip check both die; and the rewrite is a new failure class (a missed reference is a silent corruption). **It is the right mode for a mirror pull into a warm store**, which is why it is parked as a mode (SP-WI-2), not refused forever. |
| **D-WI-2** | **Document state: replay the transitions, land everything `DRAFT`, or land the recorded state as an initial condition?** | **DECIDED 2026-12-23 — as recommended.** **Land the recorded state as an initial condition, and report the gate's objections** (WI-6). No transition runs; `revision`/`updated_at` do not move; the response's **ephemeral** `state_report` names every restored document whose **stored reference edges** the publish gate would now refuse (the community term is out of scope, M-4). **Why:** `PUBLISHED` and `ARCHIVED` are part of the state a backup exists to preserve, and a **published-but-broken** document is a state the source instance can genuinely hold (§4.4.3) — replaying would make exactly those wikis unrestorable. The engine already reports rather than blocks reference states in the one multi-write surface it has (`commit-batched-writes-review.md` §3 item 3). | **(a) Replay.** Create at `DRAFT`, then `publish`/`archive` in document order. **The price:** a source wiki with one published document whose link broke **cannot be restored at all** (`UnresolvedReference` aborts the whole transaction); every restored document gains **two more revisions** and an `updated_at` of *now*; and the state you get is the gate's opinion, not the source's. **(b) All `DRAFT`.** **The price:** the restored wiki is a **draft** wiki — publishing is the Astral-push precondition (§4.1.1), so a restored "live" corpus silently becomes un-pushed, and the operator must re-publish every document by hand (and a broken one will refuse then, which is the delay, not the fix). |
| **D-WI-3** | **Atomicity: one transaction for the whole wiki, or per-document with a resumable cursor?** | **DECIDED 2026-12-23 — as recommended.** **Whole wiki, one transaction, on the batch's plumbing, no cursor** (WI-4). A refusal leaves nothing; a retry after failure is a clean attempt; a retry after success is a 409. **Why:** a restore that stops halfway leaves a wiki that is neither the source's nor a valid target — every citation may dangle, counts lie, and no consumer can tell how far it got. Atomicity is also what makes "verify by re-export" possible at all. | **Per-document with a cursor.** **The price:** a failed import leaves a **partially restored wiki** that looks like a real one (documents exist, facts may dangle, `counts` disagree); the caller must reconstruct progress from a cursor the engine has no record of; and each document's write is a separate commit, so a "restored" wiki can be observed half-written by any reader — including a `GET /wikis/:id/export`, which would serve a corrupt artifact to the next backup. The only thing it buys is a smaller transaction (R-WI-2), which is a performance concern with a bench, not a correctness one. |
| **D-WI-4** | **Fiat attestations: restore the binding verbatim, import as an inert record, or refuse such documents?** | **DECIDED 2026-12-23 — AND IT CORRECTS THE RECOMMENDATION: THE APPROVAL IS RECONSTRUCTED, NOT DROPPED.** The user's words: *"The fact approval should itself be remaining in the wiki as the cited fact source, the approval can be reconstructed from that."* **The rule (WI-10):** the attestation document **travels in the artifact** (an ordinary `:Doc` carrying its `attests_*` fields, with the fact's citations pointing at it), and the import **restores the binding verbatim** when — and only when — the fact's citations resolve, **within the artifact**, to a document whose stored `attests_wiki`/`attests_fact` name **this wiki and this fact key**, and exactly one such document exists; otherwise **no binding is written** and the per-fact `state_report` says so. **Why this is right:** an approval *is* the cited source, so the audit record the backup exists to keep survives, the fact's read is the source's, and the `should have` exclusion keeps working (T-WI-30). **The cost, recorded honestly: the import is a second writer of the binding.** The guard is the artifact's **self-consistency (binding ⇔ citation)**, **not** an `approveFact` event — so the check proves the record agrees with the grounding, never that an operation ran; **the event chain is still not reproduced** (there is no row, no caller, no order), and the writer is narrow by construction: it writes only on a document it is creating, only from the artifact's bytes, only under the predicate. **What this does to `H-5`:** the two consequences the review added apply **only** to the no-binding case — there, the attestation document counts as independent grounding (a fact can read *more complete* than it was) and `approveFact` cannot repair it. | **Not applicable — this row is the ruling itself.** Its two rejected alternatives are **(a) the inert record** (revision 2's recommendation: it loses the audit record for exactly the wikis that have one, which the user's premise refuses) and **(b) refusing such documents** (it makes those wikis unrestorable). **The residual the ruling accepts is named in R-WI-7**, and a future `imported` marker that distinguishes a restored approval from a local one is **SP-WI-3**. |
| **D-WI-5** | **Annotations: what does a restored wiki do about node types and instance properties?** | **DECIDED 2026-12-23 — AND IT CHANGES THE ONTOLOGY MODEL, NOT JUST THE IMPORT.** The user's words: *"Ontologies should be wiki-specific anyway."* **The ruling:** custom ontologies are **wiki-scoped**, superseding the current *one global registry per engine store*. It is recorded as **`ONTOLOGY-WIKI-SCOPED`** — **decided in principle, and requiring its own gate-1 proposal before any code** (§8.4), because it moves the registry key, every type/property/constraint identity, the migration and `labelScope` machinery, the annotation labels, the `should have` type resolution, the settings `schemaId` semantics and every registry census site. **What it does to the import, exactly:** annotations become restorable **in principle**, but not today — the artifact carries only a **store-scoped summary** (`D-EX-5`) and **no instances** (`D-EX-6`), so **v1 still restores none** (WI-9), and **both of those export decisions are reopened** by the ruling. The dependency is recorded, with **two follow-ups**: SP-WI-1 (the item kinds that carry definitions + instances) and the `ONTOLOGY-WIKI-SCOPED` proposal itself. | **Importing them now** would need (i) a wiki term in the registry, (ii) a declaration on the target for every type used — a mutation of **other wikis'** vocabulary under the store-global model, which `WX-6(e)` forbids — and (iii) an export that carries them. Under the ruling, (i) becomes the ontology proposal's work and (ii) becomes legitimate **within the restored wiki**; **(iii) is unchanged and is the export's**. So the alternative is not refused on principle any more — it is **sequenced**: the ontology proposal first, then the export's item kinds, then the import. |
| **D-WI-6** | **Does the import write through the normal single-write routes, or through a store-level transactional path?** | **DECIDED 2026-12-23 — as recommended.** **A store-level transactional path**, reusing the landed transaction-aware helpers and the batch's plumbing — **not** a new *wire* surface (the route is the only wire addition). **Corrected price (M-7):** this is a **thin variant**, not a new writer — `approveFact` already composes `create_document_tx` + `update_document_tx(…, change: None, bump_revision: false)` to birth a document at revision 0 with its graph (`store.rs:7782`), and the batch already owns the lock order, the epoch reservation and the single trim (`:8311-8495`). What is **owed** is narrow and named: the **allocator** (an explicit id), the `created_at`/`updated_at` **override**, the **`state` initial value**, and the **fact**'s `updated_at`/cross-wiki citation policy. **Why still not the public routes:** their *public* forms cannot express those four things, and a replay would either lose them or refuse (A-WI-1). | **Replay the public routes** (A-WI-1). **The price, item by item:** ids re-allocated (so D-WI-1's preserve answer becomes impossible, and every reference is rewritten); the public update **needs vectors the artifact has no source for**; `created_at`/`updated_at` = now; state replayed (so D-WI-2(b) or (a)'s price applies); facts with cross-wiki citations **refused**. *(It **can** preserve the revision — via the transaction-aware path — which is precisely why the honest framing of this choice is "store-level variant vs. public replay", not "faithful vs. revision loss".)* Its one real merit — **no store-level writer** — is why it remains the honest choice if the user prefers a *reconstruction* over a restore. |
| **D-WI-7** | **The wire shape: one POST, a batch op, or a paged/staged upload?** | **DECIDED 2026-12-23 — as recommended.** **One POST, batch-shaped frame (`schemaVersion` + `idFormat` + a bespoke `payload`), no method token, no cursor; the request is the export's body plus three members; the response is the same envelope** (WI-1, §4.1/§4.2). One row, one path, one registration, one AUTH row; `dryRun` included. **Why:** it is the only shape the landed surfaces support without inventing a family (the export's argument, mirrored), it is the only one that can be atomic, and it is the only one where **posting an export is the request** (H-2). | **(a) A batch op.** **The price:** `BATCH_METHODS` 8 → 9, a semantics the batch cannot hold (pre-batch preconditions, ≤ 100 ops, 1 MiB), and a partially restored wiki for any wiki over the op cap. **(b) A paged/staged upload.** **The price:** a staging area (a second source of truth) or a non-atomic import (D-WI-3's price), plus a new state machine for the session, plus a second route to poll it. |
| **D-WI-8** | **Cross-wiki citations: require the cited coordinate to resolve, restore it dangling, or drop it?** | **DECIDED 2026-12-23 — as recommended.** **Require it to resolve _in the wiki it names_; otherwise refuse the import with a 400 naming the citation, the named wiki and the found one** (WI-8, M-5). **Why:** the fact read computes `cross_wiki` from the cited document's wiki, and an **absent** document yields `cross_wiki: false` — so a dangling external citation is **mislabelled as intra-wiki** (`src/facts/mod.rs:362-371`), which is a false statement rather than a gap; and a citation that resolves into a *different* wiki than it names is the same false statement with a live document behind it. A refusal is loud, nameable and actionable (restore the dependency first). **Cost accepted:** a wiki that cites another wiki is restorable only after that wiki, so a full recovery has an **order** (§10.2). | **(a) Restore dangling.** **The price:** every such citation reads `wiki_id: null, cross_wiki: false` — an intra-wiki claim about a document that does not exist; the consistency surface and any consumer that branches on `cross_wiki` are then wrong. **(b) Drop the citation.** **The price:** the fact's **grounding set** changes — a value change, which is not a restore (WI-7). The honest fix for (a) is a stored cross-wiki flag on the citation, a **record-format change** of its own, which is why it is not smuggled in here. |
| **D-WI-9** | **The request body's byte bound — and its refusal.** | **DECIDED 2026-12-23 — OPTION A.** The import route configures **its own** route-scoped `DefaultBodyLimit` at **`IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB)** — on `POST /wikis/:id/import` **only**; **no other route's limit moves** — and an over-limit body is the route's **own transport refusal `413 {code:\"payload_too_large\", message:…}`**: JSON, bare (top-level), the `resync_required` precedent (`gnosis_server.rs:970-984`), **no §11 row, no `StoreError` variant, no `ENGINE_ENDPOINTS` row, no new golden vector**. **The assembly transform is unchanged** — "send the export body, add three members, delete nothing" — the cap changes **no payload member**; it bounds the **transport**, not the artifact. **Why A:** it is the only option that makes *"a wiki that can be exported can be imported"* true for a real wiki, keeps every outcome inside the contract's shape, and costs one constant and one renderer instead of a lifecycle. **The bound is a promise to revisit:** a wiki whose artifact exceeds 64 MiB cannot be imported through this route until the bound moves (a dated amendment, or option C), and a 64 MiB body is a **64 MiB allocation per request** — the same class `P-1` already accepts for every route, at a larger size. | **B and C are REJECTED by the ruling.** **(B) keep 2 MiB** — it breaks the primary consumer outright (a wiki over the bound is unrestorable, and its failure mode is a plain-text 413 the consumer cannot classify). **(C) a chunked or staged upload** — a staging store (a second source of truth) or a resumable transaction (which the commit model does not offer), plus a session state machine and a second route to poll it: a unit of its own (SP-WI-4), and no cheaper for being smuggled into this one. **One correction the ruling forces and this pass makes:** `docs/defects.md`'s `P-1` said there was no per-route or per-server cap and no over-cap fail-state; **the second half was false** — and the row is corrected in this pass. |

### 8.2 Settled here, not offered to the user (so the list above is not padded)

| # | settled | why it is not a choice |
| --- | --- | --- |
| **S-WI-1** | **The route and position**: `POST /wikis/:id/import`, **row 46**, one path, one registration, no family | the census arithmetic (§5.1) and §4.1's cost argument; any other shape costs more for the same semantics. |
| **S-WI-2** | **No new §11 code, no `StoreError` variant, no new `/changes` kind** | WI-13/WI-14: every outcome is representable — four §11 rows, one decode code, the transport `401`, and the route's own `payload_too_large` (D-WI-9 = A; no §11 row and no `StoreError` variant); and the three landed kinds are the truthful ones. A new `kind` would be a `/changes` schema change for a burst of creates. |
| **S-WI-3** | **The route is not a read and does not claim read-only** | it writes; WI-2/WI-4 say what it writes and what it refuses to write (the registry, annotations, bindings, embeddings). |
| **S-WI-4** | **`counts` is required and verified; a mismatch is a 400** | it is the only integrity check the format affords, and a backup path without it cannot detect the truncated artifact (R-WI-4). |
| **S-WI-5** | **The item stream is open by `kind` on the way in as well as out** | symmetry with WX-11(e) is what makes a later family additive **on both halves at once**; a consumer that refuses an unknown kind would fork the format. |
| **S-WI-6** | **The body is `payload`-shaped and the paging members are accepted and ignored** | so an export body is postable as it is and a multi-page one is assembled by concatenating `items`; no new head keys are invented. |
| **S-WI-7** | **`dryRun` is in v1** | the batch's precedent (§14.10 clause 6) and the fact that a preview's ids are real (WI-3), so it is more informative than the batch's. A destructive whole-wiki write with no preview would be indefensible. |
| **S-WI-8** | **The importer is not stored; the artifact's attribution is** | WI-15: the engine records, never arbitrates (`gnosis.md` §4.6), and adding a caller field to `:Change` is a `/changes` schema change (SP-WI-3). |
| **S-WI-9** | **No provider call, no embedding, no re-embed in this unit** | N-WI-9: a restore that needs a provider fails when the provider is missing (FS-13), which is the state a disaster recovery is most likely in. |
| **S-WI-10** | **A `PUBLISHED` restored document may carry an unresolved reference, and the response says which** | D-WI-2's recommendation; the alternative makes the wikis that need recovery most the ones that cannot be recovered. |
| **S-WI-11** | **The request's `payload` is the export's body, verbatim, plus `caller`/`authorship`/`dryRun?`** | H-2: a re-nested request would make "the export's consumer is the import's producer" false, and would put a restructuring step (and its silent-drop risk) between an artifact and its restore. |
| **S-WI-12** | **The id counter is raised with a monotone maximum; its suffix is bounded** | B-2/H-1: an assignment can lower a store's counter and re-issue a burned id; an unbounded suffix makes the guarantee unstateable (and `i64::MAX` un-incrementable). |
| **S-WI-13** | **Edge states are derived once, after the whole wiki is written; the lexical sidecar after the commit** | H-3/M-6: per-document derivation judges a forward reference against an incomplete wiki, and a "derived write inside the transaction" is not how the store's own one multi-record write works. |

### 8.3 Future speculative features (the reversible additions)

**Recorded as speculative, not as open decisions.** Each is **additive**: it adds a
member, an item kind or a mode, and **none changes an existing clause, key or item
kind**. None is scoped, priced or promised here.

| # | feature | what would be added | why it is additive |
| --- | --- | --- | --- |
| **SP-WI-1** | **Instances, settings, rules and waivers as item kinds** | new `kind`s in the export's item stream (`instance`, `settings`, `rule`, `waiver`) and their import handling — the export work `D-EX-6` priced, plus the settings/rules records `WX-6`/R-WI-9 leave out | the item stream is **open by `kind`** on **both** halves (S-WI-5), so an unknown kind is skipped and named today; a later producer makes it meaningful with no breaking change. **This is where a restored wiki gets its annotations and its compilation settings back** — for the annotations, **only after `ONTOLOGY-WIKI-SCOPED` lands** (§8.4), because a wiki-scoped ontology is what makes "this wiki's definitions" a thing the export can carry. |
| **SP-WI-2** | **A remap `id_mode` for a warm-store mirror pull** | `payload.id_mode: "remap"` plus a bijection over document ids, a rewrite of every internal reference, and the mapping in the response (never in the store) | it is **additive to the body** (a new member with a default) and it changes no existing clause; it is a different **mode**, and D-WI-1 preserves the default. |
| **SP-WI-3** | **Storing the importer, or marking an imported approval** | a caller/`authorship` on the import's rows or on an import record, or an `imported` member on the attestation block so a reader can tell a restored approval from a local one | each adds a field or a member; none changes a count, kind or clause of this contract. Until it lands, the shell's audit is the record (S-WI-8) and a restored approval is inert (WI-10). |
| **SP-WI-4** | **A paged or streamed upload with a staging surface** | a session/staging state and a second route to poll it, or an SSE frame family for the body | the **content** is unchanged (the same items), so it is an additive transport — parked for the day a wiki is too large for one body (A-WI-3/A-WI-4, D-WI-9's option C), never refused in principle. |
| **SP-WI-5** | **A container (zip/tar + manifest + checksum) as the artifact** | a wrapper format with a manifest and a checksum, produced by the consumer or by a later route | it wraps the pages; it changes nothing in the item bodies. It is the fix for R-WI-4's "cannot catch a corrupted body", and it is the export's A-EX-8 parked with it. |

**What is *not* in this list, and why:** D-WI-1's remap *as the default*, D-WI-3's
per-document cursor, D-WI-6's replay through the public routes, **D-WI-4's inert
record and its refuse-the-document alternative** (both superseded by the 2026-12-23
ruling, which reconstructs the approval), and D-WI-9's options **B and C**, are
**refused**, not speculative, because each one changes **what a restored wiki is** —
its identity, its atomicity, its gates or its audit record — so re-opening one is a
new gate-1 review, not an additive feature.

### 8.4 Decisions recorded beyond the nine

**Two things belong here**, because the rulings produced them and neither is one of the
nine: the **operational rule** the `D-WI-4` ruling turns on, given its own id so a later
unit can cite it without paraphrasing a decision, and **a new architectural decision**
that is emphatically **not** the import's to implement.

#### `D-WI-RECONSTRUCT` — the approval's reconstruction rule (**DECIDED 2026-12-23**)

**The rule, stated so it can be implemented and tested without interpretation.** For a
fact `f` in artifact `A` whose wiki id is `w`, let `C(f)` be `f`'s citation set **and**
`f`'s own home coordinate, and let `D` be the set of documents `d` in `A` such that

1. `d` is one of `A`'s document items (so it exists after the restore);
2. `d.attests_wiki == w` **and** `d.attests_fact == f.fact_key` (the binding names **this**
   wiki and **this** fact); and
3. `d` is named by some member of `C(f)` — i.e. the approval **is** a cited source of the
   fact, exactly as the ruling's premise says.

**If `|D| == 1`,** the import writes that document's ten `attests_*` fields
**verbatim**, and `f`'s read serves the same `attestation` block the source did.
**If `|D| == 0` or `|D| > 1`,** no binding is written for `f`, and `f` appears in
`state_report` with `attestation: "not-bound"` (WI-10). **The predicate is a function of
the artifact alone** — it needs no live query, no event and no clock — and it is
**self-consistency, not provenance**: passing it proves the record agrees with the fact's
grounding, never that an `approveFact` operation ran. **The event chain is not
reproduced** in either case, and a future marker that distinguishes a restored approval
from a local one is **SP-WI-3**.

#### `ONTOLOGY-WIKI-SCOPED` — custom ontologies are **wiki-scoped** (**DECIDED IN PRINCIPLE 2026-12-23; its own gate-1 proposal is required**)

**The ruling.** The user's words: *"Ontologies should be wiki-specific anyway."* **One
engine store may hold many wikis; each wiki owns its own ontology** — its type, property
and constraint declarations, its tombstones, its version log, its migration record and
its `registrySchemaVersion` — where the engine holds **one global registry per store**
today (`ontology-surface-spec.md`'s Q2; the single `:Meta` registry node created in
`init_schema`, `src/relate/mod.rs:272`). **This supersedes the store-global assumption
wherever it is written**, and it is **not implemented by this contract**: it is a
contract change of its own, it needs its own gate-1 review (a proposal, an adversarial
pass, a census re-derivation), and **no code may follow from this paragraph alone**.

**The affected surfaces, named so the proposal cannot be under-scoped:**

1. **The registry key** — store → wiki. The registry's identity becomes `(wiki, …)`;
   the single `:Meta` node becomes one per wiki (or one node keyed by wiki), and
   `ontology_registry()` (`store.rs:1405`) stops being a store-wide read.
2. **Type / property / constraint identity and uniqueness** — a name is unique **per
   wiki**, and every declaration, lookup, tombstone and conflict becomes a `(wiki, name)`
   question. The reserved-name and reserved-token sets (§1.1/§1.6 of the ontology spec)
   stay **store-wide**, because they protect the *schema*, not a wiki's vocabulary.
3. **The migration path for existing stores** — `registrySchemaVersion` and the
   `labelScope` migration machinery become **per-wiki**; a store-wide migration must
   **fan out** to every wiki, and an existing store's single registry has to be
   **assigned** to a wiki (or copied to all) by a recorded rule — a data-migration
   decision with its own evidence, not a default.
4. **The annotation labels** — `Ont_node_<type>`/`Ont_rel_<type>` are **store-global**
   today (`ontology-surface-spec.md` §1.4/§6.4). Either the label gains a wiki term or
   the annotation carries one; **either is a record-format change**, and the
   `validate_ontology_registry` sweep must follow it.
5. **The `should have` `appliesTo.type` resolution** — a rule's type reference must
   resolve **in the rule's wiki**; today it resolves in the one registry, so a rule and
   its type cannot disagree. A wiki-scoped registry makes "unknown type" a real state
   the completeness view must handle.
6. **The settings record's `schemaId` semantics** — `(wikiId, settingKey)` ownership is
   already wiki-scoped (`WIKI-COMPILATION-SETTINGS`, D-5); whether a **`schemaId` itself**
   is wiki-scoped (the same id meaning different things in two wikis) is **the
   proposal's question**, and the settings record's 409 semantics move with the answer.
7. **Every census site that counts registry rows** — `GET /ontology`'s counts and
   status projection, the ontology conformance/property targets, the seven
   `INIT_CONSTRAINTS` guard (unchanged in *content*, but its *scope* sentence changes),
   and **the export's `ontology` summary** (`WX-5(v)`), which is **store-scoped metadata
   today** and would become a per-wiki block.

**What it does to the import (and why v1 is unchanged).** Annotations become
**restorable in principle**, but only once **(a)** the ontology is wiki-scoped **and**
**(b)** the export carries the wiki's ontology **definitions and instances**. Neither
holds today: `D-EX-5` exports a **summary only** and `D-EX-6` puts **instances out**. So
**v1 keeps "annotations not restored"** (WI-9), and the dependency is recorded with two
follow-ups: **SP-WI-1** (the item kinds that carry definitions + instances) and **the
`ONTOLOGY-WIKI-SCOPED` proposal itself**.

**What it does to the export — `D-EX-5` and `D-EX-6` are REOPENED.** Both were decided
on the store-global assumption, and under `ONTOLOGY-WIKI-SCOPED` the export must
**eventually** carry a **wiki-scoped ontology block (definitions + instances)**; the
summary-only and instances-out choices become a **dated record**, not the target state.
The note is recorded on `docs/specs/wiki-export-review.md` (the merged proposal), and
**it changes no export clause id and no census figure** — it is the same
"approved-and-unimplemented proposal is amendable by a dated note" discipline the export
review itself used for its ordering decisions.

---


## 9. Test-shape plan

*This branch owes no test (`PBT-GATE-MANDATORY`'s docs-only exemption;
`engine-wire-contract.md` §14.1's precedent). The authorised unit owes the cells
below, derived from §3–§6 **alone** — a TestWriter must not read §7's rationale.*
**Namespace:** `T-WI-n` and `P-WI-n`, chosen because **`P-IM-nn` is the AUTH
register's namespace** (`P-IM-44`…`P-IM-48`) and a property row named `P-IM-*` would
collide with a cap row in exactly the way the export review's §5.2 warns about.
**Six cells were appended in revision 2** (`T-WI-23…28`) and **none was renumbered**;
each new cell's reading order is named in its row.

### 9.1 Red-first cells (behavioural, one clause each)

| # | cell | asserts |
| --- | --- | --- |
| **T-WI-1** | route and position (WI-1) | `route_bijection()` row **46** is exactly `("POST /wikis/:id/import", <its own handler>)`; row **45** is still the export and 42–44 the settings rows; the path is **not** in `TWO_VERB_PATHS` (`[&str; 7]`); the live `router()` carries one `.route(` for it; `GET /wikis/:id/import` is **405**; rows 1–45 byte-identical to their pre-unit values |
| **T-WI-2** | the minimal round-trip (WI-2, WI-5, WI-7; G1/G2) | an artifact of one document (a graph with one `doc-head`, one `doc-end`, two nodes, one `NextSection`) and one fact restores into an empty store; `GET /wikis/:id` and `GET /documents/:id` return the artifact's ids, graph, title, tags, author, state and `created_at`/`updated_at`; `GET /wikis/:id/facts/:key` returns the artifact's value, citations, home and `authorship`; the document's `revision` is **0**; a re-export's **content projection** equals the artifact's |
| **T-WI-3** | the preconditions (WI-2) | an existing `:id` ⇒ **409 `conflict`**, nothing written; **an id that exists in another wiki** (`doc-1` minted by a sibling wiki) ⇒ **409 naming the id** (M-3); `payload.wiki_id` ≠ `:id`, and `payload.wiki.wiki_id` ≠ `:id` ⇒ **400 `validation_error`** naming all three; a document whose `wiki_id` ≠ `:id` ⇒ the same 400; a **wiki name** that is empty or 101 chars ⇒ **400** naming the field (L-4) |
| **T-WI-4** | identity and the counter (WI-3, INV-WI-2) | after importing an artifact whose ids are `wiki-7`/`doc-9`/`doc-10`, `createDocument` on the same wiki allocates **above** `doc-10`, and a second import of an artifact containing an existing `doc_id` is **409**; a store that already holds `doc-9` refuses, with nothing written; **and** an imported `doc-0` lands (the allocator's first id is legal) |
| **T-WI-5** | revision and tokens (WI-5, INV-WI-3) | a source document at `revision: 7` lands at **0**; there is **no** `update_document` row for it in the feed; the response's `source.revision_max` is 7 and `derived.revision` is 0; a fact's `last_seq` equals its import row's `seq` (an `updateFact` with `precondition` = that seq succeeds; with `"0"` is 400) |
| **T-WI-6** | state as an initial condition (WI-6, D-WI-2) | three documents at `Draft`/`Published`/`Archived` land with exactly those states and `revision: 0`, with **no** transition row and **no** `updated_at` move; a `Published` document whose restored `link` target is absent lands `Published` **and** appears in `state_report` with `unresolved: 1`, while a `Published` document with live references does **not** appear; the report is **not** readable from any later route (it is not stored), while `GET /wikis/:id/edges` shows the `BROKEN` row (M-4) |
| **T-WI-7** | `ARCHIVED` is terminal after import (WI-6) | a restored `Archived` document refuses `publish` with **409 `invalid_state`**; a restored `Published` document accepts `unpublish` and then refuses `publish` while its restored reference is broken (**422 `unresolved_reference`**) |
| **T-WI-8** | facts: home, grounding, duplicates (WI-7, INV-WI-4) | a fact whose home document/node is not in the artifact — the fact's own virtual `fact-<key>` home excepted, I1c ⇒ **400**; an empty citation set ⇒ **400**; two items with the same `(wiki, fact_key)` ⇒ **400** naming the key; a valid fact lands with its citation **order**, **home** (`document_id`/`node_id`) and `updated_at` preserved, and reads back identically (modulo `last_seq`, which is not in the view) |
| **T-WI-9** | cross-wiki citations (WI-8, D-WI-8) | (i) with the cited wiki **already restored**, a `cross_wiki: true` citation restores and reads `wiki_id` = the cited wiki, `cross_wiki: true`; (ii) with the cited wiki **absent**, the import is **400** naming the citation **and the missing wiki**, nothing written; (iii) the stored citation pair is never rewritten to the target's own wiki |
| **T-WI-10** | **the approval is reconstructed, or it is not (D-WI-4, WI-10, INV-WI-6)** | **(i) the self-consistent case:** an artifact carrying an attestation document (title/tags/graph + all ten `attests_*` fields) that **is** the fact's cited source — the fact's citation names it, its `attests_wiki`/`attests_fact` name this wiki and this fact key, and it is the only such document — restores with the binding **verbatim**: `GET /documents/:id` returns the `attests_*` fields, the fact's view carries the **same `attestation` block** as the source's, and `dropped.attestation_bindings` is **0**. **(ii) the three no-binding cases**, each restoring the document as ordinary and reporting the fact in `state_report` with `attestation: "not-bound"`: **(a)** the binding names **another** wiki or another fact key; **(b)** the binding document is **not** in the fact's citations or its home; **(c)** **two** candidate documents bind the same fact. In every no-binding case the fact's view has **no** block, and a raw-body scan for `attests_` over the **stored** document finds none. **(iii) the predicate is the artifact's alone** — the same artifact restores identically into a store that has never seen an `approveFact` (no live state, no event, no clock is consulted). |
| **T-WI-11** | derived fields (WI-11, INV-WI-5) | an artifact edge carrying `"state": "Resolved"` whose target is **absent** on the target lands with the store's own derivation (`BROKEN`), not `Resolved`; a restored document's nodes have **no** embedding — asserted while **another wiki in the same store holds an embedded document**, so the vector leg is demonstrably alive and the assertion is about *this wiki*, not an empty index (M-9); the lexical leg finds a restored document's title and a restored fact's key immediately after the commit |
| **T-WI-12** | artifact validation (WI-12, G5, R-WI-4) | `format: "other/1"` and `format_version: 2` ⇒ **400** naming the pair; `counts.documents: 3` with **two** document items ⇒ **400** naming both numbers (the truncated-artifact case); a document whose graph has **two** `doc-head` edges ⇒ **400**; a document with an **empty** graph ⇒ **200** (the legal create state); a body with `cursor`/`complete`/`limit`/`retry` present ⇒ accepted, members ignored |
| **T-WI-13** | the open kind (WI-12, S-WI-5) | an artifact whose items include `{"kind":"instance", …}` restores the documents and facts, **skips** the unknown item, and names the kind in `skipped.kinds`; the import never refuses the page for it |
| **T-WI-14** | atomicity, by a **validation** refusal at the last record (WI-4, INV-WI-1; M-9) | a five-record artifact whose **last** fact has an empty citation set (a validation refusal, **not** the `fail_next_commit` seam — that seam fences the engine at *commit* and never exercises the rollback path this cell is about) leaves **no** wiki, **no** document, **no** fact, **no** `/changes` row, **no** cursor/floor move, **no** counter move and **no** retention trim; a retry with that record corrected then succeeds (**200**) |
| **T-WI-15** | `dryRun` (WI-13, S-WI-7) | `dryRun: true` returns the same `imported`/`state_report`/`skipped`/`dropped` body with `cursor: null`, and nothing persists (the wiki is 404 after it); the following real import returns the **same** body with a non-null `cursor` and `rows` |
| **T-WI-16** | the outcome set (WI-13, L-2) | a malformed F2 frame ⇒ **400 `invalid_envelope`** (top-level); a bad artifact ⇒ **400 `validation_error`** nested at **`payload.error`**; an existing wiki/id ⇒ **409 `conflict`** at `payload.error`; a fenced handle ⇒ **503 `persistence_unavailable`**; an undecodable item ⇒ **502 `engine_error`**; token-less ⇒ **401 `{code:"unauthenticated"}`** top-level; the §11 table still has **24** rows and `StoreError` still **24** variants (an enumerator assertion, not a grep); **and** the set is asserted as **four §11 rows + one decode code + two transport codes** — `invalid_envelope`, `unauthenticated` and the route's own `payload_too_large` — and a body **just over `IMPORT_BODY_MAX_BYTES`** is the `413` while a body **over 2 MiB but under the bound** is accepted (**`T-WI-29`**) |
| **T-WI-17** | the feed and the cursor (WI-14, H-6) | a fixture with **one pre-existing retained row** before the import: after importing 3 documents and 2 facts, `GET /changes` **replays from the floor** — the pre-existing row **and** the import's **six** rows (one `create_wiki`, three `create_document`, two `create_fact`), in write order, each with its own cursor; the response's `rows` is **6** and its `cursor` equals the last row's `seq`; `?since=<a value at or above the floor>` is **ignored** (the body still starts at the floor); `?since=0` with a non-zero floor is **400 `resync_required`**; the closed `kind` set is still **21** |
| **T-WI-18** | the registry is untouched (WI-9, INV-WI-7) | `GET /ontology` before and after an import is **identical** (`version`, all four counts, `valid`, `errors`, the versions log); the import path contains **no** call to a declaration, a migration or `revalidate`; a `GET /ontology/instances` for every declared type returns nothing new |
| **T-WI-19** | no mutation on refusal, measured (INV-WI-1, P-WI-3; M-9) | for **each** refusal class — including a **validation refusal on the last record** of a many-record import, not the `fail_next_commit` seam — the full observable set (wikis, documents, facts, `/changes` length, `commit_epoch()`, `change_cursor()`, `retention_floor()`, the ontology block, the lexical hit list, the id counter) is unchanged |
| **T-WI-20** | attribution and the transport (WI-15, INV-WI-8) | a token-less request is **401**; a missing/malformed `caller` or `authorship` is **400 `invalid_envelope`**; the response echoes `payload.by.caller`/`by.authorship`; a document's `author` and a fact's `authorship` after a restore are the **artifact's** values, not the caller's, and no stored row (document, fact, `:Change`, wiki) carries the importing caller; the route is in the non-exempt AUTH set (a `route_bijection()`-driven probe, so a later exemption turns it red) |
| **T-WI-21** | the empty artifact (WI-2, WI-12) | `items: []` with `counts: {documents: 0, facts: 0}` restores a wiki with **no** documents (`200`, `imported.documents: 0`, `rows: 1`), and the empty wiki is a legal state (the export's own empty-wiki rule, `WX-5`) |
| **T-WI-22** | idempotence and retry (INV-WI-9) | a second import of the same artifact into the same store ⇒ **409 `conflict`** with nothing written (the first restore is byte-identical before and after); a retry after a **failed** import ⇒ **200** with the same result as the first success would have had |
| **T-WI-23** | **the counter never decreases, and the suffix is bounded (NEW — B-2/H-1; reads beside T-WI-4)** | a store that has issued and then **deleted** three documents (`m.next == 3`, ids free) imports an artifact carrying `doc-0` and `doc-1`: the import is **200**, `doc-0`/`doc-1` land, `m.next` is **still ≥ 3** (**not** reset to 2), and the next `createDocument` is **`doc-3`** — never a re-issued `doc-2`; after a **reopen** the counter is still ≥ 3; **and** an artifact whose id is `doc-9223372036854775807` (`i64::MAX`) is **400 naming the id**, with nothing written (H-1) |
| **T-WI-24** | **the forward reference (NEW — H-3; reads beside T-WI-11)** | a wiki where `doc-2` carries a `link` edge to `doc-10`, and the export's string order puts **`doc-10` before `doc-2`** (`"doc-10" < "doc-2"`): the restored edge is **`Resolved`**, not `Broken`; the same artifact with the edge's own `"state"` forged to `"Resolved"` over an **absent** target is still stored as the store's derivation (`Broken`) — the two halves together prove the state is derived **once, at the end**, and never copied |
| **T-WI-25** | **a real export body is postable (NEW — H-2; reads beside T-WI-2/T-WI-12)** | take a **single-page** body produced by `GET /wikis/:id/export` for a seeded wiki, add exactly `caller`, `authorship` and (optionally) `dryRun` inside the existing object, post it as `payload` — **200**, and the item-by-item round-trip of T-WI-2 holds. A companion assertion: the body's `limit`/`cursor`/`complete`/`retry` are **accepted and ignored** (a body carrying `complete: false` still imports the whole artifact if `counts` agrees), which is what makes "send the export body, add three members, delete nothing" literally true |
| **T-WI-26** | **the wrong-wiki citation (NEW — M-5; reads beside T-WI-9)** | an artifact whose fact cites `doc-4` **with `wiki_id` naming this wiki** while `doc-4` is stored in **another** wiki ⇒ **400** naming the citation **and both wikis**, nothing written; and the mirror case — a citation marked `cross_wiki: true` whose document is stored in **this** wiki ⇒ the same 400. A control: the same fact with both cells agreeing restores normally |
| **T-WI-27** | **the caller's item order is not relied on (NEW — M-9; reads beside T-WI-8)** | an artifact whose `items` array lists a **fact before the document that homes it**, and a `link` edge before its target document, restores successfully: the fact's home resolves, the edge derives `Resolved`, and the result is **byte-identical** (on the content projection) to the same artifact in the export's own order. This is the cell that pins WI-12's "documents are written before facts whatever order the array is in" |
| **T-WI-28** | **read-after-import (NEW — M-4/M-9; reads beside T-WI-6)** | after a restore that carried one `Published`, one `Archived` and one `Draft` document, **`GET /documents/:id`** reports each state and `revision: 0`, and **`GET /wikis/:id/edges`** reports the stored `state` of every restored reference edge — the two places a later reader actually has, since `state_report` is ephemeral and there is **no `/consistency` route**. A companion negative: no route serves the import's `state_report` after the response |
| **T-WI-29** | **the route's own byte bound (NEW — D-WI-9 = A; reads beside T-WI-16)** | a body of **just over 2 MiB** (the framework's default, and **over it**) is **accepted** (`200`) on this route — proving the route-scoped limit is really raised — while a body **over `IMPORT_BODY_MAX_BYTES`** (64 MiB) is the route's own **`413 {code:\"payload_too_large\"}`**, JSON, **top-level**, present **before** any parsing (an unparseable 64 MiB+ body gets the 413, not a `validation_error`); no other route's limit moved (a 3 MiB body on `POST /documents` is still the framework's plain-text 413), and the §11 table and `StoreError` stay **24 / 24**. |
| **T-WI-30** | **the `should have` fiat exclusion survives a restore (NEW — the D-WI-4 ruling; reads beside T-WI-10)** | a wiki whose fact is **correctly incomplete** on the source — its `should have 3` rule is *not* satisfied, because the approved fact has **2** independent citing documents and its third citation is the attestation document that the fiat exclusion **subtracts** — is exported and restored: with the binding reconstructed, **`GET /wikis/:id/incomplete` still reports the fact as pending** (measured **2**, exactly as the source did), and a control wiki whose fact has **3** genuine citations reports it complete. **This is the test the ruling implies:** the exclusion is computed from the stored `attests_wiki`/`attests_fact` binding, so a restore that reproduces the binding reproduces the exclusion — and a cell that restores *without* the binding shows the flip (measured 3, complete) as the counter-example in the same test. |

### 9.2 The property layer (five rows; the shape `PBT-GATE-MANDATORY` wants)

| row | property | why it is the right one |
| --- | --- | --- |
| **P-WI-1** | **identity and counter monotonicity** — for any artifact, any pre-existing store state and any pre-import counter `p`: after a successful import every id is the artifact's, `Meta{name:"id"}` is **`≥ max(p, maxSuffix+1)`** (**it never decreases**, B-2), a subsequent allocation never produces an imported **or a burned** id, and for any *refused* import no counter moved | INV-WI-2 cannot be established by one example: the collision class is a function of the store's prior history and the artifact's id set, which a generator can vary independently — and the **lowering** bug is invisible to any fixture whose counter happens to be below the artifact's maximum (which is why T-WI-23 exists beside it) |
| **P-WI-2** | **round-trip content equality** — for any wiki the generator builds from the landed write routes, `export → import (empty store) → export` yields an item set equal on the **content projection** (§10.1) and differing only on the declared volatile set (`revision`, `watermark`, edge `state`, attestation blocks, `last_seq`); and the document set is never a strict subset | G1/G3/INV-WI-3; a single fixture cannot rule out a field class the projection forgot, and the *definition* of the projection is the thing to falsify |
| **P-WI-3** | **atomic refusal** — for any malformed artifact (a shape, count, id, key, graph, citation or wiki-agreement violation), the store's entire observable set is bit-identical to its pre-request state | INV-WI-1; the unit's whole safety argument rests on it, and the failure mode (a partial wiki) is invisible to a happy-path fixture |
| **P-WI-4** | **grounding** — for any artifact, every restored fact's citation list is exactly the artifact's (same members, same order, same dedup, same **home**), every intra-wiki citation resolves into a document of the artifact's wiki, and every cross-wiki citation resolves into the wiki it names; no citation is dropped, added, re-pointed or re-homed | WI-7/WI-8/M-5; a "helpful" restore that drops an unresolvable citation is a value change, and a generator that builds facts with mixed intra- and cross-wiki citations (and a spliced one) finds it |
| **P-WI-5** | **derived/stored discipline** — no imported edge `state`, `last_seq`, embedding, annotation or registry entry is ever written verbatim; every field in INV-WI-5's *stored* list (including node and edge **order** and a fact's **home**) is restored exactly; and every derived edge state equals the store's own derivation over the **completed** wiki | INV-WI-5/INV-WI-7; the two lists are the contract, and the two failures a reviewer cannot see by reading a diff are a field that quietly moved from one list to the other, and a state derived against a half-written wiki |

**Determinism of the fixtures:** fixed ids in the artifact (the ids are the input, so
this is natural), a fixed item order **and a deliberately different one for
T-WI-27**, no clock dependence **except** through the store's own `updated_at` on a
document created by the fixture (the restore overwrites it with the artifact's, so
the cell must assert the artifact's value, not "now"), and the **`counts`** field
built from the item list so a generator cannot produce a self-inconsistent artifact
by accident.

**Caps:** each row carries its own `≤ 100` case budget; a register sketch that fits
the standing `Σ caps ≤ 400` is `[60, 70, 70, 60, 60] = 320` — **the typed register
lands with the unit** (`PBT-GATE-MANDATORY` artifact #1; `P-WI-n` is a free id
namespace in this repo) and the audit follows it.

### 9.3 Obligations the unit owes beyond the cells

- **A bench** (U-WI-2/R-WI-2): a 500-document, 2 000-fact import, wall time and
  spread, plus the transaction's row count and the retention floor's move —
  recorded, so a later "the import is slow" or "the import resets my cursor" claim
  has a number to argue with.
- **A live-battery row** (**`R-L12`**, the next free id after the export's `R-L11`):
  a live import of a seeded wiki's artifact against the booted server over real
  HTTP with the Bearer token, a byte comparison of the pre-import artifact against
  the re-export's content projection, and a `dryRun` followed by the real call.
- **The `P-1` correction — MADE in this pass, not owed** (§7.1 R-WI-13, D-WI-9 =
  A): `docs/defects.md`'s `P-1` claimed that no per-route or per-server cap and no
  over-cap fail-state exist; **the per-server cap is axum's 2 MiB default and its 413
  is real**. The row is corrected here, states the transport bound exactly (2 MiB by
  default; this route raises its own to 64 MiB with a classified refusal), and keeps
  its conclusion: **there is still no *content* bound** anywhere.
- **A `docs/HANDOFF.md` notice** (R-WI-7/R-WI-9): the consumer-facing statement that
  an import restores **state, not history**; that a restored wiki has no
  annotations, no compilation settings, no rules/waivers and no vector leg; that an
  imported approval's binding is **reconstructed when the artifact is self-consistent**
  and absent otherwise — in which case the fact may read *more complete* than its
  source; and that the source artifact is the audit record.
- **The `§14.15` consumer appendix** (Appendix C, drafted here) plus **the one-clause
  export obligation** (Appendix D), landing **with** the unit.
- **The recovery procedure** (§10.2) copied into the user guide set, since it is
  the only place the *order* of a multi-wiki restore is written down.

---

## 10. Round-trip, recovery, and what is genuinely unrecoverable

### 10.1 What `export → import → export` must guarantee, and what it cannot

**The guarantee is a *content projection*, defined here so a test can assert it.**
After restoring artifact `A` into an empty store and re-exporting the same wiki as
`A′`, the two must agree **exactly** on:

- the **document set** (`document_id`, `wiki_id`), the **node set** (ids, `kind`,
  `value`, `fact_key`, `target`) **in their order**, and the **edge set** (source,
  target, `kind`, `cross_wiki`, `relation_type`) **in their order** — including
  every `doc-head`/`doc-end`/`NextSection` endpoint, unchanged;
- each document's **`title`, `tags`, `author`, `state`, `created_at`,
  `updated_at`**;
- the **fact set**: `(wiki_id, fact_key)`, `value`, the citation list in order,
  the **home** (`document_id`/`node_id` — which may be the virtual `fact-<key>`
  coordinate the engine itself mints, I1c) and **`updated_at`**, and `authorship`;
- the **`counts`** (`documents`, `facts`) of the wiki.

**REVISION 5 (stage 3, 2026-12-24) — the guarantee now includes the ontology and the
instance rows.** The projection additionally reproduces, exactly:

- the **canonical declaration set** — the same keys, names, labels, properties, value
  types and kinds, compared **as a set** (declaration order is the block's; a set is what
  the clause claims);
- the block's **`version`** (from the block, never recomputed from `versions`),
  **`definitions`** (`"own"`/`"inherited"`, **recomputed** from the restored `forked`
  flags, never trusted), **`valid`**/**`errors`** (a self-consistent artifact restores a
  valid wiki) and the four **custom counts**;
- the **declaration log** — the same `version`, `op`, `entity`, `name`, `type`,
  `property`, `kind` and `at` per entry (the **content hash** is excluded: recomputed on
  the target, and spelled differently in the block and the read);
- the **instance rows** — `entity`, `type`, identity, `properties` and `wikiId`, in the
  pinned `(entity, type, documentId, nodeId|edgeKey)` order.

**It cannot guarantee, and must not be read as guaranteeing:**

| field | why it cannot round-trip |
| --- | --- |
| **`watermark`** | it is the **source store's** committed change sequence (`WX-3`/`WX-4`). The target's sequence counts the target's commits; the two spaces are unrelated, and the import echoes the artifact's as `source.watermark` only so a consumer can file them together. |
| **`revision`** | restored at **0** (WI-5). It counts committed changes the import did not replay; writing it would assert a history. The artifact's maximum travels as `source.revision_max`. |
| **`last_seq`** | regenerated as the import row's `seq` (WI-5). It is a **write token in the target's value space**, not content (`SHOULD-P1`), and a value that travelled would let a precondition match a row it never observed. |
| **edge `state`** | re-derived on the target, **once, over the completed wiki** (WI-11). It is the **exporter's** derivation at its watermark; a restore that copied it would assert liveness nobody checked — and where the two differ, the *restored* value is the truthful one. |
| **annotations / instance rows** | *(**REVISION 5, 2026-12-24**: **they round-trip** — stage 3 restores them from the `instance` items in the pinned order, and this row is the dated stage-1/2 record.)* not in the artifact (`D-EX-6`), not written by the import (WI-9). **They become restorable in principle under `ONTOLOGY-WIKI-SCOPED`** (§8.4), but only after that proposal lands **and** the export carries definitions + instances — so this stays a *cannot* for v1, with a named dependency rather than a silence. A re-export's `ontology` block is the **target's** registry summary, so it differs whenever the two stores' vocabularies differ — by design (`WX-5(v)` is store-scoped metadata, `INV-EX-9`), and **it is a block the ontology ruling will have to redesign**. |
| **the ontology body** | *(**REVISION 5, 2026-12-24**: **the block round-trips** — the restore writes the artifact's declarations, version and log; only an **inert** constraint and the recomputed hashes may differ, and the hashes are excluded by spelling.)* the export carries **counts + version + registry format only** (`D-EX-5`); there is no definitions/built-ins/validity/versions log to restore, and the import writes no registry state (WI-9). |
| **attestation blocks — and the completeness signal** | **it depends on one predicate, and the contract says which case you are in** (D-WI-4, WI-10). **When the artifact is self-consistent** (exactly one cited document binds this wiki and this fact key), the binding is restored **verbatim**, the fact's `attestation` block round-trips **exactly**, and the `should have` fiat exclusion keeps working — the completeness signal is the source's. **When it is not**, no binding is written, the block is **absent**, the attestation document is ordinary grounding, and a fact that was correctly incomplete can read **complete** (H-5) — the one round-trip difference that is not merely informational, and the one `state_report` names per fact. |
| **cross-wiki citation cells** | they round-trip **iff the cited wiki is restored too** and the citation's named wiki agrees with the stored one (WI-8/M-5). If either fails the import refuses rather than landing a mislabel. |
| **embeddings, the vector leg** | derived, not exported, not imported (N-WI-9): empty until a re-embed pass. |
| **settings, rules, waivers** | not in the artifact at all (N-WI-6). |

**One read-side caveat the import inherits, stated so nobody reads it as a restore
bug** (Appendix D): a **fact citation** whose document is absent reads `wiki_id:
null, cross_wiki: false` — which means *"the cited document is not in this store"*,
**never** *"this citation is intra-wiki"*. The import's WI-8 prevents a restored
wiki from holding such a cell, but the projection rule is the read's and applies to
any store. **The edge half is not affected:** `Edge.cross_wiki` is a **stored**
field (`src/store/mod.rs:178`), so an edge's marking is exact everywhere.

**Determinism, and its use.** The export is deterministic for an unchanged wiki
**and** registry (`INV-EX-3`), so the content projection is a stable comparator: a
consumer can restore into a scratch store, re-export, and diff the projection to
prove the restore. That is the **verification story** (§10.2 step 7) and the reason
D-WI-1's preserve answer matters — a remap mode would make every id differ and the
diff unusable.

### 10.2 The recovery story, step by step

**The situation.** A store is lost (disk, host, a refused `open`). What the user has
is a set of per-wiki artifacts, each produced by `GET /wikis/:id/export`, plus
whatever checkpoint copies survived.

1. **Stop writing.** No engine process, no second writer. (The single-writer
   posture is what makes every rule below hold; a live second writer invalidates
   WI-3's counter argument and the export's `WX-3` alike.)
2. **If the durable checkpoint survived, use it first.** `open` is
   recover-or-refuse (`durable-store-spec.md` §2.5) and it is the **only** path that
   restores **everything** — every wiki, the journal, the meta head, and the history.
   Import is **not** a replacement for it and is never the first choice when it is
   available and healthy.
3. **If it did not: boot an empty store, and expect the id precondition to be
   strict.** Import requires that **neither the wiki nor any id the artifact names
   exists** (WI-2) — and `Doc.doc_id` is **globally unique**, so "a store that
   already holds some wikis" is only safe **if none of them minted the artifact's
   ids**, which two aged stores routinely will (both start at `doc-0`). In practice:
   restore into a **fresh** store, or check the artifact's ids against the store
   first; a `409` naming a `doc_id` means a collision, not a corrupt artifact.
4. **Restore in citation-dependency order.** Wikis with no cross-wiki citations
   first; then the ones that cite them. A **400 naming a missing wiki** (WI-8) is the
   signal that a dependency is missing, not a corrupt artifact.
5. **Per wiki: assemble and check the artifact.** Concatenate the pages' **items**,
   keep the **first** page's head, and leave the paging members alone (they are
   ignored). Confirm `counts` matches what you assembled — if it does not, **a page
   is missing** (WI-12) and the artifact is incomplete; fetch it again from wherever
   it is stored. **Then add `caller`, `authorship` and (optionally) `dryRun`.**
6. **`POST /wikis/:id/import` — `dryRun: true` first.** Read `imported`,
   `state_report`, `skipped`, `dropped` and `source`. The preview's ids are the real
   ones, so a preview is a true rehearsal (WI-13/S-WI-7). Then post again with
   `dryRun: false`. **If the body is rejected with `413 payload_too_large`**, the
   artifact exceeds the route's **64 MiB** bound (`IMPORT_BODY_MAX_BYTES`, D-WI-9 = A)
   — there is no partial import and nothing to split: that wiki cannot be restored
   through this route until the bound is amended (a dated change) or a staged upload
   exists (SP-WI-4). **A plain-text 413 would mean the route's own limit was not in
   force** — that is a deployment defect, not an artifact one.
7. **Verify by re-exporting.** `GET /wikis/:id/export` and diff the **content
   projection** (§10.1) against the stored artifact. The expected differences are
   exactly the volatile set; anything else is a finding, not a tolerable drift. **Read
   `state_report` and, if it named a document, `GET /wikis/:id/edges`** — that is the
   durable trace, since the report itself is ephemeral (M-4).
8. **Re-apply what the artifact cannot carry.** In this order:
   **(a)** ~~declare any ontology types the wiki used (the registry is store-global and
   the import declared nothing, WI-9)~~ — **REVISION 5 (stage 3, 2026-12-24): the restore
   now declares the block's types/properties/constraints *and* creates the custom
   constraints, so there is nothing to re-declare**; **(b)** ~~re-assign the node-type
   annotations through `POST /ontology/instances`~~ — **the `instance` items are restored
   too, at the artifact's own identities**; **(c)** re-declare the wiki's compilation
   settings (`POST /wikis/:id/settings`) and any rules/waivers — none of which is in
   the artifact (N-WI-6, still in force); **(d)** re-run whatever embedding pass the
   deployment has, so the vector leg is no longer empty (N-WI-9).
9. **Accept what is gone.** The history is gone (§10.3). A restored wiki is the
   wiki's **state** at the artifact's watermark — no more — and **its completeness
   signal may read stronger than the source's** (H-5); the operator should say so in
   the incident record and keep the source artifacts as the audit trail.

**What an operator must not expect:** that import restores the store's journal (it
writes new rows), that it restores `revision` or timestamps of *edits* (only
`created_at`/`updated_at` of the document), that it restores an approval **as an
approval** (WI-10) or its completeness consequence (H-5), or that a wiki with
cross-wiki citations can go first (WI-8).

### 10.3 What is unrecoverable, stated once

1. **Document history** — the revision log (the store keeps the current revision
   only; `N-EX-8`).
2. **The event chain of an approval** — which op, which caller, which order
   (`WX-12(h)`); the record survives as text, the event does not (WI-10).
3. **Any change committed after the artifact was taken** — the artifact is a
   point-in-time copy at its watermark, not a continuous backup; changes between two
   artifacts taken at different times are recoverable only from an artifact taken
   after them.
4. **The store's own journal/change feed** for the lost window — import writes new
   rows; the old ones are gone with the store.
5. **Ontology instances and annotations**, the **registry body**, **rules and
   waivers**, and the **wiki's compilation settings** — ~~never in the artifact
   (N-WI-5/N-WI-6)~~. **REVISION 5 (stage 3, 2026-12-24): the ontology half is
   recoverable** — the `instance` items and the block's declarations/version/log
   restore — **except the enforced schema where a constraint was `inert`** (OW-15) and
   any identity the import must refuse as an orphan. What remains unrecoverable here is
   **rules, waivers and the settings record** (N-WI-6).
6. **Embeddings** — derived, never exported, and not re-derived by this unit.
7. **A restored fact's fiat standing — when the binding could not be
   reconstructed** (`D-WI-4`'s no-binding case): the block, the replaced coordinate and
   the reason as a stored field are absent, and the fact's place in the incomplete view
   moves (H-5); `approveFact` cannot repair it (N-WI-7). **When the artifact is
   self-consistent the record is reconstructed and this item does not apply** — what is
   unrecoverable in *both* cases is the **event** (which op, which caller, which order).
8. **Any wiki that was never exported** — which is why the export's own consumer
   obligation still stands: *a consumer that needs a copy keeps its copy*
   (`WX-11`, retention).

### 10.4 What the rulings change about what is recoverable

**Two of the "cannot"s became "can, under a stated predicate", one stayed with a named
dependency, and the transport limit became a decision.** Stated so a later reader does
not carry revision 2's list as the in-force one:

| signal | revision 2's answer | **in force (the rulings)** |
| --- | --- | --- |
| the fact's `attestation` block | dropped (inert record) | **restored verbatim when the artifact is self-consistent** (WI-10/`D-WI-RECONSTRUCT`); absent, and reported per fact, otherwise |
| the `should have` completeness signal | flipped in every restored wiki | **kept when the binding is restored** (T-WI-30); flips only in the no-binding case, which `state_report` names |
| annotations / instances | absent, with no path | **absent, with a named dependency**: `ONTOLOGY-WIKI-SCOPED` (its own gate-1) **and** an export that carries definitions + instances (`D-EX-5`/`D-EX-6` reopened) |
| the request's byte bound | the framework's 2 MiB, plain-text 413 | **64 MiB** (`IMPORT_BODY_MAX_BYTES`), this route only, with a classified **`413 payload_too_large`** (D-WI-9 = A) |

**What does *not* change, and is not a ruling away:** document history, `revision`,
`last_seq`, embeddings, the wiki's settings/rules/waivers, and the **event chain** of an
approval. A restore is still **state, not history** — the rulings moved *which pieces of
state* travel, not what a restore is.

---

## 11. Gate state

- **Gate 1: CLOSED — APPROVED 2026-12-23** *(the dated record: the unit has since landed
  in full — `WIKI-IMPORT` on 2026-12-24, and its stage-3 amendment as **REVISION 5**;
  the sentence below is what the closure said at the time)*. **All nine decisions are
  ruled** (§8.1):
  six as recommended (`D-WI-1`, `D-WI-2`, `D-WI-3`, `D-WI-6`, `D-WI-7`, `D-WI-8`), **one
  with a correction** (`D-WI-4`: the approval is **reconstructed**, not dropped), and
  **one deciding a new architectural question** (`D-WI-5`: custom ontologies are
  **wiki-scoped**, recorded as **`ONTOLOGY-WIKI-SCOPED`** — **decided in principle, its
  own gate-1 proposal required**, §8.4). **§3–§6 are the contract.** **No implementation
  is authorised by this closure**, and **nothing exists**: there is no route, no
  handler, no store accessor, no test and no `§14.15` appendix on any branch.
- **Stage 3 (REVISION 5) — LANDED 2026-12-24.** The import restores the artifact's
  ontology block and its `instance` items; the five superseded statements carry dated
  markers in place. The unit's cells are `tests/ontology_import.rs` (**19** — the
  stage-3 fourteen plus the five the **`OW-S3b`** fix pass added, 2026-12-24); the
  contract's consumer record is `engine-wire-contract.md` **§14.15 clause 9**.
- **`ONTOLOGY-WIKI-SCOPED` authorises nothing at all.** It is a **contract change that
  requires its own gate-1 review** (proposal, adversarial pass, census re-derivation)
  **before any code**; it is recorded here because the import's annotation gap depends
  on it, and it **reopens `D-EX-5`/`D-EX-6`** on the export (a dated note is on
  `docs/specs/wiki-export-review.md`).
- **B-1 is CLOSED — by the `D-WI-9` ruling, not by a clause.** The review's second
  blocker is, in substance, *"the request cannot carry a wiki"*: true under an unruled
  2 MiB cap with an unclassified plain-text 413, false once this route carries **its
  own** bound (`IMPORT_BODY_MAX_BYTES = 67_108_864`) and **classifies** the refusal. **No
  clause changed to close it**, and the revision-2 note that recorded it as
  *un-reproduced* is retired.
- **What the approval would *not* do:** it would **not** authorise a unit. The
  import unit needs its own go-ahead, exactly as the export unit did after `D-EX-7`
  closed gate 1 (`wiki-export-review.md` §10's load-bearing sentence).
- **The export's language does not change on this branch.** `WX-12`, `N-EX-1`,
  `§2.3` and `D-EX-7` say the artifact is **a portable copy, not a restorable
  backup**, and that whole-store restore from the durable checkpoint remains the
  only restore path. **Those sentences stay true, and stay in force, until this
  contract is ruled *and* an import unit lands and goes green.** This branch changes
  none of them — it prepares the document that will, when it lands.
- **What the import unit would owe:** the route row + handler; the restore path —
  the **explicit-id allocator** and the timestamps/state overrides (§1.3 item 3),
  the **counter raise** with its max and its bound (WI-3), the **born-at-0** write
  (WI-5), the **state report** (WI-6, now with the per-fact attestation term), the **fact
  writes with the wiki agreement** (WI-7/WI-8), the **binding's reconstruction** and its
  consistency predicate (WI-10, `D-WI-RECONSTRUCT`) and the **two-phase edge derivation
  plus the post-commit sidecar** (WI-11); WI-12's validation set; WI-13's outcome set,
  `dryRun` and `applied`; WI-14's rows, cursor and feed statement; **the ruled bound —
  `IMPORT_BODY_MAX_BYTES = 67_108_864` — and its `413 payload_too_large`**; the §5.2
  pinned-assertion list re-derived at red
  time **against the export unit's base** (rows **45 ⇒ 46**, paths **38 ⇒ 39**,
  registrations **39 ⇒ 40**, AUTH **44 ⇒ 45**, executed **283 ⇒ 287**, caps
  re-budgeted to stay **400** via `P-IM-47` `45 ⇒ 41`, plus the conformance target's
  `+2`, plus the **parsed `NON_EXEMPT_ROWS`** site); the §9 cells (including **`T-WI-30`**, the exclusion that must survive a restore); the `P-WI` register
  + executed layer + audit; the bench; `R-L12`; the **`P-1` correction** in
  `docs/defects.md`; the `HANDOFF` notice; the recovery procedure in the guide set;
  the **`§14.15`** appendix (Appendix C) **and** the one-clause export obligation
  (Appendix D).
- **What this document does *not* settle, and says so:** whether the restore path can
  reuse the transaction-aware helpers as-is (U-WI-1, with the allocator's factoring
  already named), the one-transaction cost with *n* rows (U-WI-2), the `CASE WHEN`
  counter form under the vendored relate (U-WI-3), the sidecar's crash behaviour
  (U-WI-4), the timestamp ordering (U-WI-6), and the export contract's revision on
  `main` (U-WI-7). **U-WI-5 is retired in place** (its question is answered by WI-6's
  out-of-scope ruling).
- **The census is unchanged and was verified, not re-derived:** `46 / 39 / 40 / 45`;
  `99 / 94 / 287 / 400`; fifteen terms summing `45`.

---

## Appendix A — the `docs/decisions.md` row (landed in this pass, **PENDING GATE 1**)

One row is added at the head of the Gnosis-local decisions table, **marked PENDING
GATE 1** so it cannot be read as in force. Its text, verbatim:

> | **`WIKI-IMPORT-APPROVED`** (per-wiki graph import/restore — **gate 1 CLOSED**) | 2026-12-23 | **APPROVED AT GATE 1 — the nine decisions below are IN FORCE, and no implementation is authorised by this row.** *(This row was `WIKI-IMPORT-PROPOSED` at revisions 1–2; the rename marks the closure and this sentence is the record of it.)* **The contract:** `docs/specs/wiki-import-review.md` **revision 4** — §3 clauses **WI-1…WI-15**, §5 census and the pinned assertion sites, §6 **INV-WI-1…9**, §8 the decisions (with §8.4's two recorded beyond the nine), §9 the cells, §10 round-trip/recovery. **The surface:** **one POST-only route**, `POST /wikis/:id/import` (**row 46**, appended after the export's row 45), in the **batch's frame** (`schemaVersion` + `idFormat` + a bespoke `payload`) with **no method token and no family**, whose **`payload` IS the artifact the export serves** — the export body **verbatim** (`format`, `format_version`, `wiki_id`, `wiki`, `watermark`, `counts`, `ontology?`, `items`) **plus exactly three members the export does not carry** (`caller`, `authorship`, `dryRun?`) — with the paging members accepted and ignored; it **reconstructs one whole wiki in one transaction, under the artifact's own ids, into a store that holds neither the wiki nor any id it names**. **THE RULINGS (2026-12-23), all nine:** **(D-WI-1)** preserve ids — `wiki_id`/`document_id`/`node_id`/`(wiki_id, fact_key)` unchanged; the store's `id` counter raised to `max(m.next, maxSuffix+1)` and **never lowered**; each imported suffix canonical and inside `0 ≤ N ≤ 2^63−2`; any collision **409** with nothing written. **(D-WI-2)** document state lands as an **initial condition** (no transition replayed); the response's **ephemeral** `state_report` carries the two reference terms **and, per fact, the attestation term**, the durable trace is `GET /wikis/:id/edges` (there is no `/consistency` route), and the **community term is out of scope** because communities are not exported. **(D-WI-3)** one transaction on the batch's plumbing — the three locks in the batch's fixed order (`change_lock` → `fact_home_lock` → `ontology_lock`), the change epoch loaded once with **N contiguous `seq`s** reserved, **one** retention trim after the last row — with **no cursor** and nothing written on a refusal. ***(D-WI-4) DECIDED WITH A CORRECTION — THE APPROVAL IS RECONSTRUCTED, NOT DROPPED.*** The attestation document travels (an ordinary `:Doc` carrying its `attests_*` fields, which the fact cites), and **the binding is restored verbatim iff, within the artifact, exactly one document that the fact cites — or homes at — carries `attests_wiki` = this wiki and `attests_fact` = this fact key**; otherwise **no binding is written** and the fact is reported (`attestation: "not-bound"`). The import is therefore a **second writer of the binding**, guarded by the artifact's own **binding ⇔ citation self-consistency**, and **the event chain is still not reproduced** (the record is the document, not the operation). `H-5`'s two consequences apply **only** to the no-binding case; with the binding restored the **`should have` fiat exclusion keeps working after a restore** (**T-WI-30**). ***(D-WI-5) DECIDED — AND IT CHANGES THE ONTOLOGY MODEL: custom ontologies are WIKI-SCOPED.*** Recorded as **`ONTOLOGY-WIKI-SCOPED`** — **decided in principle; its own gate-1 proposal is required before any code** — moving seven surfaces (§8.4): the registry key (store → wiki), type/property/constraint identity and uniqueness, the migration path and the `labelScope` fan-out, the annotation labels, the `should have` type resolution, the settings `schemaId` semantics, and every census site that counts registry rows (including the export's `ontology` block). **v1 still restores no annotations** — the artifact carries a store-scoped summary and no instances — and **`D-EX-5`/`D-EX-6` are REOPENED**, with a dated note on `docs/specs/wiki-export-review.md`. **(D-WI-6)** a store-level transactional path, priced as a **thin variant** of code that exists (`approveFact` already composes a born-at-0-with-a-graph document; the batch already owns the plumbing) — owed are the explicit-id allocator, the timestamp override, the state initial value and the fact's `updated_at`/cross-wiki policy. **(D-WI-7)** one POST, the export body plus three members. **(D-WI-8)** a `cross_wiki: true` citation must **resolve in the wiki it names** (or the import is a 400 naming the citation and both wikis), and an intra-wiki citation must resolve **into this wiki**. ***(D-WI-9) DECIDED — OPTION A.*** A route-scoped `DefaultBodyLimit` at **`IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB)** on this path **only**, and an over-limit body answered by the route's **own transport refusal `413 {code:"payload_too_large", message:…}`** — JSON, bare, **no §11 row, no `StoreError` variant, no `ENGINE_ENDPOINTS` row**; options **B and C are rejected**. **The assembly transform is unchanged** by the cap. **The outcome set:** **four §11 rows** (`validation_error` 400, `conflict` 409, `engine_error` 502, `persistence_unavailable` 503) **+ one decode code** (`invalid_envelope` 400) **+ two transport codes** (`unauthenticated` 401, `payload_too_large` 413) — **no new §11 code and no new `StoreError` variant**. **The rows:** one `create_wiki` + one `create_document` per document + one `create_fact` per fact (**`rows = 1 + documents + facts`**), each with its own contiguously reserved `seq`, **no new `kind`** (the closed set stays **21**); the response's `cursor` is the last row's `seq`, and **`GET /changes` replays from the retention floor** — `since` is only a resync guard, so the cursor is filed and the replay de-duplicated. **State vs history:** documents born at **`revision 0`** with their graph; facts' **`last_seq` regenerated**; edge **states derived once, after the whole wiki is written**; the lexical sidecar updated **after the commit** (`applied: true` naming the failed effect); **embeddings absent**; **settings, rules and waivers not in the artifact**. **Attribution:** `caller`/`authorship` are required and **echoed in the response, stored in no row**; the artifact's own `author`/`authorship` are restored; **the engine decides no policy**. **Census owed by the unit, unmoved:** rows 45 ⇒ **46**, paths 38 ⇒ **39**, registrations 39 ⇒ **40**, non-exempt AUTH 44 ⇒ **45**; executed **283 ⇒ 287**; caps stay **400** via `P-IM-47` **45 ⇒ 41**; the partition is **fifteen terms = 45**. **No implementation is authorised by this row:** the import unit needs **its own go-ahead**, and **`ONTOLOGY-WIKI-SCOPED` is a contract change requiring its own gate-1 review before any code**. **The export's "portable copy, not a restorable backup" language is unchanged by this row** — it changes only when an import unit lands green. **Revisit trigger:** the import unit's go-ahead; the `ONTOLOGY-WIKI-SCOPED` proposal; then the unit. |

## Appendix B — the `docs/pending.md` row (landed in this pass)
```markdown
## `WIKI-IMPORT` — **APPROVED AT GATE 1 — IMPLEMENTATION PENDING AUTHORISATION** (2026-12-23)
```

**Its body**, verbatim:

> **What this row is.** The per-wiki **import/restore** that `D-EX-7` made the required
> follow-up to the export, now **APPROVED AT GATE 1 (2026-12-23)**: the contract is
> `docs/specs/wiki-import-review.md` (**revision 4**), all **nine** decisions are ruled
> (§8.1), and **§3–§6 are the contract**. **Nothing is implemented** — no route, no
> handler, no store accessor, no test, no `engine-wire-contract.md` `§14.15` — and **no
> implementation is authorised by the approval**: the import unit needs its own go-ahead.
>
> **The surface.** `POST /wikis/:id/import` as **row 46** (POST-only; the export's row 45
> stays; one new path, one registration, one non-exempt AUTH row; the **batch's frame** —
> `schemaVersion` + `idFormat` + a bespoke `payload` — **no method token, no method
> family, no `ENGINE_ENDPOINTS` row**). **The `payload` is the artifact the export
> serves, verbatim** — `format`, `format_version`, `wiki_id`, `wiki`, `watermark`,
> **required `counts`**, optional `ontology`, `items` — **plus exactly three members the
> export does not carry** (`caller`, `authorship`, `dryRun?`); the paging members are
> accepted and **ignored**. One transaction, ids preserved, into a store that holds
> neither the wiki nor any id the artifact names. **The outcome set is four §11 rows +
> one decode code + two transport codes** (`invalid_envelope` 400, `unauthenticated` 401,
> `payload_too_large` 413) — **no new §11 code, no new `StoreError` variant** — and the
> route carries its own byte bound: **`IMPORT_BODY_MAX_BYTES = 67_108_864` (64 MiB)**, on
> this path only (D-WI-9 = A).
>
> **The rulings (2026-12-23).** **(D-WI-1)** preserve ids, the counter raised to
> `max(m.next, maxSuffix+1)` and **never lowered**, the suffix canonical and bounded,
> collision ⇒ 409. **(D-WI-2)** state as an **initial condition** with an **ephemeral**
> report (the durable trace is `GET /wikis/:id/edges`). **(D-WI-3)** one transaction on the
> batch's plumbing — three locks in order, the epoch reservation for N contiguous seqs,
> one trim after the last row — no cursor. **(D-WI-4) DECIDED WITH A CORRECTION: the
> approval is RECONSTRUCTED.** The attestation document travels, and the binding is
> restored **verbatim** iff, within the artifact, **exactly one** document that the fact
> cites (or homes at) carries `attests_wiki` = this wiki and `attests_fact` = this key;
> otherwise no binding is written and the fact is reported (`attestation: "not-bound"`).
> The import is a **second writer of the binding**, guarded by the artifact's own
> binding ⇔ citation self-consistency, and **the event chain is still not reproduced**;
> with the binding restored the `should have` exclusion keeps working (T-WI-30), and
> `H-5`'s two consequences apply only to the no-binding case. **(D-WI-5) DECIDED — AND IT
> CHANGES THE ONTOLOGY MODEL: custom ontologies are WIKI-SCOPED**, recorded as
> **`ONTOLOGY-WIKI-SCOPED`** (**decided in principle; its own gate-1 proposal required
> before any code**), moving the registry key, the declaration identities, the migration
> and `labelScope` machinery, the annotation labels, the `should have` type resolution,
> the settings `schemaId` semantics and every registry census site; **v1 still restores no
> annotations** (the artifact has a store-scoped summary and no instances) and
> **`D-EX-5`/`D-EX-6` are REOPENED** with a dated note on `docs/specs/wiki-export-review.md`.
> **(D-WI-6)** a store-level transactional path (thin variant). **(D-WI-7)** one POST, the
> export body + three members. **(D-WI-8)** a `cross_wiki: true` citation must **resolve in
> the wiki it names** or the import is a 400 naming both. **(D-WI-9)** a route-scoped 64 MiB
> limit plus the classified `413 payload_too_large`; B and C rejected.
>
> **What it restores, and what it cannot.** It restores **state**: documents with their
> graphs (in order), ids, titles, tags, authors, states and `created_at`/`updated_at`;
> facts with their keys, values, citation lists (in order), homes, `updated_at` and
> `authorship`; **and, when the artifact is self-consistent, the fiat approval's binding**,
> so the fact's `attestation` block and its place in the incomplete view survive. It does
> **not** restore **history**: a restored document sits at **`revision 0`**, a restored
> fact's **`last_seq` is regenerated** from its own row, **edge `state` and embeddings are
> re-derived**, **annotations/instances and the registry do not travel at all**, the
> **event chain of an approval** is not reproduced, and **the wiki's compilation settings,
> rules and waivers are not in the artifact** — the consumer re-applies them after a
> restore. **A fact whose binding could not be reconstructed** may then read *more
> complete* than its source, and `approveFact` cannot repair it: keep the source artifact
> as the audit record.
>
> **The recovery consequence, stated so nobody plans around the wrong path.** Import is
> **not** a replacement for the durable checkpoint: `open` = recover-or-refuse remains the
> **only** restore that brings back **everything**, including history, and it is the
> **first** step of the written recovery procedure (§10.2). Import is the path when the
> checkpoint is gone, and it has **two preconditions and an order** — the target store must
> not already hold the wiki **or any document id the artifact names** (`Doc.doc_id` is
> globally unique, so two aged stores both mint `doc-0`) — and wikis with no cross-wiki
> citations go first.
>
> **What this row does NOT authorise.** No implementation of the import; and **no
> implementation of `ONTOLOGY-WIKI-SCOPED` at all** — it is a contract change requiring
> its own gate-1 review (proposal, adversarial pass, census re-derivation) before any
> code.
>
> **The export's wording is unchanged by this row.** `WX-12`/`N-EX-1`/§2.3/D-EX-7's
> *"portable copy, not a restorable backup"* and *"whole-store restore from the durable
> checkpoint remains the only restore path"* **stay in force** until an import unit
> **lands green**.
>
> **Status:** **APPROVED AT GATE 1 (2026-12-23) — IMPLEMENTATION PENDING AUTHORISATION.**
> **Revisit trigger:** the import unit's go-ahead; the `ONTOLOGY-WIKI-SCOPED` proposal;
> then the unit.

## Appendix C — the consumer appendix, drafted for the unit (**not** landed in this pass)

*(**Drafted, NOT landed — it lands WITH the unit.** The number is **`§14.15`**: §14.14
is the export's, and a later unit that inserts between them renumbers with a dated
note — the number is not the contract (the export review's R-EX-8 discipline).
**`engine-wire-contract.md` is deliberately untouched by this commit.** Kept here so
the landing pass has nothing to invent.)*

> ### 14.15 Appendix — the per-wiki **import/restore** (`WIKI-IMPORT`, `POST /wikis/:id/import`, row 46)
>
> **Authority.** `docs/specs/wiki-import-review.md` §3 (clauses **WI-1…WI-15**), §5
> (census and the pinned assertion sites), §6 (invariants **INV-WI-1…9**), §8 (the
> owner's decisions), §9 (the test shape), §10 (round-trip and recovery). **Additive
> only:** one route row (**46**), **no §11 code**, **no `StoreError` variant**, **no
> `/changes` `kind`**, **no `ENGINE_ENDPOINTS` row**, **no batch method**, **no new
> golden vector**, and no clause of §14.1–§14.14 moves.
>
> **The wire shape, stated once.**
>
> ```
> POST /wikis/:id/import                                   (row 46, POST-only)
> { schemaVersion: 1, idFormat: "opaque-string-v1",
>   payload: {  // ← the export's body, verbatim …
>              format: "provident-graph/1", format_version: 1,
>              wiki_id, wiki: {wiki_id, name},     // both MUST equal :id
>              watermark: "<decimal>",             // provenance only
>              counts: {documents, facts},         // REQUIRED, verified
>              ontology?: {…},                     // echoed, never applied
>              items: [ {kind:"document", document:…}, {kind:"fact", fact:…} ],
>              limit?, cursor?, complete?, retry?, // accepted, IGNORED
>              // ← … plus the three members the export does not carry:
>              caller, authorship: {source, authority}, dryRun?: false } }
>
> → 200 { schemaVersion, idFormat, payload: {
>           imported: {wiki, documents, facts}, by: {caller, authorship},
>           skipped: {items, kinds}, derived: {edge_states, revision},
>           dropped: {attestation_bindings, annotations, instances},
>           source: {watermark, revision_max, ontology},
>           state_report: [ {document_id, state, unresolved} ],
>           rows: 1 + documents + facts, cursor: "<last row seq>",
>           valid: true, applied: true } }
> → 200 (post-commit derived step failed) { …, payload: { …, applied: true, failed } }
> → 200 (dryRun) { …, payload: { …, cursor: null, valid: true } }     (nothing written)
> → 4xx { schemaVersion, idFormat, payload: { error: {code, message} } }
>                          // validation_error / conflict / engine_error / persistence_unavailable
> → 400 top-level { code: "invalid_envelope", message }               // the frame's decode code
> → 401 top-level { code: "unauthenticated", message }                // transport
> → 413 top-level { code: "payload_too_large", message }              // body > 64 MiB (D-WI-9 = A)
> ```
>
> | # | clause | what the shell may rely on | cites |
> | --- | --- | --- | --- |
> | **1** | **THE ROUTE AND THE CENSUS** | row **46** (appended after the export's 45), POST-only, one new path (`38 ⇒ 39`), one registration (`39 ⇒ 40`), non-exempt AUTH `44 ⇒ 45`; `ENGINE_ENDPOINTS` **11**, the §11 map **24**, `StoreError` **24**, the closed `kind` set **21**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**, `registrySchemaVersion` **3** — all unmoved. `:id` is authoritative; `payload.wiki_id` and `payload.wiki.wiki_id` must both equal it. **The route carries its own byte bound** (**`IMPORT_BODY_MAX_BYTES = 67_108_864`**, 64 MiB, this path only) and refuses an over-limit body with the route's own **`413 payload_too_large`**. | review §5, D-WI-9 |
> | **2** | **WHAT YOU POST** | **the artifact itself**: the export body, unchanged, **plus** `caller`, `authorship` and (optionally) `dryRun`. Nothing is renamed or re-nested; the paging members are ignored. `counts` is required and verified; a mismatch is the truncated-artifact 400. | review WI-1/WI-12, §4.2; H-2 |
> | **3** | **THE PRECONDITIONS** | the wiki **must not exist**, **no id the artifact names may exist in the store** (`Doc.doc_id` is globally unique), and the wiki **name** must be non-empty and ≤ 100 chars. A collision is **409** with nothing written. **No merge, no append, no resume.** | review WI-2, M-3 |
> | **4** | **ATOMICITY** | the whole wiki lands in **one** transaction on the batch's plumbing; a refusal writes **nothing** (no wiki, document, fact, row, cursor/floor move, counter move, trim); a retry after a failure is clean, after a success a 409. | review WI-4, INV-WI-1 |
> | **5** | **IDENTITY** | the artifact's `wiki_id`/`document_id`/`node_id`/`(wiki_id, fact_key)` are the restored wiki's; the store's `id` counter is **raised, never lowered** (`max(m.next, maxSuffix+1)`); a suffix outside `0…2^63−2` is refused. **No reference is rewritten.** | review WI-3, INV-WI-2; B-2/H-1 |
> | **6** | **STATE, NOT HISTORY** | `revision` is **0** on every restored document; a fact's `last_seq` is its **own import row's** seq; the artifact's `revision` is echoed as `source.revision_max`; edge `state` is **derived once over the completed wiki**, embeddings are absent, and the lexical sidecar is updated **after** the commit (`applied: true` if it fails). | review WI-5/WI-11, INV-WI-3/INV-WI-5; H-3/M-6 |
> | **7** | **DOCUMENT STATE** | `Draft`/`Published`/`Archived` land **as the artifact records them**, with no transition replayed; the response's **ephemeral** `state_report` names every restored document whose **stored reference edges** the publish gate would refuse; the durable trace is **`GET /wikis/:id/edges`** (there is no `/consistency` route), and the community term is out of scope. `ARCHIVED` is terminal afterwards. | review WI-6, M-4 |
> | **8** | **FACTS** | `(wiki, fact_key)`, `value`, the citation list (order preserved), the **home** (the fact's virtual `fact-<key>` coordinate included, I1c) and `updated_at` and `authorship` are the artifact's; every citation resolves **into the wiki it names**; a `cross_wiki: true` citation must resolve **in the wiki it names** or the import is a **400 naming both** (restore that wiki first). | review WI-7/WI-8, M-5 |
> | **9** | **WHAT DOES NOT TRAVEL, AND WHAT IS RECONSTRUCTED** | no ontology declaration, migration, tombstone, annotation or instance row, no version bump, no revalidation (and, under `ONTOLOGY-WIKI-SCOPED`, that is a **dependency**, not a principle); no rule, waiver or **settings** record (none is in the artifact); **the fiat approval's binding IS restored** when the artifact is self-consistent — exactly one cited document binds this wiki and this fact key — and **not** otherwise, in which case the fact is reported and may read *more complete* than its source (**and the loss cannot be repaired**; keep the source artifact as the audit record). **The approval's event chain is never reproduced.** | review WI-9/WI-10, H-5, D-WI-4/D-WI-5 |
> | **10** | **THE ARTIFACT IS VALIDATED** | `format`/`format_version` pinned; the three wiki ids agree; `counts` **required and verified**; duplicate document ids / fact keys refused; the id suffix bounded; a non-empty graph must have **exactly one `doc-head` and one `doc-end`**; paging members ignored; an **unknown item `kind` is skipped and named**, never refused; the caller's **item order is not relied on**. | review WI-12 |
> | **11** | **THE FEED, THE CURSOR AND THE BOUNDARY** | the import writes **a `create_wiki` row plus one row per record**, each with its own seq (`rows = 1 + documents + facts`); **`GET /changes` replays from the retention floor** and `since` is only a resync guard, so **file the `cursor` and de-duplicate the replay** — there is no delta request; Bearer token required; `caller`/`authorship` **required** and **echoed, never stored**; `dryRun` previews with **real ids**; the engine records the **artifact's** attribution and **decides no** policy; an import restores **state, not history** and is **not** a replacement for the durable checkpoint. | review WI-13/WI-14/WI-15, §10; H-6/M-2 |

## Appendix D — the export-reader obligation owed **with** the unit (**not** a defect row)

**Revision 1 drafted this as an OPEN `docs/defects.md` row and that was wrong.** The
projection behaves exactly as written and documented, no test is red, and filing it
as a defect would put a correct behaviour in the defect register. **It is a consumer
obligation**, and it is owed to the **export's** appendix, not to the import's — so
this appendix carries the exact text the unit's landing pass adds, as **one clause**
to `engine-wire-contract.md` **§14.14**, and a cross-reference in §10.1:

> **Add to §14.14 (one clause, no numbering change to existing clauses):**
>
> **A CITATION'S `cross_wiki` IS ONLY MEANINGFUL WHEN `wiki_id` IS PRESENT.** A fact
> citation's cell is `{document_id, node_id, wiki_id, cross_wiki}`; when the cited
> document **is not in this store**, the projection reports **`wiki_id: null` and
> `cross_wiki: false`** (`src/facts/mod.rs:362-371`). A consumer **must** read that as
> *"the cited document is not in this store"* and **must not** read `cross_wiki:
> false` as *"this citation is intra-wiki"* — the two are different facts and only
> the first is true. **An edge is not affected:** `Edge.cross_wiki` is a **stored**
> field (`src/store/mod.rs:178`), written by the writer and read back verbatim, so an
> edge's cross-wiki marking is exact whether or not its target resolves.

**Why it lands with the import unit and not before:** it is the pass that touches
both files (the export appendix and this contract's WI-8), and it is the pass that
*needs* the distinction — WI-8's refusal rule exists because the read cannot express
"known external", and the export's own consumers need to know that before they branch
on the field.

**What is explicitly *not* claimed here:** that the projection is a defect (it is not),
that `cross_wiki: false` is wrong for a **present** document (it is right), or that the
edge surface has the same limitation (it does not — its flag is stored).
