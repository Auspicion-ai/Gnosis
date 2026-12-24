# Per-wiki graph export — gate-1 proposal review (docs-only)

*(Gate-1 proposal review (`AGENTS.md` §Process gates 1–2). **No code, no route, no
`src/`, no `tests/`, no commit of an implementation.** **Gate 1 is CLOSED —
APPROVED 2026-12-22** (REVISION 3, §0): §3–§6 are the **contract**, §8 records the
user's rulings, and **no implementation is authorised by this document** — the
export unit needs its own go-ahead, and **import is the next unit** after it.)*

## REVISION 6 — THE `ONTOLOGY-WIKI-SCOPED` STAGE-2 AMENDMENT (2026-12-24)

**What this revision is.** The ruling `ONTOLOGY-WIKI-SCOPED` (2026-12-23) reopened
this record's **`D-EX-5`**, **`D-EX-6`**, **`INV-EX-9`**, **`WX-3`** and
**`WX-11(b)`/`WX-11(d)`** on the store-global assumption in terms
(`ontology-wiki-scoped-review.md` §5.7). **Stage 1** landed the per-wiki
registry, the fork and the two reads; **stage 2** (this revision) lands the
export amendment and the `instance` item kind; **stage 3** (the import restore)
is the next unit and is **not** in force here.

**What moves, and what does not.**

| item | was | now (in force) |
| --- | --- | --- |
| **`D-EX-5`** | store-level summary: `version` + `registry_schema_version` + four counts only | **REOPENED → RESOLVED (superseded by OW-14):** the `ontology` block is **this wiki's** registry — `version`, `registry_schema_version`, `wiki_id`, `wiki_term`, `definitions`, `valid`, `errors`, the four declaration arrays and the four **custom** counts. **`versions` is carried** (bounded at 256), because OW-15 restores *the artifact's* log; omitting it would lose the op/`at`/content-hash history and make a post-import re-export differ in a field the contract says is restored. |
| **`D-EX-6`** | instances **out** of v1 | **REOPENED → RESOLVED (superseded by OW-14/OW-15):** the `instance` item kind is **in**. Each item is `{kind:"instance", entity, type, identity:{documentId,nodeId}\|{edgeKey}, properties, wikiId}` — the landed `GET /ontology/instances` item shape plus the row's `entity` and its wiki. It is ordered by `(entity, type, documentId, nodeId\|edgeKey)` after the document and fact families, in the **same** ordinal space. `counts` gains **`instances`**. |
| **`INV-EX-9`** | the block is **store-scoped metadata**, not a claim about this wiki's rows | **RESTATED:** the block is **this wiki's registry**, and its `version`/`counts` **are** a claim about this wiki's declarations (OW-14/INV-OW-9). It is still **not** a claim about the *enforced* schema (a constraint may be inert, §5.7) and is still served by the **non-revalidating** read. |
| **`WX-3`** | the pin is **one** committed token | **EXTENDED:** the pin is the **pair `(watermark, ontology_version)`**. `watermark` keeps its exact type and meaning; `ontology_version` is the wiki's registry version, a **number**, and the two are **equal inside one page** (the block's `version`). Two pages may be concatenated only if **both** match the first page's; **either** moving means **discard and restart**. **One named exception (OW-S2c/AR2-07):** the provenance write clears `forked`/`forked_at` (and may flip `definitions` `"inherited"`→`"own"`) with no version bump — the one block-visible write outside the token; see §6. |
| **`WX-11(b)`** | a page whose `watermark` differs means discard and restart | **EXTENDED to the pair** — the obligation is the check on **both** tokens. **The engine does not restart on `ontology_version` alone:** an annotation write moves no committed head, so the server cannot rewind a cursor on the version; the check is the **consumer's** (OW-14's chosen reading). |
| **`WX-11(d)`** | `counts` describes the wiki, and the ontology block is **outside** that claim | **CHANGED:** the block **joins** the claim (it is the wiki's), and `counts` gains `instances`. |
| **kind census** | 2 (`document`, `fact`) | **3** (`document`, `fact`, `instance`). `route_bijection()` stays **47** rows and the export stays **row 45** — **no route moves**. |
| **`valid`/`errors`** | absent (the summary had none) | carried from the **non-mutating** `validity_snapshot(wiki)`: the §6.4 sweep runs into a local value and **neither clears the dirty flag nor overwrites the cached list** (H-9/T-OW-50). |
| **spellings** | snake_case head, camelCase only inside embedded bodies | unchanged in principle; the block is snake_case **all the way down** — a property's **`value_type`**, not `valueType` — and the `instance` item keeps the read's camelCase island (`identity.documentId`, `wikiId`). |

**The second-token mechanism, stated because the contract left it implicit.** An
annotation write emits no `:Change` row and moves no head (`WX-3`'s N-1
narrowing), so the committed watermark cannot detect an annotation landing
between two pages. For the pair to work at all, the **per-wiki registry version
must move on an annotation write**. Stage 2 therefore advances the wiki record's
`version` by one on every applied annotation write, inside the same
transaction, **without appending a `versions` entry** (that log stays the
declaration log) and without changing a content hash. A declared version is
still bumped once per accepted declaration. The two facts a reader must not
conflate: **`version` is a content token over the wiki's ontology** (declarations
*and* annotations); **`versions` is the declaration history**. This is the one
place this amendment extends landed behaviour rather than only re-spelling it;
it is recorded here so `props_ontology`'s old "an instance write moved the
registry version" invariant is not rediscovered as a regression.

**The fix pass (`OW-S2b`, 2026-12-24) — the review's findings, applied.** The
independent review of stage 2 found one CRITICAL, two HIGH, eight MEDIUM and six
LOW; the code-facing ones are cleared here and the rest are recorded.

- **AR2-01 (CRITICAL) — the second token is now sandwiched.** The page reads
  `o1` **before** the instance content and `o2` **at the tail**, and
  `retry = w1 != w2 || o1 != o2 || torn` (bounded by
  `EXPORT_SNAPSHOT_ATTEMPTS`). An annotation (or declaration) committing inside
  the build moves `o2`; the page restarts rather than pairing stale `items` with
  the new token. The seam `force_export_ontology_move_for_test` stands where such
  a commit would; the cell `ow14_the_second_token_is_sandwiched…` asserts the
  retry, not a torn page. The engine still does **not** restart a cursor on the
  version alone.
- **AR2-06 (MEDIUM) — an instance write is a write even when unchanged.** The
  token-less no-op is a **declaration** rule (`T-OW-3`); an annotation re-assign
  commits and advances `version`. §14.14 clause 4 states it, and
  `ow14_an_idempotent_annotation_re_assign_still_moves_the_version` pins it.
- **AR2-08 (MEDIUM) — orphan annotations travel.** A row whose identity no
  longer exists is exported as an `instance` item; the block's non-mutating
  snapshot reports the wiki `valid:false` with the finding. The cell
  `ow15_an_orphan_annotation_travels_and_the_block_is_invalid` pins it; stage 3
  must refuse or re-point the row on the target.
- **AR2-03/AR2-04 (HIGH/MEDIUM) — the version/log split is now tested.** A cell
  declares three times, then writes two annotations, and asserts
  `version == 5`, `versions.len() == 3` and the tail (3) precedes the token; the
  block's `versions` is asserted to be the per-wiki read's, every entry to name
  the wiki, and a 260-declaration cell pins the 256 window. `wiki_export::wx5`
  restores the **exact** block key set (13 members, including `versions`).
- **AR2-09/AR2-10 (MEDIUM) — the costs are recorded, not hidden.** The instance
  family is materialised in full per page and the dirty validity sweep is
  whole-store; both are `docs/defects.md` rows (`EXPORT-INSTANCE-FAMILY-O-ANNOTATIONS`,
  `EXPORT-VALIDITY-WHOLE-STORE-SWEEP`) with owners and triggers.
- **AR2-12/AR2-15 (LOW) — recorded as stated properties.** The store-level
  `version` is the **max** of the per-wiki versions (OW-13), so a non-max wiki's
  annotation bump need not move it; and the store-level record errors are merged
  into every wiki's block exactly as `GET /wikis/:id/ontology` merges them. Both
  are §14.16 residuals, not defects.
- **AR2-14/AR2-16 (LOW) — fixed.** A poisoned cache lock now serves its inner
  value (never a fabricated `version:0`), an empty term is a 400 (the landed
  per-wiki read's rule), and the instance items are **re-sorted in Rust** by the
  pinned tuple rather than trusting the engine's `ORDER BY`.
- **AR2-11/AR2-13 (package/foundation) — recorded, not fixed in this unit.** The
  producer contract's `ont-surface-spec` §3.4/§6.1 and this document's OW-14 now
  carry the dated amendment (`version` = content token over declarations and
  annotations; `versions` = declaration history; a restore takes `version` from
  the block). The fork's `max(versions[].version)` derivation is
  `docs/defects.md::FORK-REWINDS-CONTENT-VERSION` (no live path; a future
  re-fork would rewind annotation bumps).

**What does not travel (unchanged in spirit).** Another wiki's *authored*
vocabulary (copies may travel with `forked:true` — C-1), the store-level
migration log, built-ins, `distinct`/`wikis` (they are `GET /ontology`'s body),
rules/waivers, the feed, cursors, derived artifacts, durable bytes, history and
host state. The artifact remains a **portable copy**, not a restore, until
stage 3 lands.

**Census.** `route_bijection()` **47** rows unmoved; the export stays row **45**;
`/changes` kinds **21** unmoved (an annotation still writes no feed row); the
export's **item** kinds move **2 → 3**. The §11 code table, `StoreError`,
`ENGINE_ENDPOINTS` and `registrySchemaVersion` (4) are unmoved.

## REVISION 2 — the independent review's findings, applied

**What this revision is.** Revision 1 (`bb633cd`) went to an independent
read-only review and came back **REVISION REQUIRED** with **1 Blocker / 5 High /
9 Medium / 3 Low**. Every finding is applied below. The Blocker was in the one
place a proposal cannot survive one: **WX-3 had no working mechanism** — the
snapshot token it named was an `AtomicU64` read outside any snapshot, could
*overstate*, and was not monotone across a restart. **WX-3 is rewritten around
committed store state**, and INV-EX-2, INV-EX-3, T-EX-7, P-EX-1, the retry
outcome and the determinism claim are re-derived from the new mechanism rather
than patched around the old one. Three of the High findings (**F-2**, **F-5**,
**F-6**) were *over-reach* — a borrowed request cap, a whole-registry snapshot
that revalidates, and a "record read" that is not one — and each is now priced
honestly instead of asserted.

**No clause id was removed or renumbered.** One is **NEW**: **WX-13** (the
divergence record — F-4). Two invariants changed by scope (**INV-EX-2**,
**INV-EX-3**), one was added (**INV-EX-9**), and one had its byte half **struck**
(**INV-EX-4**, F-2(ii)). The decision set stays **seven** (`D-EX-1`…`D-EX-7`):
**D-EX-5**, **D-EX-6** and **D-EX-7** are repriced, and **no id was added or
removed**.

| # | sev | finding (as filed) | where it is closed | what changed |
| --- | --- | --- | --- | --- |
| **F-1** | **Blocker** | WX-3's token was `commit_epoch()` — an `AtomicU64` read outside the connection's snapshot, so "a token read between `begin` and `rollback`" describes nothing; read *after* content it **overstates** (`watermark = T+1` with state `S`, then page 2 at `T+1` carrying `S′` ⇒ the consumer's equal-watermark append check **splices**); the sandwich cannot see a commit whose `last_seq` is recorded *after* the commit (`record_bookmark`); and the token is **seeded from the change head at open** but grows as a relate bookmark ⇒ **not monotone**, re-acceptable after a restart | **WX-3 (rewritten)**, WX-4, **INV-EX-2**, INV-EX-3, **T-EX-7**, **P-EX-1**, §9.3, §7.3 U-1/U-3 | the token is the **committed change head** read on the page's own connection — the pair the open path uses (`Meta{name:'head'}` ∪ `max(:Change.seq)`, `store.rs:4602-4625`), which `write_change_on` writes **inside** the writer's transaction (`store.rs:4738-4785`); order **token → content → token** with the reported token only if both reads agree; the **document** item is read in **one transaction** while the **page** is not; the vague "measurement cell" is replaced by the one that matters — *no commit can land without moving the token* — plus its honest complement (§9.3) |
| **F-2** | High | the 1 MiB figure is `MAX_BATCH_BODY_BYTES`, a **request** cap (`src/wire/batch.rs:93`); the engine has **no** per-document bound and **P-1 is OPEN**; so the page is unbounded in exactly the case the clause named | **WX-7**, **INV-EX-4** (byte half struck), **R-EX-10** (promoted to High), N-EX-11, §10 | the borrowed precedent is **deleted**; the bound is **item-count only**; **P-1** is named as the byte gap this route inherits; the follow-up (**F-2(i)**, a write-side per-document serialized-body cap refused as the existing `validation_error`) is recorded as the unit that restores a byte claim — recommended **(ii)** for this proposal |
| **F-3** | High | two of the three consumers need the import this proposal excludes | **§1.2**, **§2.3**, **WX-12**, **D-EX-7**, N-EX-1, R-EX-7 | restated honestly: **catalog rebuild is fully served**; "per-wiki backup" is a **portable copy, not a restorable backup** (whole-store restore stays the path); "pull to keep live" means the **shell renders a mirrored wiki from the artifact, the engine not involved** — *or* the owner sequences an import unit first (**D-EX-7**) |
| **F-4** | High | WX-7's `400` for a malformed cursor contradicts `effective_page`/§4.6 case (iii) ("uninterpretable ⇒ first page"), which the same clause claimed to inherit | **WX-7**, **WX-13 (NEW)**, **T-EX-5**, S-EX-9 | the `400` is **kept** (supervisor's decision) **and the divergence is recorded as its own clause** with its reason (an ordinal is not a page number; silent restart **duplicates items** in a backup path) and a cell asserting the divergence from `effective_page`; the *inherited* parts (`limit` refusals) are re-sourced to `parse_should_list_window` (F-17) |
| **F-5** | High | the ontology "snapshot" was `ontology_registry()` — the **whole store registry** (definitions, built-ins, the `versions` log) **and it recomputes validity**, clearing the dirty flag and overwriting `valid`/`errors`: a cross-wiki disclosure in an artifact that leaves the instance, and it made T-EX-9 vacuous | **WX-5**(v), **WX-6**, **WX-2**, **INV-EX-9 (NEW)**, **D-EX-5**, §4.2, **T-EX-9**, **T-EX-15** | the projection is **counts + `version` + `registry_schema_version` only** — no errors, no validity, no versions log, no built-ins, no labels, no definitions; the **serializer and its spelling are pinned** (the export's own **snake_case** head — `GET /ontology`'s body is **camelCase**, `src/ontology.rs:419-438`, and that divergence is stated); **`ontology_registry()` is forbidden on the read path**, with a **non-revalidating accessor** named as unit work; the overstatement that "a pointer breaks INV-EX-2" is **deleted** (a count is not a state claim about the wiki's rows) |
| **F-6** | High | instances are not "a record read": `list_ontology_instances` **requires a type**, has **no wiki parameter**, filters one document at a time and has no per-wiki count | **D-EX-6** (repriced), **WX-5**, **WX-6**, §4.2 (`counts.instances` **deleted**), T-EX-11 | **instances are OUT of v1** (supervisor's decision): "in" would need a new accessor, a wiki join, a pinned order, a count and a page-cost number — all named in the repricing; "out" leaves a **stated rendering gap** the catalog can close later with its own read |
| **F-7** | Medium | determinism was claimed unconditionally, over a token that was not committed state | **G5**, **WX-8**, **INV-EX-3**, T-EX-10 | scoped once: **an unchanged wiki *and* an unchanged registry** ⇒ byte-identical; **monotonicity is stated as a property of the committed-head token** (a max over persisted state, never rewound by a trim), and a registry change is a **store event that must** change the bytes |
| **F-8** | Medium | the rationale for the watermark was **false**: fact writes **do** move the change sequence (`create_fact`/`update_fact`/`delete_fact` each write a `:Change`); the writes that do not are ontology declarations, instance/annotation assignment, rule/waiver records and the maintenance pass | **WX-4**, §1.3, **Appendix D** (`docs/defects.md` row) | the rationale is corrected (the reason to use the **committed head** is F-1: committed, monotone, restart-stable — not fact visibility); the two **stale comments** (`port.rs:505-513`, `facts/mod.rs:9-13`) are filed as a defect row rather than left to mislead the unit |
| **F-9** | Medium | "byte-identical to `GET /documents/:id`" named the wrong thing: that route is **envelope-shaped**, so the claim is about its **`result` member**, not the route body | **G2**, **WX-5**(ii), **WX-11**(a), **T-EX-13**, §4.4 | one sentence, four places: the item's `document` **is the `result` member** of `GET /documents/:id` (`{schemaVersion, idFormat, payload:{method, resultVersion, result}}`), and the export's own response has **no envelope at all** |
| **F-10** | Medium | the census had no base and read as if it were live forever | **§0**, **§5.1**, §5.2, §10 | the base is named (**`main` @ `4aadb66`**, after PR #21/#22: 41/35/36/40, executed **267**, caps **400**); §5.1/§5.3's numbers are marked **dated**; **the site list is the durable artifact** and every literal is re-derived at red time |
| **F-11** | Medium | one pinned site was missing: `tests/props_gnosis_server.rs:942` (`NON_EXEMPT_ROWS == 40`) | **§5.2** | the site is added, as its own row (it is a **parsed** literal like `:935`/`:939`, not part of the loop that re-derives the other four) |
| **F-12** | Medium | three cells were missing, one cell was not falsifiable, two were sloppy | **§9.1/§9.2** | added **T-EX-15** (delete-during-export **and** that it moves the token), **T-EX-16** (the ontology counts are store-scoped, not wiki-scoped), **T-EX-17** (cursor restart under a live writer); **P-EX-5** loses its "unless a single item does" escape; **T-EX-3**'s one-page cross-check is size-aware; **T-EX-9** is made non-vacuous (dirty-write-then-export **and** a source census excluding `revalidate`) |
| **F-13** | Medium | retry exhaustion answered **503 `engine_unavailable`**, which is FS-8 "not ready" — the wrong class | **WX-3**, **WX-7**, **WX-9**, S-EX-11 | **200 with the same cursor and `retry: true`**, no new code; the consumer **must not** treat it as progress; FS-8 leaves the outcome set because the route never gates on READY |
| **F-14** | Medium | the outcome set omitted existing outcomes the route can produce | **WX-9**, §4.2 | the set now names **`persistence_unavailable` (503**, the fence — `store_error`'s mapping, `port.rs:1545-1550`) and **`engine_error` (502**, the FS-9 class); "no new code" still holds, and the set is **argued total** rather than listed by memory |
| **F-15** | Medium | WX-12's restore reasons were incomplete | **WX-12** | three more reasons: **(g)** document **state** (publish/archive are transitions with preconditions), **(h)** a fiat **attestation without its event chain** (and re-allocated ids inside `attests_replaced_*`), **(i)** **cross-wiki citations dangle by design** |
| **F-16** | Low | "the `FactView` minus `last_seq`" described a field the view never had | **WX-4**, **WX-5**(iii) | the item is the **`FactView` verbatim**; the **stored `:Fact.last_seq`** is not exported, and a future restore must **regenerate** preconditions (it is a write token, not content) |
| **F-17** | Low | the `limit 1..=100 default 50` precedent was cited to the wrong family | **WX-7**, §5.2 | re-sourced to **`parse_should_list_window`** (`src/bin/gnosis_server.rs:1745-1753`, `SHOULD_LIST_LIMIT_DEFAULT/MAX`) — which is also the family's own evidence that a **bad `limit` is refused**, so only the *cursor* case diverges (F-4) |
| **F-18** | Low | two citation drifts, one mis-classified site, and an unresolved appendix number | **§5.2**, **§10**, **R-EX-8**, **Appendix C** | the bin's comment-range citation is re-pointed **by clause name** to `fn router` (`src/bin/gnosis_server.rs:2036`, last append comment `:2131`); `tests/ontology_surface_conformance.rs:3892` is re-classified as a **derived sum** (its *expression* gains the term, its *message* is the only stale text); and **row 42 vs the unmerged §14.12** is resolved by an **ordering rule** — the unit lands **after** the settings merge, or renumbers with a dated note ***(CLOSED by REVISION 4, 2026-12-22: the settings unit merged first, this route is row 45, and §14.14 is this unit's — R-EX-8, Appendix C)*** |

**What did *not* change:** the route, its verb, its position (row 42 **then** — row **45** since the 2026-12-22 ordering decision, REVISION 4), the
census delta (§5.1), the no-new-code rule, the no-family rule, the restore
exclusion, and every settled item that no finding touched.

## REVISION 2.1 — the confirmation pass's three findings, applied

**What this revision is.** The confirmation pass closed **10/10** and returned
**one remaining defect (N-1, Medium)** and **two one-sentence scope items**
(N-2, N-3). All three are applied in place. **No clause id was added or removed,
no invariant or clause was renumbered, and no census figure, table row or file
moved** — WX-3, WX-2, INV-EX-2, R-EX-1, R-EX-2, P-EX-1, §10, T-EX-15 and Appendix C's
clause 3 are amended in place, and the two tracker rows carry the same
correction.

| # | sev | finding (as filed) | where it is closed | what changed |
| --- | --- | --- | --- | --- |
| **N-1** | Medium | **WX-3's exclusion sentence was false:** an **ontology declaration** bumps `ontology.version` and the counts — bytes the export serves — and writes **no** change row, so the token does not move while a served byte changes; **T-EX-15 asserted both halves and was unsatisfiable** | **WX-3**, **T-EX-15**, **Appendix C clause 3**, and the same echo in `docs/decisions.md` / `docs/pending.md` | the claim is narrowed to the bytes **the watermark claims** — the `items` and `counts` — and the store-scoped `ontology` summary is stated to be **explicitly outside `W`'s claim** (INV-EX-9); T-EX-15 now asserts the honest form (**a declaration changes the `ontology` block while `watermark` stays put**) |
| **N-2** | Medium | the per-document `begin … rollback` rested on an isolation property **U-1 no longer covers**, and it could **serialise writers per document**, while the token sandwich already excludes a mid-window commit | **WX-3**, **R-EX-2**, **§10** | **option (a) chosen** — the per-document read is a **plain multi-statement read**, and the **sandwich is what excludes the tear** (a document write is a change-rowing *served* mutation, so it cannot land inside a window where `w1 == w2`); this removes an unverifiable isolation dependency **and** a per-document lock class in one line, and R-EX-2's "no new lock" stands unqualified |
| **N-3** | Low | "a commit that changes a served byte writes a change row" is a property of the **served mutating routes**, not of the store: the in-process plain mutators (`port.rs`'s inherent methods, `store.rs`'s `change: None` paths) write no change row | **WX-3**, **R-EX-1** | one sentence states the scope and the consequence: the mechanism also assumes **the served surface is the only writer** (one writer per durable store — the single-writer posture) |

**A dated record, kept and pointed at (not rewritten):** revision 2's **F-1** row
and **WX-3**'s first version said the document item is read *in one
transaction*. That reading is **superseded by N-2(a)** — the read is plain, the
sandwich does the work — and the F-1 cell is left verbatim as the 2.0 record.

## REVISION 3 — THE GATE-1 CLOSE-OUT (2026-12-22)

**The user has ruled, and gate 1 is closed.** The rulings are **decisions, not
recommendations**, and §8 records them in force. **No clause, invariant, cell,
census figure or file moves:** the clause set stays **13** (`WX-1…WX-13`), the
invariants **9**, the cells **18** (one added, **T-EX-18**, for the open `kind`
stream), and §5's figures are untouched.

| # | ruling | recorded in |
| --- | --- | --- |
| **D-EX-1** | **as recommended** — the `result` member of `GET /documents/:id`, labelled `provident-graph/1` v1 | §8.1 (DECIDED); the new-DTO alternative is **REJECTED**, not speculative |
| **D-EX-2** | **as recommended** — paged | §8.1 (DECIDED); the single-response alternative is **REJECTED**, not speculative |
| **D-EX-3** | **as recommended** — paged JSON with the item-ordinal cursor | §8.1 (DECIDED); the **SSE stream** variant becomes a **future speculative feature** (§8.3) |
| **D-EX-4** | **as recommended** — facts inline, `FactView` verbatim | §8.1 (DECIDED); the **separate facts route** becomes a **future speculative feature** (§8.3) |
| **D-EX-5** | **as recommended** — counts + `version` + `registry_schema_version` only | §8.1 (DECIDED); the **full `OntologyBody`** becomes a **future speculative feature** (§8.3) |
| **D-EX-6** | **as recommended** — instances **out of v1** | §8.1 (DECIDED); **instances in** becomes a **future speculative feature** (§8.3) |
| **D-EX-7** | **THE PRIMARY CONSUMER IS BACKUP — and `D-EX-7`'s own recommendation is CORRECTED by the ruling:** a backup whose artifact cannot be restored is only half a backup, so **import is the required follow-up unit** for the backup story (not a speculative feature, not "optionally later"). The shell-rendered mirror, catalog rebuild and pull-to-live remain **valid secondary consumers**, but backup is first and import completes it. | §8.1 (DECIDED, with the correction named); §1.2, §2.3, §10, WX-12 |

**What this closure does *not* do — the load-bearing sentence:** **no
implementation is authorised by this closure.** §3–§6 are now the **contract**;
the **export unit needs its own go-ahead** from the user, and **import is the
next unit for this feature** after it (§10). The `§14.14` wire appendix stays
**drafted, not landed** (Appendix C), and `engine-wire-contract.md` is **not
touched** by this commit.

**One new requirement landed with the rulings:** the item stream is **open by
`kind`** — a consumer **must ignore** an item whose `kind` it does not recognise
(§4.2, WX-11(f), **T-EX-18**). That is what makes §8.3's speculative additions
**additive** rather than breaking.

## REVISION 5 — THE E1b FIX PASS (2026-12-23): the review's conditions cleared

**What this revision is.** The landed unit (`feat/wiki-export-unit` @ `849d4e7`)
came back from independent review **PASS-WITH-CONDITIONS** (3 High / 7 Medium /
7 Low / 5 package) and this pass clears all of it. **The contract clauses WX-1…WX-13
are unchanged in meaning**; the four edits that touch §3-adjacent prose are
recorded here and in `engine-wire-contract.md` §14.14, and the **numbers below are
the only figures that move**:

| finding | what changed | where |
| --- | --- | --- |
| **H-1** | a row that **vanishes** inside the page window is *the window moving* → bounded retry → the honest `200 retry:true`; `502` is reserved for a row that is there and cannot be decoded | `src/relate/store.rs::export_wiki_page*`, §14.14 clause 3 |
| **H-3** | the retry branch now **executes**: `force_export_window_move_for_test` / `force_export_row_vanish_for_test` (the `fail_next_commit_for_test` seam shape) + an attempt counter, with cells for the retry shape, the recovery and the exhaustion | `tests/wiki_export.rs`'s `wx3_*` cells |
| **M-1** | the citation-wiki lookup runs **on the page's own connection** (`wiki_ids_for_documents_on`), so WX-3's "one connection" claim is the code's | `src/relate/store.rs` |
| **M-2/M-3** | the watermark's exclusion is **(b) the store-scoped `ontology` summary and (c) the `wiki` record — and nothing else** (the item bodies were wrongly excluded before); a residual records that each page materialises the wiki's **id lists** (bodies stay `O(limit)`) and **INV-EX-4** is softened to bodies | §14.14 clause 3 + residual (e); §6's INV-EX-4 |
| **M-4** | the export is its **own** request-encoding class: **`CLASS_EXPORT_READ = 1`**, `CLASS_SHOULD_READ` back to **4**, partition **14 terms = 44** | §5.2's partition row, §5.3's sum, §14.14's errata |
| **M-5** | a query string the transport cannot percent-decode is refused by the **route** as `400 validation_error` (JSON with a `code`), not axum's unclaimed plain-text body | `export_wiki_handler`, §14.14 clause 9 |
| **L-5** | the cursor is documented as **echo-normalised** on a retry (canonical decimal) and `cursor: null` with `complete:false` is stated to be a first-page retry, whose non-watermark members are **advisory** | `ExportPage`'s doc, §14.14 clause 7 |
| **L-6** | the export's `limit` window is the record family's own (`SHOULD_LIST_LIMIT_{DEFAULT,MAX}`), not a second literal pair | `src/relate/export.rs` |
| **L-7** | §14.11.1 carries the forward pointer: **the in-force partition is §14.14's** | §14.11.1 |
| **M-6/M-7/L-1…L-4** | the tests: the revalidation pair (T-EX-9(ii)/(iii)), the delete/insert-between-pages cells, the empty/undecodable query cell, the E1-parity cell, the `fn router` region parse, the consumer-side label, and the stale literals this unit created | `tests/wiki_export.rs`, `tests/props_auth.rs`, `tests/props_gnosis_server.rs`, `tests/auth_transport_conformance.rs` |
| **P-1…P-5** | the package/foundation rows, recorded in `docs/defects.md` | `docs/defects.md` |

**No clause is added or retired:** WX-1…WX-13 keep their ids and their meaning,
the outcome set is still the four §11 rows plus the transport `401` and the
`200 retry:true`, and **no census figure other than the partition's term count
moves** (rows 45, paths 38, registrations 39, AUTH 44, caps `[97, 40, 31, 45, 92,
40, 55]` all stand).

---

## REVISION 4 — THE ORDERING DECISION (2026-12-22): settings first, export at **row 45**

**The user has ruled the order: the settings unit lands FIRST, then the export
unit.** The settings proposal pins its three record routes to rows **42–44**
(`wiki-compilation-settings-review.md` §6.2), so this route is **row 45**, not
row 42, and every figure derived from that position moves with it. **The
settings documents are untouched by this revision** — their `41 → 44` census
stands as approved and unimplemented, and this document consumes it as its
**base**.

| what | before (pre-ordering) | **in force (post-settings base)** |
| --- | --- | --- |
| this route's row | 42 | **45** (appended **after row 44**) |
| `route_bijection()` rows | 41 → 42 | **44 → 45** |
| distinct paths | 35 → 36 | **37 → 38** |
| live `router()` registrations | 36 → 37 | **38 → 39** |
| non-exempt AUTH rows | 40 → 41 | **43 → 44** |
| `P-IM-44` cases / cap | 80 → 82 / 89 → 91 | **86 → 88 / 95 → 97** |
| `P-IM-48` cases / cap | 84 → 86 / 84 → 86 | **90 → 92 / 90 → 92** |
| `AUTH_EXECUTED_TOTAL` | 267 → 271 | **279 → 283** |
| the offset (`P-IM-47` cap) | 61 → 57 | **49 → 45** |

**The identity, checked rather than invented:** post-settings `44 rows = 37
paths + 7` two-verb paths (`/documents`, `/documents/:id`, `/wikis`,
`/ontology/instances`, `/wikis/:id/rules`, `/wikis/:id/waivers`,
**`/wikis/:id/settings`** — the settings unit's seventh, `TWO_VERB_PATHS`
`[&str; 7]`); after this route `45 rows = 38 paths + 7`, because the export is
**GET-only** and adds **one path and no two-verb path**, so the difference stays
**7**. **No clause, invariant, cell or decision id changed:** §5's figures move,
§5.2's site *list* keeps its structure and only its literals move, and the route
position moves from 42 to 45 everywhere it is named.

**Why the numbers are not simply "the old ones plus three":** the AUTH registers
are **cap-equal** and the layer's ceiling is `Σ caps = 400`, so the settings unit
already spent the headroom (`P-IM-47` `61 → 49`). This unit's `+2` on each matrix
row therefore needs its **own** offset (`P-IM-47` `49 → 45`), and the sum is
checked at the foot of §5.3 — `97 + 40 + 31 + 45 + 92 + 40 + 55 = 400`.

---

## 0. Status block

| field | value |
| --- | --- |
| document | gate-1 proposal review — *a per-wiki export of the graph* (**REVISION 2.1**) |
| **status** | **LANDED 2026-12-23 (`849d4e7`; E1b fix pass `05ff34b`) — the gate-1 state kept verbatim below as the dated record.** **APPROVED / GATE 1 CLOSED — 2026-12-22.** The user ruled **D-EX-1…D-EX-6 as recommended** and **D-EX-7 with a correction: the primary consumer is BACKUP, and import is the required follow-up unit** (§8, REVISION 3). §3–§6 are the **contract**. **No implementation is authorised by this closure** — the **export unit needs its own go-ahead**, and **import is the next unit** after it (§10). |
| branch | `spec/wiki-export`, off `main` @ `20ffcd6`; **rebased onto `4aadb66`** (PR #21 licence, PR #22 settings proposal) |
| **base (the census's authority)** | **`main` @ `44e4857`**, 2026-12-22 — **both** proposals are merged as docs (PR #22 settings, PR #23 export) and **neither is implemented**, so the route table is still **41** rows: `route_bijection()` **41** rows / **35** distinct paths / live `router()` **36** / non-exempt AUTH **40** / §11 codes **24** / `StoreError` **24** / closed `kind` set **21** / `ENGINE_ENDPOINTS` **11** / `BATCH_METHODS` **8** / `INIT_CONSTRAINTS` **7** / `registrySchemaVersion` **3** / AUTH executed **267** / AUTH caps **400** |
| date | 2026-12-22 |
| revision | **5** (the E1b fix pass, the block above) — **4** (the ordering decision) — revision 1 was `bb633cd`; **2** applied the independent review's **1 Blocker / 5 High / 9 Medium / 3 Low** in full (the table above), **added one clause** (`WX-13`), **added one invariant** (`INV-EX-9`), **struck one invariant's byte half** (`INV-EX-4`), **rescoped two** (`INV-EX-2`, `INV-EX-3`) and **added three cells** (`T-EX-15…17`); **2.1** applied the confirmation pass's **N-1 (Medium) / N-2 (Medium) / N-3 (Low)** in place (the second table above); **3** records the user's rulings and closes gate 1 (REVISION 3), adding **one requirement** (the open `kind` stream) and **one cell** (T-EX-18), and changing **no clause id, invariant, census figure or file**. **4** records the **ordering decision**: the settings unit lands first, so this route is **row 45** and §5's figures are restated at the post-settings base (`44 ⇒ 45` rows, `37 ⇒ 38` paths, `38 ⇒ 39` registrations, `43 ⇒ 44` AUTH, executed `279 ⇒ 283`, caps `400` via `P-IM-47` `49 ⇒ 45`), with the pre-ordering figures kept as a **dated record**; **no clause, invariant, cell, decision id or settings figure changed**. No decision id was added, removed or renumbered. |
| author-role | spec_writer |
| shape | docs-only. This branch lands **this file**, one `docs/decisions.md` row now **ACTIVE** (Appendix A), one `docs/pending.md` row (Appendix B, *approved at gate 1 — implementation pending authorisation*) and **one `docs/defects.md` row** (Appendix D, required by **F-8**). It lands **no** route, **no** wire code, **no** `StoreError` variant, **no** `/changes` kind, **no** `src/` byte and **no** test. |
| trigger | the owner's brief: a sibling service will offer *optional* cloud backup and remote search for Gnosis wikis; per-wiki backup, catalog rebuild and a local instance pulling a published wiki all need **a per-wiki export of the graph**, and the engine has none. |
| contract cross-refs | `docs/specs/gnosis.md` §4.1.1–§4.1.3 (documents), §4.1.4 (optimistic concurrency), §4.2.1–§4.2.3 (graph), §4.2.7.2 (derived-never-authoritative), §4.3.1–§4.3.2 (facts), §4.4 (consistency), §4.6 (the refused revisioned projection), §4.9 (the `should`-have records); `docs/specs/engine-wire-contract.md` §4.6 (case (iii), the amended cursor rule), §11 (the 24-row code map), §14.2 (the CRUD transport posture), §14.10/§14.11/§14.11.1 (the appendix style, the paging idioms and the census convention); `docs/specs/durable-store-spec.md` §2.4 (atomic commit), §2.5 (`open` = recover-or-refuse), §2.6/§2.13 (revision and commit-token semantics), §2.14 (the failed-commit outcome), §2.15 (retention floor); `docs/specs/er-01-fact-read-surface-review.md` §11/§13 (the snapshot-paged envelope, the watermark, `ER-01-WATERMARK-CHURN`); `docs/specs/ontology-surface-spec.md` §3.1/§3.6/§6.1 (route append discipline, no new §11 row, the registry record); `docs/specs/wiki-compilation-settings-review.md` §6.1 (**the model for §5.2's pinned-assertion list** — read from branch `spec/wiki-compilation-settings` at commit `6fa2a1d`; **that file does not exist on this branch's `main`**, see §7.3 U-6). |
| census **in this branch** | **nothing moves** (§0's base figures stand as stated). |
| census **owed by the unit, if authorized** | **at its own base (post-settings, REVISION 4):** rows **44 ⇒ 45**, distinct paths **37 ⇒ 38**, live `router()` **38 ⇒ 39**, non-exempt AUTH **43 ⇒ 44**; everything else **unmoved**; plus the register literals of §5.2 (**AUTH executed `279 ⇒ 283`**, caps re-budgeted to stay **400** via `P-IM-47` `49 ⇒ 45`, plus the conformance target's own `+2` — **`+6` executed across the AUTH instruments**, §5.3). |
| authority for the census | `src/server.rs::route_bijection` (41 rows, counted at the base), `route_bijection()`'s own doc block, `docs/specs/engine-wire-contract.md` §14.11.1's closing paragraph, `docs/decisions.md` `ONTOLOGY-SHOULD-HAVE-U2-LANDED` (`41 / 35 / 36 / 40`). |

**One-sentence summary (the approved contract).** The engine can already checkpoint *the whole store*
atomically, but it cannot hand out *one wiki* as a self-describing artifact; the approved route adds **one read-only GET route** that serves a wiki as an ordered,
item-bounded sequence of pages whose content is pinned to a **committed change
head read on the same connection**, in the same document bytes the engine
already serves, carrying enough provenance (`format`, `format_version`,
`wiki_id`, `watermark`, per-document `revision`) for a consumer to trust the
artifact and detect drift — **without** adding a §11 row, a route family, a lock,
a feed row or a restore path.

---

## 1. The problem

**1.1 What exists today, measured at the base.**

- **The whole store backs up.** `docs/specs/durable-store-spec.md` §2.4 pins the
  commit vehicle (*temp artifact → `fsync` → rename over the live artifact*, with
  the directory entry synced) and §2.5 pins the only recovery path (`open` =
  recover-or-refuse). So "back the store up" is a solved, atomic, whole-store
  operation.
- **Per-wiki granularity does not exist.** `route_bijection()`
  (`src/server.rs:149`) carries **41 rows over 35 distinct paths**; there is no
  export route among them, and no store accessor that returns "one wiki" as an
  artifact.
- **The obvious shortcut is refused by design, not by oversight.**
  `GET /snapshot?revision=` (and a `stale_revision` code) are **REFUSED, not
  parked** (`docs/specs/engine-wire-contract.md` §4.6): the engine owns **no
  consumer-visible store-wide revision**, a consumer-held projection keyed on it
  would be **a second source of truth** (§4.2.7.2), and the store is sharded so
  there is **no point-in-time read across shards** (`SHARDED-RWLOCK-STORE`). A
  per-wiki export must therefore be **re-shaped**, not re-requested: it carries a
  **committed-state watermark** (WX-3) and says plainly that it is **not** a
  point-in-time read of the store.

**1.2 The consumers, with the primary one corrected (F-3; the 2026-12-22 ruling).**

Revision 1 claimed three consumers were served by one export and ranked them by
what happened to be easiest to serve. **The user's ruling reverses that: the
primary consumer is BACKUP** (D-EX-7), and that is the load-bearing correction
of this whole document — **a backup whose artifact cannot be restored is only
half a backup.**

1. **Per-wiki backup — PRIMARY, and it needs the follow-up unit.** The sibling
   service wants to store one wiki's artifact, re-take it later and prove it is
   the same wiki. This export is that half. **It is not the other half:**
   restoring a per-wiki artifact needs its **own contract** (WX-12's nine
   reasons), so **import is the required follow-up unit for the backup story**
   — not a speculative feature and not "optionally later" (§10). **Until import
   lands, the artifact is a _portable copy_**: it survives the loss of the
   source instance's store, and **whole-store restore from the durable
   checkpoint remains the only restore path** (§2.5). Calling it a backup is
   honest only with the word **portable** attached, and this document says so
   every time it can.
2. **Catalog rebuild — fully served.** The service indexes titles, tags, authors,
   document states, fact keys, values and citations for remote search, with no
   engine and no indexes. A **valid secondary consumer**, served without
   qualification.
3. **Pull-to-keep-live — served by the *shell*, not the engine.** A local
   instance pulls the artifact and the **shell renders the mirrored wiki from
   it, with the engine not involved** in serving that mirror. Also a **valid
   secondary consumer** — and the one that would be *upgraded* to an
   engine-served mirror by the import unit, not by this one.

**What the ranking does not change:** all three consume the **same** artifact
(no consumer gets a different body), and none of them may treat it as a source
of truth (§3 WX-11). The ranking changes **priority and sequencing** — backup
first, import next — not the wire.

**1.3 The hazard the new route must not inherit — a structural reading.**

`get_document` (`src/relate/store.rs:5712-5790`) reads a document with **three
statements on one connection and no transaction**: the `:Doc` head row
(`:5729`), then `:N` nodes (`:5746`), then `:Edge` edges (`:5753`). Two
consequences, both of which a naive export would inherit:

- **The doc head and the graph can be torn.** A concurrent `update_document`
  that commits between statement 1 and statement 2 pairs an **old `revision`**
  with **new bytes**. For a single-document read that is a narrow window and a
  consumer can notice (re-read and compare `revision`). For an **export** — an
  artifact a consumer stores and later trusts as "wiki W at watermark T" — it is
  a silent corruption: the artifact claims a state the wiki never had.
- **A wiki is many documents.** Even a per-document atomic read repeated N times
  is N snapshots, not one.

Whether the tear is a **defect of `get_document` itself** or an accepted narrow
window is **not ruled here**: it is recorded as §7.3 **U-7** and, if the unit
reproduces it, belongs in `docs/defects.md` **with the unit**, not with this
review.

**A second structural reading the mechanism depends on (F-1, F-8).** The
adapter's `commit_epoch()` is `RelateEngine::last_token()`
(`src/relate/port.rs:514`) — an `AtomicU64` written by `record_bookmark` **after**
`c.commit()` returns (`src/relate/store.rs:4830-4831`), and **seeded at open from
the change head** (`store.rs:4623-4625`). It is therefore **not** a snapshot
token, it can **overstate** a page's state, and it is **not monotone across a
restart** (the change head may sit far below the relate bookmark, so it *rewinds*
at open). It must not be the export's watermark. WX-3 names what replaces it.

**1.4 Why "just compose it from the existing routes" is not the same thing.**

The existing surface can *nearly* reconstruct a wiki: `GET /wikis/:id/nodes` and
`GET /wikis/:id/edges` page the wiki's structural rows, `GET /documents/:id`
reads one document, and `GET /wikis/:id/facts` pages the facts. Three
consequences make that a different artifact: (a) the node/edge pages carry **no
document metadata, `revision` or `state`**, so a consumer cannot say which
revision it read; (b) there is **no shared token across those routes**, so
nothing detects a write between them — the composed artifact has **no
watermark**; (c) `GET /documents/:id` is a **GET whose identifier lives in the
F2 body** (§14.2 row 2), so a proxy that strips a GET body turns it into a
`400 invalid_json`, and a per-wiki export becomes N proxy-hostile requests.
§7.2 A-EX-3 records this as a refused alternative.

---

## 2. Goal and non-goals

### 2.1 Goals

- **G1 — one wiki, one artifact, one committed state.** An ordered,
  item-bounded sequence of pages that a consumer concatenates into a single
  artifact describing **one** wiki at **one** committed change head (§3 WX-3,
  WX-4, WX-7).
- **G2 — the bytes the engine already serves.** Each document item's `document`
  member **is the `result` member** of `GET /documents/:id` (that route is
  envelope-shaped; the item is not), so the export introduces **no second
  serialisation** of the graph (§3 WX-5, §8 D-EX-1).
- **G3 — read-only, provably.** No revision bump, no `/changes` row, no cursor
  advance, no journal sequence, no lock held after the response, no `updated_at`
  move, no derived-index rebuild, **and no ontology revalidation** (§3 WX-2,
  §6 INV-EX-1).
- **G4 — provenance sufficient to trust and to drift-detect.** `format`,
  `format_version`, `wiki_id`, `watermark`, per-document `revision`, and a resume
  cursor that names the watermark it belongs to (§3 WX-4, §6 INV-EX-8).
- **G5 — determinism, scoped (F-7).** Two exports of an **unchanged wiki** *and*
  an **unchanged registry** are **byte-identical**: no clock, no random salt, no
  map iteration order enters the body. **The scope is stated because it is
  real:** the artifact's head carries a store-level registry summary (WX-5/v),
  so a declaration that lands between two exports **must** change them — hiding
  it would make two different stores' artifacts identical (§3 WX-8,
  §6 INV-EX-3).
- **G6 — item-boundedness (F-2).** No page requires the whole wiki in memory: a
  page carries at most `limit` items and the reader materialises **one document
  at a time**. **There is no byte bound** — the engine has none anywhere (**P-1**,
  `docs/defects.md:174`), and this unit does not invent one (§7.1 R-EX-10,
  N-EX-11, §3 WX-7).

### 2.2 Non-goals (each is a refusal, not a deferral)

| # | not doing | why |
| --- | --- | --- |
| **N-EX-1** | **per-wiki *restore* / import — out of *this* unit, and the required *next* one** | §3 **WX-12**, §8 **D-EX-7**, §10. Export alone does **not** give restore, and the user's ruling makes the consequence explicit: because the **primary consumer is backup**, **import is the required follow-up unit** (with its own gate and its own contract — WX-12's nine reasons). It is **not** a speculative feature. Until it lands, whole-store restore from the durable checkpoint stays the only restore path (§2.5). |
| **N-EX-2** | a revisioned projection (`?revision=`, `stale_revision`, "the wiki as of N") | REFUSED by §4.6 and by `GNOSIS-CHANGE-CURSOR`; unchanged here. The export's `watermark` is a **committed-state token for this page**, never an as-of-N request. |
| **N-EX-3** | a new §11 code, a new `StoreError` variant, or a route-level code | §3 **WX-9**; every outcome maps to an existing row (§5.4). |
| **N-EX-4** | a `/changes` row, a new `kind`, or a cursor advance | §3 WX-2/WX-6; the closed `kind` set stays **21**. |
| **N-EX-5** | a method family (`ExportMethod`), a `wire/` codec module, an `ENGINE_ENDPOINTS` row | §4.1. A new family is a **real cost** — a `wire/` module, a method enum, a decoder, an `ENGINE_ENDPOINTS` guard row — bought for one read. |
| **N-EX-6** | streaming the export as SSE | **parked**, not refused (§7.2 A-EX-2): a stream is the successor if a wiki turns out to be too large to page comfortably, and it costs a new frame family. |
| **N-EX-7** | exporting derived artifacts (vector/lexical indexes, RRF scores, the incomplete view, a community's derived state) | §4.2.7.2: they are **rebuildable**, instance-local, and not part of the wiki's authoritative structure. |
| **N-EX-8** | exporting document **history** | the store keeps the **current** revision of each document, not a revision log; an export can never be a history export. |
| **N-EX-9** | a byte-for-byte "restore-ready" container (zip/tar, checksummed manifest) | §7.2 A-EX-8. A container is a **restore** decision (N-EX-1) and a canonicaliser decision of its own cost (the WCS-9 class). |
| **N-EX-10** | gating the export on policy (who may export a wiki) | the engine holds **no user-facing credentials and does no authorization** (`gnosis.md` §4.6, `:898-903`; the A1/C5 posture). It requires the boot's transport token and records nothing; **policy is the shell's**. |
| **N-EX-11** | **a per-document or per-response byte cap** (F-2) | the engine has none, and adding one is a **write-side, request-side** contract of its own — `P-1` is the open row for exactly that gap (`docs/defects.md:174`: no `DefaultBodyLimit`/length cap anywhere in the bin, no over-cap fail-state). This route **inherits** the gap rather than claiming a bound it does not have; the follow-up that restores a byte claim is named in §10. |

### 2.3 What this export is for — backup first, import to complete it (F-3 + the ruling)

Stated plainly, so nobody builds it expecting import **and** nobody mistakes the
artifact for a finished backup:

- **The primary use is per-wiki backup, and it is half the feature.** The
  artifact is storable, addressable by `(wikiId, watermark)`, re-takeable and
  comparable byte-for-byte. **It is a _portable copy_, not a restorable
  backup:** loading it back is a separate contract (WX-12) and a separate unit
  — **the required next unit for this feature** (§10). **Until import lands,
  whole-store restore from the durable checkpoint remains the only restore
  path** (§2.5). A consumer that needs a restorable backup today must keep using
  the checkpoint.
- **A catalog source (secondary)** — titles, tags, authors, states, fact keys,
  values and citations, without a live engine and without indexes.
- **A mirror source for the shell (secondary)** — a local shell renders a
  published wiki from the artifact; "unchanged" is *provable* (identical bytes),
  "changed" is *detectable* (a different `watermark`, or a different
  `ontology.version`). **The engine is not involved in serving that mirror**;
  the import unit is what would upgrade this to an engine-served mirror.
- **A drift oracle (secondary)** — two instances holding the same wiki compare
  artifacts; a different watermark, or different bytes at the same watermark, is
  a signal (the second case being a defect worth filing).

**What it is not.** It is not an import, not a merge, not a write path, not a
source of truth, and **not — by itself — a restorable backup**. An instance that
mirrors a wiki **must** keep the watermark with the bytes and **must not**
answer "is this current?" without a fresh export — §3 WX-11 makes that a
consumer obligation rather than a hope.

---

## 3. The contract clauses

**The wire shape, stated once.**

```
GET /wikis/:id/export?limit=<1..=100>&cursor=<opaque>      (route_bijection() row 45, GET-only)

→ 200 {
    "format": "provident-graph/1",
    "format_version": 1,
    "wiki_id": "wiki-1",
    "wiki": { "wiki_id": "wiki-1", "name": "Field notes" },
    "watermark": "1234",
    "limit": 50,
    "cursor": "1234:12",          // the RESUME token for the next page; absent/null when complete
    "complete": false,
    "retry": false,               // `true` ONLY on the "the store moved under this page" outcome (WX-3)
    "counts": { "documents": 12, "facts": 40 },
    "ontology": { "version": 7, "registry_schema_version": 3,
                  "counts": { "node_types": 3, "relationship_types": 1,
                              "properties": 7, "constraints": 2 } },
    "items": [
      { "kind": "document", "document": { …the `result` member of GET /documents/:id… } },
      { "kind": "fact",     "fact":     { …the E1 FactView, verbatim… } }
    ]
  }

→ 200 { …, "retry": true, "items": [], "cursor": <the cursor the request carried, or null> }
→ 400 top-level { "code": "validation_error", "message": … }        (limit, cursor shape)
→ 404 top-level { "code": "wiki_not_found", "message": … }
→ 502 top-level { "code": "engine_error", "message": … }             (an undecodable stored row)
→ 503 top-level { "code": "persistence_unavailable", "message": … }  (the fenced handle)
→ 401 top-level { "code": "unauthenticated", "message": … }          (transport, not a §11 row)
```

| # | clause | what the consumer may rely on | cites |
| --- | --- | --- | --- |
| **WX-1** | **THE ROUTE AND ITS POSITION** | `GET /wikis/:id/export` is **one** row, appended **after row 44** as **row 45** (the settings unit takes 42–44 — REVISION 4), over **one** new distinct path, with **one** `.route(` registration in the bin's `router()`. It is GET-only and carries **no F2 envelope**, no `method` token, no `args` and **no method family** (§4.1 derives the cost of a family and why this route must not be one). `:id` is the wiki and is **authoritative** — there is no second copy to disagree with it (the write family's *"`args.wikiId` is authoritative, `:id` decorative"* rule exists because those routes carry both; this one carries one). Rows 1–44 keep their positions and bytes. | §14.11.1's append discipline; `src/server.rs::route_bijection`; §5.1 |
| **WX-2** | **READ-ONLY, NO SIDE EFFECTS** | An export **writes nothing and moves nothing**: no document's `revision`, `updated_at` or `state`; no `:Change` row; no `journal` sequence; no `epoch()`/`commit_epoch()` advance; no cursor or retention-floor move; no derived-index rebuild or swap; no `state_annotations` write; no community `STALE` flip. **And — F-5 — the route must not revalidate the ontology:** it may not call `ontology_registry()` or `ontology_status()` (both call `revalidate_ontology_if_dirty`, which `swap(false)`s the dirty flag, runs a graph-scan validation and **overwrites** `valid`/`errors`, `store.rs:4225-4243`), so an export cannot clear a pending revalidation or answer a validity question it was not asked. The read opens a connection and issues **plain reads**: it opens **no** transaction (so there is no rollback to make and no lock class to hold — N-2(a)), **no lock is held after the response**, and no lock is held across pages (WX-3). The engine's query-audit log is **not** written: its shape is `{query, filters, mode, resultCount, timestamp, requester}` (§4.3.4) and a bulk export is not a query. **The residual is stated, not hidden:** an export leaves no engine-side trace, so "who exported what" is a **shell-side** audit obligation. | §4.3.4; §4.2.7.2; `SHARDED-RWLOCK-STORE`; **`store.rs:4225-4243`** (the revalidation side effect); durable-store §2.4.2's state rule |
| **WX-3** | **ONE COMMITTED SNAPSHOT PER PAGE — the mechanism (F-1; N-1/N-2/N-3)** | **The token is committed store state, read on the page's own connection, and it is the same pair the open path restores from:** `watermark W = max( Meta{name:'head'}.seq , max(:Change.seq) )` — the two queries `restore_change_meta` runs at open (`src/relate/store.rs:4602-4625`), with the same `max`, so a **trimmed** `:Change` row can never rewind it. **Why this works and the old token did not:** `write_change_on` writes the `:Change` row **and** `MERGE (m:Meta {name:'head'}) SET m.seq = $seq` **inside the caller's open transaction** (`store.rs:4738-4785`), so the head moves **atomically with the data commit** — there is no window in which committed data exists and the head has not moved, and no window in which the head has moved and the data has not. **The order is token → content → token on one connection:** read `w1`; read the page's content; read `w2`; **report `w1` only if `w1 == w2`**. If they differ a commit landed inside the window: retry, **bounded at 3 attempts**, and then answer **`200` with `retry: true`, `items: []`, `complete: false` and the *same* cursor** (WX-7, S-EX-11) — **never** a 503, because nothing is "not ready" (F-13). **What a concurrent write does:** a commit that **writes a change row** before `w1` is in the page; one that lands after `w2 == w1` is **not**, and the next page's watermark moves so the consumer restarts (WX-11); one that lands **inside** the window triggers the retry. **A write that writes no change row — narrowed (N-1):** an ontology declaration, an instance/annotation assignment, a rule/waiver record or the maintenance pass (F-8) **does not move `W`, and changes no byte the watermark claims** — the `items` and the `counts`. **The store-scoped `ontology` summary is read from registry state and is explicitly OUTSIDE `W`'s claim (INV-EX-9):** a declaration **bumps `ontology.version` and the counts while `watermark` stays put**, and that is correct behaviour, not an exception — so no clause here may say "no served byte changed" of such a write. **The premise, scoped (N-3):** "a commit that changes a byte *the watermark claims* writes a change row" is a property of the **served mutating routes**, **not of the store** — the in-process plain mutators (`src/relate/port.rs`'s inherent methods, `store.rs`'s `change: None` paths) write **no** change row — so the mechanism also assumes **the served surface is the only writer** (one writer per durable store: the single-writer posture). **The per-document read is a plain read (N-2(a)):** the document item's three statements (`get_document`'s head/nodes/edges) run **without a transaction**, and **the sandwich is what excludes the tear** — a document write is a change-rowing *served* mutation, so it cannot land inside a window in which `w1 == w2`. That removes an unverifiable isolation dependency and a per-document lock class in one line: no transaction, no lock, no writer starvation. The **page** is likewise **not** one transaction (a page-wide transaction cannot contain a meaningful committed-state token, which is the Blocker's core). **What this is still not:** not a point-in-time read of the store (§4.6's refusal stands) and not a guarantee that **all** pages share a watermark — pages are separate requests, so the watermark is the consumer's check. | **`store.rs:4602-4625`** (the committed pair, and the trim-proof `max`); **`store.rs:4738-4785`** (`write_change_on`: row **and** head inside the writer's txn); **`store.rs:4830-4831`** (`record_bookmark` is after the commit — the reason `commit_epoch()` is unusable); §1.3; §4.6's refusal; N-1/N-3's scope |
| **WX-4** | **THE SNAPSHOT TOKEN SET** | the head carries **`format`** (`"provident-graph/1"`), **`format_version`** (`1`), **`wiki_id`** (the field's spelling of §4.1.1's `wikiId`), **`watermark`** (**WX-3's committed change head**, a decimal string), **`limit`**, **`cursor`**, **`complete`**, **`retry`**, **`counts`** and **`ontology`** (WX-5/v). Each item carries its own `revision` (documents) or its fact's `updated_at` (facts). **`watermark` is monotone and restart-stable by construction** (F-1/F-7): it is a **max over persisted state** — the `Meta{name:'head'}` row is written in place, never trimmed, and the row-max term is the trim guard — so a reopen cannot rewind it and a stale cursor cannot be re-accepted after a restart. **The value's space, stated:** it is the adapter's **change sequence** — the same number a `commitToken` and the feed cursor carry, because that is what `write_change_on` writes and what the open path restores — and **not** relate's `relate:<n>` bookmark. The export uses it as a **coherence token only**: it is never a feed position, there is no `resync_required` and no floor check, and the un-trimmed `Meta{head}` term is what makes it trim-proof. **`cursor` is `"<watermark>:<ordinal>"`** — the same `<decimal>:<decimal>` shape as the landed U4/ER-01 resume token, where the second term is the **item ordinal already delivered** (not a page number, §4.3). **No `last_seq` and no `commitToken` is exported** per fact: `FactView` carries **neither** (F-16) — the **stored `:Fact.last_seq`** is not exported, it is a *write precondition*, and a future restore must **regenerate** preconditions rather than import them (`SHOULD-P1`'s two value spaces are the reason it must not travel). **Corrected rationale (F-8):** the watermark is **not** chosen because "the change sequence does not move on a fact write" — fact writes **do** write change rows (`create_fact`/`update_fact`/`delete_fact`); it is chosen because it is **committed state that is monotone and restart-stable**, which `commit_epoch()` is not. **Accepted churn:** any committed change-rowing write (any wiki) moves it, so a live export restarts (`ER-01-WATERMARK-CHURN`). | WX-3's citations; ER-01 §11/§13; `src/facts/mod.rs:77-87` (`FactView` has no `last_seq`); `docs/defects.md` `SHOULD-P1`, **`WATERMARK-COMMENT-DRIFT`** (Appendix D); `src/bin/gnosis_server.rs:1006` (the cursor shape) |
| **WX-5** | **WHAT A WIKI EXPORT CONTAINS** | **(i) the wiki record** (`{wiki_id, name}`, §4.1.2); **(ii) every document in the wiki**, in the **`result` member of `GET /documents/:id`** (F-9) — `document_id`, `wiki_id`, `revision`, `state`, `graph {nodes, edges}`, `title`, `created_at`, `updated_at`, `tags`, `author`, plus the **C4b `attests_*` binding fields where present** — so a fiat attestation document is exported as an **ordinary document** (its binding rides in the body; there is **no** separate "reference state" item to look for); **(iii) the wiki's facts**, as the **E1 `FactView` verbatim** (F-16) — including the `attestation` block where the fact's coordinate was set by `approveFact`, so a fact's fiat provenance travels with the fact; **(iv) the wiki's size**, `counts {documents, facts}` (the wiki's, not the page's — the E1-4 rule); **(v) the store's registry summary**, `ontology {version, registry_schema_version, counts {node_types, relationship_types, properties, constraints}}` — **counts of custom entries only** (the seven built-ins are never counted, `src/ontology.rs:366-372`), **no errors, no `valid`, no versions log, no built-in definitions, no declared names** (F-5), explicitly **store-scoped metadata**, not a state claim about this wiki's rows (INV-EX-9). **The item stream is OPEN by `kind`:** a consumer **must ignore** an item whose `kind` it does not recognise — it must not refuse the page, drop the rest of it or fail the artifact — because that is what makes a later **additive** item family (e.g. §8.3's `instance`) non-breaking (**T-EX-18**). **Ontology instances/annotations are NOT in v1** (F-6, D-EX-6). **An empty wiki is not a `404`:** it is a `200` with `items: []` and `complete: true`. | §4.1.1–§4.1.3; §4.3.1–§4.3.2; `src/store/mod.rs:197-240` (`Document`); `src/facts/mod.rs:77-87`; §14.10 clause 8 (the C4b binding); **`src/ontology.rs:419-438`** (camelCase body — the divergence in §4.2); §8 D-EX-5/D-EX-6 |
| **WX-6** | **WHAT IT DELIBERATELY DOES NOT CONTAIN** | **excluded, each with its reason:** **ontology instances/annotations** — v1 out (F-6): the only accessor is **type-scoped, document-filtered and wiki-blind** (`list_ontology_instances(type_name, page, page_size, document_id?, node_id?)`, `store.rs:3752-3759`), so a per-wiki projection needs a **new accessor, a wiki join, a pinned order and a count** that do not exist; **the registry body** — definitions, built-ins, `valid`, `errors` and the `versions` log are **out** (F-5): it is a **cross-wiki** artifact and a revalidating read, and only the four counts + `version` + `registry_schema_version` survive; **rules and waivers** — consumer-authored `should` policy records (§4.9), not graph content, and a mirror must not silently inherit another instance's policy (D-EX-7); **the query-audit log**, **the change feed**, **cursors, the retention floor** — instance-local; **every derived artifact** — vector/lexical indexes, fusion scores, the incomplete view, a community's derived state (§4.2.7.2, and not portable); **the durable store's on-disk artifacts** — checkpoint, WAL/journal files, format headers, epochs (§2.5); **document history** — the current revision only (N-EX-8); **secrets and host state** — the boot token, provider configuration, file paths, environment; **`last_seq`/`commitToken`** per fact (WX-4). **The registry's scope is a finding, not a preference:** `declare_ontology_type`/`_property`/`_constraint` are keyed by `(entity, type, …)` with **no wiki term** (`store.rs:1372/1467/1680/1969`), so there is **no "this wiki's ontology"** — a per-wiki subset would have to be invented, and inventing it is how a second source of truth starts. | §4.2.7.2; §4.9; §2.5; `store.rs:3752` (the instance accessor's signature); `store.rs:1372` (`ontology_registry` is store-wide and revalidating); §8 D-EX-5/D-EX-6/D-EX-7 |
| **WX-7** | **THE PAGE, THE CURSOR AND THE OVER-CAP OUTCOME** | `limit` is **1..=100, default 50** — **an unparseable, a zero and an over-100 `limit` are all the same `400 validation_error` naming the parameter and the bound**, which is the **record family's own practice** (`parse_should_list_window`, `src/bin/gnosis_server.rs:1745-1753`; F-17), not a new rule. `cursor` is absent (start at ordinal 0) or `"<watermark>:<ordinal>"`; a **malformed** cursor (`"abc"`, `"1:"`, `":2"`, `"1:2:3"`, negative) is **`400 validation_error`**; a cursor whose watermark **differs** from the freshly-read one **restarts at ordinal 0** with the current watermark (the landed `effective_page` rule, `:1042`), and the consumer **must** treat that as "discard what you have" (WX-11). **The `400` is a deliberate divergence from §4.6 case (iii)** and is recorded as such in **WX-13**. **The `retry` outcome (F-13):** when WX-3's window keeps moving, the answer is **`200`, `retry: true`, `items: []`, `complete: false`, and the cursor the request carried** — the consumer **must not** treat it as progress, and the route never answers 503 for it. **Boundedness (F-2):** a page carries **at most `limit` items** and **there is no byte bound** — the engine has none (**P-1**), and this route inherits that gap (**R-EX-10**, N-EX-11) rather than borrowing a *request* cap (`MAX_BATCH_BODY_BYTES` is a request bound, `src/wire/batch.rs:93`) for a response. The reader materialises **one document at a time**; `complete` is `true` **iff** this page contains the last item of the walk; an ordinal at/past the end is a `200` with `items: []` and `complete: true` (the family's past-the-end rule), never a 404/416. | `parse_should_list_window` (`:1745-1753`); `:1042` (`effective_page`); §14.11 clause 1 (page bounds, past-the-end); **`docs/defects.md:174` (`P-1`)**; **WX-13**; §6 INV-EX-4 |
| **WX-8** | **THE ORDER AND THE DETERMINISM** | Items are ordered **documents** (`document_id` ascending, the store's string order), then **facts** (`fact_key` ascending) — the same order the family's own reads use (`ORDER BY doc, id`). **Nothing time-varying is in the body:** no `exportedAt`, no request id, no random salt, no `HashMap` iteration order, no clock read. Therefore two exports of an **unchanged wiki** are byte-identical — head, `watermark`, `cursor`, `counts`, `ontology` and items — **provided the registry is unchanged too** (G5/F-7): a declaration changes `ontology.version`/`counts`, and that **must** change the bytes, because it is a change to the store's vocabulary. **`watermark` is part of that identity**, so "same bytes" is a claim about **one** wiki at **one** committed head, which is the only claim worth making. | ER-01 §13's stable ordering; `list_wiki_nodes`'s `ORDER BY doc, id`; §2.1 G5; §6 INV-EX-3 |
| **WX-9** | **NO NEW ERROR CODE — ARGUED, AND TOTAL (F-14)** | The §11 table **stays 24 rows** and `StoreError` **24 variants**. The set is **complete for this route** and each member is an existing row: **`400 validation_error`** — the `limit` and the malformed-cursor shapes (`ValidationError` is exactly a request-shape failure); **`404 wiki_not_found`** (FS-2); **`502 engine_error`** (FS-9) — a stored row that cannot be decoded into a `Document`/`FactView`; **`503 persistence_unavailable`** (the fold's row) — the fenced handle, i.e. a relate `Storage` error surfaced through `store_error`'s one mapping (`port.rs:1545-1550`), **nothing landed**; **`401 unauthenticated`** — **transport**, §14.5's closed outcome, **never** a §11 row; and **`200 retry: true`** for WX-3's moving window (F-13), which is **not** an error at all. **`engine_unavailable` (FS-8) is deliberately absent:** the route **never gates on READY**, so "not ready" cannot arise — that is precisely why revision 1's 503 was the wrong class. **Specifically refused:** no `stale_revision` (§4.6 + `RESERVED-ERRVARIANTS-DISCIPLINE`); no `export_too_large` (there is no unservable request — the bound is item-count and one item always fits, WX-7); no `export_incomplete` (incompleteness is normal traffic, carried by `complete`); no `resync_required` (**the export is not the feed**); no `not_found`/`fact_not_found` (the route addresses a wiki, never a document or a fact). **The reverse lookup and the enumerators are untouched**, so `code_table()`, `from_wire`, `server_status`, the golden vectors and every hand-maintained variant list stay green. | §11 (the 24 rows), §5 (the map's closure rule); durable-store §2.14; §14.5; `port.rs:1545-1550` (`store_error`'s mapping); er-01 §3.6 |
| **WX-10** | **THE TRANSPORT BOUNDARY AND THE REFUSAL NESTING** | A **plain-JSON** read: `Content-Type: application/json` exactly, **no F2 envelope**, and **every** refusal is the **top-level** `{code, message}` shape (the paged-read convention: `GET /changes`, `GET /wikis/:id/nodes`, the fact reads) — the envelope's `payload.error` nesting belongs to the write families and is **not** used here. The route requires the boot's Bearer token like every non-exempt row (only `GET /engine/status` is exempt); a token-less request is the closed **`401 unauthenticated`**, not a §11 row and not a policy decision. **No consumer may parse a `message`** (its wording is unpinned, the `WCS` M-6 precedent). | §14.5; §14.11 clause 7; P1a's NEW-2 transport posture |
| **WX-11** | **CONSUMER OBLIGATIONS** | a consumer **may** rely on: (a) **every document item's `document` being exactly the `result` member of `GET /documents/:id`** (F-9), so an existing document decoder works unchanged once it is pointed at the member; (b) **all pages of one artifact sharing one `watermark`** *if it checks it* — and the obligation is the check: **a page whose `watermark` differs from the first page's means "discard and restart", not "append"**; (c) the concatenation of all pages from a cold start containing **each item exactly once** (INV-EX-5); (d) `counts` describing **the wiki**, not the page (the E1-4 rule), computed in the same window; (e) the item stream being **open by `kind`** — **a consumer must ignore an item whose `kind` it does not recognise**, never refuse the page or fail the artifact on it (WX-5, **T-EX-18**; this is the rule that lets §8.3's additions stay additive). A consumer **must not**: treat the artifact as a source of truth or reconcile *engine-ward* from it (INV-EX-7); assume a document's `state`/reference `state` is a *fresh* derivation on its own store (it is the **exporter's** derivation at that watermark); read `ontology` as wiki-scoped or as a claim about this wiki's rows (WX-5/v, INV-EX-9); assume `last_seq`/`commitToken` is anywhere in the body (WX-4); **treat `retry: true` as progress** (WX-7); parse a `message`. **Retention:** an export is **not** a retention guarantee — the engine may trim its journal (§2.15) and may delete documents between two exports; a consumer that needs a copy **keeps its copy**. | ER-01 §13 (E1-4); §2.15; WX-4/WX-5/WX-7; §6 INV-EX-5/INV-EX-7/INV-EX-9 |
| **WX-12** | **WHAT THIS UNIT DOES NOT DO — RESTORE IS NOT IN IT** | **An export is not an import, and this unit adds no restore path.** Importing a single wiki needs **its own contract**, and **nine** reasons are named so nobody assumes one: **(a) id allocation** — the receiver's `documentId`/`wikiId` come from the store's monotonic counter (`ID-SCHEME-RECONCILE-MONOTONIC`), so a restored document either keeps a foreign id (colliding with the receiver's `next_id` after a reopen, §2.7) or is re-allocated, which breaks every citation **and every `attests_replaced_document`** that names it; **(b) revision and precondition semantics** — a restored document lands at what `revision`, and what does a caller's `base_revision` mean across the restore (§4.1.4, §2.6)? **(c) fact-key and annotation collisions** — `(wikiId, factKey)` is unique per wiki (§4.3.1) and the annotation label is entity-scoped (`Ont_<entity>_<type>`); **(d) constraint validation** — the receiver's native constraints and `INIT_CONSTRAINTS` (7) must hold over the imported rows; **(e) the store-global registry** — an imported wiki's types may not exist on the receiver, and declaring them mutates **other wikis'** vocabulary (WX-6); **(f) feed and token meaning** — would an import write `:Change` rows (with which `seq`?), and what does a `commitToken` mean across a restore (§2.13)? **(g) document state (F-15)** — `publish`/`archive` are **transitions with preconditions** (§4.1.1: `DRAFT→PUBLISHED→ARCHIVED`, `ARCHIVED` terminal, `Unpublished` only from `PUBLISHED`), so an artifact that records `state` does not record **how** the document got there, and a restore must decide what a `PUBLISHED` or `ARCHIVED` import *is* (a transition? an initial state? a refused import?); **(h) the fiat attestation's event chain (F-15)** — an attestation document and the fact's re-pointed coordinate are exported, but the **approval event** (which op, which caller, which prior coordinate, in which order relative to other ops) is not a record in the artifact, and the `attests_replaced_*` ids name documents that may be re-allocated on the receiver — so the audit trail can be **structurally preserved and factually wrong**; **(i) cross-wiki citations dangle by design (F-15)** — a fact's citation into another wiki is exported **marked** (WX-5/INV-EX-6), not followed, so a restored wiki points at documents that do not exist on the receiver, and the receiver's `UnresolvedReference` gate (§4.4.3) would refuse the publish that the source instance answered `200` for. **Whole-store restore from the durable checkpoint remains the restore path** (§2.5: `open` = recover-or-refuse, the only recovery path). **This is not designed here and it is not optional:** under the user's 2026-12-22 ruling the **primary consumer is backup**, so **import is the required follow-up unit** (D-EX-7) — these nine reasons are its scope, and it will need its own gate, its own clauses and its own census (D-EX-1's contract does not shrink it). | §4.1.1/§4.1.4, §2.5–§2.7, §2.13, §2.15; §4.3.1, §4.4.3; `decisions.md` `ID-SCHEME-RECONCILE-MONOTONIC`; §4.2.7.2; §14.10 clause 8 (the attestation) |
| **WX-13** | **THE DIVERGENCE RECORD — §4.6 case (iii) is amended for this route (F-4)** | **The rule being diverged from:** §4.6 case (iii) and its landed implementation (`effective_page`, `src/bin/gnosis_server.rs:1042-1070`) treat an **uninterpretable** cursor as *"start at the first page"* — a silent restart, which is right for a **list** whose pages stand alone. **The divergence:** on this route a **malformed** cursor is **`400 validation_error`** (WX-7), and **only** a cursor whose *watermark differs* restarts. **Why:** an export's pages are **concatenated into one artifact**, and its cursor position is an **item ordinal**, not a page number — so a silent restart on a *garbage* cursor would re-serve items the consumer has already appended, i.e. **duplicate content in a backup path**, which is a data-integrity defect rather than a convenience. The two cases are therefore **split by cause**: *uninterpretable* is a caller error and refused; *stale watermark* is normal traffic and restarts (as landed). **The amendment is scoped to this route only** — `GET /changes`, `GET /wikis/:id/nodes`, `/edges`, `/facts` and `/incomplete` keep case (iii) unchanged — and it is **citable by this clause id**, so a later unit either keeps it or re-opens it deliberately. **Asserted by T-EX-5(ii)**, which pins both sides: the `400` here, and the restart behaviour on the sibling pager. | §4.6 case (iii); `src/bin/gnosis_server.rs:1042-1070`; WX-7; T-EX-5; S-EX-9 |

---

**Dated restatement (REVISION 6, 2026-12-24) — `WX-3`, `WX-5`, `WX-11`.**
`WX-3`'s pin is now the **pair** `(watermark, ontology_version)` (both required,
either moving ⇒ discard and restart; the engine does **not** restart on the
version alone — the check is the consumer's). `WX-5(v)` is now **this wiki's**
registry, not the store summary; `WX-5(iv)` counts gain `instances`;
`WX-5`'s item stream gains the `instance` kind (2 ⇒ 3). `WX-11(b)` extends the
discard-and-restart check to the pair; `WX-11(d)` puts the block inside the
wiki's claim. The full record is **REVISION 6** at the head of this document;
`D-EX-5`/`D-EX-6` and `INV-EX-9` carry their own dated markers in §6/§8.1.

## 4. The wire surface (the owner's four questions, answered)

### 4.1 The exact route, and why a method family is a real cost

**The route is `GET /wikis/:id/export`, with the wiki in the path and the two
paging arguments (`limit`, `cursor`) in the query.**

Why not a method token (an `exportWiki` inside an F2 envelope)? Because a method
token means **a method family**, and a family is not free in this codebase:

- a **`wire/` codec module** — a request type, a response type, an encoder and a
  decode-then-validate path (`src/wire/`'s shape, §6/§7 of the wire contract);
- a **method enum** with a `FromStr`/`Display` bijection, a `UnknownMethod`
  arm and its own conformance cells (the `CrudMethod`/`OverrideMethod`/
  `BatchMethod` precedent, each of which owns a table and a codec);
- an **`ENGINE_ENDPOINTS` guard** — that table is the 11-row CRUD bijection
  (`route_bijection_crud_paths_equal_engine_endpoints`'s filter,
  `src/wire/graph.rs:57`), and a new family either widens it (an 11-row frozen
  table **moves**, with every pinned assertion that reads it) or needs a second
  guard of its own;
- **and it buys nothing.** A GET with two query parameters needs no envelope, no
  `caller`, no `authorship`, no `schemaVersion` and no request body — the
  envelope exists to carry a **method + typed args**, and this route has
  neither. The plain-JSON paged-read family already exists and already crosses
  the wire (`GET /wikis/:id/facts`, `/nodes`, `/edges`, `GET /changes`).

**The census arithmetic is what makes this a forced choice, not a taste:** one
GET path costs exactly **+1 row, +1 path, +1 registration, +1 non-exempt AUTH
row** (§5.1). A family would also cost the `ENGINE_ENDPOINTS` question, which is
a bigger change than the whole unit.

### 4.2 The response shape

The head (`format`, `format_version`, `wiki_id`, `wiki`, `watermark`, `limit`,
`cursor`, `complete`, `retry`, `counts`, `ontology`) plus a
**homogeneous-by-discriminator** `items` array of `{kind, …}` objects. The
discriminator is required rather than a per-family array because the families
share **one** cursor space: a consumer that resumes at ordinal *n* must not have
to know which family *n* fell into.

**Casing — two spellings, stated (F-5).** The export's **own** head and item
envelope are **snake_case**, like the plain-JSON family's own fields (`page_size`,
`watermark`). The **embedded** bodies keep their landed spelling: a document
keeps the `Document`/`Node`/`Edge` serde spelling (`document_id`, `created_at`,
and inside the graph `fact_key`/`target` — snake_case,
`src/store/mod.rs:155-240`) and a fact keeps `FactView`'s
(`fact_key`, `document_id`, `updated_at`, `authorship` — snake_case,
`src/facts/mod.rs:77-87`). **The one divergence is the ontology projection:**
`GET /ontology`'s body is **camelCase** (`#[serde(rename_all = "camelCase")]`,
`src/ontology.rs:419-438`), and the export **does not embed that body** (WX-5/v) —
it carries its own **snake_case** block. A consumer must not expect
`GET /ontology`'s field names here, and that is deliberate: embedding that body
would import F-5's disclosure and its revalidation with it.

**REVISION 6 (2026-12-24).** The block is now **this wiki's registry** (OW-14),
still snake_case all the way down — a declaration's property spells
**`value_type`**, not `valueType` — and the `instance` item is the one camelCase
island (the landed read's `identity.documentId`, `wikiId`). **`counts` now has
three members** — `documents`, `facts`, **`instances`** — one per item family.

**The item stream is open by `kind` (a close-out requirement, 2026-12-22).**
`items[i].kind` is a **discriminator, not a closed set**: a consumer **must
ignore** an item whose `kind` it does not recognise — it must not refuse the
page, skip the rest of the page, or fail the artifact — and a producer that adds
a kind later is therefore **additive**. This is the single rule that lets
§8.3's speculative families (`instance`, and any future one) ship without a
breaking change, and it is why the four speculative items are priced as
*additive* rather than as **D-EX-1's** and **D-EX-2's** rejected alternatives
(which would have changed the artifact's shape itself). **T-EX-18** asserts it
with an injected unknown kind.

### 4.3 Paging, the cursor, and the over-cap outcome

**The idiom is the ER-01 snapshot-paged envelope, with the page number replaced
by an item ordinal.** That is a deliberate, argued divergence:

- ER-01's `{"items", "total", "page", "page_size", "cursor", "watermark"}` with
  `cursor = "<watermark>:<page>"` is the landed idiom, and it is right for a
  **list** whose pages are independently meaningful.
- An export's pages are **concatenated into one artifact**. A `page` number is
  useless without a byte bound (there is none, WX-7): the day a size bound
  arrives, page *n+1* would start at `n × limit` and **skip** what a truncated
  page held. The position is what addresses, so the cursor carries the
  **position**; it keeps the family's `<decimal>:<decimal>` shape, so a consumer
  that already treats the family's cursor as opaque needs no new parser.
- `total` is not a term of the cursor either: `counts` gives the wiki's size, and
  the ordinal is what addresses.

**Over-cap outcome:** `limit` outside `1..=100` (or unparseable) is **one**
`400 validation_error` naming `limit` and the bound (the record family's own
practice, WX-7). **There is no other cap** — the item count is the bound, and
the byte gap is P-1's (F-2, R-EX-10). No new code — WX-9.

**The `retry` outcome** is not an error and not a page: `200`, `retry: true`,
`items: []`, `complete: false`, and the same cursor back (F-13).

### 4.4 The format, and the contents boundary

**The per-document payload is the `result` member of `GET /documents/:id`,
labelled `format: "provident-graph/1"`, `format_version: 1`** (F-9: that route is
envelope-shaped — `{schemaVersion, idFormat, payload: {method, resultVersion,
result}}` — so the identity claim is about the **member**, and the export's own
response carries **no envelope**). The argument is not "JSON is nice": it is that
a **second** serialisation of the same graph is a second representation whose
equivalence the engine could not establish — the same reason §4.2.7.2 gives for
derived indexes, and the same reason the settings review refused a compiler.
Whatever `GET /documents/:id`'s `result` member is today **is** what crosses this
wire; the export may not disagree with it.

**Honest gap, marked:** this repo contains **no `provident-graph/1` schema
document**. The format name is the suite's canonical push contract
(`docs/decisions.md` `GRAPH-PUSH-FORMAT`) and `gnosis.md` §4.1.1/§5.2 name it; the
**only** serialisation that exists here is the `Document` serde body. If the
suite's `provident-graph/1` is *not* that body, the reconciliation is an
**upstream ask** (`docs/HANDOFF.md`), not something this unit may invent (§7.3
U-2).

The **contents boundary** is WX-5 (included) versus WX-6 (excluded). The four
genuinely open content questions — facts inline or on their own route, the
store-level ontology summary, instances/annotations, rules/waivers — are
**§8 D-EX-4…D-EX-7**, repriced in revision 2.

### 4.5 Read-only, and how a test sees it — non-vacuously (F-5, F-12)

WX-2 is stated as a set of **observables**, not a promise: `revision` per
document, `updated_at`, `epoch()`/`commit_epoch()`, `change_cursor()`,
`retention_floor()`, the `/changes` feed's length, the incomplete view's
`watermark`, **and the ontology's `valid`/`errors` result** are each snapshotted
before and after any number of exports and must be **unchanged** (§9 T-EX-9(i)).
The **ontology half is the one that could be vacuous**, so it is asserted two
ways (T-EX-9(ii)/(iii)): a **dirty-write-then-export** cell (mutate a document so
the registry is dirty, export, and read the *next* `GET /ontology` — its
validation must still run, proving the export did **not** clear the flag), and a
**source census** over the export path that fails if `revalidate` or
`ontology_registry` appears in it. The one thing a test **cannot** assert
in-process is "no lock is held after the response"; the falsifiable form is the
source census (no **lock guard** — `Mutex::lock`/`RwLock::read`/`RwLock::write` —
outlives the handler body, the `P-IM-44` source-text precedent) plus the
behavioural cell that a second request is served while a first is in flight.

---

## 5. Census delta and the pinned assertion sites

### 5.1 The delta at the export unit's own base (post-settings) — **figures dated 2026-12-22, base `main` @ `44e4857`, DECIDED order**

**Ordering — DECIDED (user, 2026-12-22): the settings unit lands FIRST, then
this one.** The settings proposal pins **three** record routes to rows
**42–44**, and its own approved-but-unimplemented census is
**`41 → 44` rows / `35 → 37` paths / `36 → 38` registrations / `40 → 43`
non-exempt AUTH, executed `267 → 279`, caps re-budgeted to `400` via `P-IM-47`
`61 → 49`** (`wiki-compilation-settings-review.md` §6.1/§6.2 — **consumed as
given; no figure of that document is edited here**). Therefore **this route is
row 45, appended after row 44**, and the figures below are stated **against that
base**, not against `main`'s 41 rows.

**The pre-ordering figures are a DATED RECORD, not guidance.** Before the
decision this document said `41 → 42` rows, `35 → 36` paths, `36 → 37`
registrations, `40 → 41` AUTH, executed `267 → 271`, offset `P-IM-47` `61 → 57`.
**Those apply only if the order were reversed** (export first, settings routes
then 43–45); they are kept so a reader of the revision history is not misled, and
they must not be used as the unit's target.

| figure | at base (post-settings) | after | derivation |
| --- | --- | --- | --- |
| `route_bijection()` rows | **44** | **45** | one row appended **after row 44** (`GET /wikis/:id/export`). **The row count is the authority.** |
| distinct paths | **37** | **38** | one new path; the route is GET-only, so it is **not** an eighth two-verb path — `TWO_VERB_PATHS` stays `[&str; 7]`, and `45 − 38 = 7` holds. |
| live `router()` registrations | **38** | **39** | one `.route(` per new path (the pinned style); the pre-growth `+1` "one legacy path registered twice" term is unmoved. |
| non-exempt AUTH rows | **43** | **44** | rows − 1: `GET /engine/status` stays the single exemption. |
| `ENGINE_ENDPOINTS` | **11** | **11** | CRUD table only; no CRUD path is added (N-EX-5). |
| §11 wire codes / `code_table()` | **24** | **24** | WX-9's argument; nothing is unrepresentable. |
| `StoreError` variants | **24** | **24** | same. |
| closed `/changes` `kind` set | **21** | **21** | a read emits no row and advances no cursor (WX-2/WX-6). |
| `BATCH_METHODS` | **8** | **8** | the batch allowlist is **writes**; a read is not an op. |
| `INIT_CONSTRAINTS` | **7** | **7** | no eighth constraint. |
| `registrySchemaVersion` | **3** | **3** | no record-format change (the export reads a summary, it does not migrate anything). |
| `P-IM-44` cases / executed / cap | **86** / **95** / **95** | **88** / **97** / **97** | the matrix is `NON_EXEMPT_ROWS × 2`: `43 × 2 = 86 → 44 × 2 = 88`; the row is **cap-equal**, so its cap follows its executed count (§5.3). |
| `P-IM-48` cases / executed / cap | **90** / **90** / **90** | **92** / **92** / **92** | `+2` on the seam/corpus row; cap-equal again (§5.3). |
| `AUTH_EXECUTED_TOTAL` | **279** | **283** | `+2 +2` in the capped layer (`279 + 4`), plus the conformance target's uncapped `+2` ⇒ **`+6` across the instruments** (§5.3). |
| `AUTH_CAP_TOTAL` / `pinned_caps` | **400** / `[95,40,31,49,90,40,55]` | **400** / `[97,40,31,45,92,40,55]` | the two cap-equal rows move and `P-IM-47` is the offset: `97+40+31+45+92+40+55 = **400**` (§5.3). |

**These figures are a reading, not a promise (F-10).** They are dated at the base
above; the **durable artifact is §5.2's site list**, and every literal there is
re-derived at red time. A later unit that moves the table before this one lands
does not falsify this document — it falsifies a *number* in it, and §5.2 is where
the number lives.

**The arithmetic, checked rather than invented:** **`rows 45 = paths 38 + 7`**
two-verb paths — `/documents`, `/documents/:id`, `/wikis`,
`/ontology/instances`, `/wikis/:id/rules`, `/wikis/:id/waivers` and the settings
unit's **`/wikis/:id/settings`** (`TWO_VERB_PATHS` `[&str; 7]`). The export adds
one path and no two-verb path, so the difference **stays 7**; the settings
document implies the same identity at its own base (`44 = 37 + 7`) even though it
does not print it, and **this document states it here because a reader must be
able to check the sum, not trust it**. Then **`registrations 39 = paths 38 + 1`**
(the one legacy path registered twice — that `+1` is that path's registration
form, not an invariant) and **`AUTH 44 = rows 45 − 1`**.

### 5.2 The pinned assertion sites the unit must re-pin

**This is the list a unit actually goes red on**, modelled on
`wiki-compilation-settings-review.md` §6.1 (read from branch
`spec/wiki-compilation-settings` at `6fa2a1d`). It is **not** "three docs
figures": the route census is asserted in code and in tests in **fourteen files**
(two `src/`, twelve `tests/`, including one live target) plus **three docs**, and
a **name can appear twice for two different constants** — which is precisely how
a composition-only note misses a bare literal. **Line numbers are this pass's
readings at the base**; the *symbol* is the durable anchor and the Implementer
re-derives the number.

| site / literal | now | after | where (reading at the base) |
| --- | --- | --- | --- |
| `route_bijection()`'s table | 44 rows | **45** | `src/server.rs:149` (the table) **and** its own doc block above it (which states 44/37/38 after the settings unit and the unmoved set) |
| the bin's `router()` | 38 `.route(` | **39** | **`fn router`, `src/bin/gnosis_server.rs:2036`** (the counted registration span; the last append-discipline comment is at `:2131`) — *the revision-1 `:2055`–`:2131` range is re-pointed here by the clause, F-18* |
| `TOTAL_ROWS` | **44** | **45** | `tests/auth_transport_conformance.rs:183`, `tests/props_auth.rs:459` (**two** independent copies) |
| `NON_EXEMPT_ROWS` | **43** | **44** | `tests/auth_transport_conformance.rs:186`, `tests/props_auth.rs:462` |
| `NON_EXEMPT_ROWS`, **parsed from source** | **43** | **44** | **`tests/props_gnosis_server.rs:942`** — the census probe asserts the literal `== 43` for **both** AUTH files (F‑11: it is its own site, alongside the parsed `TOTAL_ROWS` at `:939-941`) |
| `ROUTER_ROUTE_CALLS` | **38** | **39** | `tests/auth_transport_conformance.rs:196`, `tests/props_auth.rs:467` (`tests/props_gnosis_server.rs:947` **parses** it from source, so it needs no edit) |
| `DISTINCT_PATHS` | **37** | **38** | `tests/auth_transport_conformance.rs:206`, `tests/props_auth.rs:473` |
| `TWO_VERB_PATHS` | `[&str; 7]` (the settings unit's seventh is `/wikis/:id/settings`) | **unmoved** | `tests/auth_transport_conformance.rs:211`, `tests/props_auth.rs` — **the export is GET-only and must not be added here**; a unit that adds it has mis-modelled the route |
| the request-encoding partition | 15 terms `= 43`; the landed unit joined `CLASS_SHOULD_READ` (`4 ⇒ 5`, 16 terms `= 44`) | **14 terms `= 44`** — **ERRATA E1b (2026-12-23): a new class `CLASS_EXPORT_READ = 1`**, and `CLASS_SHOULD_READ` stays **4** | `tests/auth_transport_conformance.rs`'s `CLASS_*` constants and the identity assertion. **The landed implementation joined `CLASS_SHOULD_READ` (`4 ⇒ 5`), which this line did not offer** — it offered `CLASS_EXPORT_READ = 1` **or** `CLASS_PAGED_READ 2 ⇒ 3`, recommending the former. **The ruling: `CLASS_EXPORT_READ = 1`** (the export is not a `should`-have record read and `CLASS_SHOULD_READ` is the wrong name for it), so the partition is **fourteen** terms summing **44**: `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 = 44`. **No other figure moves** — rows, paths, registrations, AUTH rows and every cap are identical under either spelling. The class-naming debt this leaves (`CLASS_SHOULD_READ` now means "the record-list reads", not "every read") is recorded in `docs/defects.md`, **not** renamed here: the rename would touch five units' pinned messages for no contract change |
| `P-IM-44` cases | **86** (`43 × 2`) | **88** (`44 × 2`) | `tests/props_auth.rs:1200-1206`'s message prints the corpus size; the matrix is `NON_EXEMPT_ROWS × 2`. **Its cap equals its executed count**, so the cap moves `95 ⇒ 97` |
| `P-IM-44` cap / `B_AUTH_IM44` | **95** | **97** | `tests/props_auth.rs:292` (`B_AUTH_IM44`), `:3807`'s `pinned_caps[0]` |
| `P-IM-48` cases / cap | **90** | **92** | `tests/props_auth.rs:333` (`AUTH_EXECUTED_IM48`, `90` after the settings unit), `:296` (`B_AUTH_IM48`, `90`), `:3807`'s `pinned_caps[4]`, and `tests/auth_transport_conformance.rs:2834`'s message |
| `AUTH_EXECUTED_TOTAL` | **279** | **283** | `tests/props_auth.rs:350` — post-settings the sum reads `95 + 35 + 8 + 12 + 90 + 26 + 13 = 279`; the two matrix rows move `95 ⇒ 97` and `90 ⇒ 92`, so the total gains **4** (`279 + 2 + 2`) |
| `AUTH_CAP_TOTAL` / `pinned_caps` | **400** / `[95,40,31,49,90,40,55]` (the settings unit's vector) | **400** / `[97,40,31,45,92,40,55]` (below) | `tests/props_auth.rs:360` (`AUTH_CAP_TOTAL`), `:3807` |
| the **offset** cap that holds `Σ caps = 400` | `P-IM-47` **49** (the settings unit's offset) | **45** | `tests/props_auth.rs:3807`'s `pinned_caps[3]` — executed `12`, so a 45-cap leaves 33 cases of headroom; **a unit that raises a cap without naming its offset lands a red register** (§5.3) |
| `IN_FORCE_ROWS` — the **composed** constant | composition, `= 44` after the settings unit's own term | **`+ EXPORT_ROW_GROWTH = 1`** | `tests/a2_override_routes_conformance.rs:243-256` — the unit **adds its own term** (`EXPORT_ROW_GROWTH`), it does not hand-edit the sum |
| `IN_FORCE_ROWS` — the **bare** literal | **44** | **45** | `tests/props_a2.rs:329` (a **second, independent** constant of the same name; asserted at `:1241`, `:1586`, `:2979`, whose message text also reads "44 paths") |
| the 405-class message | `(43 − 4 − 11 = 28)` | `(44 − 4 − 11 = 29)` | `tests/a2_override_routes_conformance.rs:924-930`'s assertion message |
| `p_im_3_route_bijection`'s bare literals | `44` / `37` / `7` / `38` | `45` / `38` / `7` / `39` | `tests/props_gnosis_server.rs:784`, `:877`, `:881`, `:883` |
| `table.len() == 44` | **44** | **45** | `tests/gnosis_server_conformance.rs:346`; `tests/ontology_live.rs:972` ("all 44 rows are routed" after the settings unit); `tests/blind_p2_gnosis_server_greens.rs:385`; `tests/batched_writes.rs:3816`; `tests/blind_batch_greens.rs:403`; `tests/blind_a2_override_routes_greens.rs:250`, `:288`, `:298` |
| the **derived-sum** site (F-18) | expression `… + 1` (post-settings: `… + 6 + 1 + 3`) | **the expression gains `+ 1`** and the message reads `45` | `tests/ontology_surface_conformance.rs:3888-3896` — the **expected value is a sum** (`PRE_ONTOLOGY_ROWS.len() + ONTOLOGY_ROWS.len() + 2 + 1 + 2 + 1 + 6 + 1 + SETTINGS_ROW_GROWTH`), so **only the expression gains this unit's term and only the message text is stale**; it is **not** a pinned row count and must not be "fixed" as one |
| the other row **sum messages** (each enumerates the growth terms) | `… = 44` | `… + 1 = 45` | `tests/blind_a2_override_routes_greens.rs:252`, `tests/blind_batch_greens.rs:415` ("44 rows over 37 distinct paths" ⇒ 45/38) |
| the docs' own census cells | 44/37/38/43 | 45/38/39/44 | `docs/decisions.md` (the unit's row), `engine-wire-contract.md`'s **new appendix**, `docs/HANDOFF.md`'s notice |

**Two names are deliberately listed twice** (`IN_FORCE_ROWS` composed *and* bare;
`TOTAL_ROWS`/`NON_EXEMPT_ROWS`/`DISTINCT_PATHS`/`ROUTER_ROUTE_CALLS` in **both**
AUTH files) because **two different constants carry each name** — and
`NON_EXEMPT_ROWS` appears **three** times once the parsed probe is counted
(F-11). A composition-only note reaches green and reddens a later unit.

### 5.3 The AUTH registers: **+4 in the capped layer, +6 across the instruments**, at the post-settings base

The base is the **settings unit's** vector, not `main`'s — that unit already moved
both matrix rows (+6 each) and spent the headroom. This unit's move is therefore
**smaller and must find its own offset**:

| instrument | row | cases at base | after | capped? |
| --- | --- | --- | --- | --- |
| `tests/props_auth.rs` | `P-IM-44` (the on-path matrix, `NON_EXEMPT_ROWS × 2`) | **86** (`43 × 2`) | **88** (`44 × 2`) | **yes** — cap `95 ⇒ 97` |
| `tests/props_auth.rs` | `P-IM-48` (the seam/corpus row) | **90** | **92** | **yes** — cap `90 ⇒ 92` |
| `tests/auth_transport_conformance.rs` | the on-path probe (`401` + `200`, one pair per non-exempt row) | 43 pairs | **44 pairs** | **no** — the target carries no cap |

So: **`AUTH_EXECUTED_TOTAL` `279 ⇒ 283`** in the capped layer (`+2 +2`), and
**`+2`** in the conformance target — **`+6` executed across the AUTH
instruments**, of which **four** are inside the ≤ 400 budget.

**The re-budget, as a rule and as arithmetic.** Two cap-equal register rows move
(`P-IM-44` `95 ⇒ 97`, `P-IM-48` `90 ⇒ 92`), adding **4** to `Σ caps`; the layer's
ceiling is `Σ caps = 400` (with `AUTH_CAP_TOTAL` pinned at exactly 400), so the
move is **offset, not absorbed**: **`P-IM-47`'s cap goes `49 ⇒ 45`** (executed
`12`, so 33 cases of headroom remain) and the vector lands **on 400** —
checked, term by term:

`97 + 40 + 31 + 45 + 92 + 40 + 55 = 400` ✔

The executed total and the cap total therefore move for **different** reasons:
executed `279 ⇒ 283`, caps `400 ⇒ 400`. **A unit that raises a cap without
naming its offset lands a RED register** — the PBT audit reads the sum.

**The `§14.11.1`-style AUTH class sum** (15 terms `= 43` after the settings
unit's two write + one read terms) becomes **fourteen terms `= 44`** — one new
term, **`CLASS_EXPORT_READ = 1`**, with `CLASS_SHOULD_READ` left at **4**
(*ERRATA E1b, 2026-12-23 — see §5.2's partition row: the landed join into
`CLASS_SHOULD_READ` was corrected to its own class*). Written out:
`11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 = 44`. The docs identity
in `engine-wire-contract.md` §14.11.1 and in the new appendix must be restated
with it; **that prose is a site**, not a comment.

### 5.4 What does not move, and why (the no-new-code argument, restated as a census)

`ENGINE_ENDPOINTS` **11** (no CRUD method, N-EX-5) · §11 codes **24** and
`code_table()` **24** and `StoreError` **24** (WX-9: every outcome has a row — the
four the export uses, plus the transport `401`) · the closed `kind` set **21** (a
read emits no row) · `BATCH_METHODS` **8** (the allowlist is writes) ·
`INIT_CONSTRAINTS` **7** · `registrySchemaVersion` **3** · `OVERRIDE_ENDPOINTS`/
`OverrideMethod` **4 / 4** · the golden vectors (§12 of the wire contract) — **no
new literal**, because this route has no envelope and no codec, so V-1…V-8 are
untouched and no new vector is owed.

---

## 6. Invariants

| # | invariant | why / cites |
| --- | --- | --- |
| **INV-EX-1** | **An export mutates nothing and holds nothing.** For any number of exports, no document's `revision`/`state`/`updated_at`, no `epoch()`/`commit_epoch()`, no `change_cursor()`/`retention_floor()`, no `/changes` row, no derived index, **no ontology revalidation (the dirty flag is not cleared and `valid`/`errors` are not rewritten)** changes; and no lock acquired by the request outlives the response. | WX-2; §4.2.7.2; `store.rs:4225-4243`; `SHARDED-RWLOCK-STORE`; T-EX-9 |
| **INV-EX-2** | **A page's token and a page's content are one committed state (F-1, rewritten).** `watermark` is the **committed change head** `max(Meta{name:'head'}.seq, max(:Change.seq))`, read **on the page's connection**; the token is reported only when the read **after** the content equals the read before it; and every commit **on the served surface** that changes a byte **the watermark claims** (`items`/`counts`) writes a change row **in the same transaction**, so **it cannot land without moving the token** — while the store-scoped `ontology` summary is **outside** that claim (INV-EX-9, N-1). Across pages, coherence is the consumer's check: one watermark per artifact, or discard. | WX-3/WX-4; T-EX-7, **T-EX-15**, T-EX-17; P-EX-1 |
| **INV-EX-3** | **Determinism, scoped (F-7).** Two exports of an **unchanged wiki** are byte-identical — head, watermark, cursor, counts, ontology, items — for any insertion history and any hash-map iteration order; **and the same holds across a restart**, because the watermark is a maximum over persisted state and cannot rewind. **Scope:** an unchanged *registry* is part of the premise (a declaration must change the bytes, G5). | WX-8; T-EX-10; P-EX-2 |
| **INV-EX-4** | **Item-boundedness (F-2(ii): the byte half is struck; E1b/M-3: the *body* half restated).** No page carries more than `limit` items, and the reader materialises **one document body at a time**, never the wiki's bodies. **What a page does read beyond its window is the wiki's two ordered id lists** — `O(#documents + #facts)` small rows (id columns only), once per attempt and hence up to `EXPORT_SNAPSHOT_ATTEMPTS = 3` times on a retry page; that is the ordinal space's price, not body materialisation, and the appendix records it as a residual. **There is no byte bound** — the engine has none anywhere (**P-1**), and a unit that wants one must land the write-side cap of §10's follow-up **first**; this clause does not claim it. | WX-7; N-EX-11; §2.1 G6; R-EX-10; T-EX-12; P-EX-5; E1b/M-3 |
| **INV-EX-5** | **Partition and completeness.** Concatenating all pages from a cold start yields **each item exactly once**; `complete` is `true` **iff** the last item is on that page; `counts` describes the wiki, not the page, and agrees with the concatenation. | WX-7/WX-11; T-EX-3; P-EX-4 |
| **INV-EX-6** | **Wiki isolation, with cross-wiki references marked but never followed.** Only the named wiki's documents and facts are items; a citation into another wiki carries its `wiki_id`/`cross_wiki` marking (the E1 projection) and the other wiki's content is **not** inlined. **The `ontology` summary is store-scoped, not wiki-scoped**, and discloses only counts, never a name or a row (INV-EX-9). | §4.1.2, §4.2.2 (`crosslink`); ER-01 §13; T-EX-11, **T-EX-16** |
| **INV-EX-7** | **No second source of truth.** The export is a **projection**; nothing derived from it is written back, and no engine path reads it. A mirror that diverges is a **consumer defect**, and the engine's copy remains the authority. | §4.2.7.2; WX-11; §7.1 R-EX-4 |
| **INV-EX-8** | **Provenance sufficiency.** What a consumer needs to trust the artifact and detect drift is **in the body**: `format`, `format_version`, `wiki_id`, `watermark`, and a `revision` per document — plus the registry's `version` for the store-vocabulary part (G5/F-7). Nothing requires a side channel, a header or an out-of-band note. | §2.1 G4; WX-4; T-EX-2 |
| **INV-EX-9** | **The ontology block is this wiki's registry, not metadata (F-5 as REVISED by REVISION 6, 2026-12-24; OW-14/INV-OW-9).** The block is **the named wiki's** registry — `version`, `registry_schema_version`, `wiki_id`, `wiki_term`, `definitions`, that wiki's `valid`/`errors` snapshot, its declarations and the four custom counts — so its `version`/`counts` **are** a claim about this wiki's declarations. It is still **not** a claim about the *enforced* schema (a constraint may be inert, §5.7), **not** the store's `distinct`/`wikis`, and the export path **must not revalidate** the registry to produce it (`validity_snapshot` computes into a local value and clears nothing). **REVISION 6's dated marker:** the pre-amendment sentence ("store-level summary … never a per-wiki claim, a validity claim, a list of names") is the **superseded record**, kept here as the dated record OW-14 replaces. | WX-5/v (REVISION 6), OW-14, `ontology-wiki-scoped-review.md` §5.7; `store.rs`'s `validity_snapshot`; T-EX-16; T-OW-50 |

**Dated restatement (REVISION 6, 2026-12-24) — `INV-EX-2`/`INV-EX-3`/`INV-EX-6`.**
`INV-EX-2`'s single token is now the **pair** `(watermark, ontology_version)`:
`watermark` still claims the items and `counts`, while the wiki's registry
version claims the ontology block (including the instance set). `INV-EX-3`'s
byte-identity scope now includes the wiki block and `ontology_version`.
`INV-EX-6`'s "the `ontology` summary is store-scoped" is superseded: the block is
the wiki's, and only a sibling's *authored* vocabulary is excluded (C-1's flagged
copies may travel).

**One named exception to the content token's scope (OW-S2c/AR2-07).** The
**provenance write** — a declare that clears `forked`/`forked_at` on an inherited
declaration (§8.1 C-1/N-1; `engine-wire-contract.md` §14.16 clause 8) — can flip
the block's `definitions` from `"inherited"` to `"own"` with **no** version bump,
hash change or log entry. It is the **one** block-visible write **outside** the
content token: no served route produces the pre-fork state it applies to (errata
E6), and a consumer must not treat a `definitions` flip as a version change.

---

## 7. Risks and alternatives

### 7.1 Risks

| # | risk | mitigation / status |
| --- | --- | --- |
| **R-EX-1** | **The mechanism's premise, scoped (F-1/N-3):** a commit **on the served surface** that changes a byte **the watermark claims** (`items`/`counts`) must write a change row, or the token does not move. Documents and facts do; the families that do not are **excluded from the claimed bytes**, and their only visible effect is the **store-scoped `ontology` summary**, which is outside `W`'s claim (N-1). **The premise is about routes, not the store:** the in-process plain mutators write no change row, so it also assumes the **served surface is the only writer** (single-writer per store). | This is a **property**, not an assumption: **T-EX-15** asserts a mutating route of each exported family strictly moves the watermark, **and** that a non-change-rowing write leaves `watermark` **unmoved** while (for a declaration) changing the `ontology` block (T-EX-16) — it no longer asserts the false "no served byte changed". If a later unit exports one of those families **into the watermark's claim**, this premise breaks with it and must be re-derived, not silently inherited. |
| **R-EX-2** | **The export becomes a load amplifier.** A large wiki exported repeatedly is a lot of reads, and the shell may have no rate limit. | No new lock (so no writer starvation) — and, since **N-2(a)**, no per-document transaction either, so there is no lock class to qualify — plus the item-count bound (WX-7) and the **bench obligation** named in §9.3. Rate limiting is **shell-side** (N-EX-10). |
| **R-EX-3** | **Watermark churn.** Any change-rowing write (any wiki) restarts a live export. | Inherited (`ER-01-WATERMARK-CHURN`), stated in WX-4, and cheap for the consumer (restart from 0 and compare bytes — the artifact is idempotent, INV-EX-3). |
| **R-EX-4** | **A trusted mirror.** A consumer stores the artifact, drifts, and answers "current" from it. | WX-11(a)–(e) + INV-EX-7: the watermark travels with the bytes, "current" requires a fresh export, and the engine stays the authority. **Now sharper (F-3):** the shell-rendered mirror is the *consumer's* surface, and calling the artifact a "backup" without "portable" invites a restore attempt that cannot work (§2.3, R-EX-7). |
| **R-EX-5** | **Format drift.** `provident-graph/1` is not defined in this repo (§4.4). | The exported body **is** the `result` member of `GET /documents/:id`; a change to that body is a **`format_version` bump** and a gate-1 amendment; the reconciliation is an upstream ask (§7.3 U-2). |
| **R-EX-6** | **The attestation record is silently lost.** A mirror that reconstructs documents *without* the C4b `attests_*` fields loses the audit binding (the fields are `skip_serializing_if`-present, so a naive rebuild drops them). | WX-5(ii) exports the **landed body**, so the fields ride along by construction; T-EX-13 asserts it. **And the deeper limit is stated, not fixed (F-15(h)):** the fields record *what* was replaced, not the **event chain** that replaced it — a restore can preserve the binding and still be factually wrong (WX-12(h)). |
| **R-EX-7** | **"Export implies import."** A consumer will assume the artifact restores. | WX-12 (now **nine** reasons) + N-EX-1 + §2.3 state it; the unit owes a `docs/HANDOFF.md` notice. **No response field is invented to police it** (a `restorable: false` flag would be a wire promise about a route that does not exist). |
| **R-EX-8** | **The appendix number** — **CLOSED by the ordering decision (2026-12-22).** The settings unit landed first, so its refusal note holds **§14.12** and **§14.14 is this unit's number**, not a provisional one. | **Resolved:** `spec/wiki-compilation-settings` merged (PR #22) with its **§14.12** note, and this route is **row 45** — so Appendix C's `§14.14` lands **with this unit** and needs no renumbering. **The number remains not the contract** (the clause name is the anchor — the §8.1 precedent), so a later unit that inserts between §14.12 and §14.14 renumbers with a dated note. |
| **R-EX-9** | **The registry summary can lag or lead by one declaration.** `version`/`counts` are refreshed by the declaration write path, so a declaration committed between two exports **must** change the bytes (G5) — but a *reader* may see the pair mid-flight relative to a concurrent declaration. | Stated as **metadata, not a state claim** (INV-EX-9): the values are a summary, they are **not** covered by `watermark`, and a consumer must not use them to prove anything about the wiki's rows. The alternative — omitting them — is D-EX-5's third option. |
| **R-EX-10** | **The page is unbounded in bytes (F-2, promoted to High).** A wiki with 50 × 20 MB documents returns a 1 GB page. The engine has **no** per-document or per-response cap: **`P-1` is OPEN** (`docs/defects.md:174` — no `DefaultBodyLimit`/length cap anywhere in the bin, no over-cap fail-state, owner = a later transport unit). | **Named, not mitigated.** The item-count bound is the only bound (WX-7, INV-EX-4). The follow-up that restores a byte claim is **F-2(i)**: a **write-side per-document serialized-body cap** refused as the existing `validation_error` (no new §11 row), landed as its own unit **before** any clause here promises bytes (§10). Until then, a deployment that exports very large wikis is bounded by the process, exactly as `P-1` already says for every other route. |
| **R-EX-11** | **The token's read cost.** Each page reads the head twice (token → content → token), on a connection it opens itself. | Two cheap queries (`:Change` max + a `Meta` row) per page, and the per-document reads dominate. The bench (§9.3) records the page cost; a page with one document is three-plus-two statements. |
| **R-EX-12** | **A stale cursor is accepted after a restore.** | **Closed by construction (F-1/F-7):** the watermark is a **max over persisted state** and the `Meta{name:'head'}` row is never trimmed, so a reopen cannot rewind it; a cursor naming a watermark the store no longer holds is *older*, and an older watermark is by definition a different value ⇒ restart (WX-7), never a splice. |

### 7.2 Alternatives, and why each is refused or parked

| # | alternative | disposition |
| --- | --- | --- |
| **A-EX-1** | **One unpaged response** (the whole wiki in one body) | **Refused.** It materialises the wiki (G6), has no bound at all, and a large wiki would be unservable by any transport. |
| **A-EX-2** | **An SSE stream** (`text/event-stream`, an `export` frame family with `document`/`fact`/`done` events) | **Parked, not refused.** It is the right successor if a wiki is too large to page comfortably: it needs a new frame family (a `ChangeEvent`-like codec, a client switch, a `done` frame, an error frame) — a **bigger** cost than this unit and a **different** one (streaming semantics, reconnect, backpressure). The paged idiom is landed and the shell already reads it. |
| **A-EX-3** | **Compose it from the existing routes** (`/nodes`, `/edges`, `GET /documents/:id`, `/facts`) | **Refused.** No shared token ⇒ no watermark ⇒ no drift detection (§1.4); no document metadata/`revision`/`state` in the node/edge pages; N+1 proxy-hostile body-carrying GETs; and the composed artifact would be **unprovable** as one state. |
| **A-EX-4** | **A batch method** (`POST /batch` with an `exportWiki` op) | **Refused.** The allowlist is **eight writes**; a read in it is a second surface with a write-shaped response (`failedOp`/`applied`/`commitTokens`) that a read cannot fill truthfully. |
| **A-EX-5** | **A per-document conditional read** (`If-None-Match`, a document `ETag`) | **Parked.** It is a *diff* optimisation for a mirror, not an export; it needs an ETag definition (a canonicaliser decision, N-EX-9's cost) and does not deliver a wiki artifact. The export's watermark + determinism already gives artifact-level diffing. |
| **A-EX-6** | **Serve the durable checkpoint bytes as the artifact** | **Refused.** That is a **whole-store** artifact (every wiki plus the journal/meta head — and, after the relate cutover, no persisted derived artifact at all, `RELATE-CUTOVER-D3-LANDED`), it is a **restore** input (§2.5), and it is not a wiki. It also hands a consumer the store's on-disk format, which is not a wire contract. |
| **A-EX-7** | **Add a §11 row** (`export_too_large`) | **Refused.** No request is unservable: the bound is item-count and one item always fits (WX-7). A code whose generating step cannot run is barred by `RESERVED-ERRVARIANTS-DISCIPLINE`. |
| **A-EX-8** | **A container** (zip/tar + a manifest with a checksum) | **Refused for v1, parked with restore.** The container is a **restore** decision (N-EX-1) and the manifest's checksum is a canonicaliser decision of its own cost (WCS-9). A consumer that wants one can build it from the pages — determinism makes that safe (INV-EX-3). |

### 7.3 Unverified in this pass (marked, not assumed)

| # | item | why it could not be verified here |
| --- | --- | --- |
| **U-1** | **Whether a *plain* read on a fresh connection sees committed state** (the token's whole basis) | the read is `MATCH` over committed rows with no transaction — the store's own read path does this everywhere (`get_document`, `change_cursor`), so the *assumption* is the store's basic contract rather than a new one; but this pass **did not measure** it, and **T-EX-7** is the cell that does (a writer commits between the two token reads; the token must move). If a plain read could see uncommitted rows, WX-3's premise fails and the unit stops. |
| **U-2** | **Whether `provident-graph/1` *is* the `Document` serde body** | no schema document for the format exists in this repo; `gnosis.md` §4.1.1/§5.2 and `docs/decisions.md` `GRAPH-PUSH-FORMAT` **name** it. §4.4 states the consequence and the upstream ask. |
| **U-3** | **The `Meta{name:'head'}` row's own monotonicity across a trim** | `trim_changes_on` deletes `:Change` rows and writes the **floor**; the head is a separate single row updated in place (`store.rs:4779-4784`), and `restore_change_meta` takes the **max** of it and the surviving rows' max (`:4616-4621`). That is a **code reading**, not an executed test — T-EX-17 exercises the restart side, and a trim-then-reopen cell belongs to the unit. |
| **U-4** | **The per-page cost** | not measured; the unit owes a bench (§9.3), like SH-47's. |
| **U-5** | **Whether the registry's `version`/`counts` are current after a committed declaration** | the declaration write path refreshes the in-memory registry (the `ontology_registry` doc block says so, `store.rs:1367-1371`), and the **validity** half is what the dirty flag covers. That is a **code reading**; T-EX-16 is the cell that pins the counts, and T-EX-9(ii) the dirty-flag independence. |
| **U-6** | **§6.1 of `wiki-compilation-settings-review.md` as the model for §5.2** | that file exists **only on branch `spec/wiki-compilation-settings`** (commit `6fa2a1d`), not on this branch's `main`; §5.2's shape is modelled on it **as read from that commit**, and its `§14.12` is unmerged (R-EX-8). |
| **U-7** | **`get_document`'s tear, as a measured event** | §1.3 is a **structural** reading of `store.rs:5712-5790` (three statements, no transaction), not an observed interleaving. The unit's T-EX-7 turns it into a measured one — until then it is a defect *class*, not a reproduced defect. |

---

## 8. Decisions for the user

**Seven decisions are the owner's**, unchanged in number and id from revision 1;
**D-EX-5, D-EX-6 and D-EX-7 are repriced** (F-5, F-6, F-3) and their
recommendations changed where the review showed the old price was wrong. The
items settled here are listed in §8.2 so the owner can see what is *not* being
asked.

### 8.1 The seven — **RULED 2026-12-22** (decisions, not recommendations)

**Gate 1 closed with these rulings.** They are **in force**; §3–§6 are the
contract built on them. Two alternatives are **rejected** (a rejection is not
reversible without a new gate-1 review, because it changes the artifact's
shape); four are recorded as **future speculative features** (§8.3) because they
are **additive** to this contract.

**REVISION 6's dated marker (2026-12-24): `D-EX-5` and `D-EX-6` are
REOPENED → RESOLVED by the `ONTOLOGY-WIKI-SCOPED` ruling (OW-14/OW-15, C-5).**
The rows below are the **dated record** of the store-global rulings, not the
in-force contract: the block is now **this wiki's** registry, with `definitions`,
`valid`/`errors`, the declarations and the carried (bounded) `versions` log, and
the `instance` item kind is **in**. The full amendment is **REVISION 6** at the
head of this document.

| # | question | **RULED (2026-12-22)** | the alternative, and its disposition |
| --- | --- | --- | --- |
| **D-EX-1** | **The format and the per-document payload.** | **DECIDED as recommended: the `result` member of `GET /documents/:id`, byte-identical, labelled `format: "provident-graph/1"`, `format_version: 1`** (F-9's wording). No second serialisation, existing decoders work, and §4.4's upstream gap is named rather than invented around. | **A new canonical export serialisation** (a flat node/edge list, sorted keys, its own version): **REJECTED — not reversible.** It is a second representation of the same graph (§4.2.7.2 in spirit), a permanent dual-format burden, a canonicaliser + golden vectors (the WCS-9 cost), and every consumer would have to support both. Re-opening it is a new gate-1 review, not an additive feature. |
| **D-EX-2** | **Paged or single response.** | **DECIDED as recommended: paged** (G6). | **A single response**: **REJECTED — not reversible.** It materialises the whole wiki, has no bound at all (and the byte gap is P-1's, R-EX-10), and would make a large wiki unservable. |
| **D-EX-3** | **Streamed or paged.** | **DECIDED as recommended: paged JSON** with the item-ordinal resume cursor (WX-7). | **An SSE stream** (A-EX-2): **future speculative feature** (§8.3) — additive, because it adds a transport for the *same* items. |
| **D-EX-4** | **Facts: inline, or a per-wiki route of their own?** | **DECIDED as recommended: inline**, in the same cursor space (WX-5(iii)), carrying the E1 `FactView` verbatim (F-16: it has no `last_seq`). A wiki's facts are part of the wiki; one artifact missing them is not a copy. | **A separate facts route**: **future speculative feature** (§8.3) — additive, because it adds a *read*, not a different artifact. |
| **D-EX-5** | **The store-level ontology summary — what travels (F-5).** | **DECIDED as recommended: `version` + `registry_schema_version` + the four custom counts, and nothing else** — no definitions, no built-ins, no `valid`, no `errors`, no versions log, no declared names (WX-5/v, INV-EX-9). Honest, tiny, no cross-wiki disclosure of names, and it needs **no** revalidating read. **Cost accepted:** a non-revalidating accessor is unit work, and the summary is explicitly **not** wiki-scoped. | **The whole `OntologyBody`** (revision 1's shape): **future speculative feature** (§8.3) — additive *only because* the summary is not token-covered (N-1) and the registry has a version: a later unit could add the body beside the counts without changing the existing keys. **The pointer-only variant** (registry format alone) is **not taken**: the ruled summary already carries `registry_schema_version`, and dropping the counts would weaken the artifact for nothing. |
| **D-EX-6** | **Ontology instances (annotations) (F-6).** | **DECIDED as recommended: OUT of v1.** The only accessor is type-scoped, document-filtered and **wiki-blind** (`list_ontology_instances(type_name, page, page_size, document_id?, node_id?)`, `store.rs:3752-3759`), with no per-wiki count — so "in" is **new work** (accessor with a wiki term, wiki→document join, pinned order, count, page-cost number), and it buys a consumer story (the shell renderer) that does not exist yet. **The stated gap:** a mirrored wiki renders **without** instance properties, and the catalog can close that later with its own read. | **Instances in**: **future speculative feature** (§8.3) — additive *because* WX-5's item stream is **open by `kind`** (a consumer must ignore an unknown kind), so an `instance` item can land as a new kind with no breaking change to the two existing ones. |
| **D-EX-7** | **What the artifact is *for* — and therefore whether import is sequenced — plus rules/waivers.** | **DECIDED — and the ruling CORRECTS this document's recommendation: the primary consumer is BACKUP.** A backup whose artifact cannot be restored is **only half a backup**, so **import is the required follow-up unit** for the backup story — **not** a speculative feature, **not** "optionally later". The catalog rebuild, the shell-rendered mirror and pull-to-live remain **valid secondary consumers**, but backup is first and **import completes it** (§10). **(b) Rules/waivers: OUT** (WX-6) — `should` policy records, not graph content, and a mirror must not inherit another instance's authority (§4.9). **(c) Until import lands the artifact is a _portable copy_** — whole-store restore from the durable checkpoint remains the **only** restore path (§2.5). | **Revision 1–2's own framing** — "export-only, with import sequenced only if the owner wants an engine-served pull" — is **superseded by the ruling**: it treated the backup story as complete without import, which is exactly the half-backup the ruling refuses. **Rules/waivers in** is **not** offered and not parked: it is a policy-artifact decision that would need its own gate. |

### 8.2 Settled here, not offered to the user (so the list above is not padded)

| # | settled | why it is not a choice |
| --- | --- | --- |
| **S-EX-1** | **The route, verb, path and position**: `GET /wikis/:id/export`, **row 45** (after the settings unit's 42–44 — REVISION 4), one path, one registration, no family | the census arithmetic (§5.1) and N-EX-5; any envelope/method form costs a family for no gain (§4.1). |
| **S-EX-2** | **No new §11 code, no `StoreError` variant** | WX-9: every outcome is representable; adding a code would be a fabricated variant. |
| **S-EX-3** | **No `/changes` row, no `kind`, no cursor advance** | it is a read (WX-2); the closed set stays 21. |
| **S-EX-4** | **Read-only — including *no ontology revalidation*** | the brief's constraint 1 plus F-5; a read that clears a dirty flag is not read-only (`store.rs:4225-4243`). |
| **S-EX-5** | **The watermark is the committed change head, and the page is not one transaction** | F-1: a page-wide transaction cannot contain a meaningful committed-state token, and an atomic-only token cannot see a commit that records its token after the commit. The mechanism is stated once in WX-3; there is no "eventually consistent export" a consumer could trust. |
| **S-EX-6** | **Determinism: nothing time-varying in the body, scoped to an unchanged wiki *and* registry** | G5/INV-EX-3/F-7. A timestamp or a nonce would make the artifact uncomparable; hiding a registry change would make two stores' artifacts identical. |
| **S-EX-7** | **No `last_seq`/`commitToken` per fact; no `exportedAt`; no hash field** | WX-4 (`SHOULD-P1`'s value-space hazard; and `FactView` has no such field — F-16); a hash/manifest is a canonicaliser decision (N-EX-9). |
| **S-EX-8** | **Restore is out of scope** | WX-12/N-EX-1 (nine reasons). |
| **S-EX-9** | **A stale *watermark* restarts at ordinal 0 (the landed `effective_page` rule); a *malformed* cursor is `400`** | F-4/F-13: the two cases are split by cause (WX-13 records the divergence from §4.6 case (iii)) — a silent restart on garbage would duplicate items in a backup path. **In force, and no longer overrulable at will:** gate 1 closed on 2026-12-22 **without** overruling it, so the split is **contract** and re-opening it is a new gate-1 review of **WX-13** (one clause, no code). |
| **S-EX-10** | **The item-count bound is the only bound; the byte gap is `P-1`'s** (F-2(ii)) | a borrowed **request** cap cannot bound a **response**, and inventing a per-document cap here would be a write-side contract hidden inside a read unit (N-EX-11, R-EX-10). The follow-up (F-2(i)) is named in §10. |
| **S-EX-11** | **The retry outcome is `200` + `retry: true` + the same cursor** (F-13) | `503 engine_unavailable` is FS-8 "not ready", which is **false** here: the engine is ready and serving; the *store moved*. A read that answers 503 teaches the consumer to retry with backoff against a healthy server, and a read that answers 200 with an explicit flag tells the truth in the shape the family can already parse. No new code. |
| **S-EX-12** | **The ontology summary is metadata and must not revalidate** (F-5) | INV-EX-9; a validity answer the caller did not ask for is a side effect (WX-2), and a validity answer computed mid-export is a claim about *other* wikis' rows. |

### 8.3 Future speculative features (the reversible alternatives)

**Recorded as speculative, not as open decisions.** Each is **additive to this
contract**: it would add a member, a read or a transport for the same wiki
content, and **none of them changes an existing key, item kind or clause**. None
is scoped, priced or promised here — each needs its own proposal and its own
go-ahead, and the first two (D-EX-5's body, D-EX-6's instances) would land
**after** import, if at all.

| # | feature | what would be added | why it is additive (and therefore reversible) |
| --- | --- | --- | --- |
| **SP-EX-1** | **An SSE export stream** (D-EX-3's alternative, A-EX-2) | a `text/event-stream` transport for the **same** items — a frame family (`document`/`fact`/`done`/`error`), its codec and the shell's client switch; **a new route**, or a media-type variant of this one, is that unit's call | the **content** is unchanged: the same ordered items, the same watermark and the same provenance. Nothing in this contract's body or keys moves; a consumer that speaks the paged form keeps working. |
| **SP-EX-2** | **A separate per-wiki facts route** (D-EX-4's alternative) | one more **read** — `GET /wikis/:id/facts` with the export's cursor shape, or a dedicated row — serving the facts the export already carries | it adds a **read**, not a different artifact: the export stays the one-artifact path, and a consumer that wants facts alone gets a second way to ask. No key, kind or clause of this contract changes. |
| **SP-EX-3** | **The full `OntologyBody` alongside the summary** (D-EX-5's alternative) | the definitions, built-ins, validity, errors and version log as an **additional** member (e.g. `ontology.body`) — **and** a non-revalidating way to serve it (F-5's constraint survives any such unit) | it **adds a member** beside the ruled four fields and changes none of them; the summary is explicitly outside the watermark's claim (N-1), so nothing about `W` or the artifact's identity moves. **It would be a cross-wiki disclosure decision of its own** — that is why it is speculative and not parked. |
| **SP-EX-4** | **Instances in the item stream** (D-EX-6's alternative) | a new item kind (`{"kind": "instance", …}`) plus the accessor work D-EX-6 priced (wiki term, join, order, count, page cost) | **the open-`kind` requirement makes it additive by construction** (WX-5/WX-11(e), T-EX-18): an existing consumer **ignores** the unknown kind and still decodes every document and fact. This is the one speculative item whose *shape* is already legal today. |

**What is *not* in this list, and why:** D-EX-1's new-DTO and D-EX-2's
single-response alternatives are **rejected**, not speculative, because either
one would change the artifact's **shape** — every consumer's decoder, the
identity claim (F-9) and the paging model — so it is a **new gate-1 review**,
not an additive feature.

---

## 9. Test-shape plan

*This branch owes no test (`PBT-GATE-MANDATORY`'s docs-only exemption;
`engine-wire-contract.md` §14.1's precedent). The authorized unit owes the cells
below, derived from §3–§6 **alone** — a TestWriter must not read §7's rationale.*

### 9.1 Red-first cells (behavioural, one clause each)

| # | cell | asserts |
| --- | --- | --- |
| **T-EX-1** | route and position (WX-1) | `route_bijection()` row **45** is exactly `("GET /wikis/:id/export", <its own handler>)` and rows **42–44** are the settings unit's three record routes; the path is **not** in `TWO_VERB_PATHS` (`[&str; 7]`); the live `router()` carries one `.route(` for it; `POST /wikis/:id/export` is **405**; rows 1–44 byte-identical to their pre-unit values |
| **T-EX-2** | the first page's head (WX-4/WX-5/WX-8) | `format`, `format_version: 1`, `wiki_id`, `wiki`, a decimal-string `watermark`, `limit`, a `cursor` (when incomplete), `complete`, `retry: false`, `counts{documents,facts}` and `ontology{version,registry_schema_version,counts{…}}` are all present; **`counts` has no `instances`**; the first item is the **lowest `document_id`**; a re-request with no cursor repeats the page byte-for-byte |
| **T-EX-3** | the partition (WX-7, INV-EX-5) | walking `cursor` from a cold start yields each item **exactly once**; **the cross-check is size-aware**: the concatenation equals a single `limit=100` sweep **only when the wiki fits one page by `limit`** — otherwise the check is over a wiki built to fit (the cell states which), because a second page's boundary depends only on `limit`; `complete: true` **iff** on the last page; `counts` matches the concatenation; an ordinal at/past the end is `200` with `items: []` and `complete: true` |
| **T-EX-4** | the `limit` refusals (WX-7, WX-9) | `limit=0`, `101`, `-1`, `abc` each ⇒ **one** `400 validation_error` naming `limit` and `1..=100`; `limit=1` and `limit=100` are accepted; a `200` body is never returned with a refused parameter |
| **T-EX-5** | the cursor: two cases, split by cause (WX-7, **WX-13**, F-4/F-12) | **(i)** `"abc"`, `"1:"`, `":2"`, `"1:2:3"`, `"-1:0"` ⇒ `400 validation_error` (**the divergence**); **(ii) the divergence asserted from the other side** — the *same* garbage token against `GET /wikis/:id/nodes` still **restarts at page 1** (`effective_page`'s rule), so the cell pins that only this route refuses; **(iii)** a well-formed cursor with a **stale watermark** restarts and the response's `watermark` is the new one |
| **T-EX-6** | the stale cursor under a *live* writer (F-12) | export page 1 with a live writer committing between pages; resume with the old cursor ⇒ either a restart (new watermark, ordinal 0) or — if the writer lands inside a page's window — `retry: true` with the cursor unchanged; in **no** interleaving is a page accepted whose watermark differs from the artifact's |
| **T-EX-7** | the mechanism under a concurrent write (**WX-3**, F-1, INV-EX-2) | a writer commits **between** the token read and the content read (a fault seam): the route must **not** report the first token — it retries and, if the window never closes, answers `retry: true`; every served document's `revision` is consistent with the page's `watermark`; **never** a page that reports `T+1` with state `T` |
| **T-EX-8** | unknown wiki and the empty wiki (WX-1, WX-5) | an unknown `:id` ⇒ `404 wiki_not_found`, no items; a **wiki with no documents** ⇒ `200`, `items: []`, `complete: true`, `counts.documents: 0` — never a 404 |
| **T-EX-9** | read-only, measured, **non-vacuous** (WX-2, INV-EX-1, F-5/F-12) | **(i)** snapshot every document's `revision`/`state`/`updated_at`, `commit_epoch()`, `change_cursor()`, `retention_floor()`, the `/changes` feed length and the incomplete view's `watermark`; export **five** pages; **all** unchanged; the feed yields **no frame**; **(ii) the dirty-flag cell** — commit a document mutation so the registry is dirty, export, then read `GET /ontology` and assert its **validation still ran** (the export did **not** clear the flag and the answer is not frozen); **(iii) the source census** — no `revalidate`/`ontology_registry` on the export path, and no lock guard outliving the handler |
| **T-EX-10** | determinism, scoped (WX-8, INV-EX-3, F-7) | two full exports of an unchanged wiki **and** unchanged registry are **byte-identical** (head, watermark, cursor, counts, ontology, items); two wikis built in **different insertion orders** (same ids) export identically; **and a registry declaration between two exports changes the bytes** (the scope is real, not decorative) |
| **T-EX-11** | contents and isolation (WX-5, WX-6, INV-EX-6) | a seeded wiki's export carries its documents (the **`result`-member** shape), its facts (with the `attestation` block where present), `counts{documents,facts}` and the `ontology` summary; it carries **no** `rules`/`waivers`/`last_seq`/audit/derived field and **no instance item**; a citation into **another** wiki is marked (`wiki_id`/`cross_wiki`) and **not** inlined; the other wiki's documents are absent |
| **T-EX-12** | item-boundedness (WX-7, INV-EX-4, F-2) | a wiki of 250 documents pages at `limit=50` into **five** pages of ≤ 50 items; a **single 5 MiB document** is served (the route has **no byte refusal** — the cell asserts the response is `200` and states that the byte gap is P-1's); the reader never holds more than one document beyond the page's already-encoded items (asserted by the source census or a peak-allocation probe, whichever the unit can make falsifiable) |
| **T-EX-13** | the attestation document and the fact's block (WX-5, R-EX-6, F-9) | an `approveFact`ed fact's attestation document appears as an **ordinary document** item whose `document` is **byte-equal to `GET /documents/:id`'s `result` member**; there is **no** separate `attestation`/`reference-state` item kind; and the **fact** item carries the `attestation` block (WX-5(iii)) |
| **T-EX-14** | the transport boundary (WX-10) | no Bearer token ⇒ **401** `{code:"unauthenticated", …}` **top-level**, `Content-Type: application/json` exactly, **no** envelope, **no** frame; with the token ⇒ `200`; the route is in the non-exempt AUTH set (a `route_bijection()`-driven probe, so a later exemption turns it red) |
| **T-EX-15** | **the token moves iff a byte *it claims* changed** (**NEW**, F-1/F-12, R-EX-1; honest form per **N-1**) | for **each** mutating route whose output the watermark claims (`createDocument`, `updateDocument`, `deleteDocument`, `publish`/`unpublish`/`archive`, `createFact`, `updateFact`, `deleteFact`): commit it, then export, and assert `watermark` **strictly increased**; **and a delete during an export** lands either wholly in or wholly out of a page (no half-document, no stale item) *and* moves the token; **and the honest complement** — an **ontology declaration** changes the `ontology` block (`version`/counts) **while `watermark` stays exactly where it was**, and an instance/annotation assignment or a rule/waiver record likewise moves no watermark. The cell asserts **both** directions, so a route that starts writing a change row where it did not, or a declaration that starts moving the token, reddens it |
| **T-EX-16** | **the ontology summary is store-scoped** (**NEW**, F-5/F-6/F-12) | two wikis in one store export **identical** `ontology` blocks (version, registry format, the four counts) — proving the summary is store-level and not per-wiki; the counts equal the store's **custom** entries only (the seven built-ins are not counted, `src/ontology.rs:366-372`); **no declared name, no `valid`, no `errors`, no version-log entry** appears anywhere in the body; and the export path contains **no** call to `ontology_registry`/`ontology_status` |
| **T-EX-17** | **the watermark across a restart** (**NEW**, F-1/F-7/F-12) | export a page; **reopen** the store; export again with the old cursor — the watermark is **≥** the pre-restart value (never rewound), so the cursor is either still valid or restarts; and a **trimmed** journal (a retention `n` smaller than the change count) does not rewind it either (the `Meta{head}` term) |
| **T-EX-18** | **the item stream is open by `kind`** (**NEW**, the close-out requirement; WX-5/WX-11(e)) | an export whose page carries an item with an **unknown `kind`** (a fault-injected item, since no produced kind is unknown today) is **skipped by the consumer** and the rest of the page still decodes: the cell asserts (i) the response itself is untouched (the server produces only known kinds, so this is a **consumer-side** cell over a hand-built body), (ii) a decoder that knows only `document`/`fact` yields both and ignores the third, and (iii) nothing in the contract makes the unknown kind an **error** — so §8.3's `instance` family can land without a breaking change |

### 9.2 The property layer (five rows; the shape `PBT-GATE-MANDATORY` wants)

| row | property | why it is the right one |
| --- | --- | --- |
| **P-EX-1** | **the token is committed state, and it moves iff a byte *it claims* changed** (F-1, rewritten; narrowed by **N-1**) — for any interleaving of writers and a paged export: every page's items agree with that page's `watermark`; a commit on the served surface that changes an item or a `counts` value **strictly** increases the watermark; a commit of an excluded family changes **no item and no `counts`**, and (for a declaration) may change the `ontology` block while the watermark stands still | INV-EX-2/R-EX-1 cannot be established by one interleaving; a generator finds the window an example misses — and the *premise* (which bytes the token claims) is itself the thing to falsify |
| **P-EX-2** | **determinism** — two cold exports of an unchanged wiki **and** registry are byte-identical, for arbitrary insertion histories and arbitrary id sets; a registry declaration changes them | INV-EX-3 (scoped, F-7); a single example cannot rule out hash-map or insertion-order leakage, and the scope must be tested in **both** directions |
| **P-EX-3** | **read-only** — for any number of exports over any wiki, no observable state moves (revision, state, updated_at, epoch, cursor, floor, feed length, **ontology validity/dirty flag**) | INV-EX-1; the unit's whole safety argument rests on it, and the ontology half is the one F-5 showed could be vacuous |
| **P-EX-4** | **partition and completeness** — for arbitrary wikis and arbitrary `limit`/cursor walks, the concatenation is the item set exactly once and `counts` agrees | INV-EX-5; catches a skipped or duplicated item at a page boundary — the failure mode no hand-picked fixture has |
| **P-EX-5** | **item-boundedness, with no escape clause** (F-2/F-12) — no page exceeds `limit` items; **every** page is `200` (the route has no byte refusal for any document size); `complete` is `false` on every non-terminal page and the cursor strictly advances | INV-EX-4 as struck; revision 1's "unless a single item does" escape is **gone**, because there is no ceiling left to escape |

**Determinism of the fixtures:** fixed ids, a fixed wiki build order, a
deterministic clock for `created_at`/`updated_at` (the store's own fields, set by
the fixture), and the **`result`-member** shape as the expected form — so a body
drift is a real failure, not fixture noise. **Caps:** each row carries its own
`≤ 100` case budget; a register sketch that fits the standing `Σ caps ≤ 400` is
`[70, 60, 60, 80, 60] = 330` — **the typed register lands with the unit** (the
`PBT-GATE-MANDATORY` artifact #1, `P-EX-n` is a free id namespace in this repo)
and the audit follows it.

### 9.3 Obligations the unit owes beyond the cells

- **The one measurement that matters** (F-1): **no commit can land without
  moving the token** — i.e. a cell that commits each served family and reads the
  watermark from a **fresh** connection (T-EX-15), plus the restart/trim side
  (T-EX-17). If a served mutation can land without moving it, the mechanism is
  wrong and **the unit stops and returns to this gate**; there is no
  best-effort export.
- **A bench** (U-4): a seeded 500-document wiki, `limit=50`, ten pages, median
  and spread, recorded — the SH-47 precedent, so a later "the export is slow"
  claim has a number to argue with.
- **A live-battery row** (**`R-L11`**, the next free id): a live export of a
  seeded wiki against the booted server, paged to completion over real HTTP with
  the Bearer token, byte-compared against a second run, and a concurrent writer
  exercising T-EX-7's window.
- **A `docs/HANDOFF.md` notice** (R-EX-7): the consumer-facing statement that an
  export is **a portable copy, not a restore**, that the watermark travels with
  the bytes, and that the mirror is the **shell's** to render.

---

## 10. Gate state

> **►► CLOSED OUT — LANDED (2026-12-23).** Everything below is the gate-1 reading and is kept verbatim as the dated record. **The unit landed**: `849d4e7` (row **45**, the route, the store read, the wire shapes, `engine-wire-contract.md` **§14.14**) and, after the independent review's PASS-WITH-CONDITIONS, the **E1b fix pass** `05ff34b` (**H-1** the in-window delete is now retry-not-502, **H-3** the retry branch executes, **M-1…M-7**, **L-1…L-7**, **P-1…P-5**), with **errata E4 (§15)** pinning the blind set's eight readings and the blind set at **23/23**. Where this section says *"no implementation is authorised"* or *"approved and unimplemented"*, read the **dated gate-1 state**, not the in-force one; **import remains the required next unit** (D-EX-7), unchanged by the landing.

- **Gate 1: CLOSED — APPROVED, 2026-12-22.** The user ruled **D-EX-1…D-EX-6 as
  recommended** and **D-EX-7 with a correction** (REVISION 3, §8.1): **the
  primary consumer is BACKUP, and import is the required follow-up unit.**
  §3–§6 are the **contract**; §8.3 lists the four **speculative** additions and
  §8.1 marks the two **rejected** alternatives.
- **What is NOT in force, and this is the load-bearing sentence:**
  **no implementation is authorised by this closure.** There is no route, no
  handler, no accessor and no test; the export is **approved and
  unimplemented**. The **export unit needs its own go-ahead** from the user.
- **The next unit for this feature is IMPORT, and it is required** (D-EX-7):
  because backup is the primary consumer, a per-wiki artifact that cannot be
  loaded back is **half a backup**. Import is therefore **not** speculative and
  **not** "optionally later"; its scope is WX-12's **nine** reasons — **(a)** id
  allocation, **(b)** revision and precondition semantics, **(c)** fact-key and
  annotation collisions, **(d)** constraint validation, **(e)** the
  store-global registry, **(f)** feed and commit-token meaning, **(g)** document
  **state** transitions, **(h)** the fiat attestation's **event chain** and
  re-allocated ids inside `attests_replaced_*`, **(i)** **cross-wiki citations
  dangling by design** — each of which is a contract decision, not a task. It
  gets its own gate-1 review, its own clauses and its own census; **D-EX-1's
  contract does not shrink it.** **Ordering, now decided on both axes (2026-12-22):** the **settings unit lands
  first** and the export unit follows it as **row 45** (REVISION 4); and
  **import follows the export** — the two are independent orders, and neither
  lets the backup story close early: **it is not complete until import lands**,
  and **until then whole-store restore from the durable checkpoint remains the
  only restore path** (§2.5).
- **What this branch lands:** this review; one `docs/decisions.md` row
  **ACTIVE** (Appendix A); one `docs/pending.md` row (Appendix B, *approved at
  gate 1 — implementation pending authorisation*, with **import owed** and the
  **write-side per-document body cap** named as a dependency); and one
  `docs/defects.md` row (Appendix D — the stale watermark comment, **F-8**).
  **Nothing else.** No route, no wire code, no `StoreError` variant, no
  `/changes` kind, no `src/` byte, no test, and **`engine-wire-contract.md` is
  not touched** (Appendix C: the `§14.14` appendix stays **drafted, not
  landed**).
- **What the export unit owes:** the route row + the handler; **WX-3's
  mechanism** (the committed-head accessor **on the connection**, the
  token→content→token order, the per-document **plain read** of N-2(a)) and
  **the one measurement it rests on** — *no commit that changes a byte the
  watermark claims can land without moving the token* (**T-EX-15**) plus the
  restart/trim side (**T-EX-17**); **the non-revalidating ontology accessor**
  (F-5); the paging/cursor/`retry` behaviour and the **open-`kind`** requirement
  (**T-EX-18**); the §5.2 pinned-assertion list re-derived at red time **against the post-settings
  base** (rows **44 ⇒ 45**, paths **37 ⇒ 38**, registrations **38 ⇒ 39**, AUTH
  **43 ⇒ 44**, executed **279 ⇒ 283**, caps re-budgeted to stay **400** via
  `P-IM-47` `49 ⇒ 45`, plus the conformance target's `+2`, plus the **parsed
  `NON_EXEMPT_ROWS`** site); the §9 cells; the `P-EX` register + executed layer
  + audit; the bench; `R-L11`; the `HANDOFF` notice; and the **`§14.14`**
  appendix (R-EX-8, **closed by the ordering decision**).
- **The named dependency that would make the response byte-bounded (F-2(i)):**
  the **write-side per-document serialized-body cap**, refused as the existing
  `validation_error` (no new §11 row). It is **not** in the export unit and
  **not** in the import unit by default — it is its own change, and until it
  lands the export's bound is **item-count only** and the byte gap is
  **`P-1`**'s (`docs/defects.md:174`). It is named in `docs/pending.md` as a
  dependency rather than left as a footnote.
- **The `§14.14` appendix (Appendix C) lands WITH THIS UNIT, not before it.**
  The ordering decision fixed the number: the settings unit merged first and
  holds **§14.12**, so **§14.14 is this unit's**, and **row 45 is derived from
  the post-settings base** (§5.2's list is the mechanical form of "derived":
  every literal is re-derived at red time, not copied from §5.1). A later unit
  that inserts between the two renumbers with a dated note — **the number is not
  the contract** (R-EX-8).
- **What this branch does *not* settle, and says so:** the plain-read visibility
  of committed state (U-1), the `provident-graph/1` identity (U-2), the head
  row's trim monotonicity **as an executed test** (U-3, a code reading here), the
  per-page cost (U-4), the registry summary's freshness (U-5, a code reading),
  the settings-file base (U-6), and `get_document`'s tear as a *reproduced* event
  (U-7). Five are measurements the export unit owes; one (**U-2**) is an
  upstream ask.

## Appendix A — the `docs/decisions.md` row (landed in this pass, **PENDING**)

One row is added at the head of the Gnosis-local decisions table, **marked
PENDING** so it cannot be read as in force. Its text, verbatim:

> | **`WIKI-EXPORT-APPROVED`** (per-wiki graph export — gate 1 closed) | 2026-12-22 | **APPROVED AT GATE 1 (REVISION 3); the decisions below are IN FORCE and no implementation is authorised by this row.** **The user ruled:** **D-EX-1** the `result` member of `GET /documents/:id` labelled `provident-graph/1` v1; **D-EX-2** paged; **D-EX-3** paged JSON with the item-ordinal cursor; **D-EX-4** facts inline as the `FactView` verbatim; **D-EX-5** the store-scoped ontology summary = counts + `version` + `registry_schema_version` only; **D-EX-6** instances **out** of v1. **D-EX-7 — the load-bearing correction: the PRIMARY CONSUMER IS BACKUP**, and because a backup whose artifact cannot be restored is only half a backup, **import is the REQUIRED FOLLOW-UP UNIT for the backup story** (not speculative, not 'optionally later'); catalog rebuild, the shell-rendered mirror and pull-to-live remain **valid secondary consumers**, and **until import lands the artifact is a _portable copy_ while whole-store restore from the durable checkpoint remains the only restore path**. The four **reversible** alternatives are recorded as **future speculative features** (SSE stream, separate facts route, full `OntologyBody`, instances in) — each **additive** to this contract, none scoped here, made non-breaking by the new rule that **a consumer must ignore an unknown item `kind`**; **D-EX-1's new-DTO and D-EX-2's single-response alternatives are REJECTED**, not speculative (either would change the artifact's shape, so it is a new gate-1 review). **(ORDERING, 2026-12-22 — the user's second decision: the settings unit lands FIRST, then this one.)** The settings unit takes rows **42–44** (its own approved census `41 → 44` rows / `35 → 37` paths / `36 → 38` registrations / `40 → 43` non-exempt AUTH, executed `267 → 279`, caps re-budgeted to `400` via `P-IM-47` `61 → 49` — `wiki-compilation-settings-review.md` §6.1/§6.2, unedited here), so **this route is row 45** and the shift is **+3** on every position figure; the identity is **`45 rows = 38 paths + 7`** two-verb paths (the export is GET-only and adds no eighth). The register arithmetic moves with it: **`P-IM-44` 86 ⇒ 88** (cap `95 ⇒ 97`), **`P-IM-48` 90 ⇒ 92** (cap `90 ⇒ 92`), **`AUTH_EXECUTED_TOTAL` 279 ⇒ 283**, offset **`P-IM-47` 49 ⇒ 45** to hold **`Σ caps = 400`** (`97+40+31+45+92+40+55 = 400`; `+6` executed across the instruments with the conformance target's `+2`). The pre-ordering figures (row 42, 41→42, 267→271, `61 ⇒ 57`) are a **dated record** that applies only if the order were reversed. The engine gains (on its own unit's go-ahead) **one read-only route**, `GET /wikis/:id/export` (**row 45** — ORDERING above): a wiki as an ordered, **item-bounded** sequence of pages whose content is pinned to a **committed change head** (`max(Meta{name:'head'}.seq, max(:Change.seq))`, read **on the page's own connection**; order **token → content → token**; the document item a **plain multi-statement read**, the sandwich — not a transaction — excluding the tear) — the head moves **inside the writer's transaction**, so a commit **on the served surface** that changes a byte **the watermark claims** (`items`/`counts`) cannot land without moving it; the **store-scoped `ontology` summary is outside that claim** (a declaration bumps `version`/counts while `watermark` stays put), and the token is **monotone and restart-stable**. Head: `format: "provident-graph/1"`, `format_version: 1`, `wiki_id`, decimal `watermark`, `limit` (1..=100, default 50), item-ordinal resume `cursor`, `complete`, `retry`, `counts{documents,facts}` and a **store-scoped** `ontology` summary (`version`, `registry_schema_version`, four **custom** counts — **no** definitions, built-ins, validity, errors, version log or names). Items: each document as the **`result` member of `GET /documents/:id`** (the C4b `attests_*` binding included), each fact as the **E1 `FactView` verbatim** (the `attestation` block included; `FactView` has no `last_seq`). **Out of v1:** ontology **instances/annotations** (the accessor is type-scoped and wiki-blind — new work), rules/waivers, the registry body, feeds/cursors, derived artifacts, durable bytes, history, secrets, `last_seq`. **No** F2 envelope, **no** method family, **no** `ENGINE_ENDPOINTS` row, **no** new §11 code or `StoreError` variant; every outcome is an existing row (`validation_error` 400, `wiki_not_found` 404, `engine_error` 502, `persistence_unavailable` 503) plus the transport `401` and a **`200 retry:true`** 'the store moved' outcome (**no** 503 for that — FS-8 is 'not ready', which is false here). **No lock** after the response; **no ontology revalidation** on the read path; nothing moves. **The page is bounded in ITEMS only — there is no byte bound** (the engine has none: `P-1` OPEN); the write-side per-document cap that would restore a byte claim is a named follow-up. Two exports of an unchanged wiki **and unchanged registry** are **byte-identical**. **`restore` is explicitly NOT in the unit** — nine named reasons (id allocation, revision/preconditions, fact-key/annotation collisions, constraint validation, the store-global registry, feed/token meaning, document state transitions, the attestation event chain, cross-wiki citations dangling); the artifact is a **portable copy, not a restorable backup**, and whole-store restore from the durable checkpoint remains the restore path. **Census owed by the unit, not moved here (at its own post-settings base — see ORDERING above):** rows 44 ⇒ **45**, distinct paths 37 ⇒ **38**, live `router()` 38 ⇒ **39**, non-exempt AUTH 43 ⇒ **44**; §11 24, `StoreError` 24, kinds 21, `ENGINE_ENDPOINTS` 11, `BATCH_METHODS` 8, `INIT_CONSTRAINTS` 7, `registrySchemaVersion` 3 all **unmoved**; the AUTH registers move **+6 executed** (`props_auth` 279 ⇒ 283 plus the conformance target's `+2`) with the cap vector re-budgeted to stay **400** via `P-IM-47` `49 ⇒ 45`. **Authority:** `docs/specs/wiki-export-review.md` (REVISION 4 — §3 clauses **WX-1…WX-13** incl. the §4.6 case-(iii) **divergence record**, §5 census and the pinned assertion sites, §6 **INV-EX-1…9**, §8 decisions **D-EX-1…D-EX-7**, §9 test shape). **Trigger:** the export unit's own go-ahead (approval of the contract is not authorisation of a unit); **then import, which the backup story requires**. |

## Appendix B — the `docs/pending.md` row (landed in this pass)

A `##` section is added at the head of the file, above the batched-writes
record. Its text, verbatim:

> ## `WIKI-EXPORT` — **APPROVED AT GATE 1 — IMPLEMENTATION PENDING AUTHORISATION; import owed as the next unit for backup** (closed 2026-12-22)
>
> A **per-wiki export of the graph** is **approved at gate 1** at
> `docs/specs/wiki-export-review.md` (**REVISION 4**): `GET /wikis/:id/export` as
> **row 45** (GET-only, plain JSON, one path, one registration, **no method family**, no
> `ENGINE_ENDPOINTS` row), paged by an item-ordinal resume cursor at `limit` **1..=100**
> (default 50); each document as the **`result` member of `GET /documents/:id`** (labelled
> `provident-graph/1` v1), each fact as the **E1 `FactView` verbatim**, the wiki's
> `counts{documents,facts}`, and a **store-scoped** `ontology` summary (`version` +
> `registry_schema_version` + four **custom** counts — **no** definitions, built-ins,
> validity, errors, version log or declared names). Every outcome maps to an **existing**
> §11 row (`validation_error` 400, `wiki_not_found` 404, `engine_error` 502,
> `persistence_unavailable` 503) plus the transport `401` and a **`200 retry:true`** "the
> store moved" outcome; the §11 table stays **24**, `StoreError` **24**, and a read emits
> **no `/changes` row** (the closed `kind` set stays **21**). Census owed by the export
> unit, at its own **post-settings** base and **unmoved in this branch**: **45 / 38 / 39 / 44**
> (from `44 / 37 / 38 / 43`), executed `279 ⇒ 283`, caps re-budgeted to stay `400`
> (`P-IM-47` `49 ⇒ 45`).
>
> **The user's rulings (in force).** **D-EX-1** the `result` member of `GET /documents/:id`
> as `provident-graph/1` v1 · **D-EX-2** paged · **D-EX-3** paged JSON with the item-ordinal
> cursor · **D-EX-4** facts inline as the `FactView` verbatim · **D-EX-5** the ontology
> summary = counts + `version` + `registry_schema_version` only · **D-EX-6** instances
> **out** of v1. The four **reversible** alternatives are **future speculative features**
> (SSE stream, a separate facts route, the full `OntologyBody`, instances in) — each
> **additive** to the contract and none scoped here, made non-breaking by the new rule that
> **a consumer must ignore an unknown item `kind`**; **D-EX-1's new-DTO and D-EX-2's
> single-response alternatives are REJECTED**, not speculative.
>
> **ORDERING (2026-12-22): the settings unit lands FIRST, then this one.** The settings unit takes
> rows **42–44**, so **this route is row 45** and every position figure shifts **+3** from the
> document's earlier reading; identity **`45 rows = 38 paths + 7`** two-verb paths (the export is
> GET-only and adds no eighth), and the registers move `P-IM-44` 86 ⇒ 88 (cap 95 ⇒ 97), `P-IM-48`
> 90 ⇒ 92 (cap 90 ⇒ 92), executed `279 ⇒ 283`, offset `P-IM-47` `49 ⇒ 45` to hold `Σ caps = 400`.
> The pre-ordering figures (row 42, `41 → 42`, `267 → 271`) are a dated record only.
>
> **D-EX-7 — the load-bearing correction: the PRIMARY CONSUMER IS BACKUP.** A backup whose
> artifact cannot be restored is only **half a backup**, so **import is the REQUIRED
> FOLLOW-UP UNIT** for the backup story — **not** a speculative feature and **not**
> "optionally later". Catalog rebuild, the shell-rendered mirror and pull-to-live remain
> **valid secondary consumers**; backup is first and import completes it. **Until import
> lands the artifact is a _portable copy_, and whole-store restore from the durable
> checkpoint remains the only restore path.** Import's scope is the review's WX-12's nine
> reasons (id allocation; revision/precondition semantics; fact-key and annotation
> collisions; constraint validation; the store-global registry; feed/token meaning;
> document **state** transitions; the fiat attestation's **event chain**; **cross-wiki
> citations dangling by design**) — its own gate, its own clauses, its own census.
>
> **Named dependency (not this unit, not import's by default): the write-side per-document
> serialized-body cap.** The export is bounded in **items only**; there is **no byte bound**
> anywhere — **`P-1` is OPEN** (no `DefaultBodyLimit`/length cap in the bin, no over-cap
> fail-state) — so a large wiki can return a large page. The write-side per-document cap,
> refused as the existing `validation_error` (no new §11 row), is what would let a later
> amendment make the response **byte-bounded**; it is its own change and this row records it
> as a dependency rather than a footnote.
>
> **Two things this row keeps straight.** **(i) The mechanism (revision 1's Blocker).** The
> `watermark` is the **committed change head** — `max(Meta{name:'head'}.seq,
> max(:Change.seq))` — read **on the page's own connection**, in the order **token →
> content → token**, with the token reported only when the read after the content equals the
> read before it; the **document** item is a **plain multi-statement read** and the **page**
> is not a transaction either — the sandwich is what excludes the tear. The head is written
> **inside the writer's transaction** (`write_change_on`), so a commit **on the served
> surface** that changes a byte **the watermark claims** (`items`/`counts`) **cannot land
> without moving the token**; the **store-scoped `ontology` summary is outside that claim**
> (an ontology declaration bumps `version`/counts while `watermark` stays put — the N-1
> narrowing), and the token is **monotone and restart-stable** (a max over persisted state).
> When the window keeps moving the answer is `200 retry:true` with the same cursor — **not**
> a 503. **(ii) The item stream is open by `kind`:** a consumer **must ignore** an item whose
> kind it does not recognise, which is what makes the speculative additions additive.
>
> **Status:** **gate 1 CLOSED — APPROVED (2026-12-22); implementation PENDING
> AUTHORISATION.** No implementation is authorised by the approval: the **export unit needs
> its own go-ahead**, and **import is the next unit for this feature** after it. **Revisit
> trigger:** the export unit's go-ahead; then import's own gate-1 review.

## Appendix C — the consumer appendix, drafted for the unit (**not** landed in this pass)

*(**Drafted, NOT landed — it lands WITH this unit** (R-EX-8, closed by the
2026-12-22 ordering decision): the settings unit merged first (PR #22) and holds
**§14.12**, so **§14.14 is this unit's number**, not a provisional one. **Renumbered again at the settings unit's authorisation (2026-12-22):** the settings unit's **three record routes** take **§14.13** (they land first), so this appendix is **§14.14** — the ordering decision moved it by one, and the record is dated rather than silently overwritten. **Row 45
is derived from the post-settings base** — the landing pass re-derives it (and
§5.2's literals) from the tree rather than copying §5.1's figures. A later unit
that inserts between §14.12 and §14.14 renumbers with a dated note; the number
is not the contract. **`engine-wire-contract.md` is deliberately untouched by
this commit.** Kept here so the landing pass has nothing to invent.)*

> ### 14.14 Appendix — the per-wiki **export** (`WIKI-EXPORT`, `GET /wikis/:id/export`, row 45)
>
> **Authority.** `docs/specs/wiki-export-review.md` §3 (clauses **WX-1…WX-13**),
> §5 (census and the pinned assertion sites), §6 (invariants **INV-EX-1…9**),
> §8 (the owner's decisions), §9 (the test shape). This subsection is the
> consumer-facing half of the export. **Additive only:** one route row (**42**),
> **no §11 code**, **no `StoreError` variant**, **no `/changes` `kind`**, **no
> `ENGINE_ENDPOINTS` row**, **no batch method**, **no new golden vector** (the
> route has no envelope and no codec), and no clause of §14.1–§14.12 moves.
>
> **The wire shape, stated once.**
>
> ```
> GET /wikis/:id/export?limit=<1..=100>&cursor=<opaque>   (row 45, GET-only)
>
> → 200 { format: "provident-graph/1", format_version: 1, wiki_id, wiki: {wiki_id, name},
>         watermark: "<decimal>", limit, cursor: "<watermark>:<ordinal>" | null,
>         complete: bool, retry: false,
>         counts: {documents, facts},
>         ontology: {version, registry_schema_version,
>                    counts: {node_types, relationship_types, properties, constraints}},
>         items: [ {kind:"document", document:<the `result` member of GET /documents/:id>},
>                  {kind:"fact",     fact:<the E1 FactView, verbatim>} ] }
> → 200 { …, retry: true, items: [], cursor: <unchanged> }        (the window moved; not progress)
> → 400/404/502/503 top-level { code, message }   (validation_error / wiki_not_found / engine_error / persistence_unavailable)
> → 401 top-level { code: "unauthenticated", message }   (transport; not a §11 row)
> ```
>
> | # | clause | what the shell may rely on | cites |
> | --- | --- | --- | --- |
> | **1** | **THE ROUTE AND THE CENSUS** | row **45** (appended after the settings unit's 42–44), GET-only, one new path (`37 ⇒ 38`), one registration (`38 ⇒ 39`), non-exempt AUTH `43 ⇒ 44`; `ENGINE_ENDPOINTS` **11**, the §11 map **24**, `StoreError` **24**, the closed `kind` set **21**, `BATCH_METHODS` **8**, `INIT_CONSTRAINTS` **7**, `registrySchemaVersion` **3** — all unmoved. `:id` is authoritative (no second copy exists). | review §5 |
> | **2** | **READ-ONLY** | nothing moves: no `revision`, no `updated_at`, no `:Change` row, no `epoch()`/`commit_epoch()`, no cursor/floor, no derived index, no audit row, **and no ontology revalidation** (the dirty flag is not cleared); no lock held after the response. | review WX-2, INV-EX-1 |
> | **3** | **THE MECHANISM** | `watermark` is the **committed change head** read on the page's connection; the token is reported only if the read **after** the content equals the read before it; the document item is a **plain multi-statement read** (the sandwich, not a transaction, excludes the tear); a commit that changes a byte **the watermark claims** — the `items` and `counts` — **cannot land without moving the token**, while the store-scoped `ontology` summary is **outside that claim** and may change while `watermark` stays put; when the window keeps moving the answer is `200 retry:true` with the same cursor. | review WX-3, INV-EX-2, INV-EX-9 |
> | **4** | **THE TOKENS** | `watermark` is monotone and restart-stable (a max over persisted state); `cursor` is `"<watermark>:<ordinal>"` and is **opaque**; each document carries its own `revision`; **no `last_seq`/`commitToken`** is in the body (`FactView` has neither). | review WX-4 |
> | **5** | **WHAT IS IN IT** | the wiki record; every document as the **`result` member** of `GET /documents/:id` (the C4b `attests_*` binding included, so an attestation is an ordinary document); the facts as the **E1 `FactView`** verbatim (the `attestation` block included where present); `counts{documents,facts}`; and the **store-scoped** `ontology` summary (counts + version + registry format only). An empty wiki is a `200` with `items: []`. | review WX-5 |
> | **6** | **WHAT IS NOT** | no rules/waivers, no **instances/annotations**, no registry body (definitions, built-ins, `valid`, `errors`, version log, declared names), no audit log, no change feed, no cursor/floor, no derived artifact, no durable/checkpoint bytes, no document history, no secrets/host state, no `last_seq`. **The registry is store-global** — there is no "this wiki's ontology". | review WX-6, INV-EX-9 |
> | **7** | **PAGING AND THE OVER-CAP OUTCOME** | `limit` **1..=100, default 50**; an unparseable/zero/over-100 `limit` is **`400 validation_error`**; a **malformed cursor** is also **`400`** (**a deliberate divergence from §4.6 case (iii) — review WX-13**), while a cursor whose **watermark differs restarts at ordinal 0**; a page carries **at most `limit` items and has no byte bound** (the byte gap is `P-1`'s); `retry: true` means "the store moved, nothing was served, re-request the same cursor"; an ordinal past the end is a `200` with `items: []` and `complete: true`. | review WX-7, WX-13, INV-EX-4 |
> | **8** | **ORDER AND DETERMINISM** | documents by `document_id`, then facts by `fact_key`; **nothing time-varying in the body**; two exports of an unchanged wiki **and** registry are **byte-identical**, and a registry declaration changes them. | review WX-8, INV-EX-3 |
> | **9** | **THE REFUSAL NESTING AND THE TRANSPORT** | plain JSON, `Content-Type: application/json` exactly, **no envelope**; every refusal is **top-level** `{code, message}`; Bearer token required (only `/engine/status` is exempt); `401 unauthenticated` is the transport's closed outcome; **no consumer may parse a `message`**. | review WX-10; §14.5; §7.1 |
> | **10** | **CONSUMER OBLIGATIONS AND THE BOUNDARY** | every document item **is** the `result` member of `GET /documents/:id`; all pages must share one `watermark` **or be discarded**; `retry: true` is **not** progress; the `ontology` block is **store metadata**, not this wiki's types; the artifact is **not** a source of truth and **not** an import (restore is a separate future decision; whole-store restore from the durable checkpoint remains the restore path); an export is **not** a retention guarantee — keep your copy. | review WX-11, WX-12, INV-EX-5…INV-EX-9 |

## Appendix D — the `docs/defects.md` row (landed in this pass — **F-8**)

The row is filed in `docs/defects.md`'s **OPEN** table, below `P-1`. Its text,
verbatim (the row itself is the source):

> | **`WATERMARK-COMMENT-DRIFT` — the fact-read watermark's stated rationale is false: the change sequence **does** move on a fact write** | `src/relate/port.rs:505-513` (`commit_epoch`'s doc block: *"This is **not** [`Self::epoch`]/`last_token()` (the adapter's *change* sequence, which does not move on a plain fact write — facts are not change rows today)"*) and `src/facts/mod.rs:9-13` (the same claim, one paragraph) — **versus the landed fact writers, which each write a `:Change` row inside their own transaction**: the create (`kind: create_fact`, `docs/specs/engine-wire-contract.md` §14.8 clause 3), the update (`update_fact`) and the delete (`delete_fact`, §14.9 W4), each returning that row's `seq` as its `commitToken`. The families that genuinely write **no** change row are the **ontology declarations**, the **instance/annotation assignment**, the **rule/waiver records** (§14.7 clause 5, §14.11 clause 7) and the **maintenance pass** — none of which is a fact write. | **OPEN (2026-12-22, filed by `WIKI-EXPORT`'s gate-1 review, finding F-8).** The **mechanism** is unaffected — the fact pager's watermark still separates pages correctly, it is merely *broader* than the comment claims (a fact write moves both the change sequence and `commit_epoch`) — but the **reason** is wrong, and the review that would build the next watermark consumer read it and nearly inherited it: the reason to prefer a **committed-state** token is *monotonicity and restart-stability*, **not** fact visibility (and `commit_epoch` has neither: it is an `AtomicU64` written by `record_bookmark` **after** `c.commit()` returns, `src/relate/store.rs:4830-4831`, and **seeded at open from the change head**, `:4623-4625`, so it can understate and rewind across a restart). **No test is red** — this is a **comment** drift, not a behaviour change, which is exactly why it survived. **Disposition: OPEN — owner = the next unit that touches the fact reads or a watermark (a comment-only fix, `docs/`-adjacent `src/` text, no register row); trigger = any change to `commit_epoch`/`facts/mod.rs`'s watermark, or a new consumer of either token.** Cross-refs: `docs/specs/wiki-export-review.md` §1.3/WX-4/Appendix D (`WIKI-EXPORT` deliberately does **not** use `commit_epoch` because of this row's second half); `docs/defects.md` `SHOULD-P1` (the two token value spaces, the adjacent drift). |

---

## 15. Errata E4, 2026-12-22 — readings the export's blind set had to choose

**Authority.** The unit's blind set, `tests/blind_wiki_export_greens.rs` (**23**
cells, **23/23** on the landed tree), authored from this document's clauses,
invariants and decisions **alone** — no `src/`, no `tests/wiki_export.rs`, no
`engine-wire-contract.md` §14.14 (E4-8). Eight readings were under-specified
enough that the writer had to choose; each is pinned here with an `(E4)` mark
so a later pass cannot "correct" a green cell, and **no clause id, invariant,
census figure or decision changes**. Where a clause and an erratum could be read
against each other, the clause is the contract and the erratum says how the
**test** reads it.

| # | reading | what is pinned, and why |
| --- | --- | --- |
| **E4-1** (E4) | **`cursor=` (empty) is a *present*, malformed cursor ⇒ `400`** | WX-7/WX-13 list "an empty `cursor=`" among the malformed forms, so an empty value is **not** "absent": a decoder that collapsed it to absent would silently serve page 1 — exactly the restart-on-garbage behaviour WX-13 refuses. Pinned: `GET /wikis/:id/export?cursor=` ⇒ **`400 validation_error`** whose message names the cursor. (WX-7, WX-13) |
| **E4-2** (E4) | **The accepted test form of D-EX-1's byte claim is two assertions, in order** | (i) **value equality**: `items[i].document` decodes equal to `GET /documents/:id`'s `result` member; (ii) **the page body contains that member's compact JSON text** (`serde_json::to_string`, the serializer the store itself uses). A **spelling-only** drift inside the embedded body (key order, escaping, whitespace) reddens only (ii) — and that is the intended signal, because re-serialising the document through a different writer is the one thing D-EX-1 refuses. A future cell that asserts only (i) is **not** D-EX-1's claim. (D-EX-1, WX-5(ii)) |
| **E4-3** (E4) | **`cursor` on a complete page is absent *or* `null`** | The contract says "no cursor"/"null" (§3's wire block, WX-7) and the wire shape prints `null`; both spellings satisfy it, so the cells **accept either** and refuse only a non-`null` value. A consumer (and a later test) must therefore treat "absent" and "null" as the same fact, and neither may be read as `""`. (WX-7) |
| **E4-4** (E4) | **`retry` is present and `false` on normal traffic** | WX-4's head **lists** `retry` as a member, so "not true" is too weak: an absent member would break a consumer that decodes a boolean. Pinned: the member is **present**, is a **boolean**, and is **`false`** on every non-retry page (the `200 retry:true` outcome is the only `true`). (WX-4, WX-9) |
| **E4-5** (E4) | **The position and path census is a *lib* assertion, not a wire one** | The wire cells show GET-only (a `POST` is 405), the token (401 token-less) and the absence of an F2 envelope; they **cannot** show a table position. Row **45**, the one-row/one-verb rule and the identity `45 = 38 + 7` are asserted against `route_bijection()` directly, because WX-1 is a statement about that table. No HTTP cell may be used to infer a row position or a path count. (WX-1, §5.1) |
| **E4-6** (E4) | **`registry_schema_version == 3` is a pinned literal, not "some integer"** | INV-EX-8 puts the registry's format in the body, and §5.4 lists `registrySchemaVersion` **3** as **unmoved** by this unit. The blind set pins the **value** `3`, so a record-format move reddens this cell instead of passing as a well-typed integer. (WX-5(v), §5.4) |
| **E4-7** (E4) | **The "no instance items" check is an item-kind enumeration *plus* a raw-body scan** for `"instance"` / `"annotation"` | The enumeration alone would miss a disclosure **nested inside a document or fact body**, which is the risk WX-6 names (the registry is store-global; there is no "this wiki's ontology", and annotations never travel). The raw scan is deliberately crude: a document **title** containing either word would **false-red**. That is the **accepted price** of catching a nested disclosure, and it is stated here rather than paid silently — a fixture that wants those words in a title must change this erratum first. (WX-6, INV-EX-9) |
| **E4-8** (E4) | **Fixture provenance is declared as a process record, not a clause** | The blind writer read **only** contract documents for the landed fixture **routes** it used (the fact write, the ontology declare, the document delete, and the U4 pager) — **no** `src/`, **no** `tests/wiki_export.rs`, **no** `engine-wire-contract.md` §14.14 — so every expectation in the set is traceable to §3–§6 of this document. This is a **process record**: it binds no implementation and changes no contract, and it exists so a later reader can judge the set's independence instead of trusting it. |

## Date note — 2026-12-23: **`ONTOLOGY-WIKI-SCOPED` REOPENS `D-EX-5` AND `D-EX-6`** (recorded by the `WIKI-IMPORT` gate-1 rulings)

**Authority.** `docs/specs/wiki-import-review.md` §8.1 **`D-WI-5`** and §8.4
**`ONTOLOGY-WIKI-SCOPED`** — the user's ruling of 2026-12-23: *"Ontologies should be
wiki-specific anyway."* **This is an additive dated note, not a revision of this
document**: **no clause id, invariant, cell, decision id or census figure of the export
contract moves**, and this review's revision numbering is untouched. The note exists
because the two decisions it reopens were taken **here**, and a reader of this file must
not carry them as the target state.

**What changes.** **`D-EX-5`** (the store-scoped ontology **summary** — `version` +
`registry_schema_version` + four custom counts) and **`D-EX-6`** (**instances out of v1**)
were **both decided on the store-global registry assumption** — one `:Meta` registry node
per engine store, keyed with no wiki term (`src/relate/mod.rs:272`, `store.rs:1405`).
**That assumption is superseded:** custom ontologies are **wiki-scoped**, recorded as
**`ONTOLOGY-WIKI-SCOPED`**, **decided in principle, with its own gate-1 proposal required
before any code**. Under it, a per-wiki artifact must eventually carry a **wiki-scoped
ontology block — the wiki's definitions _and_ its instances** — so:

- **`D-EX-5`'s summary-only choice becomes a dated record, not the target state.** The
  store-scoped `ontology` block remains the **in-force wire shape** until that decision
  lands and this route is amended — and the amendment is **additive** in exactly the way
  §8.3 predicted, because **the item stream is open by `kind`** (`WX-5`, `WX-11(e)`).
- **`D-EX-6`'s instances-out choice likewise.** The accessor work it priced (a wiki term,
  a wiki→document join, a pinned order, a count, a page-cost number) is now **required
  work for a later export unit**, not a deferred nice-to-have.
- **`INV-EX-9` is unaffected as a statement** — the summary *is* store-scoped metadata and
  *is* outside the watermark's claim — **but its premise is temporary**: once the registry
  is wiki-scoped, the `ontology` block becomes a **per-wiki** projection with a per-wiki
  `version`, and §4.2's "store-scoped" footnote and `WX-6`'s registry paragraph must be
  rewritten **in that pass**.
- **`WX-6`'s exclusion list is otherwise unchanged** (rules/waivers, the registry *body*,
  feeds, derived artifacts, durable bytes, history, secrets, `last_seq`), and the
  artifact's **current bytes do not change**.

**What this note does *not* do:** it authorises **no** export code and **no** import code.
The ontology decision needs **its own gate-1 review** (proposal, adversarial pass, census
re-derivation — seven affected surfaces are named in `wiki-import-review.md` §8.4), and the
export amendment needs **its own go-ahead** after that. Nothing here is implemented.
