# Gnosis — Pending / Parked / Speculative

Maintained by the document-archival loop. Three kinds of rows: (a) UPSTREAM —
constraints owned by the Auspicion Suite top-level architecture repo that Gnosis
must respect; (b) DEFERRED — lower-value gaps parked until a use case surfaces;
(c) SPECULATIVE — future features with their revisit conditions.

## `WIKI-EXPORT` — **LANDED 2026-12-23; import owed as the next unit for backup** (gate 1 closed 2026-12-22 — the gate-1 status word *"APPROVED AT GATE 1 — IMPLEMENTATION PENDING AUTHORISATION"* is kept below as the dated record)

> **►► LANDED 2026-12-23 (`849d4e7`), E1b-fixed (`05ff34b`), closed out on `feat/wiki-export-unit`.** The
> heading's parenthetical *"APPROVED AT GATE 1 — IMPLEMENTATION PENDING AUTHORISATION"* is the
> gate-1 status word, kept verbatim as the dated record; **the in-force state is: landed.** The route, the store read, the wire shapes
> and the target are on `feat/wiki-export-unit` — `GET /wikis/:id/export` is **row 45**, the
> consumer-facing half is `docs/specs/engine-wire-contract.md` **§14.14**, and
> `tests/wiki_export.rs` carries **37** cells (28 red-stage wire cells + 9 E1b cells). The
> census below (`45 / 38 / 39 / 44`) is the landed one; the **only** figure the E1b fix pass
> moved is the request-encoding partition's **term count** — the export is its own
> `CLASS_EXPORT_READ = 1`, so the partition is **fourteen terms summing 44** (the review's
> M-4 ruling; `wiki-export-review.md` §5.2/§5.3's dated errata). **Import has since LANDED (2026-12-24)** — see the `WIKI-IMPORT` section below; **the backup
> story is closed** (export out, import in) and this export note is the dated record.
## `WIKI-IMPORT` — **LANDED 2026-12-24** (gate 1 was 2026-12-23; the gate-1 record follows)

> **►► LANDED 2026-12-24 — the per-wiki graph import is implemented, green and on the
> branch.** `POST /wikis/:id/import` is **row 46**, POST-only, one path, one registration, its
> own handler, in the batch's F2 frame with a bespoke `payload`; the store path is
> `RelateStore::import_wiki` (one transaction on the batch's plumbing); the consumer appendix is
> `engine-wire-contract.md` **§14.15**; the tests are `tests/wiki_import.rs` **41/0** and the
> blind set `tests/blind_wiki_import_greens.rs` **22/22**. **Commits:** `258e97e` (the unit),
> `1337a3b` (the I1b PASS-WITH-CONDITIONS fix pass), `0f3adfc` (I1c — the blind set's finding).
> **The five claims this section's gate-1 state made are now all false and are kept only as
> that dated record:** the route, the handler, the store accessor, the tests and `§14.15` all
> exist. **Census in force:** rows **46**, distinct paths **39**, live `router()` **40**,
> non-exempt AUTH **45**; executed **287**, `Σ caps` **400** via the `P-IM-47` **41** offset.
> **The I1c gap (found by the blind set, not by any suite):** no engine-produced artifact
> carrying a fact was importable — `createFact` homes a fact at the virtual `fact-<fact_key>`
> coordinate, which the export's `Document` body cannot carry — so WI-7 now accepts exactly
> that shape and nothing wider. **The backup story is CLOSED: the artifact the export produces
> is now a RESTORABLE backup, not merely a portable copy** (the durable checkpoint remains the
> only restore that brings back *history*). **THE NEXT UNIT IS THE ONTOLOGY UNIT AT ROW 47**
> (`ONTOLOGY-WIKI-SCOPED`, below), which needs its own gate-1 proposal; **merge order:
> settings → export → import → ontology.**
>
> **The gate-1 record, kept verbatim as the dated record.**
>
> **What this row is.** The per-wiki **import/restore** that `D-EX-7` made the required
> follow-up to the export, **APPROVED AT GATE 1 (2026-12-23)**: the contract is
> `docs/specs/wiki-import-review.md` (**revision 4**), all **nine** decisions are ruled
> (§8.1), and **§3–§6 are the contract**. **Nothing is implemented** — no route, no
> handler, no store accessor, no test, no `engine-wire-contract.md` `§14.15` — and **no
> implementation is authorised by the approval**: the import unit needs its own go-ahead.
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
> **The recovery consequence, stated so nobody plans around the wrong path.** Import is
> **not** a replacement for the durable checkpoint: `open` = recover-or-refuse remains the
> **only** restore that brings back **everything**, including history, and it is the
> **first** step of the written recovery procedure (§10.2). Import is the path when the
> checkpoint is gone, and it has **two preconditions and an order** — the target store must
> not already hold the wiki **or any document id the artifact names** (`Doc.doc_id` is
> globally unique, so two aged stores both mint `doc-0`) — and wikis with no cross-wiki
> citations go first.
> **What this row does NOT authorise.** No implementation of the import; and **no
> implementation of `ONTOLOGY-WIKI-SCOPED` at all** — it is a contract change requiring
> its own gate-1 review (proposal, adversarial pass, census re-derivation) before any
> code.
> **The export's wording is unchanged by this row.** `WX-12`/`N-EX-1`/§2.3/D-EX-7's
> *"portable copy, not a restorable backup"* and *"whole-store restore from the durable
> checkpoint remains the only restore path"* **stay in force** until an import unit
> **lands green**.
> **Status:** **LANDED 2026-12-24** *(the gate-1 status above is the dated record)*.
> **Revisit trigger:** the `ONTOLOGY-WIKI-SCOPED` proposal (row 47); any later import
> amendment (the 64 MiB cap's revisit, the parked remap mode, annotations once the ontology
> is wiki-scoped).

### `WIKI-IMPORT` — OWED AFTER THE LANDING (2026-12-24, the close-out's own register)

| # | owed | state and the precise reason |
| --- | --- | --- |
| **IMPORT-BENCH-1** | **the bench** (U-WI-2/R-WI-2): a 500-document, 2 000-fact import — wall time and spread, the transaction's row count, the retention floor's move — recorded so a later "the import is slow"/"the import resets my cursor" claim has a number | **OWED.** No bench target was written; the unit's greens are wire cells on small fixtures, and the one-run-per-pass discipline makes a 500-document wall-time run a separate, deliberate exercise rather than a gate appendage. Owner: the next import-touching pass (or the ontology unit if it re-measures the write path). Trigger: any import performance claim or any change to the import transaction. |
| **IMPORT-LIVE-1** | **`R-L12`** (the next free live-battery id after `R-L11`): a live import of a seeded wiki's artifact over real HTTP with the Bearer token, a byte comparison of the pre-import artifact against the re-export's content projection, and a `dryRun` followed by the real call | **OWED.** The unit's cells spawn the real bin and speak real HTTP (so the route is exercised end-to-end), but the **formal live-battery row** belongs to the live-scenario gate's register, which the import unit did not run; writing a row without executing it would be the `R-L11` "CONTRACT-ONLY" shape. Owner: the live-scenario gate. |
| **CROSS-WIKI-CITATION-LABEL** | **a consumer obligation, NOT a defect**: when a fact citation's document is absent from the store the projection reports `wiki_id: null, cross_wiki: false`, and a consumer must read that as "not in this store", never as "intra-wiki" | **LANDED as a contract note** — the import review's Appendix D text is now a clause of `engine-wire-contract.md` **§14.14** (one clause, no numbering change) and §14.15 points at it; there is **no** `docs/defects.md` row because the projection behaves as written and documented (the review's own conclusion). This is the pass that touched both files. |

The other close-out items are **done, not owed**: the trackers (`docs/next-steps.md`'s DONE row,
`docs/decisions.md`'s dated LANDED line, this section and `docs/HANDOFF.md`'s consumer notice),
the `P-1` correction, and the §14.15 appendix.

## `ONTOLOGY-WIKI-SCOPED` — **SUPERSEDED 2026-12-24 — see the STAGE 1 LANDED section below** (dated record of the in-principle ruling, 2026-12-23)

> **The ruling.** *"Ontologies should be wiki-specific anyway."* **One engine store may
> hold many wikis, and each wiki owns its own ontology** — declarations, tombstones, version
> log, migration record and `registrySchemaVersion` — superseding the **store-global registry**
> that `docs/specs/ontology-surface-spec.md` Q2 pins (one `:Meta` node per store,
> `src/relate/mod.rs:272`; `ontology_registry`, `store.rs:1405`).

> **Status:** **DECIDED IN PRINCIPLE — AND THAT IS ALL.** It is a **contract change that
> requires its own gate-1 review** (a proposal, an adversarial pass, a census re-derivation)
> **before any code**; it is recorded so the import's annotation gap is visible, **not** so it
> can be built as a side effect. **No implementation exists or is authorised.**

> **The seven affected surfaces** (named so a proposal cannot be under-scoped): **(1)** the
> registry key (store → wiki) and the registry node's identity; **(2)** type/property/constraint
> identity and uniqueness — a name is unique per wiki (the reserved-name/token sets stay
> store-wide: they protect the *schema*); **(3)** the migration path — `registrySchemaVersion`
> and `labelScope` become per-wiki, a store-wide migration fans out, and an existing single
> registry must be assigned to wikis by a recorded rule; **(4)** the annotation labels
> (`Ont_node_<type>`/`Ont_rel_<type>` are store-global today — either the label or the row
> gains a wiki term, a record-format change); **(5)** the `should have` `appliesTo.type`
> resolution (a rule's type must resolve in the rule's wiki); **(6)** the settings record's
> `schemaId` semantics; **(7)** every census site that counts registry rows — `GET /ontology`,
> the conformance targets, the `INIT_CONSTRAINTS` guard's scope sentence, and **the export's
> `ontology` block**.

> **What it unblocks, and what it reopens.** Annotations become **restorable in principle**
> for `WIKI-IMPORT`, but only once the ontology is wiki-scoped **and** the export carries the
> wiki's definitions **and** instances — so **v1 still restores none**. **`D-EX-5` and `D-EX-6`
> are REOPENED** (both decided on the store-global assumption); a dated note is on
> `docs/specs/wiki-export-review.md`, and the summary-only / instances-out choices become a
> dated record, not the target state.

> **Authority:** `docs/specs/wiki-import-review.md` §8.1 `D-WI-5`, §8.4. **Revisit trigger:**
> its own gate-1 proposal being queued; then the export amendment; then the import's
> annotation item kinds.


## `ONTOLOGY-WIKI-SCOPED` — **STAGES 1–3 ALL LANDED 2026-12-24 — THE ARC IS COMPLETE; the owed list is the only open work**

**Status, in one place.** The ruling of 2026-12-23 (*"Ontologies should be wiki-specific
anyway"*) is **implemented in full**: one registry per wiki with the format 3 → 4 fork
(stage 1, `GET /wikis/:id/ontology` = row 47, `engine-wire-contract.md` **§14.16**); the
export's per-wiki `ontology` block, the `(watermark, ontology_version)` pair and the
`instance` item kind (stage 2, **§14.14**, `wiki-export-review.md` **REVISION 6**, errata
**E7**); and the import's restore of the block **and** the `instance` rows (stage 3,
**§14.15** clause 9, `wiki-import-review.md` **REVISION 5**, errata **E8**). The branch
chain is `feat/ontology-wiki-scope` → `feat/ontology-export` → `feat/ontology-import`
(nothing merged, nothing pushed; `main` @ `dfba5e5` carries settings, wiki-export and
wiki-import only). ***(SESSION CLOSE, 2026-12-25 — the `nothing pushed` half is
superseded in fact and is kept as the close-out-time record: all three branches and
`docs/consumer-ontology-guide` are on `origin` at the SHAs the merge order names, and
**the three PRs are prepared but not opened** (their bodies are written out; this
environment has no `gh` and no API token). Nothing is merged. The resume point is
`docs/session-handoff-2026-12-25.md`.)*** ***(MERGED 2026-12-25 — the close-out marker
above is itself superseded in fact, and this is the in-force record: **#27**
`feat/ontology-wiki-scope` (`e066677`), **#28** `feat/ontology-export` (`f2b460a`),
**#29** `feat/ontology-import` (`fccbe55`), in order, then the branches deleted on origin.
`main` is `fccbe55` — tree byte-identical to the measured `3163418`, full suite
`1692 / 0 / 4` over 93 result lines. The one branch left, `docs/consumer-ontology-guide`
(`dd7df01`), is **not** mergeable as it stands: it teaches the store-global registry and
needs the revision filed as `docs/defects.md::CONSUMER-ONTOLOGY-GUIDE-STALE`.)*** **The unit's own reviews are closed:** stage 1 cleared **4 CRITICAL /
4 HIGH** and a delta CRITICAL/MEDIUM (S1b/S1c); stage 2 cleared its **CRITICAL** (the
two-token `o1`/`o2` sandwich) and **2 HIGH** (S2b), then landed the provenance exception
and the two consumer notes (S2c); stage 3 cleared **2 HIGH / 6 MEDIUM / 8 LOW** (OW-S3b)
and its blind set found one more — a message that did not name the log entry's `op`
(fixed, cell untouched). The blind sets are **17/17**, **17/17** and **12/12**, authored
from the records alone.

**What is owed (one list, with owners and triggers — nothing here is dropped).**

| owed item | what it is | owner | trigger |
| --- | --- | --- | --- |
| **T-OW-28** | the **rename**'s wiki-scoped label move (hard remove + rename) is new code with no dedicated cell | the next ontology unit's test ledger | the next pass that touches rename/`hard_remove`, or the ontology cell ledger |
| **T-OW-29** | fork **atomicity** beyond the file-level kill (a mid-fork failure's rollback) | the durable-store/fork revision | any change to the fork's transaction or OW-2's state table |
| **T-OW-52** | the **file-level SIGKILL** cell for the fork | the durable/live battery | the next live or soak battery run |
| **the hidden-shim signature migration** | the 332 landed call sites still use the `#[doc(hidden)]` single-wiki shims; the wire boundary is the `_in`/`_scoped` five (`§14.16` residual (d)/(f)) | the next wire-boundary pass | the first route that needs the `_in`/`_scoped` signature, or the shim-retirement unit |
| **`EXPORT-INSTANCE-FAMILY-O-ANNOTATIONS`** | the export materialises the wiki's whole annotation family per page (`store.rs::export_wiki_instances_on`) | a later export/catalog unit | the first wiki whose instance page cost is measured above the document/fact page cost |
| **`EXPORT-VALIDITY-WHOLE-STORE-SWEEP`** | a dirty per-wiki export runs the **whole-store** §6.4 sweep (`validity_snapshot_on`) | the same ontology/performance unit | a multi-wiki store with a dirty registry whose per-wiki export latency is budgeted |
| **`IMPORT-VALIDITY-WHOLE-STORE-SWEEP-UNDER-LOCKS`** | the import's post-commit §6.4 sweep runs whole-store **while all three write guards are held** (`import_wiki` step 8b) | the same ontology/performance unit — fix with the export row | a budgeted multi-wiki **import** latency, or the first measurement that blames it |
| **the provenance exception** | the flag-clearing declare is the **one block-visible write outside the version token** (OW-16/N-1, AR2-07): a `definitions:"inherited" → "own"` flip can appear on a page whose `ontology_version` did not move | the export's consumer contract (a dated note is on `wiki-export-review.md` REVISION 6) | any change to the provenance write, the token claim, or a consumer that compares `definitions` across pages |
| **the `blind_should_have_settings` flake** | a flake was **reported** in `tests/blind_should_have_settings_greens.rs`; **not reproduced** in any 2026-12-24 run (the target is green in every recorded full-suite pass), so it is recorded as **unreproduced**, not fixed — see `docs/defects.md::BLIND-SHOULD-HAVE-SETTINGS-FLAKE` | the settings unit's next pass | the first red run of that target (attach the failing cell and the run) |

**The gate-1 record (2026-12-23), kept as the dated record.** The rest of this section is
the proposal as approved — the six `C` rulings, the contract's shape and the census — and
its *"NO CODE IS AUTHORISED"* sentences are true only of that date.

**What this row is.** The ruling of **2026-12-23** — *"Ontologies should be wiki-specific
anyway"* — together with its **gate-1 contract, approved the same day**, recorded in
`docs/decisions.md` as **`ONTOLOGY-WIKI-SCOPED` — APPROVED AT GATE 1 (six `C` items
decided), IMPLEMENTATION PENDING AUTHORISATION**. The contract is
`docs/specs/ontology-wiki-scoped-review.md`, at **revision 3**, which applied an
independent review's **2 Blocker / 9 High / 10 Medium / 5 Low** and then the confirmation
pass's **N-1 / N-2 / N-3**; the two Blockers were both fatal and are worth naming: **a
fresh store would not have opened** (the store-level record's creation state was outside
the state machine) and **every annotation row would have read as an "undeclared column"**
(a new identity column missing from `ANNOTATION_IDENTITY_COLUMNS`). **The six decisions
were ruled as recommended: `C-1` provenance + filter (`forked` flag, `definitions`
marker, "declared here" ∪ explicitly inherited) · `C-2` a required `wikiId` on the instance
read, no census movement · `C-3` the fixed `FORK_WALL_CLOCK_CEILING`, not configurable,
bench as acceptance, `tookMs` recorded · `C-4` `INIT_CONSTRAINTS` stays 7 · `C-5`
definitions *and* instances in v1 · `C-6` `counts` as per-wiki copies with `distinct`
beside it. ***(SUPERSEDED IN FACT 2026-12-24 — see the `LANDED — stage 1` block at the
foot of this section: the unit's go-ahead was given and stage 1 landed. The sentences
from here to that block are the dated gate-1 record, kept verbatim.)*** **NO CODE IS AUTHORISED BY THAT APPROVAL**: the unit needs its own go-ahead, and
none exists — there is no per-wiki registry record, no `wikiScope` migration kind, no
`GET /wikis/:id/ontology`, no test, and no `src/` byte on any branch. **The in-force
behaviour is unchanged** — `ontology-surface-spec.md` §9.1 **Q2** (one global registry per
engine store) — until a unit lands.

**The proposed contract, in one sentence.** One registry record **per wiki**
(`:Meta{name:'ontology_registry_wiki', wiki_id}`) carrying `version`, `types`,
`properties`, `constraints`, `versions` **only**, beside one **store-level** record
(`:Meta{name:'ontology_registry'}`) that keeps **only** `registry_schema_version`,
`layout:'per-wiki'` and the **single** migration log — created by `init_schema` in exactly
that state, so a **fresh store is born valid and is not a fork candidate**; types,
properties and constraints keyed **and** hashed with the **wiki term first**, with every
stored `contentHash` (on declarations **and** on the `versions` log) rewritten at fork; the
annotation label `Ont_<entity>_<w>_<type>` and the compiled name
`ont_<entity>_<w>_<type>_<prop>_<kind>` carrying a **normalised, collision-checked** wiki
term, so **no wiki's `exists`/`key` can judge a sibling's rows** (the B1 lesson at the wiki
axis); a `wiki_id` column on the annotation row with **`ANNOTATION_IDENTITY_COLUMNS` 10 ⇒
11** and **both** §6.4 sweeps moved with it, the wiki **derived** from the document on the
instance write and **required** as a `wikiId` argument on the instance read; a **new
appended read** `GET /wikis/:id/ontology` (**row 47** at the post-import base) while
`GET /ontology` keeps its path, its handler and its key set and becomes the **store-level**
read (**copy** counts, plus `distinct` and `wikis[]`); a **required `wikiId` arg** on the
three declaration routes (**no new rows**); per-wiki `should`-have resolution and
`typeResolvable`, and per-wiki `valid` with a store-level `Degraded`; **`registrySchemaVersion`
3 ⇒ 4** with a fourth migration kind **`wikiScope`** and an **open-time fork** in **one
relate transaction** that copies **every** declaration to **every** wiki **with a `forked`
provenance flag**, rewrites every hash and served name **in place** (no `add` entry, no
version bump), re-labels every annotation and recreates every compiled constraint; and the
**export/import carrying this wiki's ontology definitions *and* its instances**, pinned by
the **pair** `(watermark, ontology_version)` — because an annotation write moves no change
head — with `valid`/`errors` from a **non-mutating** `validity_snapshot(wiki)`. **The round
trip is a projection, not byte-identity**: a constraint may be `inert` on one side.

**The six decisions were ruled as recommended on 2026-12-23** (`C-1`…`C-6`, §10 and §10.3 of
the contract; the nine `D-OW-n` questions of revision 1 are **settled** in its §10.2):
**(C-1)** a per-wiki artifact **may** carry the pre-fork global vocabulary, with a
per-declaration `forked` flag, a `definitions:"own"|"inherited"` marker and a filter to
*declared here* ∪ *explicitly inherited*; **(C-2)** the instance read takes **one required
`wikiId` argument**, zero census movement (the per-wiki route stays the priced alternative);
**(C-3)** the fork's budget is the fixed **`FORK_WALL_CLOCK_CEILING`**, not configurable,
with the bench as the acceptance criterion and `tookMs` recorded; **(C-4)**
`INIT_CONSTRAINTS` **stays 7** (`MERGE` + `ontology_lock` + the single-writer lease, with a
duplicate reported per wiki); **(C-5)** definitions **and** instances in v1; **(C-6)**
`GET /ontology`'s `counts` counts **per-wiki copies**, with `distinct` carrying the by-key
count beside it. **The alternatives that were not taken stay in the contract's §10 as the
priced record.**

**What is reopened, and dated.** `wiki-export-review.md`'s **`D-EX-5`**, **`D-EX-6`**,
**`INV-EX-9`**, **`WX-11(b)`**, **`WX-11(d)`** and **`WX-3`**, and
`wiki-import-review.md`'s **`WI-9`** and **§10.1** — **nine** items, each written against
the store-global registry and each owed a **dated supersession**, never a silent edit. The
two that matter most: `INV-EX-9` said the ontology block is *"store-scoped metadata, **not a
state claim about this wiki's rows**"* — under this proposal it is **exactly** that claim;
and `WX-3`'s one committed token becomes a **pair**. **Nothing here weakens `D-EX-7`**:
backup is still the primary consumer, and this makes the backup **complete** for the part
the ruling made wiki-specific.

**Census owed by the unit, not moved here — at the POST-IMPORT base** (`spec/wiki-import`;
rows 46 / paths 39 / registrations 40 / non-exempt AUTH 45 / executed 287 / caps 400 as the
**seven** pinned terms `[97,40,31,45,92,40,55]`): `route_bijection()` rows **46 ⇒ 47**,
distinct paths **39 ⇒ 40**, live `router()` **40 ⇒ 41**, non-exempt AUTH **45 ⇒ 46**, AUTH
executed **287 ⇒ 291**, caps re-budgeted to stay **400**; **`registrySchemaVersion` 3 ⇒ 4**
(the one pinned *value* that moves), the readable format range `1..=3 ⇒ 1..=4`, the
migration `kind` set 3 ⇒ 4, and **`ANNOTATION_IDENTITY_COLUMNS` 10 ⇒ 11**. **Unmoved:**
`INIT_CONSTRAINTS` **7** (8 only under `C-4(b)`), `RESERVED_ROUTE_COUNT` **22**,
`RESERVED_WIRE_CODE_COUNT` **22**, the §11 code table **24**, `StoreError` **24**, the
closed `/changes` `kind` set **21**, `ENGINE_ENDPOINTS` **11**, `BATCH_METHODS` **8**. **No
new §11 code is needed** — every refusal is an existing class (`validation_error` 400,
`wiki_not_found` 404, `engine_unavailable` 503, `persistence_unavailable` 503). The
**41-base** figures (41/35/36/40, executed 267) are revision 1's **dated record**, not the
base.

**The test sites that assume the global registry** are listed in the proposal's §7.2
**by name** (lines are hints): `tests/ontology_surface_conformance.rs` (**88**
`.ontology_registry()` calls and six direct `:Meta{name:'ontology_registry'}` reads/writes),
`tests/props_ontology.rs`, `tests/a2_residual_cleanup.rs`, `tests/a2_fact_hardening.rs`,
`tests/ontology_wire_conformance.rs`, `tests/ontology_live.rs`,
`tests/blind_ontology_facts_greens.rs`, `tests/wire_conformance.rs`, the route/AUTH census
sites (`tests/auth_transport_conformance.rs`, `tests/props_auth.rs`,
`tests/gnosis_server_conformance.rs`, `tests/a2_override_routes_conformance.rs`), the
should-have view sets, `src/relate/port.rs`'s five public ontology signatures,
`src/relate/store.rs`'s pre-write duplicate check, and — **on the export unit's tree, not
this branch** — `tests/wiki_export.rs` (the `ontology` key set pinned to exactly
`{counts, registry_schema_version, version}`) and `tests/blind_wiki_export_greens.rs`
(`registry_schema_version == 3`).

**Status:** **gate 1 CLOSED — APPROVED (2026-12-23); IMPLEMENTATION PENDING
AUTHORISATION.** The spec gate's reviewer loop returned `EMPTY` and the six `C` items were
ruled as recommended, so the contract is in force **as a specification**; **the approval
authorises no code**, and the unit needs its own go-ahead. **Sequencing:** this unit lands
**after** the import unit (being implemented on `feat/wiki-import-unit`), so its route is
**row 47** at the post-import base. **`C-5` fixes the order inside the unit:** (1) the
registry split + the store-level record + the fork + the routes (the per-wiki read, the
declaration `wikiId`, the instance-read `wikiId`, the `forked` flag, the `wikiScope`
migration, the eleventh identity column); (2) the export's ontology block + the `instance`
item kind + the two-token pin, with the export record's dated supersessions; (3) the
import's restore of both, with the import record's dated supersessions. **Revisit
trigger:** the user's go-ahead for the unit; then step (1). Any evidence that the
store-global registry must stay would be a decision conflict against the ruling, not a
defect in this record.


A **per-wiki export of the graph** is **approved at gate 1** at
`docs/specs/wiki-export-review.md` (**REVISION 4**): `GET /wikis/:id/export` as
**row 45** (GET-only, plain JSON, one path, one registration, **no method family**, no
`ENGINE_ENDPOINTS` row), paged by an item-ordinal resume cursor at `limit` **1..=100**
(default 50); each document as the **`result` member of `GET /documents/:id`** (labelled
`provident-graph/1` v1), each fact as the **E1 `FactView` verbatim**, the wiki's
`counts{documents,facts}`, and a **store-scoped** `ontology` summary (`version` +
`registry_schema_version` + four **custom** counts — **no** definitions, built-ins,
validity, errors, version log or declared names). Every outcome maps to an **existing**
§11 row (`validation_error` 400, `wiki_not_found` 404, `engine_error` 502,
`persistence_unavailable` 503) plus the transport `401` and a **`200 retry:true`** "the
store moved" outcome; the §11 table stays **24**, `StoreError` **24**, and a read emits
**no `/changes` row** (the closed `kind` set stays **21**). Census owed by the export
unit, at its own **post-settings** base and **unmoved in this branch**: **45 / 38 / 39 / 44**
(from `44 / 37 / 38 / 43`), executed `279 ⇒ 283`, caps re-budgeted to stay `400`
(`P-IM-47` `49 ⇒ 45`).

**The user's rulings (in force).** **D-EX-1** the `result` member of `GET /documents/:id`
as `provident-graph/1` v1 · **D-EX-2** paged · **D-EX-3** paged JSON with the item-ordinal
cursor · **D-EX-4** facts inline as the `FactView` verbatim · **D-EX-5** the ontology
summary = counts + `version` + `registry_schema_version` only · **D-EX-6** instances
**out** of v1. The four **reversible** alternatives are **future speculative features**
(SSE stream, a separate facts route, the full `OntologyBody`, instances in) — each
**additive** to the contract and none scoped here, made non-breaking by the new rule that
**a consumer must ignore an unknown item `kind`**; **D-EX-1's new-DTO and D-EX-2's
single-response alternatives are REJECTED**, not speculative.

**ORDERING (2026-12-22): the settings unit lands FIRST, then this one.** The settings unit takes
rows **42–44**, so **this route is row 45** and every position figure shifts **+3** from the
document's earlier reading; identity **`45 rows = 38 paths + 7`** two-verb paths (the export is
GET-only and adds no eighth), and the registers move `P-IM-44` 86 ⇒ 88 (cap 95 ⇒ 97), `P-IM-48`
90 ⇒ 92 (cap 90 ⇒ 92), executed `279 ⇒ 283`, offset `P-IM-47` `49 ⇒ 45` to hold `Σ caps = 400`.
The pre-ordering figures (row 42, `41 → 42`, `267 → 271`) are a dated record only.

**D-EX-7 — the load-bearing correction: the PRIMARY CONSUMER IS BACKUP.** A backup whose
artifact cannot be restored is only **half a backup**, so **import is the REQUIRED
FOLLOW-UP UNIT** for the backup story — **not** a speculative feature and **not**
"optionally later". Catalog rebuild, the shell-rendered mirror and pull-to-live remain
**valid secondary consumers**; backup is first and import completes it. **Until import
lands the artifact is a _portable copy_, and whole-store restore from the durable
checkpoint remains the only restore path.** Import's scope is the review's WX-12's nine
reasons (id allocation; revision/precondition semantics; fact-key and annotation
collisions; constraint validation; the store-global registry; feed/token meaning;
document **state** transitions; the fiat attestation's **event chain**; **cross-wiki
citations dangling by design**) — its own gate, its own clauses, its own census.

**Named dependency (not this unit, not import's by default): the write-side per-document
serialized-body cap.** The export is bounded in **items only**; there is **no byte bound**
anywhere — **`P-1` is OPEN** (no `DefaultBodyLimit`/length cap in the bin, no over-cap
fail-state) — so a large wiki can return a large page. The write-side per-document cap,
refused as the existing `validation_error` (no new §11 row), is what would let a later
amendment make the response **byte-bounded**; it is its own change and this row records it
as a dependency rather than a footnote.

**Two things this row keeps straight.** **(i) The mechanism (revision 1's Blocker).** The
`watermark` is the **committed change head** — `max(Meta{name:'head'}.seq,
max(:Change.seq))` — read **on the page's own connection**, in the order **token →
content → token**, with the token reported only when the read after the content equals the
read before it; the **document** item is a **plain multi-statement read** and the **page**
is not a transaction either — the sandwich is what excludes the tear. The head is written
**inside the writer's transaction** (`write_change_on`), so a commit **on the served
surface** that changes a byte **the watermark claims** (`items`/`counts`) **cannot land
without moving the token**; the **store-scoped `ontology` summary is outside that claim**
(an ontology declaration bumps `version`/counts while `watermark` stays put — the N-1
narrowing), and the token is **monotone and restart-stable** (a max over persisted state).
When the window keeps moving the answer is `200 retry:true` with the same cursor — **not**
a 503. **(ii) The item stream is open by `kind`:** a consumer **must ignore** an item whose
kind it does not recognise, which is what makes the speculative additions additive.

**Status:** **gate 1 CLOSED — APPROVED (2026-12-22); implementation PENDING
AUTHORISATION.** No implementation is authorised by the approval: the **export unit needs
its own go-ahead**, and **import is the next unit for this feature** after it. **Revisit
trigger:** the export unit's go-ahead; then import's own gate-1 review.

**LANDED — stage 1 (2026-12-24).** The registry split, the store-level record,
the fork, the two reads, the required declaration and instance-read `wikiId`, the
identity-column move and the per-wiki `should` resolution are implemented.
`tests/ontology_wiki_scope.rs` is **30 passed / 0 failed / 0 ignored** (the three
formerly-ignored cells are real forged-pre-fork cells, and nine cells were added
for the state table, C-1/C-3/C-4, per-wiki validity, duplicates, tombstone and
hard remove); the independent blind set `tests/blind_ontology_wiki_scope_greens.rs`
is **17/17**. The FAIL → rework history is in one sentence: the first review found
4 CRITICAL / 4 HIGH, S1b cleared them (the fork never refuses above the bench
ceiling, the legacy/global scope is gone, the zero-wiki fork refuses with a named
reason, the instance write has no sibling fallback, validity/tombstone/hard
remove/duplicate detection are per-wiki), and S1c fixed the delta review's
CRITICAL (the zero-count fork stamp left the legacy declaration fields and
self-bricked the next open) and MEDIUM (the hidden shims no longer create a wiki
from a read).
`engine-wire-contract.md` **§14.16** is the consumer appendix. Census in force:
rows **47**, distinct paths **40**, live `router()` **41**, non-exempt AUTH **46**,
executed **291**, caps `[101, 40, 31, 37, 96, 40, 55]` summing **400**, the
request-encoding partition **16 terms = 46**; `registrySchemaVersion` **4**, the
readable range **1..=4**, the migration kind set **4**, `ANNOTATION_IDENTITY_COLUMNS`
**11**, `INIT_CONSTRAINTS` **7**. **Stage 2** (the export's ontology block + the
`instance` item kind + the two-token pin) and **stage 3** (the import's restore of
both) remain **pending**; §14.14/§14.15 carry the dated "reopened, stage 2/3"
notes. **Named conditions owed to the close-out (not dropped):** **T-OW-28**
(the rename's wiki-scoped label move is new code with no dedicated cell);
**T-OW-29** (fork atomicity beyond the file-level kill); **T-OW-52** (the
file-level SIGKILL cell); and **the hidden single-wiki shim signature
migration** (the 332 landed call sites still use the `#[doc(hidden)]` shims; the
wire boundary is the `_in`/`_scoped` five). Each is carried, with owner and
trigger, in this section's **owed list** above, and recorded in §14.16
residual (d)/(f) — not silently closed.

**LANDED — stage 2 (2026-12-24).** The export amendment and the `instance` item kind
are implemented (commits `257d7d4`, `49c0106`, `381b86b` on `feat/ontology-export`;
the independent blind set `tests/blind_ontology_export_greens.rs` is **17/17**).
**What landed:** the `GET /wikis/:id/export` `ontology` block is **this wiki's**
registry — the **13** OW-14 members (`version`, `registry_schema_version`, `wiki_id`,
`wiki_term`, `definitions`, `valid`, `errors`, `node_types`, `relationship_types`,
`properties`, `constraints`, `counts`, `versions`); the page gains the top-level
**`ontology_version`** (the wiki's registry version) and the consumer compares the
**pair** `(watermark, ontology_version)`; the **`instance`** item kind travels after
documents then facts in the pinned `(entity, type, documentId, nodeId|edgeKey)`
order; the head's `counts` gains **`instances`**; the block carries the bounded
(**256**) `versions` log. `valid`/`errors` come from the **non-mutating**
`validity_snapshot(wiki)`. The stage-2 review's **CRITICAL (AR2-01)** — the token
sampled once, after the content — was cleared by the **`o1` → instance content →
`o2`** sandwich; the two **HIGHs** are cleared (`dropped.*` is
`"skipped-not-restored"`, AR2-02; the `version`/`versions` split is tested, AR2-03).
***(SUPERSEDED IN FACT 2026-12-24 by stage 3 — `dropped.annotations`/`instances` are
numeric counts (`0` on a clean restore) and the stage-2 string is retired; the sentence
above is the stage-2-time record. Dated marker filed by `OW-S3b`/L-6.)***
The provenance write is the **one** named block-visible exception outside the token
(AR2-07, `engine-wire-contract.md` §14.16 clause 8 and `wiki-export-review.md`
REVISION 6). The consumer appendix is `engine-wire-contract.md` **§14.14**
(REVISION 6), with the dated **errata E7** for the blind set's seven readings in
`docs/specs/ontology-wiki-scoped-review.md`.
**Stage 3** (the import's restore of declarations **and** instances) has **LANDED —
2026-12-24** (`ONTOLOGY-WIKI-SCOPED` stage 3, branch `feat/ontology-import`). The import
now restores, in its **one transaction**, the artifact's `ontology` block (the
ordinary declaration semantics with the content hashes **recomputed** against the
target's wiki term, the **custom constraints actually created**) and the `instance`
items (the ordinary instance write, the pinned order), taking `ontology.version`
**from the block** and never recomputing it from `versions`. `dropped.annotations`/
`dropped.instances` are **counts** now (`0` on a clean restore) — the stage-2 strings
are retired — and the orphan arm is **refuse** (`400`, nothing written). The dated
supersessions are `docs/specs/wiki-import-review.md` **REVISION 5** (`WI-9`,
`INV-WI-7`, `INV-WI-4`'s last clause, `N-WI-5`, §10.1) and `engine-wire-contract.md`
**§14.15 clause 9**. Stage 3's cells are `tests/ontology_import.rs` (**19** — the
close-out's 14 plus the five the **`OW-S3b`** fix pass added on 2026-12-24, which cleared
the unit review's **2 HIGH / 6 MEDIUM / 8 LOW**: a repeated `(entity, type, identity)`
inside the artifact is now `400` naming all three (H-1), the block's `wiki_id`/
`wiki_term` are required to agree with the path wiki and the **recomputed** term (H-2),
the block's `valid`/`errors` are recomputed and `payload.valid` is the post-state verdict
(M-1/M-2), the declaration log is validated at decode and an unrestorable entry keeps the
artifact's hash (M-3), `dropped.*` is asserted as a numeric `0` (M-4), a value-type
violation is proven to refuse inside the transaction (M-5), and the three amended cells
whose names asserted their negation were renamed (M-6)). **`OW-S3b`'s one item recorded
rather than fixed:** `docs/defects.md::IMPORT-VALIDITY-WHOLE-STORE-SWEEP-UNDER-LOCKS`.
**Recorded stage-2 residuals (not dropped):**
`docs/defects.md::EXPORT-INSTANCE-FAMILY-O-ANNOTATIONS` and
`docs/defects.md::EXPORT-VALIDITY-WHOLE-STORE-SWEEP`; the four **stage-1** conditions
(T-OW-28, T-OW-29, T-OW-52, the hidden-shim signature migration) remain open — every
one of them, plus the import row, the provenance exception and the settings blind-set
flake, is carried with its owner and trigger in this section's **owed list** above.
**Census:** rows **47** (no route moved; the export stays row 45), export **item**
kinds **3**, no new `/changes` kind, no new §11 code; full suite **1692 / 0 / 4 over
93 result lines** (5 unittests + **87** integration binaries + 1 doctest = 93; the
stage-3 unit binary is the 86th and `OW-S3b` added cells to it, so the line count
moved only when the blind target landed, 92 → 93).

## BATCHED WRITES — C1–C6 LANDED AND MERGED (2026-12-19)

**C1+C2 (the internal half) are LANDED** — the ordered batch executor
(`RelateStore::apply_batch`), the transaction-aware op variants, the deferred
pre-state fact gates, the fixed `change_lock → fact_home_lock → ontology_lock`
order, and the post-state validator. Evidence and the exact shape/totals are in
`docs/specs/commit-batched-writes-review.md` §8 (C1+C2) and the §DONE row of
`docs/next-steps.md`; the new target is `tests/batched_writes.rs` (7 cells).

**C3 (the wire route) is LANDED** — `POST /batch` appended as
`route_bijection()` row **34** (live `router()` 31 registrations; AUTH non-exempt
rows 33; distinct paths 30), the F2 envelope around
`{operations, atomic, dryRun?}`, the explicit op allowlist (seven methods at C3;
**eight with C4's `approveFact`**), the per-op `commitTokens` + `cursor`, the
`dryRun` rollback mode (`RelateStore::validate_batch`), and the ≤100 ops /
1 MiB limits. The contract appendix is `engine-wire-contract.md` **§14.10**; the
gate record is the review's §8 C3 entry.

**C4 (the fiat approval) is LANDED** — `approveFact` is the batch allowlist's
**eighth** method (§12 decision 2). It materializes a real **attestation
document** in the fact's wiki (title naming the fact + the reason, tags
`attestation`/`operator-assertion`, `author` = the caller, one content node
holding the reason, a minimal doc-head/doc-end graph) and **re-points** the
fact's invalidated home (the default, plus every citation that no longer
resolves at that op's point) or one named citation to its content node, in the
same transaction. The fact read exposes the coordinate additively as
`attestation: {document_id, node_id, reason, authorship, at}`; the engine records
the caller/authorship and enforces **no policy** (the shell authorizes); a later
re-point/approval **supersedes** it (no revocation op). **C4b then binds the
record to this fact's own `(wiki, key)` and adds the stored `caller` and the old
`replaced` pair, so the landed block carries all seven keys** (see the C4b
paragraph below). The op writes two rows —
the attestation's `create_document` and the fact's `update_fact` — and its wire
token is the **fact row's** seq. **No approval route, no `revokeApproval`, no
`should have` layer**: a fiat approval clears the hard block and **does not**
satisfy a future `should have` requirement (the completeness signal stays
pending, unimplemented). `ENGINE_ENDPOINTS` stays **11**, the §11 code table
stays **24**, the closed `kind` set stays **21**, and no single-write route or
byte moved. Evidence: the review's §8 C4 entry, `engine-wire-contract.md`
§14.10's amended clauses, and the 9 new cells in `tests/batched_writes.rs`
(the target 16 ⇒ 25).

**C4b (the C4 adversarial-fix pass) is LANDED** — the reviewer's **H1
(blocking)** is cleared by **binding**, not by a tag: `approveFact` is the only
writer of `attests_wiki`/`attests_fact` (plus the M2/M3 audit fields) on the
attestation `:Doc`, and the read matches **this fact's** `(wiki, fact_key)`; the
four-step forgery and a fact citing another fact's attested node read no
`attestation` block. **M1:** preconditions compare against the fact's
**pre-batch** `last_seq` (snapshotted once before the first op); a fact created
earlier in the same batch has no snapshot, so a precondition naming it is a
conflict. **M2:** the block's `authorship`/`caller` are stored at approval, not
the live fact row's. **M3:** the replaced `{document_id, node_id}`, the replaced
row's prior provenance and the reason are stored, and `replaced` is exposed.
**M4:** a post-commit failure reports the emitting op, not the effect index. The
L-set: revision 0 (L4), no home staleness on the citation form (L6), zero
dry-run tokens (L7), preview = committed body (L8), the `attestations_at_on`
comment (L9), strict `replaces` shapes (L10), the consumer-guide feed-row note
(L11), the always-on document lookup note (L13) and the deletable-record note
(L5). `tests/batched_writes.rs` moved 25 ⇒ **39** cells. **No census row moved**
(allowlist 8; route 34, router 31, paths 30, AUTH 33, `ENGINE_ENDPOINTS` 11, code
table 24, `StoreError` 24, kinds 21; `BATCH_METHODS` 8). Evidence: the C4b entry
in `docs/specs/commit-batched-writes-review.md` §8 + §12 decision 2; the C4b row
in `docs/next-steps.md`.

**C5 (the wire/live battery) is LANDED** — ten cells appended to
`tests/batched_writes.rs` (target **39 ⇒ 49**) proving, against the spawned
server: same-fact concurrency (one winner, the rest `409`, the winner's token
chains), gap-free journal seqs under concurrent writers (distinct tokens, each
row once, `cursor` == the last row written), no false conflicts across facts,
`failedOp` + no seq consumption on a 3-op rollback, op-order feed framing
(including `create_document` before `update_fact` inside `approveFact`), both
auth refusals writing nothing, cross-wiki citations marked on the read while a
mismatched `approveFact` `wikiId` is a fact-lookup `404 not_found`, the
limits/shapes refusals, `dryRun` under load, and the end-to-end approval →
chained-supersession scenario. **First-run red set empty; five temporary `src/`
mutations then went red and were reverted** (lock removal diagnosed the engine's
underlying serialization; the precondition rule, the rollback epoch, the
`approveFact` effect order, the auth layer and `dryRun` purity each produced a
cell red — see review §8 C5), so the battery is not vacuous. **No production
defect found; no landed `src/` change.** No census row moved (route 34, router
31, paths 30, AUTH 33,
`ENGINE_ENDPOINTS` 11, code table 24, `StoreError` 24, kinds 21,
`BATCH_METHODS` 8). Evidence: the review's §8 C5 entry,
`engine-wire-contract.md` §14.10's C5 note, and the C5 row in
`docs/next-steps.md`.

**C6 (the close-out) is LANDED** — the standalone consumer guide
`docs/consumer-batch-guide.md`, the canonical-contract ask
`docs/specs/gnosis-batch-surface-ask.md`, the blind set
`tests/blind_batch_greens.rs` (**27 cells `bb01`–`bb27`, all green**), and the
executed property layer `tests/props_batch.rs` (**`P-BW-1`…`P-BW-5`; caps
**20 / 20 / 16 / 12 / 10 = Σ 78**; **5 property rows executed** — one `#[test]`
per row, each looping its own capped case budget; pinned seed
`0x0A17_0A17_0A17_5EED`; serial runtime **14.87 s**). The C6 ambiguity list is
reconciled below. **No `src/` byte changed.** Test-side bookkeeping: the
`P-TP-9` census (`tests/props_a2.rs`) registers `blind_batch_greens.rs` in its
`EXCLUDED` set by name (the file is post-`A2` and contributes **one** class-1
site, `rows.len() == 34`); the pinned **`11 = 4 + 7`** therefore **stands**
(unregistered the sweep would read `12 = 5 + 7`), and `props_batch.rs`
contributes no census site. Full suite **1152 / 0 / 3 ⇒ 1184 / 0 / 3** (+32;
**76 result lines = 75 binaries + the doctest run**); moved targets
(`scripts/test-relate.sh`, 16) **304 / 0 / 1** unchanged; `batched_writes`
**49** cells unchanged; `cargo build` clean · `cargo clippy --all-targets` no
new warnings · `cargo fmt --check` exit 0. Evidence: the review's §8 C6 entry,
`engine-wire-contract.md` §14.10's C6 note, and the C6 row in
`docs/next-steps.md`.

**The `C6 PARKED` phrases in the C1–C5 in-pass records are dated records;
C1–C6 are landed and merged** (PR #14, merge commit `c25b51a`; branch tip
`bfeada7`).

**Known documentation staleness left out of the post-merge pass (recorded, not
silently carried).** The 2026-12-19 post-merge reconcile corrected the
*batched-writes* statements only (`HANDOFF.md`, `decisions.md`, `pending.md`,
`next-steps.md`'s six C1–C6 rows, the consumer guide, the review header and
`engine-wire-contract.md` §14.10). The **DONE rows for earlier units**
(`ONTOLOGY-SURFACE`, `M1`, `M2`, `RELATE-CUTOVER`, `R9`, `R8a/b/c`, `B1`–`B4`,
`A1`) still read **"nothing pushed" / "`main` untouched"**, and the dated reviews
`relate-rebase-review.md`, `relate-cutover-spec.md` and `ontology-surface-spec.md`
carry the same phrasing as historical record. Containment was checked for every
commit those rows cite: **all of them are ancestors of `origin/main`**, so the
phrasing is history rather than live state — but the rows were left verbatim
because a truthful correction needs each unit's own merge reference, and guessing
PR numbers would be worse than a dated record. A dedicated pass should add the
real merge reference per row (`git rev-list --ancestry-path <sha>..origin/main
--merges`) and re-word the three reviews as records. The live state is this section, the C6 DONE row, the
review's §8 C6 entry and §14.10's C6 note.

**Decided (2026-12-19) — recorded here so the open list does not re-open it.**

0. **Empty `operations` — DECIDED 2026-12-19: Rule A (the 200 no-op).** The C5
   brief asked for `[]` to be refused; §14.10 clause 1 defines `operations` as
   an array and clause 6 bounds it **above** at 100, with no minimum stated.
   The question was surfaced rather than decided, and the user pinned **Rule
   A**: `operations: []` is a valid request answered `200 {results: [],
   commitTokens: [], cursor: <prior>, valid: true}`, nothing applied, no journal
   seq consumed. **Rule B (400 `validation_error`) was rejected** — it forces a
   zero-case on every consumer building a batch from a filtered selection, for a
   request that is not a mistake in itself. Landed with the decision: §14.10
   clause 6 states the zero minimum and the exact shape; `bb13` was tightened
   from "accepts either" to pinning the 200 no-op (required `cursor` = prior);
   the C5 HTTP cell keeps its byte-level pin and now cites the decision; the
   guide (§9, §11, §12 (a)) and review §12.3 record it. **No `src/` change** —
   the route already behaved this way.

**Open decisions / questions for the user (not decided by C6).**

1. **The code for an absent `reason` (open contract wording; small).** Clause 8
   pins a **blank** `reason` as 400 `validation_error` and states that a
   missing/ill-formed `caller`/`authorship` is 400 `invalid_envelope`; it does
   not name the absent-`reason` case. The landed decoder answers **400
   `invalid_envelope`** (the required-arg decode rule; `bb21` pins the status
   for both forms and accepts the contract-implied code for the absent one).
   Candidate pins: **`invalid_envelope`** (consistent with the other required
   args; cost: clause 8 must add `reason` to its required-arg sentence) or
   **`validation_error`** (consistent with the blank-value rule; cost: the
   decoder becomes more permissive and absent/blank are conflated).
3. **The request-level vs op-level failure shape (open contract wording).**
   The landed surface serves a **request-level** refusal (malformed envelope,
   a limit, non-object `operations`) as the standard bare `{code,message}` with
   **no `failedOp`/`applied`**, and an **op-level** failure as
   `{failedOp,error,applied}`. Clause 5 pins only the op-level shape; the
   asymmetry is real and is stated in the guide. Candidate pins: leave the
   transport shape bare (the landed convention; cost: the shell must branch on
   two shapes) or wrap every failure in the op-indexed shape with
   `failedOp:null` (one shape; cost: a wire-shape change and a re-derivation of
   the request-level cells). **Not a blocker; the guide documents both.**
4. **The canonical contract ask (upstream).**
   `docs/specs/gnosis-batch-surface-ask.md` requests an additive canonical
   §4.7 + the §4.3/§4.4/§4.6/§6 cross-references. `docs/specs/gnosis.md` is the
   copied canonical contract and was **not edited**. It must take the suite's
   proposal-review path (validity ∥ critique → architecture review →
   change-analysis → a passing review plus the user's go-ahead), after which the
   copy is re-landed. Whether to make the minimal additive edit to the local
   copy now (Option B) or wait for the upstream review (Option A, recommended)
   is the user's decision; see the ask's §5.

**Ambiguity reconciliation (the blind writer's list).**

- **(a) empty `operations`** — open, item 1 above; `bb13` accepts either shape;
  the guide says not to send one.
- **(b) missing `reason`** — settled in behaviour (400 `invalid_envelope`, the
  required-arg decode rule; blank ⇒ 400 `validation_error`, clause 8), open in
  wording; item 2 above; `bb21` pins both statuses.
- **(c) request-level bare vs op-level indexed** — real; clause 5 pins only the
  op-level shape; stated in the guide §5/§8; item 3 above.
- **(d) malformed op object** — settled by clause 1 (400 at the op's index) and
  the batch's one op-decode code, `invalid_envelope` (`src/wire/batch.rs`;
  `bb19`).
- **(e) preview-vs-commit equality with the clock stripped** — settled by
  clause 6 and C4b/L8: compare **op effects**, excluding `updated_at`,
  `created_at` and `at` (a preview and the commit can straddle a tick); pinned
  by `bb11` and `P-BW-3`. A preview id is a would-be id, never a durable
  reference.
- **(f) the block's exact keys** — settled by clause 8 / ER-01 §14: the **seven**
  keys `document_id`, `node_id`, `reason`, `authorship`, `caller`, `at`,
  `replaced`; pinned by `bb23`.
- **(g) `at` == the attestation document's `created_at`** — settled by ER-01
  §14; pinned by `bb23`.
- **(h) fact-read routes are bin-level** — **not a defect; a documented seam
  fact.** `GET /wikis/:id/facts[/:fact_key]` are `route_bijection()` rows 29/30
  and the **bin's** router serves them; the lib dispatcher
  `gnosis::relate::wire_handle` is an internal test seam that routes the
  CRUD/A2 table, the fact **writes** and the batch arm, but **not** the two fact
  reads (documented in `docs/specs/ontology-facts-blind-report.md` §2). The
  shell talks to the server, so no consumer surface is affected; **no defect row
  is filed.**

**The future `should have` layer (`ONTOLOGY-SHOULD-HAVE`).** **AMENDED
2026-12-19 twice: this paragraph is the pre-landing record. BOTH halves are now
LANDED** — the *record* half (unit 1, the six rule/waiver routes) and the
*view/evaluation* half (unit 2, `GET /wikis/:id/incomplete`) — see the paragraph
below. The unit-2 half was a **future feature, not this pass** at the time: a
declaration may carry hard (`must`) and soft (`should`) requirements; an instance
missing a `should` is **flagged incomplete**, not invalid, and the status/read
surface exposes the flag (review §12.2). **A fiat approval does not satisfy a
`should have`**: it clears the hard block and leaves the completeness signal
pending the stronger grounding. No field of the attestation block or the fact read
claims completeness. The `should` **rule** vocabulary exists since unit 1 (the
`severity:"should"` record) and **is consumed by the unit-2 view**; no `must`
vocabulary is implemented.

**`ONTOLOGY-SHOULD-HAVE` is now SPECIFIED, not merely a future note.** The
gate-1 proposal `docs/specs/ontology-should-have-review.md` (branch
`docs/should-have-proposal`, loop **EMPTY**, decisions D3-1…D3-10 closed) fixes
the shape: wiki-scoped consumer-authored rules (three kinds), per-node waivers
as the §4.2.8 manual form, a derived incomplete-node view ranked by
interconnectedness, and the invariant **a fiat approval does not satisfy a
`should have`** (set-valued over every attestation bound to the fact). **Unit 1
landed 2026-12-19** (branch `feat/should-have-rules`, stacked on
`docs/should-have-proposal`; review §13/§14): the **six record routes** are rows
**35–40** (rules declare/list/retire; waivers declare/list/retire) over four
paths, census **route rows 34 → 40, paths 30 → 34, live registrations 31 → 35,
AUTH 33 → 39**; `ENGINE_ENDPOINTS` 11, §11 24, `StoreError` 24, kinds 21,
`BATCH_METHODS` 8, constraints 7, `registrySchemaVersion` 3 all unmoved. The
blind set is **28/28** and the unit suite **70/0**; the full suite is
**1282 / 0 / 3** over 78 result lines. **Unit 2 landed 2026-12-19** (branch
`feat/should-have-view`, stacked on `feat/should-have-rules`; `main` untouched)
**— both units are now LANDED**: `GET /wikis/:id/incomplete` is **row 41** (census
route 41, paths 35, live router 36, AUTH 40; `ENGINE_ENDPOINTS` 11, §11 24,
`StoreError` 24, kinds 21, `BATCH_METHODS` 8, constraints 7,
`registrySchemaVersion` 3 unmoved), the view serves the three predicates, the
capped four-term score, the global ranking, paging and the aggregates over the
unit's **43** cells, and the unit-2 blind set is **24/24**. The full suite is
**1351 / 0 / 4** over 81 result lines (80 test binaries + the doctest run; the pre-blind tree is 80, so the unit adds the blind target's 24 cells and one result line). **All eight unit-1 blind readings are
pinned as errata E2** (review §14) and **the eight unit-2 readings as errata E5**
(review §17); the contract corrections the unit's own gate found are **E4**
(review §16: the fiat node-arm credit and the arm-type map); the package findings
are `docs/defects.md`'s `SHOULD-P1/P2/P3` plus the two closed/partly-closed U2
findings `SHOULD-P4`/`SHOULD-P5` and the read census `SHOULD-P6`. **The `should`
layer is now a consumer surface**, stated additively in the canonical contract
`docs/specs/gnosis.md` **§4.9**.

**Future config — score-on-write (`ONTOLOGY-SHOULD-HAVE-SCORE-INDEX`).** v1
evaluates and ranks the **whole candidate set on every request** (read-side);
the user's ruling is *read-side for now*, with the write-side index as a
**possible future config depending on production state and benchmarks**. The
alternative maintains four integer counters plus a sort key per subject and an
index ordered by `(score, subject)`, so a page is a range read — behind the
**same wire contract** (no clause, route, response or code changes). Its cost is
**not arithmetic but coupling**: every mutation path must update it (edge
create, archive/fact-staleness state flips, citation rewrite, fact delete/merge,
document delete/update, node delete, ontology property writes, rule
declare/retire, waivers, every batch op), and a missed path is a silent wrong
ranking. Adoption gate: SH-47's measured number exceeding an interactive budget
the bench states, **plus** a differential property test (incremental vs full
recompute) and a rebuild/verify path. **The number SH-47 produced (2026-12-19,
AMD Ryzen 5 4500U): median 85.5 ms at 500 candidates / 50 waivers on the U2
landing, and median 91.7 / 99.0 / 92.7 ms over three U2b re-runs** — ≈0.17–0.20 ms
per candidate-evaluation, i.e. tens of milliseconds per page, comfortably
read-side. That is the figure that would justify putting the score on write: **not
today's**, but one where a realistic wiki's candidate/waiver set (or `SHOULD-P6`'s
store-wide per-type instance scan) pushes the median out of the interactive band —
so the trigger is a re-measurement of this bench on a grown store, never a guess.
The analysis is §4.9 of `docs/specs/ontology-should-have-review.md` (the score's
evaluation strategy — distinct from the contract's own §4.9, which is the soft
requirement section).

## UPSTREAM (imported constraints)

| Constraint | Source | What Gnosis does |
| --- | --- | --- |
| Honor the canonical contract `docs/specs/gnosis.md` | **this repo's own `docs/specs/gnosis.md`** (decision `GNOSIS-OWNS-ITS-CONTRACT`, 2026-12-19 — the earlier "imported from `../Auspicion Suite`" framing is retired) | Every behavior is derived from the contract; a change is made **directly** in this repo through the proposal-review gate (validity ∥ critique → architecture review → change-analysis), not by asking another repository. |
| **Amend `gnosis.md` with the batched-writes surface** *(vehicle corrected 2026-12-19)* | `docs/specs/gnosis-batch-surface-ask.md` (**retired framing, kept as a dated record**) | The vehicle is no longer an ask: under `GNOSIS-OWNS-ITS-CONTRACT` the amendment is made **directly** in `docs/specs/gnosis.md` through this repo's review gate. The clause set the ask drafted (an additive **§4.7**: atomic batches, deferred gates + one post-state pass, per-op tokens + cursor, pre-batch preconditions, `dryRun`, 100-op/1 MiB limits, the fiat approval, the `should have` boundary, plus the §4.3/§4.4/§4.6/§6 cross-references) is the material for that direct amendment; nothing external is awaited. |
| Gnosis is a pure backend — no MCP/GUI surface | spec §4.6.2 | Gnosis exposes its API to the shell; D4 parity applies at the shell. |
| Incanter is archived as a prototype | decision GNOSIS-ENGINE | Gnosis supersedes Incanter; do not reuse Incanter as the production engine. |

## DEFERRED / PARKED (from the spec §7 gaps + the parked retrieval surfaces)

| Item | Disposition |
| --- | --- |
| **`WIKI-COMPILATION-SETTINGS` — the opaque per-wiki compilation-settings record, and the P1–P7 process for adding a setting** | **LANDED (2026-12-23) — the record, the wire and the process are implemented and green; the authoritative record is `docs/next-steps.md`'s §DONE row.** **What landed:** rows **42–44** (`POST`/`GET /wikis/:id/settings`, `POST /wikis/:id/settings/:setting_key/retire`) over two paths; the wiki-scoped `(wikiId, settingKey)` record (at most one live row, retained tombstones) of consumer-authored settings that the engine **stores and returns value-faithfully (canonical form, key order aside) and never interprets, validates for meaning, defaults or executes**; the **WCS-9** canonicaliser/hash (the sibling `relate::should::canonical_json`, reused; both goldens reproduced by the engine — `b0fcf23a292b85d9`, `d4fd71564a2ea637`); the **nine closed structural checks** (incl. the decoded-name duplicate-member refusal, E3-8) and **closed `args` on both writes** (E2-5, W-8/N-4); the **D-4(C) atomic replace** with no settingless window; **no `/changes` row** (D-3). **Census moved:** rows **41 → 44**, paths **35 → 37**, registrations **36 → 38**, non-exempt AUTH **40 → 43**; `P-IM-44` **86/95**, `P-IM-48` **90**, executed **279**, `Σ caps` **400** via `P-IM-47` **49**. **Unmoved:** `ENGINE_ENDPOINTS` 11, §11 24, `StoreError` 24, kinds 21, `BATCH_METHODS` 8, `INIT_CONSTRAINTS` 7, `registrySchemaVersion` 3. **Greens:** `tests/should_have_settings.rs` **72/0**, the blind set **26/26**, full suite **1449 / 0 / 4 over 83 result lines**, moved **304 / 0 / 1**. **Errata E2 (§13) and E3 (§14)** are applied in the review; the consumer appendix is `engine-wire-contract.md` **§14.13**; **1 HIGH** (the escaped-spelling scan bypass, H1) was found red-first and fixed. **Still open, and not this row's to close:** `docs/defects.md`'s **`WCS-P4`** (tombstone growth per edit; **trigger: the first wiki whose `counts.retired` exceeds 1 000** — the row keeps its trigger); **the import unit is still owed for the backup story** (`WIKI-EXPORT-APPROVED`, D-EX-7: a backup whose artifact cannot be restored is only half a backup); and **the export unit (`GET /wikis/:id/export`) is next, at row 45** (`docs/specs/wiki-export-review.md`; §14.14). |
| **F2 — engine transport/API reconciliation** | **SUPERSEDED IN PART (2026-09-09) — F2 LANDED.** The mechanism-agnostic **wire contract** (the §7.2 F2 engine seam) is now implemented + green (`docs/specs/engine-wire-contract.md`, `src/wire/`, `tests/wire_conformance.rs` + `tests/props_wire.rs`; see `docs/next-steps.md` F2 DONE row). What remains deferred is the **transport mechanism** — the exact HTTP-over-native-IPC server + shell-side SSE client + bind/auth/TLS + full `RagStore` CRUD routing + boot→READY lifecycle + HTTP-status rendering + D2-absent shell behavior — which is owned by a **later Astrographer-shell integration unit** (recorded in `docs/specs/7-2-f2-review.md` §"Deferred / OUT of F2", `docs/specs/engine-wire-contract.md` §2/§14, decision `F2-WIRE-CONTRACT-A1`). Design at the shell seam unit. |
| **P1b–P1e + P2 + A1–A2 — the remaining CRUD wire + server + shell-client** | **P1a + P2 + A1 + A2 LANDED (2026-09-10, decisions P1A-DOCUMENT-CRUD-WIRE-LANDED + P2-GNOSIS-SERVER-LANDED).** The **document-CRUD wire shapes** (the 11 §4.1 request/response shapes, the codecs, the RBAC `caller` shape, the endpoint paths, the NEW-2 request-decode outcome) are frozen + green (`docs/specs/p1a-document-crud-wire.md`, `src/wire/crud.rs`, `tests/crud_wire_conformance.rs` + `tests/props_crud_wire.rs`; see the P1a DONE row in `docs/next-steps.md`), the **`gnosis-server` binary crate** (the loopback server host that serves the CRUD + retrieval-trio endpoints, the §11 status rendering + NEW-2 request-decode outcome, the READY lifecycle, the RBAC `caller` threading) is implemented + green (`docs/specs/p2-gnosis-server.md`, `src/bin/gnosis_server.rs` + `src/server.rs`, `tests/gnosis_server_conformance.rs` + `tests/props_gnosis_server.rs` + `tests/gnosis_server_e2e.rs`; see the P2 DONE row in `docs/next-steps.md`), the **Astrographer-side CRUD routing client (A1)** (`createEngineCrudRagStore`, the 11 §4.1 document-CRUD wire client over the frozen P1a wire) is implemented + green, and the **Astrographer-side document-CRUD D4 wiring (A2)** (the 11 `gnosis.document.*`/`gnosis.wiki.*` MCP tools + the `gnosis-edit` group + the extended `handleGnosisTool` + the `AuthorityStore` + the `IdempotencyRegistry` + the GUI document-editor/wiki screens over the A1 proxy — the final MVP unit) is implemented + green (see the A1 + A2 DONE rows in the Astrographer `docs/next-steps.md` + the ENGINE-CRUD-WIRE-CLIENT / ENCODE+DECODE / P4-IDEMPOTENCY-RETRY + GNOSIS-CRUD-EDIT-GROUP / GNOSIS-DOCUMENT-TOOLS / GNOSIS-RBAC-CALLER-STORE / GNOSIS-409-UX / GNOSIS-IDEMPOTENCY-DEDUP decision rows in the Astrographer `docs/decisions.md`). **THE DOCUMENT-CRUD MVP IS COMPLETE (P1a + P2 + A1 + A2).** What remains deferred: **P1b–P1e** (the graph/fact/consistency/RAG-companion wire shapes — follow-on wire units, NOT part of P1a). The P1a/P2/A1/A2 live-scenario batteries are parked on a running `gnosis-server` + a running app (`docs/specs/p1a-document-crud-wire-live-pending-battery.md`, `docs/specs/p2-gnosis-server-live-pending-battery.md`, `docs/specs/unit-a1-crud-routing-proxy-live-pending-battery.md`, `docs/specs/unit-a2-document-crud-wiring-live-pending-battery.md`). |
| **F3 — Adaptive RAG routing to Zodiac** | **PARKED** (spec §7.4): a query-complexity router; land after the MUST/SHOULD retrieval foundation. |
| **F4 — Community summaries** | **LANDED (2026-09-09, decision F4-COMMUNITY-RETRIEVAL).** The re-scoped F4 — a **retrieval surface**, not a derivation surface — is implemented + green: `getCommunityContext(communityId) → CommunityContext` (a new read-only `RagStore` accessor returning the authoritative manual summary + member set + current `CommunityState`, a pre-joined read of `get_community` + `community_state`) in `src/store/mod.rs` + `tests/community_context_integration.rs` + `tests/props_community_context.rs`. Fail-state `CommunityNotFound` only. **Zero runtime change** (no new deps, no provider, no derivation, side-effect-free); §4.2.8.4 manual-override + §4.4.3 staleness preserved; FS-24 stays RESERVED. **411 tests green**, clippy/fmt clean. **Suite-side / parked:** LLM-generated summaries (needs a text-generation provider — a NEW seam), hierarchical detection, global/theme retrieval (the §7.5 benefit), the full GraphRAG pipeline. See `docs/specs/f4-community-summaries-review.md` + the F4 DONE row in `docs/next-steps.md`. |
| **F5 — LLM-generated dynamic graph query** | **PARKED** (spec §7.6): gated on a graph-query substrate the suite lacks. |
| **F6 — RAG evaluation harness** | **LANDED (2026-09-09, decision F6-EVAL-RE-SCOPED).** The re-scoped F6 — a **deterministic, ground-truth-labeled contextual precision/recall module** (a dev/QA gate, NOT a runtime contract element) — is implemented + green: `src/retrieval/eval.rs` (`contextual_precision`/`contextual_recall`/`ndcg_at_k`/`mrr_at_k` over `RagResult` + a labeled relevant-node set) + the `gnosis-eval` `[[bin]]` + `tests/eval_harness.rs` + `tests/props_eval.rs` + the labeled-corpus fixture. **Zero runtime change** (no §4.3.4/§4.5/§4.6 surface change; zero new runtime deps); the harness re-runs `rag_query` against a READY engine. **387 tests green at F6 landing** (current repo total **411** after F4), clippy/fmt clean. Faithfulness/answer-relevancy + the DeepEval Python harness + answer generation + user-facing retrieval-quality surface remain **suite-side, not Gnosis**. See `docs/specs/6-f6-eval-review.md` + the F6 DONE row in `docs/next-steps.md`. |

## ENGINE-INTERNAL DEFERRED (surfaced by the §4.3 adversarial gate; not spec gaps)

| Item | Disposition |
| --- | --- |
| **Fact-store sharding** | `fact_store` is a single global `RwLock` (a de-facto store-wide write serialization point for fact-heavy loads). **DEFERRED (re-scoped 2026-09-09 after §4.5):** the per-wiki nested map already gives lookup locality and the commit paths are serialized by design (grounding under the integrity lock then commit under `fact_store.write()`), and no §4.5 load path justifies sharding yet. **Refreshed revisit condition:** only a **measured** signal — a throughput/contention benchmark or a fact-heavy multi-writer workload proving the single outer `fact_store` write lock is a bottleneck. The bounded unit, if revisited, is: shard `fact_store` by wiki-hash across N `RwLock`s (mirroring SHARDED-RWLOCK-STORE), preserving the exact commit critical section. |
| **Fact `node_id` coherence** | §4.3.1 says `documentId`/`nodeId` is the fact's location in the store, but the stored `node_id` is a fabricated `fact-{fact_key}` handle, not a live graph `fact` node. **CLOSED as a spec-vs-impl wording tension / spec-reconcile (2026-09-09):** §4.5.4 makes `factKey` the canonical retrieval identity ("similarity ≠ relevance", exact-match), so `factKey` — not `(documentId, nodeId)` — is the fact's true location identity. The engine will **not** auto-materialize a graph `fact` node on commit (that would change `create_fact`/`update_document` authoring semantics and contradict the frozen `Node`/`Fact` model + the manual-override convention §4.3.2a.3/§4.2.8; pinned tests lock in the `fact-<key>` handle). Contract §4.3.1 should reconcile to: a fact's canonical identity is `factKey`; `documentId`/`nodeId` are a derived conventional handle (`nodeId` = `fact-<key>`, corresponding to a live graph `fact` node only when the caller authored one). Reconcile at the spec seam. See `docs/defects.md` + `docs/HANDOFF.md`. |
| **Engine-side query audit-log recording sink** | **RESOLVED (2026-09-09) — the §4.5 query path delivers it.** `Store` carries `query_audit_log: RwLock<Vec<QueryAuditEntry>>`; `rag_query` appends a real entry on every committed query (filters/mode/result_count/timestamp/requester) and `rag_stream` routes through `rag_query`, so §4.3.4 `getQueryAuditLog` returns real entries. Pinned by `tests/facts_integration.rs::get_query_audit_log_returns_audit_entry_shape` and `tests/rag_query_integration.rs::rag_query_appends_query_audit_entries`. |
| **Cross-field consistency gate** | §4.3.2a.1 lists cross-field consistency as a gate check. **CLOSED as a documented non-goal / spec-reconcile (2026-09-09):** the §4.3 gate enforces schema/grounding/dedup only (`rejected_outcome` is invoked only with `code:"schema"`; no `cross-field`/`CrossField` branch exists in `src/`). Enforcing "value consistent with cited nodes' content" needs an LLM/embedding *judgment* on the commit path, which breaks the spec's deterministic fail-closed gate framing (§4.3.2a) and injects a provider dependency into the manual-override flow (§4.3.2a.3). **Recorded as a deliberate non-goal** (`code:"schema"` only). Reconcile spec §4.3.2a.1 to mark cross-field as an aspirational/offline semantic check, **not** enforced by the runtime §4.3 gate; optional re-scope to a SHOULD "future offline fact-validation pass over the §4.5 embedding leg." |
| **Full sub-task DAG (`subTaskDag`)** | Spec'd **opto-in / SHOULD-HAVE** (§4.5.4, same class as adaptive RAG F3, which is PARKED). Currently parsed + validated only; **decomposes nothing** — a single-node decomposition (the query itself) is the honest stand-in, no fake decomposition is fabricated (decision SUB-TASK-DAG-VALIDATED-ONLY). `SubTaskDagFailed` is a RESERVED variant (throwable once the real decomposition lands); no test requires it to throw. **PARKED (engine-internal deferred):** revisit with complex multi-hop queries; the DAG decomposition + a runner that fans sub-queries out (and merges their results) lands here. |
| **Non-degradable compressor leg (`CompressionFailed`)** | The local compressor is **total** (Filter/Extract/Graph only transform; it degrades gracefully to uncompressed — spec-correct). `CompressionFailed` is a **RESERVED** variant for a future compressor leg that cannot degrade on failure. **PARKED:** only implement a throw-path when a real non-degradable compressor lands; do not fabricate a failure mode. |
| **`resolve_entities` residual alias / alias-cycle behavior** | `resolve_entities` records alias→canonical for the requested set but **never removes a PRIOR alias entry** (`src/store/mod.rs` only `insert`s the durable map), so an overlapping re-resolution with a different canonical can leave a residual alias (e.g. `e1→e2` while `e2→e1`); same-call idempotence holds, full convergence does not. **RESOLVED (2026-09-09) — decision RESOLVE-ENTITIES-AUTHORITATIVE-OVERWRITE.** Each `resolve_entities` call is an **authoritative overwrite**: it re-stabilizes the durable alias→canonical map to an **acyclic, flat** alias graph (the canonical is never an alias; every alias points directly to it; prior aliases pointing to a now-re-aliased node are re-pointed via path-compression). A later manual call supersedes an earlier one (manual-vs-manual last-write-wins); the §4.2.9.2 "never overwritten by an **automatic** computation" invariant is preserved. Same-call idempotence (P-TP-2) holds and overlap convergence is now guaranteed — no residual alias, no cycle. Implemented in `src/store/mod.rs` `resolve_entities`; pinned by the updated P-TP-2 overlap test + new overlap-flip/chain-flatten tests. |

## DOC-REVIEW GAPS (surfaced by the 2026-09-09 core doc-review; not spec gaps)

Real gaps found while reconciling the greens/specs to the crate. Each is a
documented-but-untested behavior that **is** implementable/checkable from the
current crate. Preferred recording over forcing a test in this pass because the
session is docs-only (read-only on `src/`/`tests/`).

| Item | Disposition / revisit condition |
| --- | --- |
| **Engine-assigned `documentId` (and `wikiId`) are not UUID v4** | Spec §4.1.1/§4.1.2 say `documentId`/`wikiId` are "stable, globally-unique … (UUID v4)". The crate assigns `doc-{N}` / `wiki-{N}` (a monotonic counter prefix), **not** an RFC-4122 UUID v4. **RESOLVED (2026-09-09) — reconciled to monotonic (decision ID-SCHEME-RECONCILE-MONOTONIC).** The revisit condition fired (F2 landed; the id format is an on-the-wire contract). The landed wire contract (`engine-wire-contract.md` §4.1) treats ids as **opaque strings** and does not require UUID v4; the monotonic `doc-{N}`/`wiki-{N}` scheme satisfies the spec's actual invariant (stable, globally-unique, never-reused, distinct-on-recreate — pinned by PBT register P-IM-1/P-TP-3). RFC-4122 adoption is **not** taken up (would add a `uuid` dep + change the wire `id_format` to `"uuid-v4"` for no functional gain). The `id_format` seam (`"opaque-string-v1"`) is the documented extensibility point for a future scheme change. **Reconcile request recorded in `docs/HANDOFF.md`** to amend §4.1.1/§4.1.2's "UUID v4" wording to "stable, globally-unique, never-reused". |
| **`createdAt`/`updatedAt` ISO-8601 UTC format not pinned by any test** | Spec §4.1.1/§4.3.1 require ISO-8601 UTC timestamps. The crate's `iso_now()` does emit `YYYY-MM-DDThh:mm:ss.nnnnnnnnnZ` (ISO-8601 UTC), but no test asserts the format (only non-empty). **CLOSED (2026-09-09, doc-review quick-pin test pass)** — `assert_iso8601_utc` added to `tests/store_integration.rs`/`tests/facts_integration.rs`/`tests/graph_integration.rs` + wired into store create (`created_at`/`updated_at`), fact create/update (`updated_at`), triple `created_at`, and `merge_facts` (`updated_at`); pins the emitted `YYYY-MM-DDThh:mm:ss.nnnnnnnnnZ` shape (30-byte, 9 fractional digits + `Z`) against real values. |
| **`author` metadata not round-trip-tested** | Spec §4.1.1 exposes `author` (string). ~~No test asserts it is stored/returned~~. **CLOSED (2026-09-09, by the PBT-gate retrofit):** the §4.1 `props_store.rs` P-TP-2 row (`p_tp_2_metadata_preserve_update` + the P-TP-3 `p_tp_3_delete_recreate` continuation) asserts `author` is set at create, returned on `get_document`, preserved across graph-only/title-only/tags-only updates, and preserved across recreates. Disposition superseded; removed from the open quick-pin set. |
| **`MultiQueryExpansionFailed` (FS-19) fail-state is reachable but untested** | `expand_query_variants` genuinely returns `MultiQueryExpansionFailed` when a multi-query fan-out (`multiQuery:{enabled,n≥2}`) has **no distinct indexable term to add** (e.g. an empty/near-empty store: `term_popularity` yields nothing). Unlike the other engine-internal variants it is **drivable from a typed test** with no seam. **CLOSED (2026-09-09, doc-review quick-pin test pass)** — `tests/rag_query_integration.rs::rag_query_multi_query_empty_wiki_is_expansion_failed` + `rag_stream_multi_query_empty_wiki_emits_error_chunk` drive FS-19 via an empty-wiki seed (`term_popularity` yields no term → `expand_query_variants` returns `MultiQueryExpansionFailed`); reachability confirmed through the public API, no seam. |

## SPECULATIVE

| Item | Disposition / revisit condition |
| --- | --- |
| **F4-LLM — automatic community / manual-enrichment pass via a harnessed LLM** | **SPECULATIVE / FUTURE-INTEGRATION (2026-09-09).** A suite tool with a **harnessed LLM** (Familiar, Astrographer, or Emerald) drives Gnosis's existing **manual-override-authoritative** enrichment surfaces (`declareCommunity`/`updateCommunitySummary`, `resolveEntities`, `mergeFacts`) to run an automatic enrichment pass — the LLM *proposes*, Gnosis's manual-override invariants stay authoritative (the LLM host is a caller, not an engine-internal automatic pass). **Not a Gnosis-repo code unit** (Gnosis has no text-generation provider; `EmbeddingProvider` is embed-only). **Revisit condition:** a suite tool with a harnessed LLM lands a text-generation seam and wants to drive Gnosis's enrichment surfaces; if a wire surface is needed, the shell-integration unit must land first. Contract: `docs/specs/f4-llm-enrichment-integration.md`. | ***(DOC AUDIT, 2026-09-27 — **the SPECULATIVE / FUTURE-INTEGRATION status and the revisit condition STAND** (not a Gnosis code unit; nothing un-parked). Three clauses of this row are superseded in fact and kept above as the dated record: **the property it forward-references LANDED as `A1`** (`Community.authorship` / `entity_authorship` / `Fact.authorship` + the required positional `&Authorship` on all seven surfaces), **the wire it awaited LANDED with `A2`** (`POST /graph/communities`, `.../summary`, `/graph/entities/resolve`, `/graph/facts/merge`; `src/server.rs:115-121`), and the remaining half is the **host's** harnessed LLM + its validation gate/budget. `InsufficientAuthority` and `EnrichmentBudgetExceeded`/FS-24 stay **RESERVED** (absent from `src/`). A **deterministic stub proposer** is the in-repo e2e vehicle and needs no engine work or un-park; see `docs/specs/f4-llm-enrichment-integration.md`'s new stub section.***)*** 
| **Authorship-source property + future locks** | **SPECULATIVE / DESIGN-RECORDED (2026-09-09, decision AUTHORSHIP-SOURCE-PROPERTY).** A persisted `{source, authority}` provenance on the enrichment records (`Community`/`entity_authorship`/`Fact`), set from a per-call `authorship` parameter, enabling a future **opt-in engine lock** (`authority(new) >= authority(prior)`, `InsufficientAuthority` RESERVED). `authority` is a total-ordered enum `System < Agent < LlmHost < HumanJunior < HumanSenior`; `source` is the attribution dimension. **Doc/design-only now** — additive but code-bearing (changes `Community`/`Fact`/options/trait + the 454 pinned tests). **Revisit condition:** the F4-LLM integration unparks (a suite tool with a harnessed LLM drives the enrichment surfaces) or a concrete lock use case (agents cannot override human input; junior staff cannot override senior-staff changes) surfaces. Design: `docs/specs/authorship-source-review.md`. ***(DOCUMENTATION REVIEW gate (A1), gate 8, 2026-09-22 — THIS ROW'S STATUS WORD (`SPECULATIVE / DESIGN-RECORDED`), ITS *"Doc/design-only now"* CLAUSE AND ITS `454 pinned tests` FIGURE ARE SUPERSEDED IN FACT BY THE UNIT'S OWN LANDING AND ARE KEPT VERBATIM ABOVE AS THE 2026-09-09 RECORD; the park/revisit text above stays as that record too. **In force: the property is CODE-BEARING AND LANDED** — realized as unit **`A1`** (`docs/specs/authorship-provenance-spec.md`; decision row `docs/decisions.md`'s `AUTHORSHIP-SOURCE-PROPERTY`, whose own 2026-09-09 text carries the same dated supersession). **Landed, in terms:** the three carriers (`Community.authorship` `src/store/mod.rs:272`, `Fact.authorship` `:383`, the canonical-keyed `entity_authorship` cell `:2005` with its read accessor declared `:1632` and implemented `:4938`), the **required positional `&Authorship` on all seven surfaces** on both halves (trait `:1551`/`:1577`/`:1605`/`:1649`/`:1681`/`:1716`/`:1739`; impls `:4365`/`:4468`/`:4663`/`:4958`/`:5114`/`:5283`/`:5396`), `Authority`'s declaration-order rule (the only ordered type), the R-C merge `max`, the REMOVE-on-alias pin, and `FORMAT_VERSION 1 ⇒ 2` **refuse-not-migrate** (`src/store/durable.rs:274`, written `:298`, mismatch `:326-331`). **The revisit condition's FIRST disjunct is therefore DISCHARGED** — the code-bearing unit landed **without** waiting for the F4-LLM un-park, by the user's 2026-09-22 ruling that `A1` comes **first** and the traversal routes (`A2`) after it; **the SECOND disjunct (a concrete lock use case) is UNTRIGGERED**, so the future opt-in lock (`authority(new) >= authority(prior)`) stays RESERVED and unlanded, and that half of this row remains future work rather than parked design. **The `454 pinned tests` figure is a 2026-09-09 suite count and is now date-stamped:** the landed suite reads **1000 passed / 0 failed / 1 ignored on 50 test targets**, identically with and without `GNOSIS_SERVER_OLLAMA_URL` (that trio figure is the **supervisor's** `cargo test -- --test-threads=1` run, named as such — this docs-only pass has **no shell and could not execute `cargo`**; what it re-derived statically is the target delta from attribute counts: `tests/a1_authorship_provenance_conformance.rs` **22** + `tests/props_a1.rs` **8** + `tests/blind_a1_authorship_provenance_greens.rs` **16** = **46**, against the pre-`A1` **954 / 0 / 1 on 47** targets). **LAYER (RCA-12):** every green named here is **lib/boot-level** — pure data, records and parameters; **nothing verifies an assembled or rendered application**, and this repo has **no MCP/UI surface at all** (Gnosis is a headless backend, so D4 parity lives at the Astrographer shell). **This row must no longer be read as an open SPECULATIVE item**: its live remainder is the RESERVED lock only.***)*** |
| **`STALENESS-DECISION-MODEL` — a decision model (the Jev / Julia 1 class) as a first-pass staleness/conformance check on update** | **RESEARCH INTAKE CLOSED (2026-09-28) — NO UNIT PROPOSED; the run's own finding argues against a model at two of the three surfaces. PARKED SPECULATIVE with the measurement that would re-open it.** **Carrier:** the bulk-research run `docs/research/2026-09-28-staleness-decision-models/` (`run-summary.md`; **29** topic rows; **28** report pairs; `levels.json` recomputed dependency depths L1 11 · L2 5 · L3 7 · L4 2 · L5 2 · L6 1; `injections-ledger.json` 62 rows; `ingest-log.jsonl` 50 lines). **What the run found, each claim owned by a report:** the two names in the ask are **real** — *Jev* is **TypeSafe AI's System One Model** (hosted, proprietary, **no released weights**, three primitives `choice`/`score`/`noul`, `POST /v1/systemone`, no explanation field, no seed/temperature) and *Julia 1* is **`SupersonicLabs/Julia-1`** (Apache-2.0 **weights**, mmBERT-small encoder + a 2-layer decision head, `"calibration": null`, no abstention primitive) — while **"Jevons" is the economist, not a second model**, and the *Julia* programming language is a **confirmed false lead** (`reports/T1.md`, `T4.md`, `T5.md`, `T7.md`). The mechanism is a **bounded chooser over a caller-declared closed output space**: it cannot enumerate what was not declared, and it emits one declared key / a level / a yes-no probability — **never a set and never a propagation cut** (`T8`, `T9`). **Fit (`T24`): two of the three Gnosis propagators must get NO model at all** — a fact-value change is a **justification-closure** question whose answer is a set, and reference `STALE`/`BROKEN` is already a content/version-key comparison plus the never-silently-traverse invariant, which a model would convert from a provable correctness property into a probabilistic one; **the community/chunk layer is the only surface where a model is admissible**, and there only for the **materiality / semantic-drift** judgement — the staleness verdict stays a key comparison ("the model may score materiality; it may never score staleness"). **Boundedness (`T25`):** the bound is **four caps**, and the option cap is a **semantic** boundary, not a capacity knob (Julia native 2–20 options; a grouped Router result is *conditional on the candidate set, never a global distribution*), so an over-cap candidate set is a **different question** and its verdict is scoped to the narrowed set — the silent-truncation class the suite already refuses via `HopLimitExceeded`/`EnrichmentBudgetExceeded`. **Placement (`T26`):** TIER 1 (inside the mutation's existing fsync critical section) is **deterministic-only** — version-key comparison, dirty-marking, a bounded worklist enqueue — and the scorer is TIER 2, **outside** it; of TIER 2's two carriers the change-triggered background pass is **unavailable in this repo today** and the on-demand/operator-triggered pass **is landed**. **Discipline (`T27`):** the output is a **derived decision record** (inputs hash, model id+version, probabilities, threshold, outcome) that never authors facts/embeds/links (§4.2.7.2). **Baseline (`T29`):** deterministic reachability + dirty marking + revision/content keys + topological order + early cutoff answers most of the ask cheaply; a learned model earns its cost only at the ambiguous **stop boundary** — and that half is recorded as **architect-ratifiable, not an external fact**. **Revisit condition (the measurement owed, not yet taken):** a **measured** per-community re-derivation cost, a measured candidate-set fan-out, and a **quality delta against the `T29` deterministic baseline** on a real Gnosis candidate set, plus the internal critical-section latency budget — none exists today. **Nothing is owed by this run:** no defect row, no unit, no code, no battery. **The ingest leg is fail-soft parked:** the pinned `rag-ingester` CLI is absent in this environment (50 `exitCode:127` entries; one soft `0`), so the reports are **staged as docs only** and re-ingest into the RAG engine is a separate later action. **Open row carried:** `T28` (`scopeUnresolved: true` in `topics.json`/`levels.json`) is the one row of 29 with no report — a close-out reconciliation item rather than a research gap (its two candidate scopes' substance is carried by `T9`/`T25`/`T26`/`T27`). *(Concurrency note, recorded rather than hidden: two bulk-research passes ran against this run directory 16:40–17:38 local, and the later pass's `topics.json`/`levels.json` re-extraction is the authoritative numbering; all 28 reports were verified title-by-title against it, so no report is orphaned and none was regenerated.)*** **EXTENDED (2026-09-28): the retrieval-side follow-on question (*"would a decision model be useful for narrowing/expanding a query's result set — e.g. are the documents from a second-hop traverse relevant to the original query?"*) was researched as its own strand — see the `RETRIEVAL-RELEVANCE` row below.*** |
| **`RETRIEVAL-RELEVANCE` — a decision model as the retrieval-side relevance judgement / prune-vs-expand policy for multi-hop results** | **RESEARCH INTAKE CLOSED (2026-09-28) — NO UNIT PROPOSED; the verdict is NEGATIVE for the per-candidate judge and CONDITIONALLY POSITIVE only for the stopping/expansion decision. PARKED SPECULATIVE with the measurement that would re-open it.** **Carrier:** the strand `docs/research/2026-09-28-retrieval-relevance/` — two reports, `reports/R1.md` + `R1.json` (the relevance-judge unit) and `reports/R2.md` + `R2.json` (the prune-vs-expand unit); both `complete`, `residualInjectionMarkers: 0`, 42 and 66 sources. **The answer to the question, in one line: relevance *is* a legitimate decision-model question at the per-candidate level (`noul`, `score` or a 3-way `choice` all fit), but a typed chooser can never enumerate an undeclared set, so it can never generate the second-hop candidates — that stays the deterministic `FRESH`/`RESOLVED`-only, `maxHops`-capped walk's job.** **R1's findings:** the model and the incumbent **cross-encoder reranker occupy the same second-stage slot**, where the relevance-trained local cross-encoder wins on training target, calibration (Julia ships `"calibration": null`), capacity (2–20 native options; above that a Router answer is *group-conditional*, never a global relevance number), locality (Jev is hosted/proprietary — a §D2 core-function violation; Julia 1 is local at ~33 ms median / ~301 ms per typed decision) and explanation (no rationale field); relevance sits on **T24's ordering/scoring side, never the verdict side** (a derived, rebuildable ranking over the existing `score` — never a `fact`/reference state, never a `blockedBy` resolution); and the one placement whose answer type fits an unfilled hole is the **stopping/expansion decision** (T18's metareasoning question, which a cross-encoder structurally cannot answer), where the defensible default is a successor count + a cost-ratio threshold + the existing cap triple. Discharge conditions that **do not exist today:** a built comparator, a **frozen relevance-labelled second-hop set**, and a measured fan-out. **R2's findings:** the second hop is a **monotone gather with no option value** in every shipped path, so T18's degeneration applies literally and the policy is **threshold + cap + a completion certificate**; **prune is already solved deterministically** in shipped IR (safe dynamic pruning over admissible score upper bounds preserves the exact top-k with no scorer) while the engine has only the structural liveness/filter prune and **no admissible bound** (a stated gap), so a certified-error-control prune would add a *probabilistic* bound needing a predictor; **expand** is the only lever on the contract's own first-stage-recall ceiling (§4.5.3) but is **not outcome-monotone** under the pinned exact RRF merge (a widening leg can *displace* a first-hop winner); the candidate-set-flattening evidence applies to **closed-set choosers, not independent scorers**, so widening the frontier is additive for the incumbent reranker and hazardous for a System One call; and the ranked recommendation is **(1)** a certified deterministic policy (liveness gate + admissible bound + completion certificate + the existing cap triple), **(2)** make the caps **audible** (`maxParentContext` truncates silently today — the same class as the silent-truncation prohibition) plus an `ScoreBoundsUnavailable`-class fail-state, **(3)** **measure** the marginal-value and option-value curves before buying any policy, **(4)** **no per-hop model call inside the walk**, **(5)** admit a learned gate only as a recorded recommendation over a capped frontier and only if (3) fires. **Revisit condition:** the (3) measurement — marginal-value and option-value curves priced against the attributed latencies — plus a frozen labelled second-hop set and a built comparator. **Nothing is owed by this strand:** no defect row, no decision row, no unit, no code, no battery. **The two gaps R1/R2 identify are *identified, not filed* — the silent `maxParentContext` truncation and the absent admissible score bound — and filing them is the supervisor's next call on R2 §3's evidence.***(SUPERVISOR FILING, 2026-09-28 — **THIS ROW HAS PRODUCED TWO FILED SPECULATIVE PROPOSALS** at the user's direction (`SF-1`/`SF-2` in §SPECULATIVE PROPOSALS LAUNCHED below): the **stopping-point analysis** and the **invalidated/touched differentiator**. Also decided and recorded here so it is not re-opened: the `maxParentContext` truncation is **NOT a defect** — the contract pins it (`docs/specs/gnosis.md` §4.5.2: results beyond the cap are returned **without** a `parent`) and the landed guard matches (`src/store/mod.rs:7552-7557`); no defect row is owed for it.***)** |

## SPECULATIVE PROPOSALS LAUNCHED

**Launched 2026-09-28 at the user's direction**, out of the two research strands filed above (`STALENESS-DECISION-MODEL` ⇒ the update-time surface; `RETRIEVAL-RELEVANCE` ⇒ the query-time surface). Both rows are **speculative features, not units**: no contract, no authorization, no code, no gate. Each carries the constraint set the research already established, so a later proposal starts from the evidence instead of rediscovering it — and note that each is **one proposal observed on two surfaces**, not two independent ideas.

| Feature | What it is / what the research already constrains | Revisit condition |
| --- | --- | --- |
| **`SF-1` — the stopping-point analysis (the decision-model use the research found CONDITIONALLY positive)** | **What it is:** a bounded chooser answering a **sequential stopping question** — *"have I gathered enough, or should I spend one more step (another hop / another candidate batch / another refinement)?"* — i.e. the **metareasoning / value-of-computation** question (`T18`; Horvitz, Russell & Wefald, Lieder & Griffiths): *continue iff the expected improvement in the decision exceeds the cost of the computation*. The sequential form is optimal stopping / POMDP (Bellman; Wald; Arrow–Blackwell–Girshick), with value-of-information (Howard; Krause & Guestrin) as the observation specialisation and budgeted sequential allocation (Gittins; Whittle; bandits with knapsacks) as the shared-global-budget form. **Why this is the one placement that fits an unfilled hole:** a cross-encoder reranker scores *documents*, not *decisions* — the reranker the contract specifies is two-stage only (`docs/specs/gnosis.md` §4.5.3) — and the typed `noul` primitive answers the stopping question directly. **Surfaces (one proposal, two homes):** (i) **query-time** — multi-hop expansion depth/fan-out, i.e. "does a second hop pay for itself?", the primary form the user named; (ii) **update-time** — whether a flagged dependent is worth re-deriving now or may be deferred onto the re-derivation worklist (`T25`/`T26`). **Constraints the research already pins (recorded, none relaxed):** (a) **the default policy must need no model at all** — on a monotone closure the continuation has no option value and `T18`'s degeneration applies literally, so the shipped default is a **cost-ratio threshold + the existing cap triple + a completion certificate** (`T29`'s early-cutoff form, computable without a scorer); (b) **no model call inside the walk or inside the fsync critical section** (`T26`'s TIER-1/TIER-2 split — query-time is a read path, but the call still sits behind a deterministic prefilter and outside the mutation section); (c) **no silent truncation** — over-budget must stay distinguishable from nothing-was-there (`HopLimitExceeded`/`CycleDetected` are fail-states; empty results with `blockedBy` is *"a valid state, not an error"*), so exhaustion **records**, never truncates; (d) **the output is a derived recommendation, never a state** — it may not author a `fact`/reference state, may not resolve `blockedBy`, and may never become a second source of truth; (e) **any probability claim needs adopter-measured calibration with a pinned model version** (Julia 1 ships `"calibration": null`; both models are version-aliased — a stored decision cites the versioned model id, never the alias); (f) **option-window discipline** — the question must fit the 2–20 native window, and a Router/grouped answer is *group-conditional*, never a global confidence; (g) **Jev is a §D2 violation for core function** (hosted, proprietary, no weights) while Julia 1 is the D2-viable candidate (~33 ms median / ~301 ms per typed decision, local). | **A MEASUREMENT, not a design — and it must exist before a proposal is worth writing:** the **option-value curve** (does an extra step change *which* decision comes next?) and the marginal-value curve of step *k*, on a **frozen labelled set** (query-time: a second-hop task set; update-time: the candidate worklist), priced against the attributed latencies, with the deterministic policy (threshold + cap + certificate) as the **measured baseline**. A flat curve means the feature is correctly default-off. **Plus a built comparator** (the reranker, for the query-time gate) so the model is measured against something rather than against nothing. |
| **`SF-2` — the invalidated/touched differentiator (the decision-model use that survives the negative verdict, on the one admissible surface)** | **What it is:** a bounded judgement separating **invalidated** from merely **touched** — *"this dependent was affected by the change, but does its content actually need to change to conform?"* The research reached this as the **only** model-admissible judgement (`T24`: *"the model may score materiality; it may never score staleness"*), and the answer type is the same on both surfaces: **update-time**, a per-dependent materiality gate over a deterministically produced candidate set (community summaries and member chunks — the projections with a real re-derivation cost asymmetry); **query-time**, its relevance counterpart over a capped second-hop set (`R1`: relevance is a legitimate `noul` / `score` / 3-way `choice` question at the per-candidate level). **What is not negotiable (the research's own fences):** (a) **the model cannot enumerate** — it scores candidates a deterministic walk already produced (`FRESH`/`RESOLVED`-only, `maxHops`-capped, never a `STALE`/`BROKEN` edge); it never generates the candidate set; (b) **the verdict stays deterministic** — `STALE`/`BROKEN` remain content/version-key comparisons plus the never-silently-traverse invariant, and a model may not convert a provable correctness property into a probabilistic one (`T24`); (c) **the option cap is a SEMANTIC boundary, not a capacity knob** (`T25`: Julia native 2–20; a Router result is *conditional on the candidate set, never a global distribution*), so an over-cap set is a **different question**, any verdict is scoped to the narrowed set, and the truncation is **recorded, never silent**; (d) **the output is a derived decision record** — inputs hash, model id+version, probabilities, threshold, outcome — that never authors facts/embeds/links (§4.2.7.2) and never becomes a second source of truth; (e) **the incumbent it must beat is not a model** — on the query-time surface the relevance-trained **local cross-encoder** occupies the same second-stage slot and wins on training target, calibration, locality and explanation (`R1`); on both surfaces the deterministic policy is the baseline; (f) **no per-dependent/per-hop model call in the write path or the walk** (`T26`), and **neither model exposes an explanation field** — a user-facing surface must say so rather than imply a rationale; (g) **user-first precedence** — a human declaration outranks a scored suggestion (`T27`). | **Two measurements, plus one for any probability claim:** (i) the **quality delta** against the deterministic baseline **and** against the cross-encoder on a frozen labelled set (update-time: labelled invalidated/touched pairs over a real corpus; query-time: a labelled second-hop relevance set — which **does not exist today**); (ii) the **cost shape** — per-decision cost and latency against the re-derivation cost saved (`T24`'s gap `INJ-062(b)`: no measured per-community re-derivation cost and no measured fan-out exist); (iii) **adopter-measured calibration** for any probability claim. **Promote to a proposal** when those curves are measured and favourable; **close the row outright** if the curve is flat, or if baseline-plus-cross-encoder reaches the same quality without a model call. |

## PARKED per the gate-1 review of the inbound GR-1..GR-9 set (2026-09-16 — **U0 + U1 landed (2026-09-16); U2/U3 AUTHORIZED (2026-09-16 — their typed registers are authored in `docs/specs/p2-gnosis-server.md` §9.5.1/§9.5.2); U2's code LANDED 2026-09-17; **U3's code LANDED-GREEN 2026-09-17, so no U2/U3 code is owed any longer**; **U5 AUTHORIZED (2026-09-22) and LANDED-GREEN (its spec gate EMPTY at round 5; all eight gates run — `docs/next-steps.md` §DONE's U5 row)**; **U4 HELD (it alone needs the consumer-side `SHELL-2` ***(SUPERSEDED IN PLACE, 2026-09-22 — the `SHELL-2` conjunct ONLY:** U4's dependency on `SHELL-2` is **inverted** — it is now a **consumer obligation owed upstream** (`docs/HANDOFF.md`), **not** a precondition, while U4's authorization status is unchanged (never authorized) and its precondition is its own spec gate. `docs/specs/gnosis-async-authority-review.md`, ACTIVE decision `GNOSIS-ASYNC-CONSUMPTION-AUTHORITY`)*)** ***(DOC-REVIEW gate, 2026-09-22 — the U4-status word of this header is now ALSO superseded and this extension is the in-force reading: U4 was AUTHORIZED, its code is **LANDED-GREEN**, and all eight gates have run (red set **104** missing-symbol compile errors → in-crate green **720** → blind-greens **+40** → trio `cargo test` **760 / 0** serial · `cargo fmt --check` exit 0 · `cargo clippy --all-targets` 0 warnings · `cargo build` clean; property layer **400 executed / 400 caps ≤ 400**, 7/7 rows HELD; blind-greens **40/40**; route table `14 ⇒ 17`). U4 is therefore **AUTHORIZED-AND-LANDED** and no parked row below is held by its authorization; the only code-bearing unit still unauthorized among the U-series is U6 (spec-only), and D-D1's code additionally waits on the consumer's O-8 amendment.)*** ***(DOC-REVIEW gate (U6), gate 8, 2026-09-22 — the U6 clause of that sentence is now ALSO superseded in fact and this marker is the in-force reading: **U6 is AUTHORIZED-and-LANDED** (all eight gates run — `docs/next-steps.md` §DONE's U6 row; `cargo test` **802 passed / 0 failed / 1 ignored** on **35 targets**; property layer 6/6 HELD at `116 executed ≤ 310 caps ≤ 400`; blind set **30 GREEN / 0 RED / 1 NOT-VERIFIED (ignored)** + 2 unexpressible cells), so **no U-series unit's code is unauthorized any longer** and the only unauthorized code-bearing unit in the tree is **D-D1** (gated on the consumer's O-8 `SINGLE-WRITER-STORE` amendment). No parked row below is held by U6's authorization, and no row below moves.***)*** ***(PROOFREADER gate (U6), 2026-09-22 — the U6 half of that clause is superseded in fact and is kept verbatim above: U6's code is **AUTHORIZED and LANDED-GREEN** (`docs/next-steps.md`'s U6 GREEN row: `cargo test` **772 passed / 0 failed** serial on 39 targets, six register rows HELD at `19/16/16/6/33/26 = 116 executed ≤ 310 caps ≤ 400`; the temporary `u6-pending-impl` gate removed). **No U-series code-bearing unit is unauthorized any longer except through D-D1**, whose code still waits on the consumer's O-8 amendment; the battery's `R-L4` stays PARKED only because its live pass has not been run.***)***; spec gate OPEN**)

Parked by the proposal-review gate on the inbound Astrographer feature-request set
(record: `docs/specs/gnosis-gr-inbound-review.md`). **Nothing here is authorized or
in force** — these rows are parked, each with the **measured un-park trigger** the gate
pinned (and the GR-7 row additionally records the user's roadmap direction from open
question 4). The go-ahead has now covered **U0 (landed) + U1 (the P2/F2 contract amendment,
LANDED 2026-09-16 — its spec-gate reviewer loop returned EMPTY, so the spec gate is OPEN)**,
while **U2/U3 are AUTHORIZED (2026-09-16 — their §9.5 registers are authored; only the code was owed, and both
codes have since landed: U2 realized-green, U3 landed-green 2026-09-17) and
U4/U5 remain HELD** pending the user's next go-ahead (U4 additionally needs the consumer-side `SHELL-2` ***(SUPERSEDED IN PLACE, 2026-09-22 — the `SHELL-2` conjunct ONLY:** U4 no longer needs `SHELL-2`, which is now a **consumer obligation owed upstream** (`docs/HANDOFF.md`); U4's authorization status is unchanged (never authorized) — ACTIVE decision `GNOSIS-ASYNC-CONSUMPTION-AUTHORITY`, review record `docs/specs/gnosis-async-authority-review.md`)*; U5
follows U3 — it owns the boot vector-index build and the `vector:true` flip). ***(DOC-REVIEW gate, 2026-09-22 — both conjuncts of the sentence above are superseded in fact and it is kept as the record: U5 was AUTHORIZED on 2026-09-22 and **LANDED-GREEN**, and U4 was AUTHORIZED and is **LANDED-GREEN** (all eight gates run; trio `cargo test` **760 / 0** serial · `fmt --check` exit 0 · `clippy --all-targets` 0 warnings · `build` clean; property layer **400 executed / 400 caps ≤ 400**, 7/7 rows HELD; blind-greens **40/40**; route table `14 ⇒ 17`), with U4's `SHELL-2` conjunct a consumer obligation owed upstream rather than a precondition. U6's and D-D1's code remains unauthorized.)*** ***(PROOFREADER gate (U6), 2026-09-22 — the U6 half of that clause is superseded in fact and is kept verbatim above: U6's code is **AUTHORIZED and LANDED-GREEN** (`cargo test` **772 passed / 0 failed** serial; six register rows HELD at `116 executed ≤ 310 caps ≤ 400`; the temporary `u6-pending-impl` gate removed), so only **D-D1**'s code remains unauthorized (consumer O-8).***)*** ***(DOC-REVIEW gate (U6), gate 8, 2026-09-22 — CONFIRMED in force, with the figure corrected: U6 **is** AUTHORIZED-and-LANDED and its chain is COMPLETE (gate 8 = `archive/reviews/2026-09-22-u6-vector-index-freshness-doc-review.md`); the in-force trio figure is `cargo test` **802 passed / 0 failed / 1 ignored** on **35 targets** (the `772`/39-target reading above is the pre-blind-set record). Only **D-D1**'s code remains unauthorized.***)*** **UPDATE (2026-09-17, proofread
pass): U2's code has since LANDED REALIZED-GREEN** (`cargo test` 582 / 0, U2's property layer 400 cases HELD,
blind set 24/24, the live battery's `R-L1` PASSED live — `docs/specs/p2-gnosis-server.md` §U1), so the
"only the code is owed" clause now applies to **U3 only**; **U4/U5 remain HELD and NOT authorized** ***(DOC-REVIEW gate, 2026-09-22 — superseded in fact and kept as the 2026-09-17 record: U5 was AUTHORIZED (2026-09-22) and LANDED-GREEN, and U4 was AUTHORIZED and is LANDED-GREEN, all eight gates run; trio `cargo test` **760 / 0** serial; property layer 7/7 HELD, **400 executed / 400 caps ≤ 400**; blind-greens **40/40**; route table `14 ⇒ 17`.)***. **SUPERSEDED
AGAIN (2026-09-17, the U3 documentation pass): U3's code has LANDED-GREEN** (`cargo test` 604 / 0 serial, its
five §9.5.2 rows HELD with 127 executed ≤ 400, the blind set 13/13, the live battery 9/9 incl. `R-L2`), so **no
U2/U3 code is owed any longer** — **U4 is the only unit still HELD and NOT authorized** ***(DOC-REVIEW gate, 2026-09-22 — superseded in fact and kept as the 2026-09-17 record: U4 was AUTHORIZED and its code is **LANDED-GREEN** with all eight gates run (red set **104** missing-symbol compile errors → in-crate green **720** → blind-greens **+40** → trio `cargo test` **760 / 0** serial; property layer **400 executed / 400 caps ≤ 400**, 7/7 rows HELD; blind-greens **40/40**; route table `14 ⇒ 17`), so **no HELD/NOT-authorized code-bearing unit remains among U2–U5**; the durable half of its battery row `R-L8` and the refused-cursor-bytes instance stay parked on D-D1 / `O-8`.)*** *(“HELD" here means **not authorized**; its dependency on the consumer-side `SHELL-2` is **inverted as of 2026-09-22** — `SHELL-2` is a **consumer obligation owed upstream** and no longer a precondition (`docs/specs/gnosis-async-authority-review.md`; ACTIVE decision `GNOSIS-ASYNC-CONSUMPTION-AUTHORITY`) — so U4's remaining precondition is **its own spec gate**)* (U5 was authorized on
2026-09-22 and has since **LANDED-GREEN** with all eight gates run: `docs/next-steps.md` §DONE's U5 row +
`archive/reviews/2026-09-22-u5-boot-vector-index-doc-review.md`). Do not start any of the rows
below from this table alone. **U5's own OPEN residues are NOT parked rows: they are the six OPEN defect rows
`U5-ADV-1`…`U5-ADV-5` + `P-9`'s fired trigger in `docs/defects.md` (a follow-up "U5 honesty/freshness" unit is
being opened for `U5-ADV-1`), and the PBT audit's `T1`–`T10` negative-generator list is the TestWriter's
undischarged obligation.** **Three U2-pass findings are parked with the transport/U2 work:** `P-5`
(SSE error-frame media type — **OPEN**) in `docs/defects.md` §OPEN, and `P-6` (the wrongly-typed-`n`
rule-vs-code divergence — **FIXED/CLOSED 2026-09-16**: the pinned clause stood and the decoder was implemented
to it) plus its wording-only companion `P-7` (**FIXED/CLOSED docs-side**), both of which stay in
`docs/defects.md` §OPEN as the historical record with their resolutions. ***(STATUS-WORD RE-POINT — `SSE-RESPONSE-SURFACE`, 2026-09-27, the landing pass; `docs/specs/sse-response-surface.md` §6.2's tracker-pointers row (`docs/pending.md:83-84` as printed at spec-gate time; re-located here by its own text). The `P-5` … **OPEN** cell above is KEPT VERBATIM as the dated record; its status word is **STALE** in force: `docs/defects.md`'s **P-5** is **FIXED** (the pre-stream `StoreError` arm, `src/bin/gnosis_server.rs:503-507`, now renders through the `[[bin]]`-private helper `sse_frame_response` `:114-124` and carries `Content-Type: text/event-stream` exactly), its sibling `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row with it (the success arm `:492-502`, the header call at `:498`). The parked-row's ownership claim — *"parked with the transport/U2 work"* — is discharged by the same pass; `P-8`'s and `P-9`'s rows below are untouched by this unit.***) ***(POST-LANDING COORDINATE RULING, 2026-09-27 — gate-4 adversarial finding F4: the coordinates re-pointed by this marker are the SPEC-GATE-TIME reading and the landing pass displaced them (the helper `sse_frame_response` was inserted above `rag_stream_handler`). **ON THE LANDED TREE: the helper is `src/bin/gnosis_server.rs:114-124` (literal :120); the re-shaped mode-400 renderer is `:126-141` (its `encode_event(` call `:136`); the success arm's pinned chain is `:492-502` (header `:498`); the pre-stream `StoreError` arm is `:503-507` (its `encode_event(` call `:505`); the `Transport` arm stays `application/json` at `:133`.** Every spec-gate-time coordinate above is kept verbatim as this marker's dated record; the clause name is the anchor, the number is the convenience (spec §8.1).**)****** **Two U3-pass findings are parked
with the same transport/status work (2026-09-17; neither is a U3 regression):** `P-8` (post-boot provider
loss is invisible to `/engine/status` — **OPEN**, owner = a later transport/status unit, which must either
re-probe on the status read or pin an explicit staleness window) and `P-9` (`encode_result`'s `expect`
panic path for a non-finite `score` — **OPEN**, owner = the F2 wire foundation / the transport unit), both in
`docs/defects.md` §OPEN and cross-filed in `docs/HANDOFF.md` §"U3 documentation pass (2026-09-17)".
***(U10 CLOSURE, 2026-12-09 — the `P-9` half of the sentence above is **superseded in fact and kept
verbatim as the dated record**: `P-9` is **FIXED** by U10's engine-side guard
(`RelateStore::ensure_finite_scores` → `StoreError::EngineError`, FS-9 → 502 / `engine_error`; the codec is
shape-stable and its `expect` names the guard as the invariant). Measured on serde_json 1.0.151, a non-finite
score did **not** panic `to_value` — it serialized to `"score": null` — so the guard is what preserves §4.5's
numeric `score` and 502 is the §11 outcome. Evidence: `tests/u10_finite_scores.rs` (8 tests). Cutover record:
`docs/specs/relate-cutover-spec.md` §22. `P-8`'s row is untouched.***)
**The U3 post-greens documentation review (gate 8, 2026-09-17) verified these statuses against the tree** —
record: `archive/reviews/2026-09-17-u3-status-honesty-doc-review.md`.

| Item | Disposition / measured un-park trigger |
| --- | --- |
| **The U5 honesty/freshness follow-up unit (the `U5-ADV-1` discharge)** — a rebuild/refresh vehicle for the boot vector index, so a post-boot write cannot leave `mode=vector` answering 200 with a `vector: true` claim while silently missing hits | **CLOSED (2026-09-27) — THE UNIT RAN AS `U5-INSTALL-SEAM-EPOCH` AND IS LANDED-GREEN (its §DONE row); the *“PARKED, NOT AUTHORIZED”* status and the rebuild-vehicle charter below are its dated record.*** **The surviving residual is the AVAILABILITY GAP only** (no silent path: a stale index refuses FS-14); the vehicle stays withdrawn. ***(`U5-INDEX-AVAILABILITY` AVAILABILITY-HALF RIDER — D2 / §8.5 item 2, LANDED BY THE GATE-8 DOCUMENTATION REVIEW (2026-09-27) — **THE SURVIVING-RESIDUAL SENTENCE ABOVE IS SUPERSEDED IN PART AND IS KEPT VERBATIM AS ITS DATED RECORD; the in-force reading is this clause, and nothing else in this row moves.*** **The availability gap is CLOSED for the `{Ready, provider wired, epoch moved}` cause ONLY** — exactly the post-boot-mutation cause this row's own charter named: `U5-INDEX-AVAILABILITY` landed the **operator-triggered** runtime re-derivation (the crate-root `pub async fn rebuild_vector_index(store: &Store) -> Result<bool, StoreError>`, `src/store/durable.rs:1572`, re-exported `src/lib.rs:194`) reachable on a served process through the **operator-only** route `POST /engine/maintenance` (`src/bin/gnosis_server.rs:87`/`:1079`; part of no consumer interface, `docs/specs/engine-wire-contract.md` §14.6), so a running server can be repaired **without a restart**. **What that unit does NOT close, stated so this rider cannot be read as a full discharge:** **(i)** the **failed-boot / `Degraded`** class and **(ii)** the **absent-or-unreachable-provider** class both stay **FS-8 (`engine_unavailable`) for the process's life** — the route re-derives the INDEX and nothing else (it does not re-probe the provider and does not re-derive engine state: `docs/specs/u5-index-availability.md` §1.2 item 1, §9.3 item 5); and **(iii)** **every change-triggered vehicle stays withdrawn** — no change-triggered maintenance, no incremental/partial/lazy build, no writer-actor (`WRITER-ACTOR-JOURNAL` stays held); the decision home is `docs/decisions.md`'s `OPERATOR-TRIGGERED-DERIVED-RE-DERIVATION` row. **`U5-ADV-1`'s status word is NOT changed by this rider** (its availability half is partially discharged; the row's adjudication is the supervisor's — `docs/specs/u5-index-availability.md` §9.3 item 1).***) ***(SUPERSEDED STATUS RECORD:** *“FILED BY THE SUPERVISOR'S TRACKER REVIEW (2026-09-22) — PARKED, NOT AUTHORIZED***; the item was named ("a follow-up *U5 honesty/freshness* unit is being opened for `U5-ADV-1`") in the U5 gate records and in `docs/defects.md`'s `U5-ADV-1` row, but had **no row of its own** until now.** **What it must discharge:** `U5-ADV-1` — the boot index is frozen and nothing ever rebuilds it, so a **post-boot write** makes `mode=vector` a **silent wrong answer** (pre-U5 the same request was a loud FS-14 503); the fix is a rebuild/refresh vehicle (or an honest refusal) plus the freshness term, and it **interacts with** `GR-3`'s maintenance half below (which needs the deliberately-held `WRITER-ACTOR-JOURNAL` writer) and with `U6`'s landed epoch-equality predicate (`P-IM-16`/`P-SM-8`). **Trigger:** the user's go-ahead (it is a contract change: a new refresh path or a new refusal outcome, owing its own spec + typed register + live row). **Related rows:** `docs/defects.md`'s `U5-ADV-1` (the defect) and `U5-ADV-3` (the golden-moving `last_error` unit, scheduled later). | ***(`U5-INSTALL-SEAM-EPOCH` SCOPE RECORD, 2026-09-27 — THIS ROW IS **NOT** DISCHARGED BY THAT UNIT AND THE ROW ITSELF IS NOT MOVED: the unit landed the **install-seam epoch invariant** (verify-before-install inside `compose_boot_indexes`; its cells are the unit's `A-1`–`A-5`) and the **un-park conversion** (the battery's `R-L3` (iii)/(v) and the `e05` replacement), and it **withdrew** the runtime rebuild/refresh vehicle: every candidate trigger crosses a landed pin (`docs/pending.md:105`'s parked route-growth rule + the route census; the closed configuration set; `docs/decisions.md:111`'s held-off writer actor with `src/store/mod.rs:2675`'s “no background task, timer, thread or writer-actor exists”; the in-force read-re-derive rejection; the second-install-site census). The residual this row describes is therefore the **availability gap** — bounded by a restart (which takes the `M-2` rebuild) — recorded, not closed; `docs/pending.md:99`'s GR-3 maintenance park is untouched.***)***
| **GR-3 vector-index maintenance on store changes** ("maintain the index as the store changes" — the second half of GR-3, distinct from the boot build) | ***(RELATE CUTOVER, U5a, 2026-12-08 — THE PARKED STATUS IS KEPT; this marker reconciles what the cutover did and did not discharge, and it measures nothing new. **What it discharges in kind:** the cutover's **C-3** shape writes the `:Change` row — and relate's ANN update — **inside each mutation's own transaction** for the 11 CRUD + 4 override routes (`docs/specs/relate-cutover-spec.md` §4.3, §15), so change-driven index maintenance for those routes needs **no writer actor and no batched rebuild**: the index moves with the commit by construction, and the derived cache this row was waiting on (D-3) is **retired** (§4, §13, §14). **What it does NOT discharge:** (i) the **named remainder** of §15/§16/§17 — plain fact/triple/reference/embed/community mutations are **not yet wire-reachable change rows**, so change-driven maintenance does not cover them; (ii) a change-triggered **rebuild/batching vehicle** (dirty feed, background task, capacity/cost work) — none was added, and `WRITER-ACTOR-JOURNAL` stays **held** with its own un-park trigger (a **measured** latency/contention signal) untouched and **not measured by this cutover**; (iii) the **lexical** sidecar, which is rebuilt **at open** and by the operator route, never on change. This row therefore stays **PARKED** on its own trigger.**)*** **PARKED per the gate-1 review (go-ahead pending).** GR-3's status-honesty half is scheduled as **U3** and the boot index build as **U5**; the *maintenance* half needs the **deliberately held-off `WRITER-ACTOR-JOURNAL` writer** (`docs/decisions.md` — the tokio writer-actor is held off until §4.2–§4.4 need the async rebuild/audit feed and the write-path latency is justified). **Trigger:** the writer-actor un-parks on a **measured** rebuild-latency/contention signal **and** U5's boot build is green (**met 2026-09-22 — U5 LANDED-GREEN, gate 8; the writer-actor conjunct alone remains**; note also that U5's landed state makes this row's motivating defect *sharper*, not milder: `U5-ADV-1` in `docs/defects.md` records that a post-boot write leaves the boot index stale while `vector` still reports `true`, so index **maintenance** is now a filed, live-confirmed gap with an owner — the "U5 honesty/freshness" unit — rather than only a parked request).  ***(SUPERVISOR, 2026-09-22 — **PARTIALLY DISCHARGED: THE CORRECTNESS HALF IS LANDED, THE CAPACITY HALF REMAINS.** The "U5 honesty/freshness" unit this row names **landed as U6**: the index is now honest at every leg (the equality predicate `vectors.is_some() && snapshot.epoch == store.epoch()`, the loud **FS-14** refusal before the provider check, the fusion leg degrading to an **empty** leg with `Ok`, the stream's error chunk) — so a post-boot write can **no longer** leave `vector: true` with a stale index serving a silent 200, which is exactly the live-confirmed gap this row cited (the blind set executed that instance end to end on one spawn, and the live battery re-confirmed the flip). **What still stands:** the index is **not maintained** — there is still **no rebuild vehicle** and no writer-actor, so the residual is now **capacity/cost** (a rebuild is owed after a mutation; the pinned behaviour is to refuse loudly rather than serve stale), and this row's own writer-actor trigger — a **measured** rebuild-latency/contention signal **plus** a green boot build — keeps the second conjunct met and the first still unmeasured.*** |
| **GR-4 revisioned projection framing** (`/snapshot?revision=` + a `stale_revision` error code, keyed on a consumer-visible store-wide revision) | **RE-FILED by `GRQ-4` (2026-09-21) — the REFUSAL STANDS, and the re-open trigger is THIS row's two conjuncts (a demonstrated stale-read need per-document `revision` cannot serve **and** a possible point-in-time store-wide read); the inbound's weaker "the engine answers the token question" wording does NOT govern — see `docs/specs/gnosis-grq-inbound-review.md` §4/§11.** **PARKED = REFUSED per the gate-1 review (go-ahead pending); the contract half of the refusal is now LANDED by U1 (2026-09-16).** The engine owns **no consumer-visible store-wide revision** — the only counter is a per-process `epoch` that also bumps on propagation/state-annotation mutations (`src/store/mod.rs:2284,2356,3348-3357`); a consumer-held projection keyed on it is a **second source of truth** (§4.2.7.2 + decision `GRAPH-OWNS-RELATION-AND-MERGE`), and `SHARDED-RWLOCK-STORE` forecloses a point-in-time read across shards. The **bulk read** half is re-shaped as **U4** (paginated, wiki-scoped, cursor-tagged). **Trigger to re-open:** a consumer demonstrates a **stale-read need that per-document `revision` cannot serve** *and* a point-in-time store-wide read becomes possible (i.e. `SHARDED-RWLOCK-STORE` is revisited). |
| **GR-6a bulk markdown ingestion — atomicity / cap / progress / cancel** | **RE-FILED by `GRQ-5` + `GRQ-6` (2026-09-21) — PARKED UNCHANGED: the re-filing leaves the trigger UNDISCHARGED (it restates the one-commit-vs-chunked contradiction and resolves neither half), its "…(a)/(b)/(c) trigger set" does NOT exist in this repo, so THIS row's single conjunctive trigger governs, and `{files:[paths]}` stays REJECTED. An over-cap outcome is a transport-level **413-class** outcome with its own register row — never a new §11 row, never a new `StoreError` variant. Record: `docs/specs/gnosis-grq-inbound-review.md` §7(iii)/§11/§15.5 (condition 8).** **PARKED per the gate-1 review (go-ahead pending).** Confirmed absent (no parser, no route, no batch primitive), but the requested contract is **self-contradictory** ("the whole corpus commits as one journal entry" vs "chunked commits or an SSE progress stream"). **Trigger:** an accepted spec resolving **one-commit-vs-chunked** + a **cap** + a **§11 fail-state allocation**. |
| **GR-6b document `path` / path-segments** | **RE-FILED by `GRQ-5`/`GRQ-6` (2026-09-21) — PARKED UNCHANGED (THIS row's trigger governs: a P1a wire-version decision for `path` + an explicit user decision on the filesystem capability, which stays REJECTED); the record-copy shape additionally owes an **id-namespace** entry question against the engine's monotonic `next_id` (`src/store/mod.rs:1556`, `:1697`).** **PARKED per the gate-1 review (go-ahead pending)**; the `{files:[paths]}` variant is **REJECTED** (it would grant the engine a **filesystem-read capability** on a loopback-only server whose accepted residual risk is "any process that can reach the loopback port may call the mutating methods"). The `path` half collides with the **FROZEN** P1a `Document` body (`docs/specs/p1a-document-crud-wire.md:253-256`, `P-IM-2`). **Trigger:** a **P1a wire-version decision** for `path`, plus an **explicit user decision** on the filesystem capability. |
| **GR-7 server-side persistence for the engine store** | **RE-FILED by `GRQ-1` + `GRQ-2` + `GRQ-11` (2026-09-21) — PARKED / DIRECTION-ONLY UNCHANGED: the 3-conjunct trigger below governs (the inbound's "(a) design scheduled/started or (b) refusal" summary omits the O-8 conjunct and the scheduled-consumer-unit conjunct), and the **durable-authority fork** the set never asks is now recorded as an upstream ask in `docs/HANDOFF.md`. The gate makes the design unit **coupled to the consumer's O-8 amendment** and **unauthorizable before the fork answer** — conditions 2/3, `docs/specs/gnosis-grq-inbound-review.md` §7(i)/§13 Q1–Q2/§15.5.** ***(D-D1 AUTHORIZATION AMENDMENT, 2026-09-22 — THE O-8 CONJUNCT IS MOOT AND THIS ROW IS **AUTHORIZED (CODE IN PROGRESS)**; the row's history above is kept verbatim and nothing in it is deleted. **The user's ruling, quoted exactly:** *"**The shell doesn't own it.**"* and *"**Create the format for the durable store and pass the interface surface and configs to the shell.**"* **What changes in the 3-conjunct trigger:** the trigger's **first conjunct — the consumer's O-8 (`SINGLE-WRITER-STORE`) amendment being recorded — is MOOT, not unmet**: the shell holds **no writer-ownership of the engine's store to amend away**, so the engine **owns the store and its format outright** and the shell is a **consumer** (this is the same conclusion Q1 = (A) reached, with its precondition removed rather than satisfied). **The remaining conjuncts are satisfied/in progress:** the **durability design** conjunct is **met** — the design exists (`docs/specs/durable-store-spec.md`, 8 register rows, `Σ caps = 400 ≤ 400`, binary total `1592`) and its **spec gate was driven EMPTY at confirm round 17** — and the **scheduled unit** conjunct is **D-D1 itself, now CODE-AUTHORIZED (2026-09-22)**. **So the row moves: PARKED-on-O-8 ⇒ AUTHORIZED (code in progress).** ***(DOC-REVIEW gate (D-D2), gate 8, 2026-09-22 — THE `CODE IN PROGRESS` WORD ABOVE IS NOW STALE IN FACT AND THIS NOTE IS THE IN-FORCE READING (the marker above is kept verbatim as its dated record): **D-D1's code LANDED** (gate 8, 2026-09-22 — `src/store/durable.rs`, the bin's `open_store` boot, the fifth configuration read, the §11 22nd row; `docs/specs/durable-store-spec.md` §8A) **and D-D2's code LANDED** (gate 8, 2026-09-22 — the retention trim and the numeric bound, gap `G-2` **CLOSED**; `docs/specs/dd2-retention-trim-greens.md`, `docs/specs/dd2-durable-store-live-report.md`), with `cargo test --no-fail-fast -- --test-threads=1` ⇒ **954 passed / 0 failed / 1 ignored** in both env states on 47 binaries and **8/8 register rows HELD** at `35/60/55/45/40/65/65/35 = 400 ≤ 400`, so the row's durable-store work is **landed, not in progress**. **What this note does NOT decide (annotation only, as the role's wall requires):** this row's own status word and D-D2's `DONE` row are the **supervisor's**, and the row's trigger conjuncts are otherwise unchanged — no measurement claim and no ruling is added here.***)*** **In force, D-D1's code may take its red set, its implementation and the rest of the repo's chain**, with its **consumer-facing deliverable** being `docs/specs/durable-store-spec.md` §8A (the format + the configuration surface + the interface surface, nine named gaps). **What this marker does NOT do:** it re-files nothing and authorizes **no other row** of this file — every other parked row keeps its own trigger, `{files:[paths]}` stays **REJECTED** for GR-6a/6b, the **`GR-3` maintenance** row still waits on the writer-actor's measured signal, and `docs/decisions.md`'s `GNOSIS-ASYNC-CONSUMPTION-AUTHORITY` is **not rewritten** (it stays the boundary rule; `SHELL-2` remains a consumer obligation owed upstream). **The hand-over ask is replaced** in `docs/HANDOFF.md` by the upstream row *"the engine owns the durable store and its format; the shell adopts the interface surface + the configuration surface and drops any writer-ownership assumption"*. **No `docs/defects.md` row is added or closed by this** — `7-2-REGISTER-NON-EXECUTABLE-ON-21-VARIANTS` stays OPEN and is closed only by D-D1's code landing, and `U6-RESID-1` stays OPEN pending the same. **Tracker-consistency note:** the gate record's `POST-RECORD UPDATE 3` (`docs/specs/gnosis-grq-inbound-review.md` §14) and `docs/decisions.md`'s direction line carry the same dated reading.***)*** **PARKED per the gate-1 review, THEN RE-STATED by the user's 2026-09-16 gate answer — a durability DESIGN unit is now ON THE ROADMAP (not "parked indefinitely").** The engine store is confirmed in-memory (`let store = Arc::new(Store::new())`, only `--port`), and persistence+revisioning **are** engine-owned work (`docs/specs/gnosis.md:82,190`; boundary A1) — but the request **raises the decisive questions it does not answer** ("what a revision means across a restore", crash-mid-commit), it would re-open `SHARDED-RWLOCK-STORE`/`IMMUTABLE-DERIVED-SNAPSHOT`, and it collides with the consumer's own parked `SINGLE-WRITER-STORE` (O-8) amendment. (The request's "the store trait's persistence seam is a trait with no disk implementation" is a **misstatement**: there is **no persistence abstraction in the crate at all**.) **USER-ANSWERED DIRECTION (2026-09-16, open question 4 → "Yes — schedule a durability design unit"):** a durability **design** unit — scope: **format / atomic commit / crash recovery / store-scope revision semantics** — is **on the roadmap**; it is **NOT authorized to start** (the go-ahead covered **U0 + U1** — U1 **landed 2026-09-16** — and **U2/U3 were subsequently AUTHORIZED (2026-09-16, registers authored; U4/U5 stay HELD)**, so it begins only on a future go-ahead) ***(REMAND ROUND 13, 2026-09-22 — THE TWO HALVES OF THIS UNIT ARE NOW DISTINCT, and only the DESIGN half has moved: **the DESIGN half is AUTHORED and its spec gate is OPEN (not EMPTY)** — the contract is `docs/specs/durable-store-spec.md` (D-D1: format / atomic commit / crash recovery / retention + compaction / the folded Q1–Q6 answers, with its typed §6 register and its review loop still running), so *"a durability design unit"* is no longer a roadmap line only; **the CODE half is UNAUTHORIZED and unchanged** — no line of D-D1 code, no `Cargo.toml` change, no route and no field may start, and it **waits on the consumer's O-8 (`SINGLE-WRITER-STORE`) amendment being recorded consumer-side** plus the user's code go-ahead (`docs/specs/durable-store-spec.md` §0's sequencing record; conditions 2/3, `docs/specs/gnosis-grq-inbound-review.md` §7(i)/§13 Q1–Q2/§15.5). **Neither half discharges the other:** authoring the contract does **not** record O-8 and does **not** authorize the code.)*** and it remains **gated on the consumer's `SINGLE-WRITER-STORE`/O-8 amendment being recorded plus a scheduled consumer unit**. Recorded as **`ENGINE-DURABLE-CORPUS-DIRECTION`** — **DIRECTION ONLY / NOT ACTIVE** in `docs/decisions.md` (no ACTIVE decision row: the unit that would pin a durable store is the durability design itself, and it is not authorized). **Trigger (unchanged):** the consumer's **O-8 amendment recorded** + the **durability design** (format, atomic commit, recovery, store-scope revision semantics) + a scheduled consumer unit.  ***(SUPERVISOR, 2026-09-22 — **RESOLVED / LANDED: THE DURABLE STORE EXISTS.** D-D1's code has landed (the on-disk format, the atomic commit temp → `fsync` → `rename` with the `seq` durable with the entry, recovery = `open` recover-or-refuse, retention/compaction + the persisted floor, the persisted derived index + its validation key, the §11 22nd row, the commit token, the fifth configuration read `GNOSIS_SERVER_STORE_PATH`, and the `durability` axis) — `cargo test` **921/0/1** in both env states, register **8/8 HELD**, blind-greens **31/31**, live **31 PASS / 1 PARKED**. The row's three-conjunct trigger is **DISCHARGED**: the **design** landed (not merely authored), the O-8 conjunct is **MOOT** by the user's ruling (*"the shell doesn't own it"* — the engine owns the store and its format), and the **scheduled-consumer-unit** conjunct is no longer a gate (the consumer-side ask is the interface/config adoption row in `docs/HANDOFF.md`). The pre-ruling wording above is kept as its dated record. Source: `docs/decisions.md`'s ACTIVE `DURABLE-STORE-LANDED` + `docs/next-steps.md`'s D-D1 §DONE row.*** |
| **GR-8 enrichment/traversal routes + a text-generation seam** | **CLOSED — BOTH ENGINE HALVES LANDED (2026-09-22); the row's remaining half is the CONSUMER's ask, carried by `docs/HANDOFF.md:99`.** ***(SUPERVISOR row-level decision, taken on the gate-8 record's own report ("whether this row's status word should now read CLOSED is a row-level tracker decision for the supervisor"): the provenance mechanism landed as unit `A1` and the four routes as unit `A2` — `route_bijection()` `17 ⇒ 21`, live row `R-L9` EXECUTED (22 PASS / 0 FAIL / 0 PARKED) — so **no unmet ENGINE-side conjunct remains on this row's trigger**; the **text-generation seam stays ruled OUT**; and what is left is the shell's own spec (adopt `engine-wire-contract.md` §14.3 + §14.4), which is a consumer obligation, not this repo's park. The superseded status follows verbatim as the row's dated record:)* **PARKED per the gate-1 review (go-ahead pending).** Confirmed absent (the four trait methods `declare_community`/`update_community_summary`/`resolve_entities`/`merge_facts` are implemented but **unrouted**; no text-gen seam exists) ***(DOC REVIEW gate (`A2`), gate 8 — THIS ROW'S STATUS TEXT IS SUPERSEDED IN FACT AND IS KEPT VERBATIM AS THE 2026-09-16 RECORD; the user-instruction marker in the next cell (2026-09-22, UNPARKED) is what the unit then walked. **In force:** the provenance mechanism **LANDED** as unit `A1` (seven surfaces with the required positional `&Authorship`, the three carriers, the R-C `max`), and the **four routes LANDED** as unit `A2` — `POST /graph/communities`, `POST /graph/communities/:id/summary`, `POST /graph/entities/resolve`, `POST /graph/facts/merge`, APPENDED to `src/server.rs`'s `route_bijection()` (**17 ⇒ 21**; `ENGINE_ENDPOINTS` stays **11**; §11's map stays **22** rows) — with the live row `R-L9` **EXECUTED** over HTTP (**22 PASS / 0 FAIL / 0 PARKED**, carrier `docs/specs/a2-override-routes-live-report.md`). So *"implemented but **unrouted**"* and *"`AUTHORSHIP-SOURCE-PROPERTY` … is **unlanded**"* are both false of the tree, and this row's trigger has no unmet conjunct left on the ENGINE side. **What is UNCHANGED:** the **text-generation seam stays ruled OUT** (the engine adds no text-generation provider — §4.2.8's LLM-host-as-caller hazard is *answered*, not re-opened, by the landed equality guard: a differing presentation is refused at 400 `validation_error`), so the row's remaining half is the **consumer's** (adopt `engine-wire-contract.md` §14.3 + **§14.4**, then author the shell-side spec). **Whether this row's status word should now read CLOSED is a row-level tracker decision for the supervisor** — reported by this gate, not invented here.***)***, but the text-generation seam is **already ruled OUT** (`docs/specs/f4-llm-enrichment-integration.md:139-149`; `docs/pending.md` F4-LLM = SPECULATIVE), and under §4.2.8 / `RESOLVE-ENTITIES-AUTHORITATIVE-OVERWRITE` an LLM host as caller would be **authoritative** and could silently supersede a human declaration while `AUTHORSHIP-SOURCE-PROPERTY` (the only mechanism recording who won) is **unlanded**. **Trigger:** `AUTHORSHIP-SOURCE-PROPERTY` landed **code-bearing** + an accepted text-gen-seam design + a consumer freeze (F4-LLM un-parked). | ***(USER INSTRUCTION, 2026-09-22 — **UNPARKED: the enrichment and manual-override use flow is BACK IN SCOPE.** The user directed that the flow be un-parked, that the **consumer (the shell) receive the spec for the shell-side half**, and that the engine gain a way of **authenticating the shell** (see the separate RBAC/auth proposal). **Process path (this row is now an active work item, not a park):** the route surface + the text-generation seam is a **contract change** (route growth + possibly a new error outcome and a new configuration read), so it goes through the **proposal-review gate** (validity ∥ critique → architecture review → change-analysis) and lands as a review record **before** its spec; the spec must carry a typed §5.x register (≤8 rows) and the same-unit obligations (the route table's growth rule, `P-IM-3`'s rows, the §11 map, the closed configuration set). **Scope to pin in that spec:** routes for the four manual-override surfaces (`declareCommunity`, `updateCommunitySummary`, `resolveEntities`, `mergeFacts`) with the canonical §4.2.8/§4.2.9 semantics and the authorship-provenance question (decision `AUTHORSHIP-SOURCE-PROPERTY`, currently doc-only), the **traversal** read surface (community/neighbourhood reads), and the **text-generation seam** decision (hosted where? provider contract? the engine's zero-cloud rule `D2` and the local-only provider posture) — each with its own register row and live-battery home. **The parked text below is kept as this row's dated record; its park status is SUPERSEDED.***** |
| **Route growth beyond U4** (any additional engine route) | **PARKED per the gate-1 review (go-ahead pending).** Ruling 2 turns the pinned `route_bijection`/`P-IM-3` (**14 rows when ruling 2 was written; `21` in force after `U4`'s and `A2`'s landings** — `11 CRUD + 3 retrieval trio + 3 U4 + 4 override`; the pre-`A2` `17 = 14 + 3` reading is the dated record) into a **growth invariant, not a fixed count** — so growth is permitted, but only through an amendment unit. **Trigger:** a named consumer need for the route **plus** an amendment unit that extends `route_bijection()` **and** its conformance/property rows **in the same unit** (the §11 map stays **21 rows** — **superseded in place, 2026-09-22: the durability Q2 fold moves the map to `22` for exactly one outcome, `PersistenceUnavailable` ⇒ 503 `persistence_unavailable` (`docs/specs/durable-store-spec.md` §2.14); the pre-fold `21` is kept as the dated record here, and no other row moves** — no new `StoreError` variant, no `stale_revision`/`decode_failed` wire code; a decode failure stays the NEW-2 **transport** outcome 400/422, never 502). | ***(`U5-INDEX-AVAILABILITY` PARTIAL-DISCHARGE RIDER, 2026-09-27 — **THE ROW MOVES ON THE PERFORMED-AMENDMENT HALF ONLY, AND THE UNMET HALF IS PRINTED SO THE MOVE CANNOT BE READ AS A FULL DISCHARGE.*** **The trigger above has TWO conjuncts, and the spec states which one this unit satisfies (`docs/specs/u5-index-availability.md` §8.5 item 1, over §4.3's classification).** **(i) THE CONSUMER-NEED CONJUNCT IS *NOT MET*, and it is recorded here as NOT met:** §4.3 classifies the unit's route as **OPERATOR-ONLY — part of NO consumer interface** (no new field, no new protocol element, no consumer duty; `docs/specs/engine-wire-contract.md` §14.6), so there is **no consumer whose need the route answers** in the sense this row's phrase *consumer need* carries, and the row may **not** be read as consumer-authorized on that ground. **(ii) THE AMENDMENT CONJUNCT *IS PERFORMED*, by this unit, in the same unit:** `route_bijection()` gains its **22nd row** (`21 ⇒ 22`, `src/server.rs:86-126`, appended so no pre-growth row moves), the live `router()` gains its **19th** `.route(` (`18 ⇒ 19`, `src/bin/gnosis_server.rs:1042-1081`), and the conformance/property rows move with them (the unit's §8.2's 13 class-1 census sites + the §8.3 N-set). **THE RECORDED NEED IS NAMED, because a row moved on one conjunct should say whose need it is:** the need recorded here is the **OPERATOR'S** — in §4.3's own words, *"an operator (or the launcher supervising the process) can repair a running server after a mutation has made the index stale, without a restart"* — and the **owning party is the LAUNCHER/OPERATOR**, on the user's own routing decision for this unit, with the **user** as the decider of record. **Neither half hides the other:** the unmet conjunct is printed, the performed half carries the move, and the need has a name and an owner. **The row's dated text above is kept verbatim, never deleted**; the trigger is spent on the amendment half and remains **unsatisfied on the consumer-need half**, so any future route growth still owes the same two conjuncts. The unit's route adds **no §11 row, no `StoreError` variant, no wire code and no configuration read** (the closed set stays five).***)
| **The four CRUD READ routes carry a request body (`GET` with a body) — should they ever stop?** (surfaced 2026-09-22 by the accepted `GRQ-9` docs appendix — `docs/specs/engine-wire-contract.md` §14.2's per-route posture table) | **PARKED (not asked for by the inbound set; recorded so the divergence has an owner).** All 11 P1a CRUD paths are served by the one `crud_handler` (`src/bin/gnosis_server.rs:194`) and **no CRUD handler reads a `:id` path segment** (the two U4 paged wiki reads do take the path segment — `Path(wiki_id)` at `src/bin/gnosis_server.rs:489`/`:499` — but they are not CRUD routes), so `documentId`/`wikiId` travel in the request envelope — meaning the **four read-only methods** (`getDocument`/`listDocuments`/`getWiki`/`listWikis`) require a GET request body, which **Node/undici rejects while Electron/Chromium permits** (a host-runtime divergence the SHELL adjudicates in-app; **not** a wire defect). If the consumer ever wants param- or path-carried read args, that is a **route/method amendment unit** (`p2` §5.2's amendment rule: `route_bijection()` + the live `router()` + `P-IM-3`'s conformance/property rows + the **5** route-count/CRUD-path assertions **in the same unit**) ***(DOC REVIEW gate (`A2`), gate 8 — THE `5` IS A P1a-ERA FIGURE AND IS SUPERSEDED IN FACT BY THE LANDED CENSUS, kept verbatim as its dated record: `A2`'s landing re-derived the count-site census as **`22 = 13 + 9`** — **13** sites that REDDEN under `route_bijection()`'s `17 ⇒ 21` (**11** literal-`17` + **2** arithmetic-form) plus **9** `ENGINE_ENDPOINTS`-sourced assertions that stay GREEN — and that is the figure a route/method amendment unit must carry in the same unit (`docs/specs/a2-override-routes-spec.md` §4.1's criterion and §4.3's roster; `tests/props_a2.rs`'s `P-TP-9` sweep asserts the **22**). `A2`'s own amendment touched **13** assertions plus **1** array-type compile obligation = **14** edit-targets. Nothing else in this cell moves.***)*** **plus a P1a wire-version decision**. **Trigger:** a named consumer need for body-less read routes, or a consumer bug report caused by the GET-with-body requirement. |
| **U4 — the change cursor + paged reads + `GET /changes` (status after the 2026-09-22 async-authority ruling)** | **CLOSED — U4 IS AUTHORIZED-AND-LANDED (2026-09-22); the status text that follows is the row's dated record.** ***(SUPERVISOR reconcile, 2026-09-22: U4's code landed green with all eight gates run — red **104** missing-symbol compile errors → in-crate green **720** → blind **+40** → trio `cargo test` **760 / 0** serial, `fmt` 0, `clippy` 0, `build` clean; register `P-IM-26…32` 7 rows HELD at **400 executed / 400 caps**; route table `14 ⇒ 17`; spec gate EMPTY at round 5. The `SHELL-2` conjunct was **inverted** to a consumer obligation owed upstream (`docs/HANDOFF.md`), and the two residuals below (the consumer-less landing and the torn page walk) remain open as *their own* rows. This row is no longer a park.)* **DEPENDENCY INVERTED; AUTHORIZATION STATUS UNCHANGED (2026-09-22).** The user's ruling makes the engine's **asynchronous consumption surface authoritative** (the shell consumes async and adapts), so **U4 no longer depends on the consumer-side `SHELL-2`**: `SHELL-2` (the bounded local cache + the cursor-resync consumer) is re-shaped into a **consumer obligation owed upstream** (`docs/HANDOFF.md`, the re-shaped `SHELL-2` row) and its old "precondition that holds U4" reading is **superseded in place, 2026-09-22**, across `docs/specs/gnosis-gr-inbound-review.md` (`:16`, `:97`, `:209-210`, `:283`, `:306-308`, `:314-321`, `:342`, `:457`, `:601`), `docs/specs/gnosis-grq-inbound-review.md` (`:203`, `:271`) and `docs/specs/durable-store-spec.md` (`:1281`, `:1285-1287`, `:2182`, `:729-730`). **U4 is NOT authorized by that ruling** — its remaining precondition is **its own spec gate** (a contract + its typed §5.x register + an EMPTY reviewer loop), which does not exist yet. ACTIVE decision: **`GNOSIS-ASYNC-CONSUMPTION-AUTHORITY`**; review record: `docs/specs/gnosis-async-authority-review.md` (PC-1…PC-8). **Next action: the U4 contract + register land, then its spec-gate loop** (`docs/next-steps.md`). ***(REMAND ROUND 13, 2026-09-22 — THE STATUS OF THIS ROW IS SUPERSEDED IN FACT, and the marker is the in-force reading: U4 was AUTHORIZED after this row was written, its spec gate was driven **EMPTY**, and its code is **LANDED-GREEN** (ACTIVE decision `U4-CURSOR-PAGED-READS-LANDED`, `docs/decisions.md`; all eight gates run — red set **104** missing-symbol compile errors → in-crate green **720** → blind-greens **+40** → trio `cargo test` **760 / 0** serial; property layer **400 executed / 400 caps ≤ 400**; route table `14 ⇒ 17`). **Landed:** `Store::change_cursor`, `retention_floor`, `journal_entries_after`, the `#[doc(hidden)]` floor seam (`retention_floor_advance`/`cursor_retention`), `CursorRetention`/`classify_cursor`, the `JournalEntry` `kind`/ids extension (`src/store/mod.rs:944-968`), `ChangeEvent`/`decode_change_event` (`src/wire/sse.rs`), the **17-row** `route_bijection()` and the bin's three routes (`GET /changes`, `GET /wikis/:id/nodes`, `GET /wikis/:id/edges`). **What still stands:** U4 is **not** blocked by anything here, and what remains owed is the **DURABLE half** (the real trim advancing the floor, the persisted journal) plus the consumer's O-8 (`SINGLE-WRITER-STORE`) amendment — see the D-D1 spec's own split. The *"not authorized … its spec gate does not exist yet"* wording above is kept as this row's dated record.)*** |
| **U4 lands consumer-less (the no-real-caller residual — priced, NOT a scheduling block)** | **PARKED / RESIDUAL (2026-09-22, the async-authority review's residual 1 = `RR-1`).** With the `SHELL-2` inversion, U4's engine half becomes **landable and independently testable** — but at landing the paged-read + change-feed surface has **the engine's own contract as its only caller**: no real consumer exercises it, so a wrong pin costs a **later P1a-class wire-version decision** plus a re-derivation of the register/goldens/count assertions (the review record's **`BIGGEST RISK`**). **Nothing is broken** — this is a delivery-order risk, hence `docs/pending.md` and **not** `docs/defects.md`. **Trigger:** the consumer records the re-shaped `SHELL-2` consumer-side (its bounded cache + cursor-resync consumer land), **or** the first consumer bug report on the paged/cursor surface — whichever comes first; if U4 is still consumer-less at that point, the engine's cursor contract is unexercised outside its own battery. |
| **The torn page walk — a page walk has no point-in-time guarantee** | **ACCEPTED RESIDUAL, parked with trigger (2026-09-22, the async-authority review's residual 2 = `RR-2`).** There is **no global store lock** (`docs/decisions.md` `SHARDED-RWLOCK-STORE`) and a **point-in-time read across shards is refused** (`docs/specs/p2-gnosis-server.md:1543-1548`), so a consumer that re-reads pages across a concurrent commit can compose a **mixed view** (some pages pre-commit, some post). The honest substitute the U4 contract must pin is the **per-page coherence watermark** — the snapshot/`epoch` the page was composed over — which is **honest but weak**; the critique's finding (i) is discharged only by pinning the guarantee *or* recording it best-effort. **Trigger:** the **U4 contract's page-walk clause landing** (`p2` §5.7's amendment), **or** a consumer reporting a **silently mixed read** — at which point the engine must revisit the watermark (a per-page watermark is not a snapshot). Also homed in the residual register beside "Unbounded payloads on the new list routes" (`docs/specs/gnosis-gr-inbound-review.md:333`). ***(REMAND ROUND 13, 2026-09-22 — THE ROW'S FIRST TRIGGER HAS FIRED: *"the U4 contract's page-walk clause landing (`p2` §5.7's amendment)"* is met — the U4 contract **has landed** (`docs/specs/u4-cursor-paged-reads.md`), and its **per-page coherence watermark is PINNED** at **§3.3 (the page-walk guarantee, E4)** — every page response carries the watermark `w` (the committed journal `seq` the page was composed over, §3.3 item 1), a resume token whose watermark differs from the freshly-read watermark is served as the **first page of the fresh snapshot** (§3.3 item 3), and a walk is therefore *"either continued at the same watermark or restarted at a fresh one, and the engine says which on every response"* (§5.2 `P-IM-27`). **The residual is NOT closed and is kept as the pinned WEAK half:** the watermark is honest but **weak** — it is not a snapshot, a mutation-interleaved walk can still compose a mixed view across pages, and §3.3's own priced consequence says *"E4's watermark must then be revisited"* if a consumer reports a silently mixed read. **The second trigger (a consumer reporting a silently mixed read) still governs**, and the residual register keeps its home beside `gnosis-gr-inbound-review.md:333`.)*** |
| **The reconnect amplification bound `ceil(N/100)` — resync read cost per missed interval** | **MEASUREMENT RISK, parked with trigger (2026-09-22, the async-authority review's residual 3 = `RR-3`).** A missed change frame forces a resync re-read at the pinned `page_size` cap of **100**, i.e. **`ceil(N/100)` requests per missed interval, per consumer** — the read load scales with corpus size × missed intervals. The engine-side **safety bounds are already stated as in force** (no replay log, no `?since=` backfill, no READY gate — refusals R2), so this is a **measurement** risk, not a design defect. **Trigger:** the **consumer's cache existing** (the re-shaped `SHELL-2` row) and reporting read load or latency from resync — any revisit is then a **page-size** decision, **never** a retention-window decision. Cross-referenced from `p2` §5.7's amendment. |
| **The `U5-ADV-3` golden-moving unit — a truthful `last_error` for the failed-build `Degraded` state** (authorized in principle by the user's U6 Q5 answer, **scheduled LATER**) | **SCHEDULED, NOT YET AUTHORIZED (2026-09-22).** The failed-`Reachable`-build branch reports `state:"Degraded"` with `last_error:"a non-core subsystem (embedding/reranker) is unavailable"` **while `subsystems.embedding == true`** — the surface blames a subsystem it simultaneously reports as wired. Moving it means pinning a **distinct `last_error`** for that branch, which **moves the §11/V-8.2 golden** (`tests/wire_conformance.rs`'s literal block + the producer coupling) in the same unit, hence its own spec + register rows. **U6 deliberately does NOT absorb it** (`docs/specs/p2-gnosis-server.md` §9.5.6's out-of-scope table); the `docs/defects.md` `U5-ADV-3` row stays **OPEN** until this lands. **Recommended sequencing: with the U4/golden work** (U4 already owes golden-adjacent edits and is HELD only on the consumer's `SHELL-2`). ***(SUPERSEDED IN PLACE, 2026-09-22 — the trigger conjunct ONLY:** the "HELD only on the consumer's `SHELL-2`" clause is spent — U4's dependency on `SHELL-2` is **inverted** (a **consumer obligation owed upstream**, `docs/HANDOFF.md`), so this unit is now **schedulable against U4's own spec-gate work** and its sequencing note no longer waits on a consumer-side unit. **It stays UNAUTHORIZED** — schedulable ≠ authorized, and its own authorization is still the trigger. ACTIVE decision **`GNOSIS-ASYNC-CONSUMPTION-AUTHORITY`**; review record `docs/specs/gnosis-async-authority-review.md`.)*** **Trigger:** **its own authorization** (U4's spec-gate work no longer gates the *scheduling*), or any consumer needing a truthful build-failure sentence. ***(U11, 2026-12-09 — **CLOSED / LANDED.** The user authorized the unit; the distinct `last_error` sentence `"the configured embedding provider is unreachable"` now replaces the generic sentence in both adapter status emitters, and the §11/V-8.2 golden moved in the same unit. `docs/defects.md` `U5-ADV-3` is closed; the cutover record is `docs/specs/relate-cutover-spec.md` §23. The text above is kept as the row's dated record.)*** |
| **The configuration surface: env vars vs a config file — to be settled WITH the durability design unit** (raised 2026-09-22, on the user's observation that the engine will hold persistent document stores and vectors and therefore **needs filesystem access anyway**) — **TRIGGER FIRED, NOT SETTLED (2026-09-22 supervisor reconcile): the durability units `D-D1` + `D-D2` have LANDED and did not settle it.** `D-D1` added the fifth configuration read (`GNOSIS_SERVER_STORE_PATH`, an env var) and pinned the *closed-set* discipline (any further read owes the closed-set amendment), so the **env-var-vs-config-file** question is now a live design question with a landed precedent on the env-var side — it is **still not decided** and stays parked with its own trigger. | **PENDING (not a defect; a design question the current records do not decide — no `docs/decisions.md`/`docs/pending.md` row has ever discussed config files).** Today there is **no configuration-file layer at all**: `Cargo.toml` has no `toml`/`clap`/`config`/`yaml` dependency, `--port` is hand-parsed from `std::env::args()`, and the provider reads `GNOSIS_SERVER_OLLAMA_URL`/`_MODEL` in the bin (four reads once U6's authorized knob lands), with the closed set asserted by `P-TP-6`'s witness. **What the user's point changes:** the old refusal ground — "a config file would introduce a **filesystem-read capability**" — **does not survive** the durability direction (`Q1 = (A)`: the engine becomes the durable authority ⇒ a store path + load-at-boot + atomic commit + recovery ⇒ the engine has filesystem access by design). What **does** survive is the narrower ground on which the `{files:[paths]}` ingest variant was rejected: **a caller naming arbitrary paths** over loopback (untrusted input choosing *what* is read) — an engine-owned store directory chosen by the operator's launcher is a different thing from a request body carrying `paths`. **Why the question matters now:** the **store path is deployment identity**, not a per-process nicety, and env-only has no reload and no precedence story; once the store lands, a config file becomes a defensible shape. **Recommended disposition:** decide it **with the durability design unit** (which also pins format/versioning/recovery and the **derived-index rebuild rule** — i.e. whether vectors are persisted or rebuilt, and if rebuilt, whether incrementally), and if a config file is adopted, keep the layering rule: a **pure lib loader** (testable/hermetic) with the **bin** supplying the path. **Trigger:** the durability design unit's authorization, or the first store-path knob landing. **Also owed when that lands:** the residual-risk register's R-1 re-placement (the accepted loopback risk is voided by *any* engine-owned durable store — `docs/specs/gnosis-gr-inbound-review.md`'s register, trigger row).  ***(SUPERVISOR, 2026-09-22 — **ANSWERED BY THE DURABILITY UNIT'S LANDING: ENV VARS, NO CONFIGURATION-FILE LAYER.** D-D1 settled this question by landing **`GNOSIS_SERVER_STORE_PATH` as the fifth read of the closed configuration set** (the engine's store path is an **environment variable**, validated and fail-closed per `durable-store-spec.md` §2.9/§8A.2 C-1), with **no `toml`/`clap`/`config`/`yaml` dependency added** and no config-file layer introduced; the closed set is asserted by `P-TP-6`'s source-text witness (four ⇒ five, paid in that unit). So the design question this row deferred is **decided**: the engine's configuration surface stays **env vars + the hand-parsed `--port`**, and a config file would need its own unit and its own amendment. **Still owed from this row:** the **residual-risk register's `R-1` re-placement** (the accepted loopback risk is voided by an engine-owned durable store) — that is a tracker item, not a design question.*** |
| **The closed-configuration-set amendment — owed by ANY unit that adds a configuration read (flagged as pending work 2026-09-22)** | **PENDING — a same-pass obligation, recorded so it cannot be forgotten.** U6 pins the bin's configuration set as **closed at four reads** (`std::env::args()`/`--port`, `GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL`, `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`) and asserts it by `P-TP-6`'s **source-text witness** ("a fifth or differently-spelled read is a witness failure"); the ACTIVE decision `GNOSIS-SERVER-TIMEOUT-KNOB` (`docs/decisions.md`) records that closed set as its content. **Consequence:** the set is closed only until the next unit opens it — so the **durability design unit** (which will very likely add a **store-path** config item and may adopt a **config file**), the transport/body-cap work, or any other unit adding a knob **must, in the same pass**: (i) extend `P-TP-6`'s witness to the new read form(s) (or supersede the witness if the config surface changes shape — e.g. a config file replacing env reads makes the text witness the wrong instrument and it must be replaced by the pure-lib-loader assertions), (ii) amend the `GNOSIS-SERVER-TIMEOUT-KNOB` decision row's closed-set clause and its "four reads" statement, (iii) update §9.5.6's configuration-surface clause and §U1's fold bullet, and (iv) re-run U6's affected rows (`P-TP-6`, and `P-IM-19`'s bin-level row if the boot diagnostics change). **Trigger:** any unit adding a configuration read, or the durability unit's store-path decision — whichever comes first.  ***(SUPERVISOR, 2026-09-22 — **PAID / DISCHARGED BY D-D1'S LANDING.** The same-pass obligation this row records was paid in the durability unit: the fifth read (`GNOSIS_SERVER_STORE_PATH`) landed, and with it the closed-set amendment — the `P-TP-6` CLOSURE witness moved **four ⇒ five** ("a sixth or differently-spelled read is a witness failure" retained), `p2` §5.2's items 1–3 and the `GNOSIS-SERVER-TIMEOUT-KNOB` decision row moved to five, and the §9.5.6 `RT(1)` / §U1 cells were reconciled (gate 7's markers). The row itself **stays as the standing rule for the NEXT unit that adds a read** — it is a template, and its own trigger is not "fired and closed" but "evergreen": any future configuration read owes the same four-step amendment in its own unit.*** |

## `AG-UG-1` — SCHEDULED / PARKED (the Astrographer shell end-user guide set, 2026-09-28)

| Item | Date | Constraint / revisit condition |
| --- | --- | --- |
| **`AG-UG-1` LANDING PASS — copy the staged guide set into the app's own repository** (the ten chapters + the README at `docs/user-guide/` → `<astrographer>/docs/user-guide/`; the `docs/FORKER.md` **ships-table** entry; the **machine** drift check; and a re-run of the blind + live layers inside the app's tree) | 2026-09-28 | **SCHEDULED.** Blocked for this session by a **recorded access constraint**: the Astrographer checkout lies outside this session's writable workspace (a write there was denied by the file sandbox and the escalation was declined by the user, whose ruling was *"write locally"*). **Revisit condition:** any session with write access to `/media/ryanr/Shared Files/Projects/Astrographer`. The staged set carries its own HEAD pin and drift rule, so a stale copy is detectable. |
| **The `AG-UG-1` guide set's residual gate-5 item — `AC-51` clause 3, three `live evidence` cells** — `C05-041` (`not driven` on a `source-verified` row, page `05`) and `C07-046` / `C08-006` (`PASS` on `source-verified` rows, pages `07` / `08`); the ledger carries **no** verdict for `C07-046` or `C08-006` | 2026-09-28 (**gate-8 documentation review**) | **OPEN — recorded, not softened into a pass.** `AC-51` stays **FAIL** on those two cells ⟨superseded: three cells, corrected 2026-09-28 by the defects review — `C08-006` reads `n/a` and the ledger's `n/a` class carries it⟩; the gate-5 artifact's own final line had recorded two, so the third (`C08-006`) is added by this review and by the artifact's dated gate-8 note. **Owner: the ledger's owner first** (`docs/specs/ag-ug-1-live-report-2026-09-28.md`'s appended row-level ledger — under `R-3` a page may not keep a verdict the ledger does not carry), **then the page authors** (either cell becomes `n/a` with the observation moved to prose, or the ledger is amended to carry the row). **Revisit condition:** the ledger's owner rules; the `docs/user-guide/README.md` inventory and contract §5.3(8) carry the corrected reading meanwhile. Evidence: `docs/specs/ag-ug-1-greens.md` (gate-8 note) · contract `§5.3(8)` (dated amendment) · `archive/reviews/2026-09-28-ag-ug-1-doc-review.md`. **Nothing here is app-green or live-green, and no source, test, config or script was touched by this unit.** |
| **The app-side findings the `AG-UG-1` live battery produced (owned by the SHELL, not by Gnosis)** — resizing unreachable (the four `.gutter[data-zone]` measure `display:none`/`0×0`); a rendered `data-document-id` row that does not open on a real click; the `+` new-tab control a no-op while a store is focused; the Debug panel painting raw source text instead of its census line; the MCP loopback-token gate not rejecting a request with no token or a wrong one; enabling the `gnosis` group opening the MCP gate while the engine panes still read "group is not enabled"; and the shell building both engine proxies **with no bearer token** so a token-protected engine is unreachable | 2026-09-28 | **PARKED — filed outward, never patched here** (Gnosis never patches another project's source). **Revisit condition:** the shell's own defect tracker picks them up (see `docs/HANDOFF.md`'s outbound block). Evidence: `docs/specs/ag-ug-1-live-report-2026-09-28.md` (coverage table + row-level ledger). |

| **`AG-UG-1` INDEX TIDY DEBT — the deferred move of the index's oversized reconciliation blocks into the archive** | 2026-09-28 | **PARKED — a recorded debt with an owner and a revisit condition.** The original tidy pass damaged (and this session repaired) about 42 characters of a **duplicated** annotation block in `docs/user-guide/README.md`; the tidy itself remains undone because every retrieval path in this session truncates a single line at ~2000 bytes, and the index's blocks are 3,000–8,500 characters on one line. **Owner:** the next documentation pass **with a shell-capable tool wall** (`sed -n 'Np'`/`awk`/`git show`), or the Astrographer landing pass. **Revisit condition:** any pass that can read a byte-exact oversized line; it must move the superseded-figure narrative to `archive/reviews/2026-09-28-ag-ug-1-doc-review.md` and leave a one-line pointer in the index. **Recorded constraint:** the damage is flagged in the index, in the gate-8 record and in the `docs/next-steps.md` DONE row — no unique claim, figure or status was lost, and the figures in force are `26 PASS / 9 FAIL / 20 not driven / 418 n/a = 473` over `473` claims / `54` `live-unverified`. |

## `CUTOVER-EVIDENCE-RE-DERIVATION` — OPEN (filed 2026-12-08, U5a doc review; re-derived at U8)

The cutover's U3/U2a/U4 units deleted the legacy boot build and re-pointed
`gnosis_eval`; six tracker cells still carry evidence that no longer exists. Each
row's **status is unchanged** until a unit re-derives its claim on the adapter.
**U8 (`docs/specs/relate-cutover-spec.md` §20) fired this row's trigger** — the
legacy engine and its oracle are deleted, so the adapter is the only store and
there is no second implementation a claim could still mean. Item 4 is closed as
obsolete in this pass; items 1–3 and 5–6 remain owned by the evidence pass:

1. `docs/defects.md` **`P-9`** — the "reachable in-repo today" argument
   (`gnosis_eval` seeds a `VectorIndex` directly) is superseded: after U4
   `gnosis_eval` is adapter-based (`open_memory(dim)` + `set_node_embedding`), and
   after U8 the `VectorIndex` type itself is deleted. The row stays OPEN
   (F2-owned); its reachability must be re-derived on `set_node_embedding`.
   **U9 (2026-12-09) — RE-DERIVED, STILL OPEN.** The reachability argument holds
   on the adapter: `RelateStore::set_node_embedding` (`src/relate/store.rs:2152-2185`)
   writes each component as `Value::Float(*f as f64)` with no finiteness guard,
   and relate accepts non-finite floats (its own `tests/queries.rs:647-648`
   exercises `NaN`/`Inf`), so `gnosis_eval`'s seeding
   (`src/bin/gnosis_eval.rs:277-285`) can still inject a non-finite component
   in-repo; a vector leg's cosine then carries it into
   `RagResultItem.score`, which `encode_result`'s
   `expect("RagResult is Serialize")` (`src/wire/codecs.rs:98`) rejects.
   Owner/trigger unchanged (F2 wire foundation / the next codec unit). No test
   is added here; this pass only re-derives the premise the old `VectorIndex`
   spelling carried.
   **U10 (2026-12-09) — CLOSED; the U9 re-derivation above is corrected in fact.**
   `set_node_embedding` does **not** accept a non-finite component: its
   `vector($vec, dim, FLOAT32)` call runs relate's `VectorCoordKind::coerce`,
   which returns `CoordError::NonFinite` for `NaN`/`±inf`
   (`tests/u10_finite_scores.rs::set_node_embedding_rejects_non_finite_vectors`
   pins it), so `gnosis_eval` cannot inject one through the typed seam. The
   non-finite score is still reachable from **finite** coordinates whose square
   under/overflows (`[1e-320, 0.0]` → ±inf, `[1e308, 1e308]` → NaN), and U10
   closed `P-9` with the engine-side guard (`RelateStore::ensure_finite_scores`
   → `StoreError::EngineError`, FS-9 → 502 / `engine_error`), applied at
   `rag_query`'s return and `rag_stream`'s `RagChunk::Result` emission for every
   mode/leg. The codec is shape-stable; its `expect` names the guard as the
   invariant. Cutover record: `docs/specs/relate-cutover-spec.md` §22.
2. `docs/defects.md` **`U5-ADV-3`** — cites the deleted failed-build branch
   (`src/bin/gnosis_server.rs:425-432`). Whether the `Degraded` +
   `embedding:true` + generic `lastError` contradiction survives on the adapter
   (`src/relate/store.rs`'s `Degraded` literal) is **UNVERIFIED**.
   **U9 (2026-12-09) — RE-DERIVED, STILL OPEN.** It survives, at the adapter's
   own status site: `PortStore::get_engine_status` returns the façade's
   `EngineState` (set `Degraded` by the boot, `src/bin/gnosis_server.rs:1189-1193`)
   with `subsystems.embedding == true` (`src/relate/port.rs:620`) and the generic
   `last_error` sentence (`:623-624`), so the surface still blames a subsystem it
   simultaneously reports as wired. Status stays **OPEN** because the fix is the
   user-deferred §11/V-8.2 golden move, not an adapter change; the adapter-side
   coordinates replace the deleted build branch as the row's evidence.
   **U11 (2026-12-09) — CLOSED.** The user-authorized golden move landed: both
   adapter status emitters (`src/relate/store.rs`'s `get_engine_status_with` and
   `src/relate/port.rs`'s `get_engine_status`) now carry
   `"the configured embedding provider is unreachable"`. The state
   (`Degraded`), the capability (`embedding:true` on the provider-wired read) and
   the `vector:false` projection are unchanged; there is no non-provider
   `Degraded` producer, so no generic fallback was retained. Goldens:
   `tests/wire_conformance.rs` V-8.2 + `props_wire`/`props_auth`/
   `auth_transport_conformance`/`blind_auth_transport_greens`, plus the positive
   `tests/relate_wire.rs` assertion. Tracker: `docs/defects.md` `U5-ADV-3` closed;
   contract: `engine-wire-contract.md` §12 V-8.2's dated amendment; cutover record:
   `docs/specs/relate-cutover-spec.md` §23.
3. `docs/defects.md` **`U5-ADV-4`** — the build's `Err` discard is gone with the
   build; whether the adapter surfaces relate-open/lexical-rebuild failures is
   **UNVERIFIED** (the row's DISCHARGED status stands as a dated record).
   **U9 (2026-12-09) — RE-DERIVED AND CLOSED.** The adapter surfaces both classes:
   a relate-open failure propagates out of `Store::open_path` and the boot prints
   `gnosis-server: the durable store could not be opened: {e}` and `exit(1)`
   **before the bind** (`src/bin/gnosis_server.rs:1159-1165`); a lexical-rebuild
   failure is not discarded either — `RelateEngine::open_path` propagates
   `rebuild_lexical()?` (`src/relate/mod.rs:141`), and the operator route returns
   the leg's own error body through `transport_error_response`
   (`src/bin/gnosis_server.rs:77-92`). The row's operator-invisible premise no
   longer holds on the adapter; its DISCHARGED status stands with no residual.
4. `docs/defects.md` **`U5-ADV-6`** — **~~CLOSED (U8, 2026-12-08) as obsolete.~~
   **SUPERSEDED (U13b, 2026-12-09): the closure was wrong in substance.** Only
   the row's *citations* (`vector_index_is_fresh`, `build_boot_vector_index`)
   were deleted by U3/U4/U8; the class itself **survives on the relate adapter**
   — a wired, answering provider with degenerate vectors stored verbatim still
   yields a green status over an index that cannot discriminate
   (`docs/specs/provider-capability-spec.md` §1.2 F1/F4). **The row is CLOSED by
   U13b's implementation, not by U8's deletion:** the width/finite/non-zero law
   (R-1/R-2) runs at every provider→graph/ANN boundary with the named
   `EmbeddingUnavailable` outcome, and the durable boot's capability probe
   (R-3) makes a non-discriminating provider `Degraded` (`vector:false`,
   `embedding:true`, V-8.3). Evidence: `tests/provider_capability.rs`,
   `tests/props_provider_capability.rs` (`P-IM-53`/`P-IM-54`/`P-SM-16`/
   `P-TP-14`), the SSE battery's discriminating stub, `tests/relate_wire.rs`'s
   CRUD boundary witness, and the live target
   `tests/blind_provider_capability_greens.rs`. Cutover record:
   `docs/specs/relate-cutover-spec.md` §25.** `U5-ADV-3` (item 2) stays the
   separate `Degraded`-sentence row, untouched by this closure.
5. `docs/decisions.md` — the 2026-12-08 `RELATE-CUTOVER-*` section supersedes the
   D-2/D-3-era rows **by name**; per-cell forward markers were deliberately not
   added in U5a (line-number discipline). A later pass may add them.
   **U9 (2026-12-09) — CLOSED with evidence.** The forward-pointer block appended
   under the `RELATE-CUTOVER-*` table names all six superseded rows
   (`DURABLE-STORE-LANDED`, `ENGINE-COMMIT-TOKEN`, `ENGINE-CURSOR-RESTART-STABLE`,
   `OPERATOR-TRIGGERED-DERIVED-RE-DERIVATION`, `U6-VECTOR-FRESHNESS-LANDED`,
   `ENGINE-DURABLE-INDEX-PERSISTENCE`) and points at the in-force rows. Per-cell
   edits of the six oversized rows would restate the same names and risk the
   line-number citations the row itself protects; the section-level marker is the
   forward pointer, and the dated texts stay verbatim.
6. `docs/HANDOFF.md` — the "durable store and its format are the ENGINE's" row
   has no in-cell pointer to the new store-format block (the block points at it).
   Cosmetic; no claim is stale.
   **U9 (2026-12-09) — CLOSED with evidence.** The row now carries an in-cell
   pointer to the end-of-file `## Store-format / durability asks — the IN-FORCE
   state after the relate cutover` block, and that block's own two stale U5a
   sentences (the `gnosis::LegacyStore` survival clause and the "legacy removal
   remains open" clause) are corrected in place with dated U8/U9 markers. No line
   above moved and no claim was silently dropped.

**Owner:** the next documentation/evidence pass. **Trigger:** that pass, or any
consumer report that depends on one of these claims.

***(U7, 2026-12-08 — the ledger is `docs/specs/relate-cutover-spec.md` §19. After
the first fixture migration the remaining legacy-store consumers were **42 files /
680 occurrences** (44 files / 725 at the U6 head); the six rows' statuses above
were unchanged. Two adapter-vs-legacy divergences found by that migration are
recorded in §19, not filed here.**)*

***(U8, 2026-12-08 — the trigger has fired and the census is zero:
`grep -rn "LegacyStore" src tests examples` returns nothing. §20 records the
retirement and the three divergence dispositions (both U7 divergences fixed on the
adapter, plus `merge_facts`' unknown-wiki 400 found here). Item 4 is closed above;
items 1–3 and 5–6 remain the evidence pass's, now with a single store to
re-derive them on.**)*

***(U9, 2026-12-09 — the evidence pass RAN; the row is CLOSED except `P-9`'s
F2-owned status. Items 1–3 are re-derived on the adapter (item 1 stays OPEN as
the P-9 row requires; item 2 stays OPEN as the user-deferred golden; item 3 is
CLOSED because the adapter surfaces both open and rebuild failures), and items
5–6 are CLOSED with the forward-pointer block in `docs/decisions.md` and the
in-cell pointer + stale-sentence corrections in `docs/HANDOFF.md`. The cutover
record is `docs/specs/relate-cutover-spec.md` §21.**)*

***(U10, 2026-12-09 — item 1's `P-9` half is CLOSED. The engine-side guard
(`RelateStore::ensure_finite_scores` → `StoreError::EngineError`, FS-9 →
502 / `engine_error`) landed at `rag_query`'s return and at `rag_stream`'s
`RagChunk::Result` emission; item 1's re-derived reachability is corrected in
place above (the typed setter rejects non-finite at relate's coercion; the
reachable producer is a finite under/overflowing cosine). The codec is
shape-stable and its `expect` names the guard as the invariant. Item 2
(`U5-ADV-3`) stays OPEN as the user-deferred golden; items 3, 5–6 stay CLOSED.
The cutover record is `docs/specs/relate-cutover-spec.md` §22.**)*

***(U11, 2026-12-09 — THE ROW IS CLOSED. Item 2 (`U5-ADV-3`) is CLOSED: the
user-authorized golden move landed (`"the configured embedding provider is
unreachable"`), so all six items are now closed (1 by U10, 2 by U11, 3 by U9,
4 by U8, 5–6 by U9). The `OPEN` word in the heading above is kept as the row's
dated record. The cutover record is `docs/specs/relate-cutover-spec.md` §23.**)*

## `A2-ADVERSARIAL-FOLLOWUPS` — **CLOSED 2026-12-18: R1–R9 ALL LANDED** (the row's dated record; it read "R1/R2/B1 IN FORCE (2026-12-17/18); R8 CLOSED (2026-12-18); R4–R7 future")

The adversarial review of the ontology + fact surfaces
(`docs/specs/ontology-facts-adversarial-report.md`) found 0 CRITICAL / 3 HIGH /
4 MED / 9 LOW. The user took the two proposed rules as recommended **as the
current version** (the fixes land now; the batched-commits revisit is a future
update):

- **H2 = cascade** — annotations follow their home document on delete/rewrite,
  with immediate status revalidation (no orphan window, no green `valid:false`).
- **H3 = refuse** — `updateDocument` refuses (`DocumentInUse`/409) when a
  committed fact's citation **or home** would be removed; the fact update route
  re-points first.
- **H1** (required-property declaration locking instance writes) — validate-first
  + immediate status revalidation, scheduled with R1.

Also deferred: **R3/A1b** (entity-scoped annotation labels, so a same-named node
and relationship type have independent native constraints; the shared
`Ont_<type>` label over-refuses cross-entity values and the owner's hard-remove
drops the survivor's backstop) — **LANDED by B1 (2026-12-18; see the landing
note below)** — **R4** (fact home wiki must equal `wikiId`),
**R5** (fact mutation responses do no post-commit fallible work), **R6** (wire
casing/`doc_in_use`), **R7** (`precondition:"0"`, total page, N+1 benches), and
**R8** (the blind set + property register over the 33 candidate invariants in the
report's §3).

**In force now:** H2 (cascade the annotations), H3 (refuse a rewrite that would
dangle a committed fact), H1 (validate-first + immediate status revalidation) —
implemented by R1/R2 on `fix/a2-integrity`. **Landed by R1/R2 (2026-12-17):**
`declare_ontology_property` refuses a default-less `required:true` over existing
instances (400, no version bump) and materializes a supplied default on them in
the declaration transaction; `delete_document` cascades the annotations whose
identity lives in the document and `update_document` prunes only the vanished
identities; a dirty flag revalidates the §6.4 findings on the next validity read
(property declarations and migrations revalidate inline, while
type/constraint/tombstone declarations and data writes set the dirty flag);
`update_document` refuses
(`DocumentInUse`/409 `doc_in_use`) when a committed fact's citation or home node
would be removed. **Future:** R4–R8 and the batched-commits revisit. The A1 fix
and the report are on `fix/ontology-constraint-entity` (`e34977e`).

**Landed by B1 (2026-12-18, `feat/ontology-entity-labels`):** **R3/A1b** —
the annotation label is entity-scoped (`Ont_node_<type>` / `Ont_rel_<type>`,
the A1 `node`/`rel` token; the wire token is unchanged), so a same-named node
and relationship type have **independent** native constraints; the open-time
**label-scope migration** re-labels a pre-B1 store's shared `:Ont_<type>` rows,
drops/recreates the constraints on the scoped labels, reconciles a pre-A1 served
name (**L5**) and logs it with the type (**L6**), bumping `registrySchemaVersion`
2 → 3 with a dated `labelScope` record (idempotent, fail-closed, after the load
and before the boot validator). M1/M2/L5/L6 are closed; the four-cell matrix, the
survivor-enforcement and the migration tests are in
`tests/ontology_surface_conformance.rs`. **Still owed:** R4–R7 and the
batched-commits revisit.

**Landed by `R8` (2026-12-18) — the blind set + the property gate; the R8 row is
CLOSED.** **`R8a`** (blind, `feat/a2-blind` at `987312a`): `tests/blind_ontology_facts_greens.rs`,
35 cells over report §3.2 items 1–33, 34 green / 1 red (the supplied-null
instance write; fixed in `bd86bb2`), with five sub-legs skipped as unreachable
from the wire. **`R8b`** (PBT, `feat/a2-pbt` off `bd86bb2`): the three typed
registers and their executed layers —
`docs/specs/ontology-property-register.md` + `tests/props_ontology.rs` (8 rows,
Σ caps 400, 8/8 HELD), `docs/specs/er-01-property-register.md` +
`tests/props_er01.rs` (8 rows, Σ 325, 6 HELD / 2 BROKEN), and
`docs/specs/er-02-property-register.md` + `tests/props_er02.rs` (7 rows, Σ 290,
7/7 HELD). The R8a skips are covered or mapped (the 256-entry truncation, the
pre-A1 legacy durable fixture, the percent-encoded key, the kind-set census, and
the two undriven races; the route-count census stays with `P-TP-9`). **Two
findings, filed not fixed** (`docs/defects.md`): **`R8B-CREATE-DELETE-DANGLE`**
(MEDIUM — `createFact` × `deleteDocument` both land, leaving a dangling fact
home) and **`R8B-NONASCII-KEY-DECODE`** (LOW — a non-ASCII percent-encoded fact
key answers 404). A **pre-existing** red is disclosed with them:
`props_a2::p_tp_9` pins 11 census sites against the tree's 13 (it fails on the
pristine base; the new layers add none).

**Landed by `R8c` (2026-12-18, `feat/a2-pbt` off `845f479`) — the two `R8b`
findings are CLOSED and the property layer is fully green.** `R8c` is the
host-side fix pass the `R8b` findings were filed for, and it changes **no**
property row, invariant, strategy, cap or assertion:

- **`R8B-CREATE-DELETE-DANGLE` (MEDIUM, `P-TP-17`) — CLOSED.** `src/relate/store.rs`
  gains the store-level **`fact_home_lock`** (the `ontology_lock` pattern,
  poison-tolerant), held across each participating **whole** transaction
  including its commit by the fact create/update paths (`create_fact_inner`,
  `try_update_fact`, `update_fact_changed`) and by the document paths that can
  remove a fact home or a cited node (`delete_document_inner`'s committed-fact
  gate, `try_update_document_meta`'s rewrite fact gate); order under
  `change_lock` is fixed (`change_lock` → `fact_home_lock`). The create also
  re-runs its home check **inside** its transaction (`verify_fact_home_on`:
  document exists, belongs to the fact's wiki, a presented node still resolves)
  — the legacy store's `reference_lock` + in-write-re-verify precedent.
  `p_er01_tp17_leg_create_document_delete_race` is green over **20/20 rounds**
  (re-run 5×); the sequential gates (`DocumentNotFound` / `DocumentInUse`) and
  the `P-SM-19`/`P-TP-17` corpora are unchanged.
- **`R8B-NONASCII-KEY-DECODE` (LOW, `P-IM-63`) — CLOSED.** `src/relate/wire.rs`'s
  `percent_decode` now collects the decoded **bytes** and converts once with
  `String::from_utf8_lossy`; the hex pair is read off the bytes, so a `%` before
  a non-ASCII byte cannot split a char (a latent panic in the old form).
  **Defined invalid-UTF-8 behaviour: lossy** — every invalid run becomes U+FFFD,
  i.e. an ordinary string that matches no stored key and answers the pinned
  `404 fact_not_found` (never a 500). ASCII/cursor/query decoding is
  byte-identical. `p_er01_im63_leg_percent_encoded_path` is green (`%C3%BC`
  addresses `ü`).
- **The `p_tp_9` census red — RESOLVED.** Re-derived on this tree: `13 = 5 + 8`
  was correct arithmetic over the **wrong scope**, not a double-count and not a
  stale pin — both extra sites live in `tests/blind_ontology_facts_greens.rs`, a
  file the `R8a` pass **added** (absent on `main` and on `987312a`), i.e. a
  post-A2 file. It now joins the probe's `EXCLUDED` scope definition by name (the
  `AUTH`/O1/U5 precedent) with a dated `R8c` note; the pinned figures stay
  `11 = 4 + 7` (`13 raw − 2 new-file sites = 11`) and the row is green.
- **Green state:** `props_ontology` 13/13, `props_er01` 12/12 (8 rows + 4 legs),
  `props_er02` 8/8; the full suite is green with **0 failed** (R8b base: 1095 / 3
  / 3, the three reds now zero). `docs/defects.md` §FIXED carries both closures
  with the evidence; the report's §5/§6 records them.

### `A2-ADVERSARIAL-FOLLOWUPS` — CLOSED (2026-12-18, unit `R9`)

**Every follow-up the adversarial report filed is landed, and this row is
closed.** The report's eight units map to landed work as follows, with no item
outstanding:

| report unit | finding(s) | landed as | state |
| --- | --- | --- | --- |
| A2-R1 | H1 (a required-property declaration locking the write path) | `A2` integrity R1/R2 | **lands** |
| A2-R2 | H3 (a rewrite dangling a committed fact's grounding) | `A2` integrity R1/R2 | **lands** |
| A2-R3 | M1/M2/L5/L6 (the shared-label residual) | `B1` (+ the A1 rename) | **lands** |
| A2-R4 | M3 (the fact's home wiki) | `B2` | **lands** |
| A2-R5 | M4 (post-commit fallible response reads) | `B2` | **lands** |
| A2-R6 | L3–L7 (wire casing / the `doc_in_use` spelling) | `B3`/`B4` (+ `R8b`'s L6 log fields) | **lands** |
| A2-R7 | L1/L2/L8/L9 (`precondition:"0"`, the total page, the boot bench, the batched citations) | `B2`/`B3`/`B4` | **lands** |
| A2-R8 | the blind set + the property gate, including the missing concurrency and post-commit-fault rows | `R8a` (blind), `R8b` (three registers + executed layers), `R8c` (the two findings' host fixes + the census re-derivation) | **lands** |
| A2-R9 | the `R8c` residuals: the lock's excluded paths, the fresh-store record format, the tracker/doc reconciliation | `R9` | **lands** |

**What `R9` closed (the last two technical residuals):**

- **The `R8c` lock note.** `delete_fact` now takes `fact_home_lock` across its
  whole transaction (it deletes a committed `:Fact` row — the row the document
  delete/rewrite fact gates scan — so outside the lock a fact delete committing
  inside a delete's window could make that delete answer `DocumentInUse` about a
  fact that was already gone). **Both merge paths join as well** (`merge_facts`,
  `merge_facts_checked`): they rewrite the canonical row's `citations` column,
  which the gates scan, and the unchecked form holds no `change_lock`. Merge was
  **evaluated and included** on that ground, with the evaluation stated: a merge
  cannot create or move a home and cannot remove a citation, so it was never an
  integrity hole — the lock closes the interleave class. Fixed order kept
  (`change_lock` → `fact_home_lock`), one guard per function, no nesting. The
  lock is **in-process by design** (the adapter is the single writer for its
  store) — documented, not changed. Evidence:
  `tests/a2_residual_cleanup.rs`'s two race cells (20 and 15 rounds) plus the
  source census cell that pins the guard's exact member set (falsifiable —
  dropping a guard reddens it).
- **The fresh/in-memory registry format.** A new record is created at
  `REGISTRY_SCHEMA_VERSION_CURRENT` (3), in-memory and fresh durable alike, so a
  store this build creates reads 3 with **no** migration record; the legacy
  constant is renamed `REGISTRY_SCHEMA_VERSION_LEGACY` (1 — the readable floor
  and the migration source) and the migration path is unchanged (`1/2 → 3` with
  one dated `labelScope` record). Evidence: the two R9 format cells (fresh
  in-memory + fresh durable + reopen; hand-built 1 and 2 stores migrating), plus
  the moved pinned expectations (§3.1 body literal, the O1/O3 reads, the
  hard-remove/rename record cells, the blind `bo01`/`bo16`, `P-TP-15` and the
  `P-IM-59` legacy leg), each with a dated note.

**Defect verification:** the A2 pass filed exactly two rows in
`docs/defects.md` (`R8B-CREATE-DELETE-DANGLE`, `R8B-NONASCII-KEY-DECODE`), both
moved to §FIXED by `R8c`; `R9` re-read the file and **no A2-pass row remains
open** (the only other `A2-`-named row, `A2-ADV-1` — a community-summary
restore race — belongs to the earlier override-routes unit, keeps its own owner
and trigger, and is untouched here). No package/foundation
finding was filed by the pass, so no `docs/HANDOFF.md` row is owed.

**Totals:** full suite **1098 / 0 / 3 → 1103 / 0 / 3** (+5; one new integration
target — 73 result lines = 67 integration + 5 unit targets + the doctest run);
property targets unchanged; `build` clean, `clippy --all-targets` 0 errors,
`fmt --check` exit 0. The report's §6 carries the dated R9 table; the
`ontology-surface-spec.md` §6.1/§6.3 carry the current-format amendment.
