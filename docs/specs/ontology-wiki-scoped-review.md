# Per-wiki ontology registries — gate-1 proposal review (docs-only)

*(Gate-1 proposal review (`AGENTS.md` §Process gates 1–2). **No code, no `src/`, no
`tests/`, no implementation commit.** **GATE 1 IS CLOSED — APPROVED 2026-12-23**: the six
decisions were ruled as recommended (the decision record below, §10, §10.3), so §3–§6 are
the **contract**. **The approval authorises no code** — the unit needs its own go-ahead
(§12). The in-force **behaviour** is still `docs/specs/ontology-surface-spec.md` **§9.1
Q2** ("one global registry per engine store") until a unit lands. This branch lands **this
file**, one `docs/decisions.md` row marked **APPROVED AT GATE 1 — IMPLEMENTATION PENDING
AUTHORISATION** and one `docs/pending.md` section, and nothing else.)*

## REVISION 2 — the independent review's findings, applied

**What this revision is.** Revision 1 (`574a110`) went to an independent read-only review
and came back **REVISION REQUIRED** with **2 Blocker / 9 High / 10 Medium / 5 Low**. Both
Blockers were of the kind a proposal does not survive: **one would have made every newly
created store unopenable** (the store-level record's creation state was not in the state
machine), and **one would have made every annotation row an "undeclared column"** (a new
identity column missing from the one table both §6.4 sweeps consult). Every finding is
applied below.

**No clause id was removed or renumbered.** The clause count stays **17** (`OW-1`…
`OW-17`); five sub-clauses and one data-model row are **new**, and the **six open
decisions are now `C-1`…`C-6`** (§10) — the nine `D-OW-n` questions of revision 1 are
**settled by this revision's contract** (the dated settlement table is §10.2), because a
proposal that keeps re-asking its own recommendations never converges. The cell set grows
`47 → 53` in revision 2 and `53 → 54` in revision 3.

| # | sev | finding (as filed) | where it is closed | what changed |
| --- | --- | --- | --- | --- |
| **B-1** | **Blocker** | **as designed, every NEW store is unopenable**: `init_schema` creates the store-level record at `registry_schema_version = CURRENT (4)`, with **no `layout`** and the declaration fields present; §5.4 said "format 4 with no `layout` ⇒ corruption", "`layout:'per-wiki'` with declarations ⇒ corruption", and §5.2 required `rsv ∈ 1..=3` to fork — **no branch yielded a valid fresh store** | **§4.1 (the creation row, new)**, **OW-2** (the state machine), **§5.4** (the state table), **T-OW-4** (now run on a **fresh** store) | `init_schema` writes `layout:'per-wiki'`, the current format and `migrations:'[]'` and **nothing else** (the five declaration keys leave the creation statement); §5.4 becomes an eight-row **state table** whose *fresh* row is valid-and-not-a-fork; §5.2's precondition is `format ≤ 3` **and** no `layout` **and** no per-wiki record |
| **B-2** | **Blocker** | **`wiki_id` on the annotation row breaks the §6.4 validator**: `ANNOTATION_IDENTITY_COLUMNS` (`store.rs:691-702`, `[&str; 10]`) is the one table both the rename's stored-column check and the boot validator consult; an unlisted column makes **every** annotation row "an undeclared column", `valid:false` for every wiki, and OW-9 then 503s every instance write | **OW-6**, **§7.2**, **T-OW-48 (new)** | `ANNOTATION_IDENTITY_COLUMNS` **10 ⇒ 11** (the eleventh is `wiki_id`), **both** sweeps move with it, and a new cell asserts a post-fork store **with rows** reads `valid:true` |
| **H-1** | High | **census base**: written at `main` (41 rows) but landing **after** settings (44), export (45) and import (46) — so this route is **row 47**, paths **40**, registrations **41**, AUTH **46**, executed **291**; the "becomes 43 if export lands first" case was nonsense | **§0**, **§6.1**, **§7.1**, **§7.3** | the primary table is restated at the **post-import base (46 / 39 / 40 / 45 / 287)**; the 41-base is kept as a **dated record**; the "43" case is **deleted** |
| **H-2** | High | **instance items are outside the export's watermark**: `assign_ontology_instance` writes no `:Change` row and moves no head, so an annotation between two pages changes `items`/`counts` with `w1 == w2` — the ordinal shifts and a document/fact is skipped or duplicated | **OW-14** (the pair), **OW-6**, **T-OW-49 (new)**, **M-7** | the page carries the committed head **and** a required **`ontology_version`** (the per-wiki version); two pages may be concatenated only if **both** match, either moving ⇒ discard-and-restart. Kind set stays **21**. Price of the two refused alternatives stated |
| **H-3** | High | **copy-all moves the F-5 disclosure into the artifact**: before the fork every declaration was store-global, so copy-all hands wiki A a copy of everything **wiki B authored**, and OW-14 then ships it in A's export | **OW-16** (consequence), **OW-14** (provenance), **C-1** (the user's), **§9.1 R-OW-11** | the disclosure is stated **and priced**; the recommendation is a per-declaration **`forked:true` provenance flag** plus a derived block-level `definitions:"own"\|"inherited"` marker, carried in the artifact and filterable by the consumer. **C-1 asks the user** |
| **H-4** | High | **`GET /ontology/instances` is 400 *always* on a multi-wiki store** after copy-all (every name is in every wiki), so "all `Person` instances in this wiki" is unreachable while the per-wiki accessor exists only as a lib call | **OW-9** (rewritten), **T-OW-22**, **T-OW-53 (new)**, **C-2** | the read takes a **required `wikiId` argument** (one argument, no new row); `documentId`/`nodeId` stay optional identity filters; absent `wikiId` is 400 naming it. The route alternative is priced in C-2 |
| **H-5** | High | **the downgrade rule was wrong**: a pre-4 binary **refuses the open** on a forked store (the migration `kind` enum is closed and parsed with `?`), and can serve/write only on a **fresh** format-4 store | **§5.5** (rewritten from the measured parser), **R-OW-7** | the refusal is cited from `parse_registry_json_array::<OntologyMigrationRecord>(…)` (`store.rs:985-990`) against the closed three-variant enum (`ontology.rs:698-703`); the residual moves to the **fresh-store** class (above-range ⇒ `valid:false`, declarations still accepted) |
| **H-6** | High | **the rollback story cited a deleted store**: `src/store/durable.rs` was deleted in `7cd23b8`; there is no snapshot, no `swap_snapshot`, no boot-time fault seam on the relate path, so T-OW-29 was **unwritable as specified** | **§5.5** (rewritten), **§5.2** (the transaction claim re-homed), **T-OW-29** (now file-level), **T-OW-52 (new)** | atomicity is re-homed on relate's **transaction/redo model** (`WriteTarget::CreateConstraint`, `RedoOp::DropConstraint` — cited from the crate at `2e1b4ad`, not readable in this worktree); rollback becomes **operational** ("copy the store directory before the first open under build 4"); the kill test is **file-level** (spawn, kill, reopen, assert pre-fork-or-forked, never half) and a boot-time seam is named as **owed work** |
| **H-7** | High | **`REGISTRY_SCHEMA_VERSION_MIGRATED` is a gate, not a number**: moving it to 4 makes the *unmodified* `migrate_legacy_annotation_labels` run for every format-3 store and write a `labelScope 3→4` record — the opposite of OW-11 — and pre-empts the fork's own precondition | **OW-16**, **§5.1**, **§5.6**, **T-OW-51 (new)** | the function is **replaced** by the fork's own step, at the **same call site** in the open order (`store.rs:866-884`), and **not re-gated**; a cell asserts a format-3 store forks in **one pass with exactly one `wikiScope` record and no `labelScope`** |
| **H-8 / M-8** | High | **the site list missed landed surfaces and was line-based**: `tests/wiki_export.rs` (the `ontology` key set pinned to exactly `{counts, registry_schema_version, version}`), `tests/blind_wiki_export_greens.rs` (`registry_schema_version == 3`), the should-have view sets (`typeResolvable`), `src/relate/port.rs`'s five public signatures, and `route_bijection`'s own doc block (41/35/36/40) were absent | **§7.2** (rewritten: **by name**, lines as hints) | every surface is named; line numbers are explicitly **hints only**; the two export files are marked as **on the export unit's tree**, which this branch does not carry |
| **H-9** | High | **the export cannot produce `valid`/`errors` without mutating**: validity exists only through `revalidate_ontology_if_dirty()`, which clears the dirty flag | **OW-14** (the accessor), **T-OW-50 (new)** | a **non-mutating** `validity_snapshot(wiki)` computes into a local value and **neither clears the dirty flag nor writes the cached errors**; the export calls it; a cell asserts the dirty flag and error list are untouched. Dropping `valid`/`errors` from the artifact is priced as the alternative |
| **M-1** | Medium | one stored copy of the format number and the migration log — the per-wiki record must not duplicate them (revision 1's §4.1 table gave it both) | **§4.1**, **§4.2**, **OW-1**, **OW-2** | the per-wiki record carries **`version, types, properties, constraints, versions` only**; the format and the log live once, on the store-level record, which is **authoritative**; the open **equality-checks** them if a future field duplicates them |
| **M-2** | Medium | the "no DDL because §1.6 forbids it" reasoning was a **misreading**: §1.6 forbids changing the seven, and permits adding beside | **OW-1**, **§1.3 item 1**, **C-4** | the real guarantee is stated (`ontology_lock` + `MERGE` + relate's single-writer lease); the **eighth constraint** is listed as a **priced option** (7 ⇒ 8) for **C-4**, not as forbidden |
| **M-3** | Medium | the AUTH cap arithmetic was wrong: the five `B_AUTH_IM44..48` do **not** sum to 400 | **§0**, **§7.1**, **§7.3** | the vector is the **seven** pinned caps — `[89,40,31,61,84,40,55]` at this branch, `[97,40,31,45,92,40,55]` at the post-import base — each summing **400** (`props_auth.rs:3807`) |
| **M-4** | Medium | `GET /ontology`'s `counts` becomes N×M (a sum of copies), not "the store's types" | **OW-7**, **§6.4**, **C-6** | `counts` is defined as **per-wiki copies** and a new `distinct` object carries the **by-key** count; the consumer obligation is priced in **C-6** |
| **M-5** | Medium | **T-OW-24 was unreachable as written**: on a pre-fork store a type declared in B *is* visible to A | **T-OW-24** (rewritten) | the reachable producer is a **post-fork** store where B declares a **new** type, which A does not hold |
| **M-6** | Medium | the fork's rewrite of the **served constraint names** and the `versions[]` log was unspecified; reusing the L5 path would bump every wiki's `version` and make the store-level `version` N-dependent | **§5.2 step 4/6**, **OW-16** | the fork is a **field rewrite, never a re-declaration**: served names, `contentHash` on declarations **and on log entries**, and the `forked` flag are rewritten in place; **no `add` entry, no version bump, no log-length change** |
| **M-7** | Medium | the reopened **invariants and consumer obligations** were unnamed: `INV-EX-9` and `WX-11(d)` say the *opposite* of OW-14, and import §10.1's projection is contradicted | **§5.7 (new)**, **OW-14**, **T-OW-35** | the reopened set is named and dated (`INV-EX-9`, `WX-11(d)`, import §10.1); the round trip is stated as a **projection** (canonical declarations, names, labels and instance rows reproduce; the *enforced* schema may differ where a constraint is inert), **not** byte-identity |
| **M-9** | Medium | the settings/ontology asymmetry was unstated: the artifact carries the ontology and **not** the settings `schemaId`, so a restored wiki cannot say which consumer schema it implements | **OW-17** | stated: a consumer must declare **both**, separately; the round trip cannot recover the settings until a settings item kind lands (`SP-WI-1`) |
| **M-10** | Medium | "bounded, small number" was unsupported: no declaration cap exists (only `MAX_VERSION_ENTRIES = 256`) | **§5.2 step 3**, **§9.1 R-OW-6**, **§11.3** | "bounded" is **withdrawn**: declarations are **unbounded** (no cap exists); only the log is capped at 256. The cost is carried by the bench obligation, and a per-wiki declaration cap is named as a follow-up, not assumed |
| **L-1** | Low | "seven other `Meta` matches" followed by sixteen lines | **§1.1** | replaced by the precise count: **15** `REGISTRY_META_NAME` sites in `src/relate/store.rs`, **one** more across `src/`, and **three** other `:Meta` records (`head`, `change_floor`, the `id` counter) — `Meta` is the store-global metadata pattern and the registry is **one of its four users** |
| **L-2** | Low | a `Meta`-touching site was missing from the six-site list (the review cites `store.rs:4119`) | **§7.2** | the **pre-write duplicate check** (`store.rs:4100-4140`) is added: it builds its label predicate from `(entity, type)` and must take the wiki term too; the line is a **hint** |
| **L-3** | Low | `route_bijection`'s doc block missing from the site list | **§7.2** | added by name (`src/server.rs`, the `route_bijection` doc block, which states 41 / 35 / 36 / 40) |
| **L-4** | Low | test drifts cited by line only | **§7.2** | every site is cited **by name**; line numbers are prefixed "hint" and the unit re-derives them |
| **L-5** | Low | §11.1's "all behaviour cells" was off by one (T-OW-19 is a census cell) | **§11.1** | the count line now separates behaviour cells from the census cell |

**What did *not* change:** the clause ids and their count (17), the nine invariants, the
five property rows, the route (`GET /wikis/:id/ontology`), the registry key shape, the
copy-all migration rule, the wiki-scoped label and compiled name, the annotation's
`wiki_id`, the per-wiki `should`-have resolution, the no-new-code rule, and the
"contract change with a migration, not a parameter" framing.

## REVISION 3 — the confirmation pass's three items, applied

**What this revision is.** The confirmation pass closed **10 of 11** items and left three.
**N-1 blocks `C-1`** — the recommended filter of `C-1` would have returned an empty block
for ever — so it is a **HIGH** and it is fixed by a supervisor's ruling (option A: a
flag-clearing declare is a write). N-2 names the C-3 budget's surface; N-3 completes
§5.4's state table. **No clause id is added or removed, and the clause count stays 17**;
the cell set grows `53 → 54`.

| # | sev | finding (as filed) | where it is closed | what changed |
| --- | --- | --- | --- | --- |
| **N-1** | **High — blocks `C-1`** | **the `forked` flag can never be cleared.** OW-16 said "a redeclaration … clears the flag", but a same-key/same-content declare reaches `DeclarePlan::Unchanged`, which **rolls back and writes nothing** (`store.rs:1598-1603`; `ontology-surface-spec.md` §3.4 pins *"identical redeclaration is the read-only no-op"*), and OW-8 said the no-op branch is **token-less and version-free**. So no path cleared the flag, `definitions:"own"` was unreachable, and C-1's recommended `"own"` filter returned an **empty block for ever** | **OW-16** (the clearing rule), **OW-8** (two arms), **§5.7** (the §3.4 sentence, narrowed), **T-OW-3** (split), **T-OW-40** (the flag-clearing assertion) | **Supervisor's ruling, option A:** a declare that would otherwise be a no-op but finds `forked:true` **is a write** — it clears the flag, commits, returns the mutating envelope with a **token**, **`applied:true`** and **`derived:{unchanged:true}`**, with **no version bump and no hash change**. The pure no-op keeps the token-less read envelope. `ontology-surface-spec.md` §3.4's sentence is **narrowed** (not repealed) and joins §5.7's reopened list with that wording |
| **N-2** | Medium | **C-3's "configured ceiling" named no surface** — it was either a compile-time constant or a **sixth configuration form**, and the second moves the closed configuration set, `P-TP-6`'s witness and the `GNOSIS-SERVER-*` decision row | **C-3**, **§5.2**, **§11.3**, **T-OW-54 (new)** | **Supervisor's ruling: a fixed constant.** It is **`FORK_WALL_CLOCK_CEILING`**, **not configurable** (no configuration read, no environment variable, no `GNOSIS-SERVER-*` key, no sixth form), it is a **bench acceptance criterion and not a runtime gate**, the bench reports the **margin** against it, the fork **records `tookMs`**, and **no configuration census moves** |
| **N-3** | Low | **§5.4's "exhaustive" table missed one combination**: `(rsv ≤ 3) ∧ (no layout) ∧ (declarations present) ∧ (per-wiki records present)` matched no row, though OW-2 catches it | **§5.4** (the ninth row), **§5.4's heading** ("nine-row"), **T-OW-5** (the matching arm) | the row is added with its reason — a per-wiki record set **cannot predate format 4**, so the format lags the layout and the pre-fork declarations were never retired — and T-OW-5 gains that arm explicitly |

**What did *not* change:** every clause id and its count (17), the registry key shape, the
fork rule and its three reasons, the route, the instance-read argument, the two-token pin,
the six decisions (then open) and their prices, the nine invariants, and the five property
rows.

## ERRATA E8 — the stage-3 blind set's eight readings (2026-12-24)

**What this is.** The independent blind set (`tests/blind_ontology_import_greens.rs`,
12 cells) was authored from `ontology-wiki-scoped-review.md` (OW-6/OW-7/OW-9/OW-14/OW-15,
E6), `wiki-import-review.md` **REVISION 5** and `wi-*` alone — **no `src/**`, no
`tests/ontology_import.rs`, no `§14.15`** — and passed **12/12** after one finding. Eight
of its readings are pinned here so a later reader does not mistake a deliberate contract
reading for a test gap. **No clause id, cell id, invariant or census figure moves**; each
item carries an **(E8)** marker.

1. **(E8) The restore is asserted read-to-read, not block-to-read.** `GET
   /wikis/:id/ontology` serves the same registry shape on both stores, so "the same
   declarations, the same `version`, the same `versions` log, `valid:true`" is asserted
   as **source read == target read**. The artifact's **snake_case** block and the read's
   **camelCase** body are two spellings of one registry (OW-7/§6.2), so comparing them
   member-for-member would test a spelling, not a restore; the one place the *block* is
   compared is `source.ontology`, which is the echo.
2. **(E8) `version == block.version` and `version != versions.len()` are pinned
   separately** (`6` vs `4` on the annotated fixture). A restore that recomputed the
   token from the log would answer `4`, the exact collapse OW-S2b/AR2-11 forbids; a
   restore that copied the block would answer `6` without the log being its reason.
   One assertion cannot tell those apart, so the cell asserts both.
3. **(E8) `source.ontology` is the block echoed unchanged** — the block the artifact
   carried, returned verbatim (cell 1 compares it member-for-member on the annotated
   fixture). The echo is the artifact's, **not** the recomputed read: cell 12 feeds a
   `valid:false` block and asserts the **read** recomputes while the response's `valid`
   is the sweep's — the two are different members and are not conflated.
4. **(E8) A `valid:false` block is accepted and recomputed, never refused.** REVISION 5's
   `valid` rule (M-1/M-2) says the verdict is a claim about the **rows**, so a block
   carrying `valid:false`/`errors` over a self-consistent instance set lands a wiki that
   reads `valid:true`/`errors:[]`. The reading is asserted as an **acceptance** (cell
   12); the alternative — a refusal — would be a contract change, and is called out in
   that cell's comment rather than silently chosen.
5. **(E8) The projection excludes the log's content hashes and compares declarations as
   sets, while the log's order is preserved.** The clause excludes the hash (recomputed
   on the target, spelled differently in block vs read) and calls the declarations "a
   set"; the `versions` log is history, so its order is compared. The cell therefore
   sorts each declaration family, nulls the hash, and compares the log array as-is.
6. **(E8) Refusal naming is asserted only where the contract pins it.** The duplicate
   instance identity **names all three** (entity, type, identity); the block-identity
   refusal **names both** values; the declaration log **names the entry's version and
   `op`** (both arms). The orphan, absent-type, foreign-`wikiId` and reserved-name
   refusals are asserted as `400` with nothing written — their wording is not pinned, so
   this set does not invent a needle.
7. **(E8) "One transaction" is read through its observables.** A wire set cannot see a
   transaction boundary, so a refusal is asserted as **nothing standing** (no wiki, no
   document, no head move, and — for the ontology — no per-wiki copy and no store-level
   count), and a success as **the head moving exactly `rows`** (the import's own
   instrument). `dropped`/`skipped` are the same claim's second instrument.
8. **(E8) `dropped.annotations == dropped.instances`, numerically.** The two members are
   one number because an annotation has no item family of its own (REVISION 5's reading
   4); the cell asserts both are `0` **and** equal on a clean restore, so a future arm
   that fills one and not the other reddens.

**The red cell, before and after (recorded so the finding is not lost).** The blind set
first ran **11/12**: `ow15_a_declaration_log_entry_with_a_third_op_or_a_later_version_is_refused`
asserted REVISION 5/M-3's "**both** refusals name the entry's version **and `op`**", and
the post-dating arm's message named the entry's version and the block's but **not the
`op`** (the third-op arm already named both). That is a **contract deviation in the
message**, not a misreading: the fix is in `validate_ontology_block` (the message now
carries the entry's `op`), the blind cell was **not edited**, and the set ran **12/12**.
The same naming is pinned a second time outside the blind set —
`tests/wiki_import.rs::wi12_the_artifact_is_validated_before_anything_is_written`'s new
log arm and `tests/ontology_import.rs`'s M-3 cell — so a regression reddens without the
blind set.

**Reach limits (stated, not worked around).** The set cannot produce a **pre-fork
store**, so `definitions:"inherited"`, the per-declaration `forked`/`forkedAt` flags and
the OW-16/N-1 provenance write are unreachable; a fresh restore is `definitions:"own"`
(asserted). It cannot reach the **`409` "different declaration already in the target
wiki" arm** (WI-2 refuses an import into an existing wiki, and the id-distinct wiki that
could hold the declarations collides on the term first): the contract says the branch
needs a test seed, and no cell fakes it. It cannot produce the **wiki-term collision**
(two live wiki ids normalising to one term — `createWiki` takes a name, not an id). It
cannot produce the **inert-constraint difference** (the declaration path either creates
the constraint or refuses) and names it in the projection cell. It stays on
`entity:"node"`, so the **`{edgeKey}` identity arm** is exercised by no cell here (the
duplicate-identity and orphan cells are node-arm cells; the same clause). It does not
manufacture a **non-zero `dropped`** — every unrestorable row is a refusal, so `0 / 0` is
the only value a `200` can carry. And it cannot observe a **durable reopen**: every child
boots an in-memory store, so a restart-with-reload of the restored registry is not
reachable from this set; the post-commit cache reload is the in-process instrument
(`payload.valid` is its verdict) and the boot load is the landed backstop.

**Disclosure.** No `src/**`, no `tests/ontology_import.rs` and no `§14.15` line was read;
the harness idiom (spawn / hand-over line / SSE feed read / reaping) is copied from the
two landed blind spawned-server suites, and no assertion is copied from any suite.

## ERRATA E7 — the stage-2 blind set's seven readings (2026-12-24)

**What this is.** The independent blind set (`tests/blind_ontology_export_greens.rs`,
17 cells) was authored from `ontology-wiki-scoped-review.md` and
`wiki-export-review.md` (REVISION 6) alone and passed **17/17**. Seven of its readings
are pinned here so a later reader does not mistake a deliberate contract reading for a
test gap. **No clause id, cell id, invariant or census figure moves**; each item carries
an **(E7)** marker.

1. **(E7) The block's key set is exactly the 13 members OW-14 prints.** `version`,
   `registry_schema_version`, `wiki_id`, `wiki_term`, `definitions`, `valid`, `errors`,
   `node_types`, `relationship_types`, `properties`, `constraints`, `counts`, `versions`.
   A block that also served a store-level key (`distinct`, `wikis`, `builtins`) or the
   camelCase registry spelling is a finding here, not a tolerance.
2. **(E7) `version` starts at 0 for a wiki with no record**, advances **+1 per accepted
   declaration** and **+1 per applied annotation write** (the OW-S2b/AR2-03-04 reading:
   three declarations + two annotations ⇒ `version == 5` while `versions.len() == 3`).
3. **(E7) `ontology_version` is a top-level head member**, the pair partner of
   `watermark` (WX-3's REVISION 6 extension); it is present on every page of a walk, a
   number, and equal to the page's own `ontology.version` (OW-14's "the two must be equal
   inside one page").
4. **(E7) The page's `counts` is exactly `{documents, facts, instances}`; the block's
   `counts` keeps the four declaration names** (`node_types`, `relationship_types`,
   `properties`, `constraints`, snake_case) — OW-14's last bullet and WX-5(iv) as
   amended.
5. **(E7) The instance item is the read's item plus `kind`, `entity` and `wikiId`**, and
   the cell compares the `type`/`identity`/`properties` subtrees rather than the whole
   object — an extra carried member is not a red; a missing identity or a re-spelled
   property set is.
6. **(E7) "Set and order match the read" is asserted by concatenating the per-type
   reads in `type` order** (the export's pinned `(entity, type, documentId,
   nodeId\|edgeKey)` reduces to that on the reachable node arm).
7. **(E7) The `versions` entries' wiki scoping is asserted on the wire only where the
   record prints it; the blind set deliberately omitted it** rather than risk a false
   red on a member it could not derive from the contract alone. The implementer's cell
   (`ontology_export`'s `ow15_the_artifact_carries_what_a_restore_needs`) covers
   `versions[*].wiki_id`, and the per-wiki read covers the served `wikiId`.

**Reach limits (stated, not worked around).** The blind set cannot produce a pre-fork
store, so it cannot reach `definitions:"inherited"`, the per-declaration `forked`/
`forkedAt` flag, the OW-16/N-1 provenance write (the one block-visible write outside the
version token, AR2-07) or the `"inherited" → "own"` flip; it asserts the reachable fresh
form (`definitions:"own"`). It cannot reach the invalid-wiki block (`valid:false` +
`errors` needs a §6.4 finding, a hand-edited store or a state the declaration/instance
paths refuse) and asserts the reachable `valid:true`/`errors:[]` on an annotated wiki. It
stays on `entity:"node"`, so the `{documentId,nodeId}` identity arm is exercised and the
`{edgeKey}` arm is not (both are the same clause). The implementer's cells cover each
unreachable half.

**Disclosure.** Two `grep`s of `docs/specs/` (to confirm landed method names) surfaced
unrelated prose from `engine-wire-contract.md` §14.7-clause-1-style and
`ontology-surface-spec.md` §3.1; **no cell rests on any §14.14/§14.16 line**, and every
assertion is traceable to the two records above.

## ERRATA E6 — the blind set's six readings (2026-12-24)

**What this is.** The independent blind set (`tests/blind_ontology_wiki_scope_greens.rs`,
17 cells) was authored from the contract alone and passed **17/17**. Six of its readings
are pinned here so a later reader does not mistake a deliberate contract reading for a
test gap. **No clause id, cell id, invariant or census figure moves**; each item carries
an **(E6)** marker.

1. **(E6) `layout` is not a wire key.** The fresh record's `layout:'per-wiki'` is a
   store-level field, not a served member; the blind set asserts it through
   `registrySchemaVersion: 4` and `wikis[]` (and the store-level read), never as a body
   key (OW-2/OW-7).
2. **(E6) A changed-redeclare `409` is driven on a property, not a type.** A type's
   content-hash preimage is its natural key alone (`wiki \x1f entity \x1f name`), so a
   re-typed type *name* is a new name, not a conflict; the changed-definition `409` is
   reachable only on a property/constraint definition (OW-3/OW-4/OW-5).
3. **(E6) The storage labels tested are `Doc` and `N`.** The blind set probes two of
   §1.3's physical labels as declaration names; the full reserved set (kinds, the seven
   constraint names, the labels, the indexes) is refused in every wiki (OW-1/OW-5).
4. **(E6) `wikis[].term` vs the wiki body's `wikiTerm`.** The store-level `wikis[]` entry
   spells the normalised term `term`; the per-wiki body spells the same value `wikiTerm`.
   They are two spellings of one derived value, asserted separately (OW-5/OW-7).
5. **(E6) The no-op envelope.** The pure no-op is `applied:false`, carries no token and no
   `resultVersion`, and is version-free; the blind set does not pin the exact key set (the
   landed `encode_ontology_noop` is the read shape) (OW-8).
6. **(E6) No store-level read shape for an unknown wiki.** An unknown wiki is a `404` on
   the per-wiki route and on the declaration routes; `GET /ontology` is the store-level
   read and has no "unknown wiki" shape. The blind set asserts the 404 on the per-wiki
   route and the declaration, not a store-level refusal (OW-7/OW-8).

**Disclosure (process note).** A `grep` of the authoring environment surfaced **three
lines** of `engine-wire-contract.md` §14.16 (the appendix written from the
implementation); **no cell rests on those lines**, and every assertion is traceable to
the contract above. The disclosure is recorded so the blind set's independence is
auditable, not merely claimed.

**What the blind set could not reach, and why.** Every fork cell (T-OW-29, T-OW-30,
T-OW-40, T-OW-42, T-OW-47, T-OW-51, T-OW-52, T-OW-54) and the N-1 provenance write are
unreachable from the wire: a pre-fork store is produced only by opening a store-level
record at format ≤ 3 with no `layout` and no per-wiki record, and no served route writes
the format/layout; a store-file writer is forbidden by the blind brief. The
**invalid-wiki state** (per-wiki `valid:false` + `503`), the **wiki-term collision** (two
wikis normalising to one term) and the **durable-reopen arm** are likewise not reached
from the wire. They are covered by the implementation cells (`tests/ontology_wiki_scope.rs`)
and named in §14.16's residuals; the blind set does not fake them.

## DECISION RECORD — the six `C` items, ruled 2026-12-23

**The user ruled all six as recommended on 2026-12-23.** The contract above is unchanged
by the ruling — it decided the six questions in favour of the recommendations it already
carried — so **no clause, no cell, no invariant, no census figure and no decision id
moved** when the rulings were recorded. What the ruling changes is the **status** (§0,
§12) and the fact that the unit may now be sequenced; **it authorises no code** (see
§12). The alternatives that were not taken stay in §10 as the **priced record of what was
not taken**.

| # | ruled | in one line |
| --- | --- | --- |
| **C-1** | **DECIDED 2026-12-23 — provenance + filter** | each copied declaration carries **`forked:true`** (and `forkedAt`); a **provenance write** clears it (OW-16/N-1); the export derives **`definitions:"own"\|"inherited"`** and **filters to *declared here* ∪ *explicitly inherited***; the artifact **labels which** each declaration is |
| **C-2** | **DECIDED 2026-12-23 — a required `wikiId` on the instance read** | `GET /ontology/instances?wikiId=…&type=…`; absent ⇒ **400 naming `wikiId`**; **no census movement** (the per-wiki-route alternative remains in §10 as the priced alternative) |
| **C-3** | **DECIDED 2026-12-23 — the fixed `FORK_WALL_CLOCK_CEILING`** | a compile-time constant, **not configurable**; the **bench is the acceptance criterion**; **`tookMs`** is recorded in the `wikiScope` record and the open diagnostic |
| **C-4** | **DECIDED 2026-12-23 — `INIT_CONSTRAINTS` stays 7** | `MERGE` + `ontology_lock` + the single-writer lease carry the one-record-per-wiki rule; duplicates are **reported per wiki**, never prevented by DDL |
| **C-5** | **DECIDED 2026-12-23 — definitions *and* instances in v1** | `D-EX-5`/`D-EX-6`/`WI-9`/`INV-EX-9`/`WX-11(d)` become **dated records**; the export gains the wiki-scoped ontology block **and** the `instance` item kind; the import **restores both** |
| **C-6** | **DECIDED 2026-12-23 — `counts` as per-wiki copies, with `distinct` beside it** | `counts` counts **declaration copies** (N × M after copy-all); `distinct` carries the **by-key** count; both are derived per read |

**Two consequences the ruling adds, and nothing else:**

1. **This unit lands *after* the import unit** — which is being implemented now on
   `feat/wiki-import-unit` — so its route is **row 47** at the **post-import base**, and
   §7.1's census table stands exactly as printed (§6.1, §0). The figures are a
   **projection** over an unmerged tree; the unit re-derives them at red time against the
   tree it actually lands on.
2. **C-5 puts the export/import amendments inside *this* unit's scope**, in this order:
   **(i) the registry split + the store-level record + the fork + the routes** (the
   per-wiki read, the declaration `wikiId`, the instance-read argument, the `forked`
   flag, the `wikiScope` migration, the eleventh identity column); **(ii) the export's
   ontology block + the `instance` item kind + the two-token pin**; **(iii) the import's
   restore of both.** The export and import records' own supersessions (§5.7) land in the
   same pass as (ii) and (iii), never before them.

---

## 0. Status block

| field | value |
| --- | --- |
| document | gate-1 proposal review — *per-wiki ontology registries, identities, constraints, annotations, migration and artifact* |
| **status** | **APPROVED AT GATE 1 — IMPLEMENTATION PENDING AUTHORISATION.** All six decisions (§10: `C-1`…`C-6`) were **ruled as recommended on 2026-12-23**, and the contract of §3–§6 is the contract. **No code is authorised by this approval**: the unit needs its own go-ahead, and nothing exists yet — no per-wiki registry record, no `wiki_id` term in any compiled name, no `wikiScope` migration, no `GET /wikis/:id/ontology` row and no test, on any branch. |
| ruling | **2026-12-23** — the six `C` items decided, all as recommended (the table at the top of this file, §10 and §10.3). **No clause, cell, invariant, census figure or decision id moved when the rulings were recorded**: the ruling decided the questions in favour of the contract it already carried. |
| revision | **3** — revision 1 was `574a110`; revision 2 was `f535494`, which applied an independent review's **2 Blocker / 9 High / 10 Medium / 5 Low**; revision 3 applies the confirmation pass's **N-1 (High — blocks `C-1`) / N-2 (Medium) / N-3 (Low)**, tabulated at the top of this file |
| branch | `spec/ontology-wiki-scoped`, off `main` @ `44e4857` |
| **base for the census (primary)** | **the post-import base** — the figures the import unit owes on the export unit's tree (`spec/wiki-import`; `docs/specs/wiki-import-review.md` @ `b3b05f0` §0): `route_bijection()` **46** rows / **39** distinct paths / **7** two-verb paths; live `router()` **40** `.route(` calls; non-exempt AUTH rows **45**; AUTH executed **287**; AUTH caps **400** as the **seven** pinned terms `[97, 40, 31, 45, 92, 40, 55]`. **That tree is not merged**, so these are the import's *owed* figures, not a measured tree this branch carries; every literal is re-derived at red time (§7.3). Settings (44), export (45) and import (46) all land before this route (§6.1). |
| **base (dated record)** | **this branch's own tree** (`main` @ `44e4857`, PR #23 merged): rows **41**, distinct paths **35**, two-verb paths **6**, live `router()` **36**, non-exempt AUTH **40**, executed **267**, caps **400** as `[89, 40, 31, 61, 84, 40, 55]`. Kept as the record of what was measured when revision 1 was written; **it is not the base** any more (H-1). |
| date | 2026-12-23 |
| author-role | spec_writer |
| shape | docs-only. This branch lands **this file**, one `docs/decisions.md` row (Appendix A) and one `docs/pending.md` section (Appendix B). It lands **no** route, **no** wire code, **no** `StoreError` variant, **no** `/changes` `kind`, **no** `registrySchemaVersion` move, **no** `src/` byte and **no** test. |
| trigger | the user's ruling of **2026-12-23**, during the import review: *"Ontologies should be wiki-specific anyway."* It is recorded as decision **`ONTOLOGY-WIKI-SCOPED`** — **decided in principle, its own gate-1 proposal required** — and it lived only in the import pass's record and tracker section until now; Appendix A is where `docs/decisions.md` first states it, marked **PROPOSED AT GATE 1 — NOT AUTHORISED**. |
| supersedes | **`ontology-surface-spec.md` §9.1 Q2** (one global registry per engine store) and, by consequence, **§3.4's "the ontology is global (Q2), not wiki-scoped"**, **§3.1's store-wide `GET /ontology` body**, **§6.1's store-level `registrySchemaVersion` as the *only* version axis**, and **`engine-wire-contract.md` §14.7 clause 5** (*"no per-wiki/per-type ontology (one global registry, Q2)"*). It **reopens** `wiki-export-review.md` **D-EX-5** (summary-only), **D-EX-6** (instances out), **INV-EX-9** and **WX-11(d)**, and `wiki-import-review.md`'s **WI-9** and **§10.1** — all decided **on the store-global assumption in terms** (§5.7). |
| contract cross-refs | `docs/specs/ontology-surface-spec.md` **§1.4** (the seven init constraints), **§1.6** (reserved means immutable), **§3.1** (rows 23–28 and the body), **§3.3** (transport-only auth), **§3.4** (idempotency and content hashing), **§3.5** (validation matrix), **§3.6** (no new §11 row), **§4.1–§4.6** (properties), **§5.1–§5.6** (constraints, **A1** and **B1**), **§6.1** (the three format constants and the readable range), **§6.3** (tombstone / hard remove / rename / **labelScope**, the migration-record kind set), **§6.4** (boot validation), **§6.5** (the status key), **§9.1 Q1–Q6**, **§12.1–§12.3** (M1/M2/A1 landed records), **§11** (UNVERIFIED discipline); `docs/specs/gnosis.md` **§4.2.1–§4.2.4** (the closed graph model), **§4.2.8** (manual override), **§4.9.2** (rules are wiki-scoped records), **§4.9.4** (the incomplete set is derived on read), **§4.9.6** (the wire appendix); `docs/specs/engine-wire-contract.md` **§14.7** (the ontology appendix, clauses 1–5), **§14.11** (clause 3 `appliesTo`, clause 7 the refusal nesting), **§14.11.1** (clauses 1/2, the item shape and `typeResolvable`), **§14.8 clause 1** and **§14.9's B2** marker (the foreign-wiki home rule — the claim pattern this proposal generalises to the ontology); `docs/specs/wiki-import-review.md` @ `b3b05f0` (**WI-4**, **WI-9**, **WI-12**, **§10.1**); `docs/specs/wiki-export-review.md` (**WX-3**, **WX-5**, **WX-6**, **WX-11(b)/(d)**, **INV-EX-9**, **D-EX-5**, **D-EX-6**, **D-EX-7**); `docs/specs/wiki-compilation-settings-review.md` (identity `(wikiId, settingKey)`, **WCS-4**, **INV-1**); `docs/specs/durable-store-spec.md` **§2.5** (open = recover-or-refuse). |
| authority for the **dated 41-base** figures (and for the constants) | `src/server.rs::route_bijection` (41 tuples, counted on this branch), `src/bin/gnosis_server.rs`'s `fn router` (36 `.route(`), `src/wire/error.rs`'s `code_table()` (24), `tests/auth_transport_conformance.rs` (`TOTAL_ROWS`, `NON_EXEMPT_ROWS`, `ROUTER_ROUTE_CALLS`, `DISTINCT_PATHS`, `TWO_VERB_PATHS`), `tests/props_auth.rs` (`AUTH_EXECUTED_TOTAL` 267, `AUTH_CAP_TOTAL` 400, the seven `pinned_caps` at `:3807`), `src/ontology.rs` (`INIT_CONSTRAINTS` 7, `REGISTRY_SCHEMA_VERSION_CURRENT` 3, `RESERVED_ROUTE_COUNT` 22, `RESERVED_WIRE_CODE_COUNT` 22), `src/relate/store.rs` (`ANNOTATION_IDENTITY_COLUMNS` **10**, the registry load/write sites), `src/relate/mod.rs` (`init_schema`'s creation statement). |
| census **in this branch** | **nothing moves** — this branch is docs-only. |
| **census owed by the unit, if authorised** | at the post-import base: rows **46 ⇒ 47**; distinct paths **39 ⇒ 40**; live `router()` **40 ⇒ 41**; non-exempt AUTH **45 ⇒ 46**; AUTH executed **287 ⇒ 291**, caps held at **400**; **`registrySchemaVersion` 3 ⇒ 4** (the only pinned *value* that moves); `ANNOTATION_IDENTITY_COLUMNS` **10 ⇒ 11**; `INIT_CONSTRAINTS` **7** (**kept at 7 by `C-4`, decided 2026-12-23**); `RESERVED_ROUTE_COUNT` **22**, `RESERVED_WIRE_CODE_COUNT` **22**, §11 **24**, `StoreError` **24**, closed `kind` set **21**, `ENGINE_ENDPOINTS` **11**, `BATCH_METHODS` **8** — all **unmoved**. **The rulings moved none of these numbers** (the decision record at the top of this file). |

**One-sentence summary (the proposed contract).** The ontology registry stops being
*the store's* and becomes *each wiki's*: a per-wiki declaration record keyed by
`(wiki_id)` beside a store-level record that keeps only the record **format** and the
**migration log**; types, properties and constraints are keyed and hashed **with the
wiki term**; the annotation label and every compiled constraint name gain the same
wiki term, so a rule declared in one wiki can never judge another wiki's rows; the
per-wiki read is a **new appended route** `GET /wikis/:id/ontology` (row **47** at the
post-import base) that matches the engine's per-wiki read convention, while `GET /ontology`
keeps its path and becomes the **store-level** read (built-ins, format, a derived per-wiki
summary and a by-key `distinct` count); an existing store is **forked at open** in one
transaction from one global registry into N per-wiki registries — *copy every
declaration to every wiki*, so no old data becomes unreadable and no `should` rule loses
its type, with the resulting disclosure **priced as C-1** — and the fork is recorded as a
**`wikiScope`** migration under **`registrySchemaVersion` 3 → 4**; the export and the
import each gain the wiki's own **ontology definitions and its instances**, pinned by
**both** the committed change head and the per-wiki ontology version. **No new §11 code,
no new `StoreError` variant, no new `/changes` kind, and no new reserved entry.**

**The word, fixed once.** This is a **contract change with a migration**, not a
parameter. It moves a *key*, a *hash preimage*, a *compiled name*, an *annotation
label*, a *record format number*, a *route*, and *two landed decisions plus four of their
invariants and consumer obligations* — and it moves them for data that already exists. A
proposal that called this "just add a `wikiId`" would be the half-measure this document
exists to refuse (§1.4).

---

## 1. The problem

### 1.1 What exists today, measured at the base

**The registry is one record with one name and no wiki term.** It is the `:Meta` node
`{name:'ontology_registry'}` (`src/ontology.rs:31`), read by one query that matches on
`name` alone (`src/relate/store.rs:908-930`) and written by one statement that matches
on `name` alone (`src/relate/store.rs:1289-1330`). It carries `version`, `types`,
`properties`, `constraints`, `versions`, `migrations` and `registry_schema_version`.
The literal `REGISTRY_META_NAME` appears at **15** sites in `src/relate/store.rs` and
**one** more across `src/`, and the same `:Meta` label carries **three** other records —
`head` (`:4594`/`:4779`), `change_floor` (`:4607`) and the monotonic `id` counter
(`next_id_on`) — each keyed by `name` alone. `Meta` is therefore **the store-global
metadata pattern**, and the registry is **one of its four users**. (L-1: revision 1's
"seven other matches" was wrong; this is the count.)

**Every declaration path takes no wiki term.** `declare_ontology_type(entity, name)`
(`src/relate/store.rs:1467`), `declare_ontology_property(entity, type, name,
value_type, required, default)` (`:1680`), `declare_ontology_constraint(entity, type,
property, kind)` (`:1969`) — no `wiki_id` in any signature, no `wiki_id` in any stored
declaration, no `wiki_id` in any content hash (`src/ontology.rs:301`, `:905`, `:969`).
`src/relate/port.rs` exposes the same five surfaces unchanged (`:593`, `:607`, `:626`,
`:641`, `:655`).

**The read is store-wide.** `ontology_registry()` (`:1372`) takes no argument and
revalidates the whole store before serving; the handler is three lines
(`src/bin/gnosis_server.rs:120-122`). The body's `counts` are store totals
(`src/ontology.rs:359-395`), and `GET /engine/status`'s `ontology` key is the same
projection (`src/relate/store.rs:1435`).

**Annotations are keyed by graph identity only, with no wiki on the row.** The MERGE is
`(v:Ont_node_<Type> {doc_id: $doc, node_id: $node})` or
`(v:Ont_rel_<Type> {edge_key: $key})` (`src/relate/store.rs:3630-3700`); the stored
properties are `entity`, the identity terms and the declared property columns. There is
**no `wiki_id`** on an annotation row, and the read
(`list_ontology_instances(type_name, page, page_size, document_id?, node_id?)`,
`:3752-3759`) has **no wiki parameter** — the wiki is reachable only by joining
`(:Doc {doc_id, wiki_id})` (`:5080`).

**One table decides what an annotation row's columns may be.**
`ANNOTATION_IDENTITY_COLUMNS` (`store.rs:691-702`) is a `[&str; 10]` list — `entity`,
`doc_id`, `node_id`, `edge_key`, `src_doc`, `src_node`, `tgt_doc`, `tgt_node`, `kind`,
`relation_type` — and **both** the §6.4 boot validator and the M2 rename's stored-column
check consult it. A column not in it is "an undeclared column" for every row that carries
it. (B-2: this is why `wiki_id` cannot be added without moving the table.)

**Constraint names and labels are entity-scoped, not wiki-scoped.**
`constraint_name` is `ont_<entity>_<type>_<prop>_<kind>` (`src/ontology.rs:933-951`),
`annotation_label` is `Ont_<entity>_<type>` (`:1089-1096`), and **B1** (2026-12-18)
made both entity-scoped precisely because two *entities* sharing one physical label
let one declaration govern another's rows (§5.3's B1 amendment; the four-cell matrix
`node_only_unique_does_not_govern_relationship_instances`). The wiki dimension is the
same hazard at a different axis, and it has not been addressed.

**The format number is store-level, its migrations are store-level, and its kind set is
closed.** Three constants, one readable range `1..=3` (`src/ontology.rs:57`, `:63`, `:82`);
three migration kinds, `hardRemove` / `rename` / `labelScope`
(`src/ontology.rs:693-720`), deserialized through a **closed enum** by
`parse_registry_json_array::<OntologyMigrationRecord>(…)` **with `?`**
(`store.rs:985-990`) — so an unknown kind does not degrade, it **refuses the open**. One
open-time migration re-labels by the row's own `entity` discriminator (`store.rs:1035`),
and it is **gated on the recorded format being below `CURRENT`** (`store.rs:876`).

**`init_schema` creates the registry record at the current format, with the declaration
fields and no layout.** `MERGE (m:Meta {name:'ontology_registry'}) ON CREATE SET m.version
= 0, m.registry_schema_version = CURRENT, m.types = '[]', m.properties = '[]',
m.constraints = '[]', m.versions = '[]', m.migrations = '[]'` (`src/relate/mod.rs:240-272`)
— idempotent, `ON CREATE`-only, run at every open. (B-1: this statement *is* the fresh
store's state, and revision 1's state machine did not admit it.)

**`should`-have rules are per-wiki records that resolve against the store-wide
registry.** A rule is `(wikiId, ruleKey)` and never crosses a wiki
(`gnosis.md:4.9.2`; `engine-wire-contract.md` §14.11 clause 2). But `appliesTo.type`
is resolved against `ShouldRegistry.node_types`, built from the **store-level**
snapshot `ontology_types()` (`src/relate/store.rs:12342-12360`;
`src/relate/should.rs:419-428`), so a rule declared in wiki A today enumerates a type
that only wiki B's authors ever use — and the incomplete view's `typeResolvable`
(§14.11.1 clause 2) is computed against that same store-wide list.

**The export and the import were designed on the store-global assumption, in terms.**
`WX-6` says it outright: *"the registry's scope is a finding, not a preference:
`declare_ontology_type`/`_property`/`_constraint` are keyed by `(entity, type, …)` with
**no wiki term** … so there is **no 'this wiki's ontology'** — a per-wiki subset would
have to be invented, and inventing it is how a second source of truth starts."*
`D-EX-5` ruled the artifact carries **counts only**, because the body is a **cross-wiki
disclosure** (F-5). `D-EX-6` ruled **instances out**, because the only accessor is
"type-scoped, document-filtered and **wiki-blind**" (F-6). `WI-9` then refused to write
the registry at all on import, because a declaration would *"mutate **other wikis'**
vocabulary"* (WX-6(e)). **All three of those grounds are the store-global registry.**
Remove it and the grounds go with it — which is why this proposal reopens those
decisions **and names the invariants and consumer obligations they carried** (§5.7).

### 1.2 What the ruling changes, stated as a delta

| surface | today (Q2, in force) | under the ruling |
| --- | --- | --- |
| registry record | one `:Meta{name:'ontology_registry'}` | one per wiki, `:Meta{name:'ontology_registry_wiki', wiki_id}` + one store-level format record |
| type / property / constraint key | `(entity, name)`, `(entity, type, name)`, `(entity, type, property, kind)` | each gains the wiki term as its first term |
| content hash preimage | the natural key | the natural key **with** the wiki term — **every stored hash is rewritten at fork** |
| compiled constraint name | `ont_<entity>_<type>_<prop>_<kind>` | `ont_<entity>_<w>_<type>_<prop>_<kind>` |
| annotation label | `Ont_<entity>_<type>` | `Ont_<entity>_<w>_<type>` |
| annotation row | identity terms + declared columns (**10** identity columns) | + `wiki_id` (**11** identity columns) |
| `GET /ontology` | the store's registry | the store-level view (built-ins, format, per-wiki summary, by-key `distinct`) |
| per-wiki read | none | `GET /wikis/:id/ontology` (**row 47**) |
| instance read | type-scoped, wiki-blind | **required `wikiId`** argument |
| declaration args | `{entity, name}` | `{wikiId, entity, name}` (`wikiId` required) |
| instance args | `{entity, type, documentId, nodeId?, edgeKey?, properties}` | unchanged — **the wiki is derived**, never an argument |
| `should` `appliesTo.type` | resolves against the store registry | resolves against **the rule's own wiki**; `typeResolvable` is per-wiki |
| record format | `registrySchemaVersion` 3, range `1..=3` | **4**, range `1..=4`, one new migration kind `wikiScope` |
| export | store-scoped counts only (`D-EX-5`), instances out (`D-EX-6`) | the wiki's **definitions + its instances**, pinned by the head **and** the per-wiki version |
| import | writes no ontology (`WI-9`) | restores the wiki's definitions + annotations, as a **projection** |

### 1.3 The structural readings that decide the design

These are readings of the landed tree, not preferences; each one removes an option a
plausible design would have taken.

1. **`Meta` has no uniqueness constraint, and adding one is a *priced choice*, not a
   forbidden one.** `INIT_CONSTRAINTS` is exactly **7** and
   `ontology-surface-spec.md` §1.6 forbids **changing** the seven — it permits adding
   **beside** them, and `INIT_CONSTRAINTS` is the one table `init_schema` compiles from
   (`src/ontology.rs:112-122`, `src/relate/mod.rs:240-245`). An eighth entry
   (`UNIQUE` on the registry's `(name, wiki_id)`) is therefore **legal**; whether to
   take it is **C-4**, priced (the reserved table 7 ⇒ 8, `reserved_set_matches_the_tree`,
   the `§1.4` prose table, the §5.5 reserved list). **The guarantee this proposal relies
   on without it** is the real one: every registry write is serialized by
   `ontology_lock`, is a `MERGE` on the identity pair, and the durable path is relate's
   **single-writer lease** — so a second record for one wiki can only come from a
   hand-edited store, which §6.4's duplicate detection reports (`valid:false`). That is a
   stated residual (§8, R-OW-4), not an oversight, and it is not an appeal to §1.6.
2. **`WikiId` is a free-form string.** `pub struct WikiId(pub String)`
   (`src/store/mod.rs:56`) with no charset rule at this layer. A wiki term
   interpolated into a *label* or a *constraint name* is therefore **not safe as
   written**, and `compile_constraint_cypher` interpolates the label raw after
   validating only the type name (`src/ontology.rs:993-1016`). The wiki term must be a
   **normalised, validated term**, never the raw id (§3, OW-5).
3. **The in-memory registry is a store-global snapshot, held under locks.**
   `ontology_types`/`ontology_properties`/`ontology_constraints` are
   `Mutex<Vec<…>>` (`src/relate/store.rs:4512-4525`), so a per-wiki registry is a
   **map keyed by wiki** (or a lazy load per wiki) — not a second store. The status
   projection, the `should` registry and the boot validator all read that snapshot, so
   every one of them gains a wiki term (§3, OW-10/OW-13; §7).
4. **The version log's `contentHash` is part of the served declaration, and the
   idempotency branch compares it.** §3.4's rule is *same key + same hash ⇒
   `applied:false`; same key + different hash ⇒ `409`*. A wiki term in the preimage
   changes every stored hash, so **without a hash rewrite at fork, every redeclaration
   of an existing type would be a `409`** — a fork that silently breaks the whole
   declaration surface. This is the single sharpest second-order break in the design
   and it is why OW-3/OW-16 exist (§3, §5).
5. **The migration log's `kind` vocabulary is closed *and failing closed*.** The three
   variants (`src/ontology.rs:693-720`) are deserialized **with `?`**
   (`store.rs:985-990`), so an unknown token refuses the **open**. A fork is therefore a
   fourth `kind` — which is a **record-format change** (format **4**, §5.1) **and** the
   reason a pre-4 binary cannot read a forked store (§5.5, H-5).
6. **`GET /ontology`'s body is consumed by the shell and pinned by goldens.** The
   camelCase body is asserted in `tests/ontology_wire_conformance.rs`, the status key in
   `tests/wire_conformance.rs`, and the counts in
   `tests/blind_ontology_facts_greens.rs`. A per-wiki body served from the same path
   would change the meaning of every one of those keys; a **new path** changes none of
   them (§3, OW-7).
7. **Every per-wiki read in this engine is path-scoped.** `GET /wikis/:id/facts`,
   `GET /wikis/:id/rules`, `GET /wikis/:id/waivers`, `GET /wikis/:id/incomplete`,
   `POST /wikis/:id/import` — the path segment *is* the wiki, and §14.11 clause 7's
   precedent ("`args.wikiId` is authoritative and the path `:id` is decorative") exists
   because the write family needed both. A `?wikiId=` query on a store-level path would
   be the only wiki term in the engine that a caller can omit (§3, OW-7) — **unless it is
   required**, which is the shape OW-9 takes for the instance read (C-2).
8. **The export's item stream is open by `kind`, and the import skips unknown kinds.**
   `WX-5` (T-EX-18) and `S-WI-5` make a new item family **additive by construction**, so
   the ontology item kind this proposal adds is non-breaking to both halves — the one
   place where reopening `D-EX-5`/`D-EX-6` costs no compatibility (§3, OW-14/OW-15).
9. **There is no declaration cap.** The registry bounds its **logs** at 256 entries
   (`MAX_VERSION_ENTRIES`, enforced by `bound_log`, `store.rs:691-703`), and bounds
   nothing else: a wiki may declare unbounded types, properties and constraints today.
   Any "small number" in a migration story is therefore an assumption, not a bound
   (M-10; R-OW-6).
10. **There is no non-mutating validity read.** `ontology_registry()` revalidates and
    **clears** the dirty flag (`store.rs:1372-1376`); the cached `errors` live in
    `ontology_errors`. An artifact that must carry `valid`/`errors` therefore needs a
    read that computes without clearing (H-9, OW-14).

### 1.4 Why "just add a `wikiId`" is not the proposal

Three cheap readings were considered and refused, each because it leaves a *measured*
defect standing:

- **A `wikiId` argument on the declarations, everything else untouched.** The
  declarations become per-wiki; the **physical** artefacts (label, constraint name,
  compiled rule) stay store-global. Then wiki A's `Person.email exists` compiles
  `IS NOT NULL` onto the label that wiki B's `Person` rows also carry, and every one of
  B's rows is refused at write time — **the M1 defect, at the new axis**, and the same
  reasoning that forced **B1**. Half-scoping a registry into a shared physical schema is
  a correctness bug, not a staging choice.
- **A store-global index record listing per-wiki registries.** It is a *second* stored
  place where "which wikis have an ontology" lives. Either it is authoritative — then
  the per-wiki records are not — or it is derived and must be rebuildable, which nobody
  rebuilds until it drifts (a deleted document, a hard-removed type, a fork that
  crashed). §4.2.7.2's single-source rule (`gnosis.md`) refuses it, and `WX-6` already
  named this exact trap: *"inventing it is how a second source of truth starts."*
- **Per-wiki records under the same `{name:'ontology_registry'}` with no name change.**
  Every existing `MATCH (m:Meta {name:'ontology_registry'})` in `src/` and in the tests
  becomes **ambiguous** — `r.rows.first()` picks an arbitrary wiki — and an older
  binary opening a forked store would read one wiki's declarations as if they were the
  store's. A record whose *identity* changed must not keep the identity's spelling
  (§5.4, the downgrade rule).

---

## 2. Goal, non-goals, and what does not change

### 2.1 Goal

Give each wiki **its own ontology**: its own types, properties and constraints; its own
version and version log; its own tombstone and migration history; its own enforcement,
which cannot judge a sibling's rows; and its own artifact (definitions **and**
annotations) that a per-wiki export can carry and a per-wiki import can restore — while
the reserved graph model, the seven init-time constraints, the §11 code table, the
`/changes` kind set and the whole existing document/fact surface stay **byte-identical**.

### 2.2 Non-goals

- **No `Node.ontology_type`, no `NodeKind::Custom`, no open `kind`.** Option B and
  Option A of `ontology-surface-spec.md` §2.1/§2.2 stay rejected; the annotation layer
  is the carrier, unchanged (`§2.3`).
- **No per-wiki *graph* model.** Node/edge kinds, the field set and the seven
  constraints are store-global and stay so (`ontology-surface-spec.md` §1.1–§1.6).
- **No cross-wiki type inheritance, no type aliasing, no "shared" or "global" type
  layer.** A type declared in two wikis is **two declarations** that happen to share a
  name; nothing links them, and no path makes one a parent of the other. (What the fork
  *copies* is a snapshot, not a link — and its disclosure cost is **C-1**.)
- **No new §11 code, `StoreError` variant, `/changes` kind, `ENGINE_ENDPOINTS` row or
  batch method.** Every refusal below is an existing class (§6.3).
- **No `unfork` (re-globalising) migration in v1**, and no attempt to make an **older
  binary** read a forked store (§5.5).
- **No engine interpretation of a consumer `schemaId`**, and no joining of the settings
  namespace to the ontology namespace (§3, OW-17).
- **No change to `provident-graph/1`.** The document body carries no ontology type
  (`ontology-surface-spec.md` §4.5, Q6), so the push contract does not move.

### 2.3 What stays store-global, and what explicitly does not change

**Stays store-global (and is *not* re-scoped by this proposal):**

| stays store-global | why | evidence |
| --- | --- | --- |
| the **4 node kinds / 9 edge kinds / the field set** | the graph model is closed and FROZEN; a wiki does not get its own graph | `store/mod.rs:100-186`; `gnosis.md:4.2.1–4.2.4`; `ontology-surface-spec.md` §1.1–§1.3, §1.6 |
| the **seven init-time constraints** and the two indexes | physical schema, one per store; unchanged in count and name (an eighth is **C-4**) | `relate/mod.rs:240-245`; `src/ontology.rs:112-122`, `:261` |
| the **reserved-name set** (kinds, tokens, labels, indexes, constraints) | a declaration in *any* wiki collides with a reserved name the same way | `src/ontology.rs:248-299`; `ontology-surface-spec.md` §3.5 |
| the **derived indexes** — `node_text`, `node_vec`, the lexical sidecar | derived, rebuildable, never authoritative; a per-wiki index would be a second source of truth | `gnosis.md:4.2.7.2`; `relate-cutover-spec.md` D-3 |
| the **constraint compiler** | one code path, one DDL site, one drop statement; only the **name** gains a term | `src/ontology.rs:993-1016`; `store.rs` `drop_compiled_constraint` (the one `DROP`) |
| the **annotation label namespace** | one relate schema; labels are store-global names even when a segment names a wiki | §3, OW-5 |
| the **wire surface** — routes, codes, envelopes, `resultVersion`, the refusal nesting | no new code, no new kind, no new envelope | §6 of this record |
| the **`/changes` feed**, cursors, retention, `commitToken` | a declaration **and an annotation write** still emit no feed row (`ontology-surface-spec.md` §3.4), so the kind set stays 21 | `engine-wire-contract.md` §14.7 clause 5; `blind_should_have_rules_greens.rs:55` |
| the **`GET /engine/status` single-key projection shape** | one key, one shape; its *values* become per-wiki sums + a per-wiki array (OW-13) | `ontology-surface-spec.md` §6.5; `engine-wire-contract.md` §14.7 clause 3 |
| **auth** — transport-only, `caller` a presence check | unchanged; which caller may declare into which wiki is the shell's | `ontology-surface-spec.md` §3.3; `engine-transport-auth-spec.md` |

**Explicitly does not change:** every document/fact/rule/waiver route and body; the
seven reserved constraints; `INIT_CONSTRAINTS`' length (7, unless `C-4(b)`);
`RESERVED_ROUTE_COUNT` (22) and `RESERVED_WIRE_CODE_COUNT` (22); the §11 table (24) and
`StoreError` (24); the closed `/changes` `kind` set (21); `ENGINE_ENDPOINTS` (11);
`BATCH_METHODS` (8); the durable store's on-disk format; `provident-graph/1`; and every
existing golden **except** the sites this proposal names by path (§7.2).

---

## 3. Clauses

Seventeen clauses. Each is a single contract sentence with its refusals, its home and
its cell. **`OW-` ids are new and are permanent**; none renumbers an
`O`/`M`/`A1`/`B1`/`SH`/`WX`/`WI`/`C` id.

**Numbering convention, because two records number their clauses independently.** A bare
`§n.m` in this document is **this record's own section** (§1–§12 as printed). A clause of
another record is **always named with its file**, e.g. `ontology-surface-spec.md` §6.4
(the boot validation this proposal scopes per wiki), `gnosis.md` §4.2.8,
`engine-wire-contract.md` §14.11. The one exception is the `*Home:*` lines of the clauses
below, which name the contract they amend by record; where a `Home:` line gives a bare
number it is that record's clause, and the record is the one the clause amends
(`ontology-surface-spec.md` for every `§3.x`/`§5.x`/`§6.x` there).

### OW-1 — A registry is a wiki's, and it is identified by its wiki

There is **exactly one** registry record per wiki, and its identity is the **pair**
`(name, wiki_id)` on the `:Meta` label:

```
(:Meta { name: 'ontology_registry_wiki', wiki_id: '<wikiId>' })
```

- **`name` is a new literal** (`ontology_registry_wiki`), never the old
  `ontology_registry` — see OW-16/§5.4 for why the spelling must move with the
  identity.
- **The record is created lazily** by the first declaration into that wiki, and by the
  fork migration (§5) for every wiki that exists at fork time. A wiki with no record
  reads an **empty registry at the store's format**, exactly as a fresh store reads
  `version:0` today — absence is not an error and is not a `404`.
- **The record carries no format and no migration log.** Its field set is `version`,
  `types`, `properties`, `constraints`, `versions` — **five** fields, not the landed
  seven: `registry_schema_version` and `migrations` live **once**, on the store-level
  record (OW-2), which is **authoritative** (M-1). If a future field duplicates one of
  them, the store-level record wins and the open **equality-checks** the copy.
- **Uniqueness** is the pair, enforced by `MERGE (m:Meta {name:$name, wiki_id:$wiki})`
  inside the declaration transaction under `ontology_lock`, on a store whose durable
  path is relate's single-writer lease. A native `UNIQUE` would be an **eighth**
  `INIT_CONSTRAINTS` entry — legal, priced, and **C-4**; it is **not** forbidden by
  `ontology-surface-spec.md` §1.6, which forbids *changing* the seven, not adding
  beside them (M-2). A store found holding **two records for one wiki** is the
  `ontology-surface-spec.md` §6.4 data inconsistency (`valid:false` for that wiki, the
  error naming the wiki), never a silent pick.
- **The wiki must exist** (a `:Wiki` row) for a declaration to land; an unknown
  `wikiId` is **404 `wiki_not_found`** (the landed row — `ontology-surface-spec.md`
  §3.6 adds no code).
- **No record is ever copied between wikis by a declaration.** Two wikis holding the
  same type name hold **two declarations**; nothing links them, no path reads one
  through the other, and a change in one is invisible to the other.

*Home:* this clause; `store.rs:908-930`, `:1289-1330`; `ontology-surface-spec.md`
§1.4/§1.6. *Cells:* T-OW-1, T-OW-2, T-OW-3.

### OW-2 — The store-level record keeps the format and the migration log, and nothing else

The store keeps **one** store-global record under the **unchanged** literal `name:
'ontology_registry'`:

```
(:Meta { name: 'ontology_registry',
         registry_schema_version: <u32>,
         layout: 'per-wiki',
         migrations: '<json>' })
```

- **It holds no `types`, no `properties`, no `constraints`, no `versions`, and no
  `version`.** Those live only in the per-wiki records (OW-1). The `version` field is
  deleted rather than zeroed, so a reader cannot mistake a store-level `version:0` for
  "an empty ontology".
- **`registry_schema_version` is a format number, not a content version.** It describes
  the *shape* every per-wiki record carries and the *physical scheme* the whole graph
  carries (labels, compiled names); those are store-global artefacts, so their format is
  store-global (§5.1). **There is one number, not N.**
- **`migrations` is the store-level migration log** — the landed
  `{kind, at, version, schemaVersionFrom, schemaVersionTo, …}` shape
  (`src/ontology.rs:822-840`) — because every migration this proposal adds or re-scopes
  (`wikiScope`, and the per-wiki `hardRemove`/`rename`) is a **store-level physical
  event** even when it is scoped to one wiki. A per-wiki *history* is expressed by the
  record's `wikiId`, not by a second log (M-1): the **log stays single and ordered**,
  because a total order over physical events is what makes a reopen reconstructible.
- **The three states of this record, exactly — the state machine B-1 was missing:**

  | state | `registry_schema_version` | `layout` | declaration fields | per-wiki records | verdict |
  | --- | --- | --- | --- | --- | --- |
  | **fresh** (created by this build) | **4** | **`'per-wiki'`** | **absent** | none | **valid — and NOT a fork candidate** |
  | **pre-fork** (any store written by an older build) | 1, 2 or 3 | absent | present (possibly `'[]'`) | none | **fork at open (§5.2)** |
  | **forked** | 4 | `'per-wiki'` | absent | some | **valid** |
  | **half-forked / contradictory** | any | any | present **with** per-wiki records, or 4 with no `layout`, or an unknown `layout` | — | **corruption — the open refuses** (§5.4) |

  The creation row is **new in revision 2** and is written by `init_schema` (§4.1): it
  removes the five declaration keys from the `ON CREATE SET` and adds `layout`, so a
  store this build creates is born in the *fresh* state and never enters the fork.

*Home:* this clause; `ontology-surface-spec.md` §6.1/§6.3; `relate/mod.rs:240-272`.
*Cells:* T-OW-4, T-OW-5, T-OW-41.

### OW-3 — A type is identified by `(wiki, entity, name)`, and its hash carries the wiki

- **Natural key:** `(wiki, entity, name)`, where `entity` stays the wire token
  `node`/`relationship` (`ontology-surface-spec.md` §3.4). A name that exists in two
  wikis is **two declarations**; a name that exists twice in one wiki for one entity is
  the landed `409 conflict`.
- **Content hash preimage:** `wikiId \x1f entity \x1f name` — the landed
  `type_content_hash(entity, name)` (`src/ontology.rs:301-305`) gains the wiki term as
  its **first** term, and the separator stays a byte that cannot occur in a wiki id
  **as written today** (`\x1f`; a wiki id is a `String` and is *not* charset-validated at
  this layer — the hash is a hex digest and never a filename, so a separator collision
  is a *hash-collision* question, not an injection one; it is stated, not papered over).
- **`type_content_hash` changes signature** to `type_content_hash(wiki_id, entity,
  name)`. **Every stored `contentHash` is rewritten by the fork migration** (§5.2),
  because a stale preimage would turn every redeclaration of an existing type into the
  `409` branch (§1.3 item 4). The migration record carries
  `hashes:{from:'legacy', rewritten:<n>}` so the rewrite is visible.
- **Idempotency is per wiki:** same `(wiki, entity, name)` + same hash ⇒ `200
  applied:false`; same key + different hash ⇒ `409 conflict`. **Reachable in v2 by
  construction:** two wikis may now hold the same `(entity, name)` with **different**
  property sets — that is the point of the ruling — and neither is a conflict for the
  other.
- **Tombstoning is per wiki:** `deprecated:true` in wiki A refuses new *A* instances and
  leaves A's existing instances readable; **B is untouched**, including B's ability to
  declare new instances of the same name.

*Home:* this clause; §3.4; §6.2 (a redefine is a new name). *Cells:* T-OW-2, T-OW-6,
T-OW-7.

### OW-4 — A property is identified by `(wiki, entity, type, name)`

- The landed natural key `(entity, type, name)` (`§4.6`, `§3.4`) gains the wiki term
  first: **`(wiki, entity, type, name)`**. `property_content_hash` (`src/ontology.rs:
  905-928`) gains `wiki_id` as its first preimage term, with the same rewrite-at-fork
  rule (§5.2).
- **The same property name may carry different value types in two wikis** — for the
  same type name. That is the case this ruling creates and the case the store-global
  model could not express: `Person.email : string` in A, `Person.email : int` in B, two
  declarations, two labels, two native schemas (OW-5).
- **Per-type only, never per-wiki-global** (`Q3` stays: no "declared for all types"
  layer). A wiki is not a scope above the type; it is a scope *around* it.
- **Required/default semantics are per declaration** and therefore per wiki: the
  `required:true` validate-first gate (`§4.3`, A2-R1a) counts existing instances
  **of that wiki** — a sibling's instances are not candidates and cannot refuse a
  declaration they do not belong to.

*Home:* this clause; `ontology-surface-spec.md` §4.1–§4.6. *Cells:* T-OW-8, T-OW-9.

### OW-5 — A constraint is identified by `(wiki, entity, type, property, kind)`; its name and its label carry a wiki term

- **Natural key:** `(wiki, entity, type, property, kind)`; `constraint_content_hash`
  (`src/ontology.rs:969-991`) gains `wiki_id` first.
- **Compiled label:** `Ont_<entity>_<w>_<type>` — the landed B1 label plus the wiki
  term. **Compiled name:** `ont_<entity>_<w>_<type>_<property>_<kind>`. `<w>` is the
  **normalised wiki term** below, never the raw id (§1.3 item 2).
- **The wiki term `<w>` is derived, validated and collision-checked:**
  1. `w = wiki_id` lower-cased if it matches `^[a-z0-9]+(_[a-z0-9]+)*$`;
  2. otherwise `w` is `wiki_id` lower-cased with every byte outside `[a-z0-9]` replaced
     by `_`, then any run of `_` collapsed, then leading/trailing `_` trimmed;
  3. a `w` of length 0, or one whose normalisation **collides with another live wiki's
     `w`**, is a **400 `validation_error` naming both wikis** at declaration time (and
     the migration refuses the open if a fork would produce such a pair — §5.4).
  The term is **served**: `GET /wikis/:id/ontology` carries `wikiTerm`, so a consumer
  can compute the label and the constraint name without re-deriving the rule.
- **The label and the name are store-global *names* with a wiki segment.** There is no
  per-wiki label space in relate; the segment is what separates them, exactly as the
  `entity` segment separates the two entities today (B1).
- **Why the label must move, stated as the reason the decision cannot be split:** a
  compiled `exists`/`key` is `REQUIRE v.<p> IS NOT NULL` on the label. On a **shared**
  label, wiki A's `exists` refuses **every** B row lacking `p` — at write time, with a
  `400` naming a property B never declared. `unique` alone is arguably tolerable (a
  missing property is not a duplicate), but a scheme whose correctness depends on
  which *kind* was declared is the M1 defect wearing a different hat. **Either the
  label carries the wiki dimension or the constraint is not per-wiki** — there is no
  third option that is safe, and this clause takes the first.
- **The compiler does not move.** One `compile_constraint_cypher`
  (`src/ontology.rs:993-1016`), one `DROP CONSTRAINT … IF EXISTS` site, one
  `IF NOT EXISTS` equivalence short-circuit; only the interpolated name and label gain
  a segment, and both segments are built from validated terms.
- **The pre-write duplicate check moves with the label.** `assign_ontology_instance`'s
  duplicate scan builds its predicate from `(entity, type)` (`store.rs:4100-4140`); it
  must add the wiki term, or two wikis' rows are checked against each other (the same
  class as B-2, in a query rather than a column table).
- **Legacy forms recognised by the migration and by the declaration path:**
  `ont_<type>_<prop>_<kind>` (pre-A1), `ont_<entity>_<type>_<prop>_<kind>` (A1),
  `Ont_<type>` (pre-B1), `Ont_<entity>_<type>` (B1). `parse_annotation_label`
  (`src/ontology.rs:1107-1121`) gains the wiki segment and returns
  `(entity, Option<term>, type)`; a legacy label returns `None` for the term.
- **Drop, rename and hard remove are per wiki** (OW-11) and **only** touch the wiki's
  own label. A sibling's same-named type keeps its native backstop — the M2 survivor
  property, now per wiki.
- **`INIT_CONSTRAINTS` stays 7** unless **C-4(b)** adds the registry's own unique
  constraint; no ontology declaration may ever target the reserved seven, and the seven
  remain undroppable by any ontology path (`ontology-surface-spec.md` §5.5).

*Home:* this clause; `ontology-surface-spec.md` §5.1–§5.6, A1/B1. *Cells:* T-OW-10,
T-OW-11, T-OW-12, T-OW-18.

### OW-6 — An annotation row carries its wiki, and a cross-wiki annotation cannot be expressed

- **The annotation row gains `wiki_id`, and the identity-column table grows with it.**
  The MERGE becomes
  `(v:Ont_<entity>_<w>_<type> {wiki_id:$wiki, doc_id:$doc, node_id:$node})` (nodes) or
  `{wiki_id:$wiki, edge_key:$key}` (edges). **`ANNOTATION_IDENTITY_COLUMNS` goes
  `[&str; 10] ⇒ [&str; 11]`** (`store.rs:691-702`), and **both** sweeps move with it:
  the §6.4 boot validator (which would otherwise call the column an *undeclared*
  property on every row and serve `valid:false` for every wiki) and the M2 rename's
  stored-column check (which would otherwise refuse the move). This is the **B-2** fix
  and it is a contract obligation, not a code detail: the two sweeps read **one** table
  precisely so a new identity column cannot be added to one and forgotten by the other.
- **The wiki is derived, never an argument** (OW-9): for a node annotation it is the
  wiki of the document that holds the node; for a relationship annotation it is the
  wiki of the **source** document. A document in another wiki ⇒ the type is looked up in
  *that* wiki's registry, and the annotation lands there.
- **A cross-wiki node annotation is therefore not expressible, by construction.** The
  instance route takes `documentId`; a document belongs to exactly one wiki
  (`:Doc {doc_id, wiki_id}`, `store.rs:5080`); there is no argument by which a caller
  could name a different wiki. **State the refusal that would otherwise be needed and is
  not:** there is no "wiki A annotates a node in wiki B" request to refuse, because no
  such request shape exists. The rule is *the document decides*, and the claim pattern
  is the one `engine-wire-contract.md` §14.8 clause 1's **B2** marker already pinned for
  facts ("the home `documentId` … must belong to `wikiId`; a foreign-wiki home is 400")
  — applied here as an *identity* rather than a refusal.
- **A `Crosslink` edge (cross-wiki by definition) is annotated from its source wiki.**
  Its target document's wiki is **not** required to hold the type; the annotation is a
  claim made by the source wiki about its own edge. The alternative (refuse a crosslink
  annotation whose target wiki lacks the type) is priced and refused in **C-2**'s
  neighbour: it would make the engine require that two wikis agree, which is the
  coupling the ruling removes.
- **Annotation writes emit no `:Change` row and move no head.** That is the landed
  behaviour (`ontology-surface-spec.md` §3.4) and it **stays** — which is why the
  export's pin must include the per-wiki ontology version (OW-14, H-2). The alternative
  (a 22nd `kind`) is priced there.
- **Validity is per wiki.** Every §6.4 finding (an undeclared column, a missing required
  property, a tombstoned type with new instances, an orphan identity, two records for one
  wiki) is reported **against that wiki**: `GET /wikis/:id/ontology` serves `valid:false`
  and `errors` for the wiki, and the store-level read serves the conjunction (OW-13).
  **A sibling's defect never reddens a healthy wiki's write path** — the store-global
  lock (an invalid registry refuses *all* instance writes, `503 engine_unavailable`)
  becomes per-wiki: only the offending wiki's instance writes refuse.

*Home:* this clause; `ontology-surface-spec.md` §6.4; A2-R1b; `store.rs:691-702`,
`:4100-4140`. *Cells:* T-OW-13, T-OW-14, T-OW-15, T-OW-48.

### OW-7 — Two reads: `GET /wikis/:id/ontology` is the wiki's, `GET /ontology` is the store's

- **New route, appended after the import's row 46 — row 47 at the post-import base:**
  `GET /wikis/:id/ontology`, GET-only, one distinct handler
  (`wiki_ontology_read_handler`), plain JSON (`application/json` exactly), **no body,
  no envelope, no cursor**, path `:id` authoritative (the `GET /documents/:id`
  precedent). It serves **the wiki's registry body**, which is the landed body shape
  with the wiki term added:

  ```json
  {
    "wikiId": "wiki-1",
    "wikiTerm": "wiki_1",
    "version": 3,
    "registrySchemaVersion": 4,
    "valid": true,
    "errors": [],
    "builtins": { "nodeKinds": [...4], "edgeKinds": [...9], "constraints": [...7] },
    "nodeTypes": [], "relationshipTypes": [], "properties": [], "constraints": [],
    "counts": { "nodeTypes": 0, "relationshipTypes": 0, "properties": 0, "constraints": 0 },
    "versions": []
  }
  ```

  `builtins` is served here **unchanged** (the seven and the 4/9 tokens are store-global
  and every wiki sees the same list) because the declaration grammar still refuses a
  reserved name in any wiki (`ontology-surface-spec.md` §3.5).
- **`GET /ontology` keeps its path, its method, its handler name and its key set**, and
  its meaning generalises from "the store's registry" to "the store's registries": every
  existing key keeps its type and its reading, with the values **summed over the wiki
  records** (`counts` = the **number of declaration copies**, `version` = the highest
  per-wiki `version`, `valid` = the conjunction), `builtins` unchanged, and **two new
  keys**:

  ```json
  "distinct": { "nodeTypes": 2, "relationshipTypes": 1, "properties": 5, "constraints": 2 },
  "wikis": [ { "wikiId": "wiki-1", "version": 3, "valid": true, "term": "wiki_1",
               "counts": { "nodeTypes": 2, "relationshipTypes": 1,
                           "properties": 5, "constraints": 2 } } ]
  ```

  **`counts` counts copies, not names** (M-4): after copy-all, one type declared in one
  wiki is present in N, so a store-wide `counts.nodeTypes` of 3 on a 3-wiki store can
  mean **one** distinct type. `distinct` is the **by-key** count (deduplicated on
  `(entity, name)` and so on), which is the number a reader expects; both are **derived
  per read** from the per-wiki records and **neither is stored**. The shape is **C-6**
  (copies + distinct, recommended; copies only, priced).
- **`wikis[]`** is one scan of the `ontology_registry_wiki` label, ordered `wikiId`
  ascending; it carries **no** declaration names, only counts and the term.
- **`registrySchemaVersion` appears once per body and is the same number everywhere**
  (OW-2): the store-level format. A wiki body does not invent a per-wiki format.
- **No `?wikiId=`.** The wiki is a routing input on the per-wiki route and is **not** a
  parameter that can be omitted on the store-level one. A stray `wikiId` query param on
  `GET /ontology` is **ignored** like any unknown param (the U4 rule) — it does **not**
  filter, because a filter that looks like a scope is how a caller comes to believe the
  store-level read is a wiki read. (The **instance** read is the deliberate exception
  where a wiki term is a *required argument* and not a filter — OW-9, C-2.)
- **The declaration routes gain no path segment.** `POST /ontology/types`,
  `/properties`, `/constraints` keep their paths and methods; the wiki is an **argument**
  (OW-8). This is the census-cheap half of the design and it is deliberate: three new
  per-wiki *write* paths would add three rows for no contract benefit, because the
  declaration body already has to name the wiki and `args.wikiId`-authoritative is the
  landed family convention (`engine-wire-contract.md` §14.11 clause 7).

*Home:* this clause; `engine-wire-contract.md` §14.7 clause 1;
`ontology-surface-spec.md` §3.1. *Cells:* T-OW-16, T-OW-17. (T-OW-19 is §7.1's
reservation cell, not a route cell.)

### OW-8 — A declaration names its wiki; an absent or unknown wiki is refused

- `payload.args` for the three declaration methods gains a **required** `wikiId`:

  ```
  { "entity":"node"|"relationship", "wikiId":"wiki-1", "name":"Person" }
  { … , "type":"Person", "name":"email", "valueType":"string", "required":true, "default":null }
  { … , "type":"Person", "property":"email", "kind":"unique" }
  ```

- **Absent `wikiId`, a non-string, or an empty string ⇒ 400 `validation_error` naming
  `wikiId`.** The envelope decodes; the *arg* is what is refused, so the refusal is the
  family's `payload.error` nesting (`engine-wire-contract.md` §14.11 clause 7), not a
  transport `invalid_envelope`.
- **An unknown wiki ⇒ 404 `wiki_not_found`** (the landed row; `ontology-surface-spec.md`
  §3.6 adds no code).
- **A reserved name is refused exactly as today**, in every wiki: the reservation is
  store-global (OW-1's last bullet, §2.3), and a wiki does **not** get to shadow a
  reserved token.
- **`caller` stays required and un-compared**; **`authorship` stays optional** (`Q5`
  unchanged). Adding a wiki term does not touch the authority boundary
  (`ontology-surface-spec.md` §3.3).
- **The response body is unchanged in shape**: the F2 envelope, `resultVersion:2`, a
  decimal `commitToken`, and the declaration view — which now also echoes `wikiId`.
  The token is the relate commit bookmark (the landed behaviour; the `SHOULD-P1`
  two-value-spaces defect is not this proposal's to fix).
- **Idempotency, conflict and the `409` are per `(wiki, …)`** (OW-3/OW-4/OW-5). The
  **pure** no-op — same key, same content, **and nothing to clear** — keeps the landed
  token-less, version-free **read** envelope (`ontology-surface-spec.md` §3.4's
  *"identical redeclaration is the read-only no-op"*); it carries **no `applied` key**,
  because the ontology family's no-op is the *read* shape and not the settings family's
  `applied:false`.
  > **ERRATA 2026-12-24 — the pure no-op's envelope.** The clause's "no `applied` key"
  > is corrected to **`applied:false`**. The landed `encode_ontology_noop` (pinned by
  > `ontology_live` and `ontology_wire_conformance`) already emits `applied:false`,
  > exactly as the settings family's no-op does; removing it would break those landed
  > goldens for no consumer benefit, and the two arms remain distinguished by the
  > **token's presence** (no token ⇒ nothing written; token ⇒ something was). The
  > no-op stays token-less and version-free.
- **The provenance write is the second arm (N-1, revision 3).** A declare that would be
  that same no-op **but finds `forked:true`** **is a write** (OW-16): it clears the flag,
  commits, and returns the **mutating** envelope (`resultVersion:2`) with a
  `commitToken`, **`applied:true`** and **`derived:{unchanged:true}`** — `applied:true`
  because a write happened, `unchanged:true` because the *derived content* (hash,
  `version`, log) did not change. The two arms are distinguishable by the **token's
  presence**, which is what a consumer keys on: no token ⇒ nothing was written; token ⇒
  something was.

*Home:* this clause; `ontology-surface-spec.md` §3.5; `engine-wire-contract.md` §14.7
clause 2. *Cells:* T-OW-3 (its second arm), T-OW-20, T-OW-21.

### OW-9 — The instance **write** derives its wiki; the instance **read** requires one

- `POST /ontology/instances` keeps
  `{entity, type, documentId, nodeId?, edgeKey?, properties:{…}}` — **no `wikiId` arg**.
  The wiki is **the document's** (node) or **the source document's** (edge), per OW-6.
- `GET /ontology/instances` **requires `wikiId`** as a query argument, alongside the
  landed `type` (required) + `page`/`pageSize` + the optional identity filters
  `documentId`/`nodeId`:

  ```
  GET /ontology/instances?wikiId=<id>&type=Person&page=1&pageSize=50[&documentId=…&nodeId=…]
  ```

  **Why it must be required and not optional (H-4):** after copy-all, *every* type name
  is declared in *every* wiki, so `type` alone is ambiguous on every multi-wiki store;
  revision 1 answered that with "require `documentId` when ambiguous", which makes "all
  `Person` instances in this wiki" **unreachable** — every multi-wiki store would be a
  permanent `400` for the one question the surface exists to ask. The wiki term is
  therefore a **required argument**, absent ⇒ **400 `validation_error` naming
  `wikiId`**; the per-wiki accessor
  `list_ontology_instances(wiki, type_name, page, page_size, document_id?, node_id?)`
  is its implementation and is **no longer a lib-only shape**.
  **C-2** prices the alternative (a per-wiki *route* `GET /wikis/:id/ontology/instances`,
  +1 row) against this one-argument fix.
- **The per-wiki instance read is the accessor `D-EX-6` priced and deferred**
  (`wiki-export-review.md` WX-6 / F-6), and this proposal requires it (§3, OW-14).
- **A write into a wiki with `valid:false` refuses `503 engine_unavailable`** (the landed
  class), and **a sibling's `valid:false` no longer refuses this wiki's writes**
  (OW-6).
- **A tombstoned type refuses new instances in its wiki only**; existing annotations
  there stay readable (`ontology-surface-spec.md` §6.3).

*Home:* this clause; `ontology-surface-spec.md` §3.1 row 27/28, §4.4.
*Cells:* T-OW-13, T-OW-22, T-OW-23, T-OW-53.

### OW-10 — A `should`-have rule resolves against its own wiki

- **At declare time**, `appliesTo.type` must be **declared in the rule's own wiki** (or
  be a built-in token `Content`/`Fact`/`Reference`; `Community` stays refused). An
  absent or typo'd type is **400** at declare ("enumerate-or-400",
  `engine-wire-contract.md` §14.11 clause 3) — and under this proposal the enumeration is
  the *wiki's* registry, not the store's.
- **`required_property`'s `property` must be declared for that type in that wiki**
  (§14.11 clause 4, §14.11.1's E4-2 reading) — the same sentence, with the wiki term.
- **The derived `appliesTo.resolvable`** (§14.11 clause 3) and the view's
  **`typeResolvable`** (§14.11.1 clause 2) are computed against the **rule's own wiki**:
  `true` for a built-in token, `true`/`false` for a custom type per that wiki's
  declaration (absent or `deprecated:true` ⇒ `false`), `null` on the fact arm
  (unchanged).
- **A rule copied between wikis is not a copy of the type.** `(wikiId, ruleKey)` is
  per-wiki and terminal per key (`gnosis.md` §4.9.2); a declare in wiki B that names a
  type B does not hold is **400**, so a copy must be preceded by B declaring the type —
  and if B declares it with a **different property set**, a `required_property` rule
  naming a property B does not declare is **400**. There is **no silent inheritance and
  no "resolve against the sibling"** path.
- **Reachability, restated honestly.** `typeResolvable:false` was *unreachable through
  any v1 route* (`SH-45` E1-8) because the only way to remove a type is a store-level
  migration. Under per-wiki scope it becomes reachable **only** the same way (a
  per-wiki hard remove — OW-11), and it gains one new reachable case that is **not** a
  route: an annotation imported (§OW-15) or hand-edited into a wiki whose registry does
  not declare its type, which the import refuses up front and the boot validator reports
  as `valid:false` (OW-6).
- **The evaluation is unchanged.** The incomplete set stays derived per read
  (`gnosis.md:4.9.4`), the score, the order, the aggregates and the waiver rules are
  untouched; only **which registry the rule's type is resolved in** moves. The
  evaluator's `ShouldRegistry` (`src/relate/should.rs:419-428`) is built per wiki,
  from that wiki's declarations (`store.rs:12342-12360`), and a rule evaluation for wiki
  W reads only W's registry.

*Home:* this clause; `gnosis.md` §4.9.2/§4.9.4; `engine-wire-contract.md` §14.11 clause 3,
§14.11.1 clause 2; SH-45. *Cells:* T-OW-24, T-OW-25.

### OW-11 — Tombstone, hard remove and rename are per wiki, and the zero-instance gate counts that wiki

- **Tombstone** (`deprecated:true`): allowed per wiki; new instances **of that wiki**
  refused; that wiki's existing instances still read; `valid` stays true for it. A
  sibling's declaration of the same name is unaffected.
- **Hard remove** — the store-level operator path
  `RelateStore::hard_remove_ontology_type(wiki, entity, type)` (**no wire route**,
  `ontology-surface-spec.md` §5.4) — gains the wiki term and:
  1. **refuses if any instance of the type exists in that wiki** (unchanged rule,
     narrowed to the wiki: an instance in a sibling is a *different declaration* and does
     **not** block);
  2. drops **that wiki's** compiled `ont_<entity>_<w>_<type>_*` constraints first, through
     the one measured `DROP CONSTRAINT … IF EXISTS` site;
  3. appends a migration record carrying `wikiId` beside the landed `removed:{…}`
     payload (the record shape is otherwise unchanged);
  4. removes the declaration plus its per-type properties/constraints **from that wiki's
     record only**;
  5. leaves `GET /wikis/:id/ontology` serving the reduced counts, and
     `GET /ontology`'s `wikis[]` entry reflecting them.
  The schema DDL and the registry write share one transaction, so a rollback restores
  the dropped constraint.
- **Rename** — `migrate_rename_ontology_type(wiki, entity, from, to)` — gains the wiki
  term; the re-label statement moves rows **from and to the wiki-scoped labels**
  (`Ont_<entity>_<w>_<from>` → `…_<to>`), the refusal set is unchanged (including the
  target-identity `409`), and the "target identity already exists under `to`" check is
  per wiki: the same graph identity cannot hold **two** annotations in one wiki, but a
  sibling's annotation of the same identity is a different row under a different label
  and is untouched. **Its stored-column check reads `ANNOTATION_IDENTITY_COLUMNS`**, so
  B-2's eleventh entry is what keeps `wiki_id` out of the "undeclared column" refusal.
- **The reserved seven remain undroppable and un-shadowable by any wiki**
  (`ontology-surface-spec.md` §5.5, unchanged). A wiki does not get a private reserved
  set.
- **The migration-record `kind` set grows by exactly one** (`wikiScope`, §5.1). The
  `removed` and `renamed` payloads gain a `wikiId` field **additively**: a record without
  one is a pre-proposal record and is read as store-wide (it was). `labelScope` is
  **no longer produced** — `wikiScope` performs its step (§5.6) — and its existing
  records stay readable.

*Home:* this clause; `ontology-surface-spec.md` §6.2–§6.3, §12.1/§12.2.
*Cells:* T-OW-26, T-OW-27, T-OW-28.

### OW-12 — `§4.2.8`'s manual override is per wiki, and it is what "declare an ontology" means

- **Declaring a type, a property or a constraint *is* the manual declaration** of a
  schema fact: no automatic computation proposes one, none can overwrite one, and
  there is no inference surface that could derive a type. `gnosis.md` §4.2.8's rule
  (`:394-443`) therefore applies exactly, with the wiki as the declaration's
  scope: **an agent/user declares the ontology of one wiki, and no automatic path
  (including an import, a fork or a sibling's declaration) can overwrite it.**
- **The fork is the one exception and it is not an override of a declaration** — it
  *moves* an existing store-global declaration into each wiki, once, at open, recording
  it (OW-16). After the fork, no path re-reads the store-level record for declarations.
  **It does not mark the copy as the wiki's own**: the provenance flag of OW-16/`C-1` is
  what distinguishes a copied declaration from an authored one.
- **The import restores a wiki's ontology** (OW-15) and is the second caller that writes
  declarations *in bulk*; it obeys the same rules as a declaration (reserved names,
  grammar, the `409`, the content hash) and **refuses rather than overwrites** a
  declaration that already exists with different content.
- **Manual override precedence** (`gnosis.md` §4.2.8.4) is per wiki: a wiki's declaration
  wins over anything the store-level or a sibling's state might suggest, and the only way
  a sibling's vocabulary reaches this wiki is the fork (once) or an operator running the
  same declaration there.

*Home:* this clause; `gnosis.md:4.2.8`, §4.9.3. *Cells:* **none of its own**, and that is
stated rather than padded: it is a *characterisation* of the declaration surface, whose
cells are T-OW-2 (a declaration is per wiki and no sibling sees it), T-OW-7 (a
redeclaration is a no-op, never an overwrite) and T-OW-40 (a fork copies; it does not
overwrite).

### OW-13 — Status is per wiki in its *values*, one key in its *shape*

- `GET /engine/status`'s `ontology` key **keeps its shape and its required presence**
  (`{version, valid, counts}`), and gains **one additive sub-key**:
  `wikis:[{wikiId, version, valid, term, counts}]`, the same derived array as OW-7's
  store read (one producer, one projection, so the two cannot disagree).
- **The values are the store-level reading** of OW-7: `version` = the highest per-wiki
  version, `valid` = the conjunction, `counts` = the four per-wiki **copy** sums (C-6's
  shape question applies here too, and `distinct` is served only on `GET /ontology`,
  because the status key is frozen at one additive sub-key).
- **The `Degraded` rule becomes per wiki and the producer states which:** `state:
  "Degraded"` with the fixed sentence *"the ontology registry is invalid"* is emitted
  when **any** wiki is invalid, and the `ontology.wikis[]` entry names the offending
  wiki. A healthy wiki's own read stays `valid:true`; the **engine** is Degraded because
  the store contains an invalid registry — that is a store-level honesty claim, and it
  is what keeps `Ready` from meaning "some wikis are fine".
- `EngineStatus` and the six frozen `EngineSubsystems` flags are **untouched**
  (`ontology-surface-spec.md` §6.5); no seventh flag.
- **The golden sites move in the same unit** as the additive key: the three V-8
  literals in `tests/wire_conformance.rs`, the `health_report_shape_frozen` key set, and
  the three live key-set assertions (`tests/auth_transport_conformance.rs`,
  `tests/props_auth.rs`, `tests/blind_auth_transport_greens.rs`) — **by name**, §7.2.

*Home:* this clause; `ontology-surface-spec.md` §6.5; `engine-wire-contract.md` §14.7
clause 3. *Cells:* T-OW-31, T-OW-32.

### OW-14 — The export carries this wiki's ontology **definitions and instances**, pinned by two tokens

*(This clause **reopens** `D-EX-5`, `D-EX-6`, **`INV-EX-9`** and **`WX-11(d)`**; each is a
dated record from the moment this clause is ruled, and none is amended in place. §5.7
names the whole reopened set.)*

- **What replaces the store-scoped summary:** the artifact's `ontology` block becomes
  **the wiki's own registry**, in the export's **own snake_case head** (the divergence
  WX-5(v) pinned stays pinned — the `GET /ontology` body is camelCase and this is not
  it):

  ```json
  "ontology": {
    "version": 3, "registry_schema_version": 4, "wiki_id": "wiki-1",
    "wiki_term": "wiki_1", "definitions": "own", "valid": true, "errors": [],
    "node_types": [...], "relationship_types": [...], "properties": [...],
    "constraints": [...], "counts": {...}
  }
  ```

  with **every declaration's name and definition**, each carrying the **`forked`
  provenance flag** (§5.2 step 3, H-3). **`definitions`** is a derived block-level
  marker, `"own"` iff no declaration carries `forked:true`, else `"inherited"` — the
  coarse instrument that lets a consumer or an operator tell a wiki's authored
  vocabulary from the pre-fork copy it inherited, **without** a per-declaration scan.
  **The disclosure this creates is real and is `C-1`'s**: an artifact may carry
  vocabulary another wiki authored before the fork.
- **`valid`/`errors` come from a non-mutating read (H-9).** The export calls
  `validity_snapshot(wiki) -> (bool, Vec<String>)`, which runs the §6.4 sweep **into a
  local value** and **neither clears the dirty flag nor writes the cached error list** —
  the landed `ontology_registry()` cannot be used, because it *clears* the flag and
  overwrites `errors` (`store.rs:1372-1376`). The artifact therefore carries the wiki's
  validity as a snapshot, and a cell asserts the export leaves the dirty flag and the
  error list untouched (T-OW-50). *Alternative, priced:* drop `valid`/`errors` from the
  artifact and let a restoring consumer re-validate after the import; **not**
  recommended, because a definition set without its validity is a claim the artifact
  cannot support.
- **Instances travel**, as a **new item kind** `instance` in the item stream (legal
  because the stream is open by `kind` — `WX-5`/T-EX-18; a consumer that does not know
  `kind` ignores the item, and today's consumers do exactly that). Each item carries
  `{kind:"instance", entity, type, identity:{documentId,nodeId}|{edgeKey}, properties,
  wikiId, forked?}` — the `GET /ontology/instances` item shape plus the wiki — read
  through the **per-wiki accessor** of OW-9.
- **The pin is now two tokens, and this is the H-2 fix.** An annotation write emits no
  `:Change` row and moves no head (OW-6), so a page whose only pin is the committed head
  cannot detect an annotation landing between two pages: `items`/`counts` would change
  with `w1 == w2`, the item-ordinal cursor would shift, and a document or fact would be
  **skipped or duplicated**. Therefore:
  - every page carries the landed **`watermark`** (the committed change head, unchanged
    in type and meaning) **and a required `ontology_version`** (the per-wiki
    `ontology.version`, the number the export's ontology block already carries — the two
    must be **equal inside one page**, an invariant the producer asserts);
  - two pages may be concatenated **only if both tokens match** the first page's; a
    change in **either** means **discard and restart** — the WX-11(b) obligation,
    extended from one token to a pair;
  - a consumer that ignores `ontology_version` is not conformant, and the obligation is
    recorded in the export's §5.7 amendment.
  *Alternatives, priced:* (ii) a **second cursor space** for instances — more machinery
  in one route for the same guarantee; (iii) a **`:Change` row per annotation write** —
  the closed `kind` set 21 ⇒ 22, `props_er01`/`blind_should_have_rules_greens`/
  `should_have_rules` re-censused, and `ontology-surface-spec.md` §3.4's "no feed row for
  ontology writes" broken for instance writes. **Both refused**; neither is forbidden by
  this record, and a unit that finds the pair insufficient returns to this gate.
- **Order:** items are ordered by `(entity, type, documentId, nodeId|edgeKey)` after the
  document and fact families — a **pinned order** the accessor must provide (the
  `D-EX-6` repricing named "a pinned order" as owed work; this is the pin).
- **`counts`** gains `instances` **only because the accessor can now count it**; the
  landed `counts{documents,facts}` is unchanged and the ontology block's own counts stay
  the four custom counts.
- **What still does not travel:** another wiki's *authored* ontology (but **copies of
  it may travel** — C-1), the store-level migration log, derived indexes, embeddings,
  the feed, cursors, **and the wiki's settings `schemaId`** (OW-17, M-9). The artifact is
  still a **portable copy, not a restore** until the import lands (D-EX-7's sentence,
  unchanged).

**OW-S2b amendments (2026-12-24 — the stage-2 implementation's dated record).**

- **`version` is a content token (AR2-11).** `ontology.version` advances by one
  on every applied ontology mutation — an accepted declaration **and an applied
  annotation (instance) write**, even when the instance row is unchanged (an
  instance write is a write; `T-OW-3`'s token-less no-op is a **declaration**
  rule). The `versions` log remains the **declaration** history: an annotation
  appends no entry. A restore takes `version` from the artifact's block and
  **never** recomputes it from `versions`. The producer contract's same-dated
  marker is in `ontology-surface-spec.md` §3.4/§6.1.
- **The second token is sandwiched (AR2-01).** The export reads
  `ontology_version` **before** the instance content (`o1`) and again at the tail
  (`o2`), and `retry |= o1 != o2` (bounded by `EXPORT_SNAPSHOT_ATTEMPTS`). A
  declaration or annotation landing between the two readings is a *moved window*
  and the page restarts; it never pairs stale `items` with the new token. The
  engine still does **not** restart a **cursor** on the version alone — the
  cross-page pair check is the consumer's.
- **Orphan annotations travel (AR2-08).** An annotation whose identity no longer
  exists (a hand-edited out-of-band node/edge delete) is still a row under the
  type's label, so it is exported as an `instance` item and the block's
  non-mutating §6.4 snapshot reports the wiki **`valid:false`** with the finding.
  It is not silently dropped; stage 3 must refuse or re-point it against the
  target (see `wiki-import-review.md`'s stage-2 marker).
- **Stage 3's obligation is named.** The import (stage 3, not landed) must
  restore the block's declarations and the `instance` items and replace the
  `dropped.instances`/`dropped.annotations` `"skipped-not-restored"` string with
  a real restoration (see `engine-wire-contract.md` §14.15 clause 9 and
  `wiki-import-review.md` WI-9/INV-WI-7).
- **Stage 3 LANDED (2026-12-24) — this bullet closes the two above.** The import
  restores the block's declarations (ordinary declare semantics, the hashes
  recomputed against the target's wiki term, the custom constraints actually
  created) and the `instance` items (the ordinary instance write) in its **one**
  transaction, with `ontology.version` from the block (never recomputed from
  `versions`); `dropped.annotations`/`dropped.instances` are **counts** (`0` on a
  clean restore) — the strings are retired. The **orphan arm chosen is `refuse`**:
  `400 validation_error`, nothing written (a re-point has no contract target and
  travel-and-flag would need a new field). The dated supersessions are
  `wiki-import-review.md` **REVISION 5** and `engine-wire-contract.md` **§14.15
  clause 9**; the cells are `tests/ontology_import.rs` (**14** at the stage-3
  close-out; **19** after `OW-S3b`'s fix pass of the same day, which added the
  duplicate-instance-identity and block-identity refusals, the recomputed
  `valid`/`errors` and the validated declaration log).

*Home:* this clause; `wiki-export-review.md` WX-3/WX-5/WX-6/WX-11(b), T-EX-18.
*Cells:* T-OW-33, T-OW-34, T-OW-35, T-OW-46, T-OW-49, T-OW-50.

### OW-15 — The import restores the wiki's ontology and annotations **as a projection**, and refuses to guess

*(This clause **reopens** `WI-9`'s "writes nothing to the registry", **`D-WI-5`** and
import §10.1's projection.)*

- **The import now writes ontology**, in the import's **one transaction** (WI-4): for
  each declaration in the artifact's `ontology` block it performs the ordinary
  declaration (reserved-name check, grammar, content hash) in the target wiki; for each
  `instance` item it performs the ordinary instance write.
- **Its refusals are the declaration surface's, not new ones:**
  - a declaration that collides with an existing **different** declaration **in the
    target wiki** ⇒ **409 `conflict`**, nothing written. In v1 this branch is reachable
    only through a **test seed**, because WI-2's precondition refuses an import into a
    wiki that already exists; the reachable case is the **in-artifact** duplicate — two
    declarations of one key **inside the artifact** — which is **400
    `validation_error`** (a malformed artifact, not a conflict with the store);
  - a name that is **reserved** ⇒ 400 (a store with an artifact that mints `:N` is
    refused);
  - a **wiki term collision** (the artifact's `wiki_term` normalises onto an existing
    live wiki's term) ⇒ **400 naming both**;
  - an `instance` item whose `type` is not in the artifact's ontology block, or whose
    identity does not resolve on the target (the document is in the artifact and was
    imported), ⇒ 400 with nothing written;
  - an `instance` item whose `wikiId` disagrees with the imported wiki ⇒ 400 (it is a
    foreign annotation, and OW-6 says it cannot be expressed).
- **Two refusals added by the unit's review (`OW-S3b`, 2026-12-24), same code, same
  nothing-written rule:**
  - a **repeated `(entity, type, identity)` among the `instance` items** ⇒ 400 naming
    **all three**, because the restore's `MERGE` by identity would otherwise write one
    row where the artifact carried two and `dropped.instances` would report `0`
    (H-1). `counts.instances` is verified against the **distinct** identities.
  - the block's **`wiki_id`/`wiki_term` disagreeing with the path wiki** ⇒ 400 naming
    **both**, because the block is this wiki's registry and not provenance to re-base,
    and the projection includes both members (H-2). The term is compared against the
    **recomputed** term, never a caller's claim.
- **It does not re-derive, re-hash or re-version silently:** the restored
  `ontologyVersion` is the artifact's `version`, the restored `versions` log is the
  artifact's (bounded at 256), and the **content hashes are recomputed** from the
  restored declarations — they are a function of the key, so recomputation is the only
  sound choice and it is stated (a hash carried in an artifact is provenance, not
  authority). **The `forked` flag travels** with each declaration, so a restored wiki
  keeps the provenance it had (`definitions` is recomputed, not trusted).
- **The round trip is a *projection*, not byte-identity (M-7).** What reproduces
  exactly is the **canonical declaration set** — the same keys, names, labels,
  properties, value types, kinds and instance rows — so a re-export after a successful
  import reproduces the same canonical block **and** re-declaring any of it is
  `applied:false`. What does **not** necessarily reproduce is the **enforced** schema:
  a constraint that was `inert` on the source (relate refused the drop/recreate) may
  create cleanly on the target, and vice versa, and the `versions`/`migrations` *history*
  is copied rather than re-derived. **Byte-identity is therefore claimed over the
  canonical declaration block only** (T-OW-35), and the enforced-schema difference is
  reported by the import's own `state_report`-style counts, not hidden.
- **`wiki_term` is recomputed on the target** from the restored `wikiId`; if the target
  already holds a wiki with that term, the import refuses **before** writing (the
  precondition, not a rename).
- **The labels and compiled constraints are created by the ordinary declaration path**,
  so the import cannot create a native schema the declaration surface would not.
- **`INIT_CONSTRAINTS` are satisfied by the import's id/counter rules** (WI-3,
  unchanged); custom constraints are now created *by* the import, so the closed
  validation set for an import gains the **custom** constraints — and that is the one
  place where the import's validation set grows, stated rather than discovered.

*Home:* this clause; `wiki-import-review.md` WI-4/WI-9/WI-12, §10.1.
*Cells:* T-OW-35, T-OW-36, T-OW-37, T-OW-38, T-OW-39.

### OW-16 — An existing store is forked at open, in one transaction, by field rewrite, and recorded

*(The migration algorithm, its rules, its refusals and its rollback are §5; this clause
is the contract sentence.)*

- On a **durable open**, at the **same call site** as the landed label-scope migration
  (`store.rs:866-884`: registry load → migration → boot validator), when the store-level
  record is in the **pre-fork** state (OW-2's table: format ≤ 3, no `layout`, no per-wiki
  record), the engine **forks**: for every wiki in the store it writes one
  `ontology_registry_wiki` record carrying **a full copy** of the landed declarations
  (types, properties, constraints, `versions`, `version`), each declaration **flagged
  `forked:true, forkedAt`**, **rewrites every `contentHash`** to the wiki-bearing preimage
  — on the declarations **and on the `versions` log entries** — **rewrites every served
  constraint name in place**, **re-labels every annotation row** and **re-creates every
  compiled constraint** under the wiki-scoped label/name scheme (§5.2). Then it records
  **one** `wikiScope` migration and writes the format **4**.
  **This is a field rewrite, never a re-declaration (M-6):** no `add` entry is appended
  to any `versions` log, no `ontologyVersion` is bumped, and no log grows — so a wiki's
  `version` and the store-level `version` (the max) are the **same numbers after the
  fork as before it**.
  **The `forked` flag is H-3's instrument**: it is what lets an artifact (OW-14) and an
  operator tell a copied declaration from an authored one. **Clearing it is a write, and
  revision 3 specifies how (N-1).** A declare that is otherwise a no-op — same key, same
  content hash — **but finds `forked:true`** is a **provenance write**: it clears the
  flag (and `forkedAt`), **commits**, and returns the **mutating** envelope with a
  `commitToken`, `applied:true` and `derived:{unchanged:true}` (OW-8's second arm). It
  **does not** bump `ontologyVersion`, **does not** change the content hash, **does not**
  append a `versions` entry and **does not** grow any log. This is the one case where
  the flag moves without the content moving. **Why it must be a write and cannot be a
  silent no-op:** the landed `DeclarePlan::Unchanged` branch **rolls back and writes
  nothing** (`store.rs:1598-1603`), so under the landed rule the flag could never clear,
  `definitions:"own"` would be unreachable, and C-1's recommended `"own"` filter would
  return an **empty block for ever** — a provenance label with no path to shed it. The
  write is the minimum that makes the provenance mean something, and it is the reason
  `ontology-surface-spec.md` §3.4's no-op sentence is **narrowed**, not kept (§5.7).
- **It is one relate transaction**: a fault rolls back the records, the relabels, the
  field rewrites and the DDL together, and the next open is a clean first attempt (the
  label-scope precedent, `ontology-surface-spec.md` §6.3). Atomicity rests on relate's
  own **transaction/redo model** (`WriteTarget::CreateConstraint`,
  `RedoOp::DropConstraint` — cited from the crate at rev `2e1b4ad`; the source is a git
  dependency and is not readable in this worktree), **not** on a snapshot facility:
  `src/store/durable.rs` was deleted in `7cd23b8` and there is no `swap_snapshot` or
  boot-time fault seam on the relate path (H-6; §5.5).
- **It is idempotent**: a store already in the *forked* state is a no-op (no second fork,
  no second record, no version bump).
- **It is fail-closed**: a store in the *contradictory* state is **corruption** — the open
  refuses, the `durable-store-spec.md` §2.5 precedent. It never guesses which side is
  authoritative.
- **The fork refuses to lose a declaration, a rule's target, or an annotation.** The
  rule is *copy every declaration to every wiki that exists at fork time* (§5.2), so a
  type that has instances in one wiki — or in two — or in **none** but is the target of a
  `should` rule — exists in every wiki afterwards, and no old read changes its answer.
  **Its one real cost is disclosure, and it is stated, not hidden:** every wiki receives
  a flagged copy of vocabulary another wiki may have authored, which an export can then
  carry off the installation — **C-1**.
- **`provident-graph/1` and the durable-store format do not move.** This is a **registry
  record-format bump (3 → 4)** and a **data migration at open**, not a change to the
  store's on-disk format and not a change to the pushed document body.

*Home:* this clause; §5; `ontology-surface-spec.md` §6.1/§6.3; `durable-store-spec.md`
§2.5. *Cells:* T-OW-29, T-OW-30, T-OW-40, T-OW-42, T-OW-47, T-OW-51, T-OW-52, T-OW-54.

### OW-17 — The settings namespace and the ontology namespace stay separate, and the artifact carries only one of them

- A settings record's identity is **`(wikiId, settingKey)`** and its `schemaId` is an
  **opaque consumer string** the engine compares for equality and nothing else
  (`wiki-compilation-settings-review.md` **WCS-4**/**INV-1**). The ontology's identity is
  `(wikiId, entity, name)`. **They are two namespaces with two grammars, and no engine
  path joins them.**
- **The only `schemaId` collision that can exist is within a wiki**, and it is not a
  collision at all: the unique key is `(wikiId, settingKey)`, so two keys may carry the
  same `schemaId` in one wiki and a `schemaId` in wiki A cannot collide with one in wiki
  B. That was true **before** this proposal (the settings record was already
  wiki-scoped) and this proposal does not change it.
- **They must not be reconciled.** Making `schemaId` name an ontology entry would (i)
  make the engine interpret a consumer schema — refused by `WIKI-COMPILATION-REFUSED`
  (`engine-wire-contract.md` §14.12) — and (ii) create a second source of truth for "what
  this wiki's schema is". The consequence is stated: **a consumer cannot infer "this
  wiki's ontology implements schema X" from a settings record**, and must not try.
- **The asymmetry the artifact creates, stated (M-9).** The export carries the wiki's
  **ontology** and **not** its settings — including the `schemaId` — so **a restored wiki
  cannot say which consumer schema it implements**, even though it can say exactly what
  its types and constraints are. That is not a defect of this proposal (the settings
  record has no item kind in the export today, `SP-WI-1`), but it becomes visible the
  moment the ontology travels. **The consequence is a consumer obligation: a consumer
  that needs both restores both, by two separate declarations** (the ontology through
  the import, the settings through the settings routes), and must not assume the artifact
  implies the other.
- **The per-wiki ontology does make one new question askable and it is refused:** whether
  a settings record may *constrain* the ontology (a per-wiki default property, a
  required type). **No** — settings are consumer payload; the ontology is the engine's
  declarations; nothing in v1 reads one to validate the other.

*Home:* this clause; `wiki-compilation-settings-review.md` WCS-4/INV-1;
`engine-wire-contract.md` §14.12. *Cells:* T-OW-45.

---

## 4. Data model

### 4.1 The two records, and the creation state

| record | label / key | fields | written by |
| --- | --- | --- | --- |
| **per-wiki registry** | `:Meta{name:'ontology_registry_wiki', wiki_id}` — one per wiki | **`version`, `types`, `properties`, `constraints`, `versions`** (each log a JSON text field) — **no** format, **no** migration log (M-1) | the declaration path, the instance path (dirty flag only), the three store-level migrations scoped to one wiki, the import, the fork |
| **store-level record — created** | `:Meta{name:'ontology_registry'}` — exactly one, **created by `init_schema` at every open** | **`layout:'per-wiki'`, `registry_schema_version = 4`, `migrations:'[]'`** — and **nothing else** | `init_schema`'s `MERGE … ON CREATE SET` (`relate/mod.rs:240-272`, **amended**) |
| **store-level record — forked** | the same record, after the fork | the same three fields, with `migrations` carrying the `wikiScope` record | the fork (§5.2 step 7), every migration |

**The creation row is the B-1 fix, and it is written exactly as this.** The landed
statement (`relate/mod.rs:262-272`) sets **eight** properties:

```
MERGE (m:Meta {name: 'ontology_registry'}) ON CREATE SET
  m.version = 0, m.registry_schema_version = CURRENT,
  m.types = '[]', m.properties = '[]', m.constraints = '[]',
  m.versions = '[]', m.migrations = '[]'
```

The unit **replaces** it with:

```
MERGE (m:Meta {name: 'ontology_registry'}) ON CREATE SET
  m.layout = 'per-wiki',
  m.registry_schema_version = 4,        -- REGISTRY_SCHEMA_VERSION_CURRENT
  m.migrations = '[]'
```

— the five declaration keys (`version`, `types`, `properties`, `constraints`, `versions`)
**leave the statement**, `layout` **enters it**, and `ON CREATE` keeps its property of
never touching an existing node, so a pre-fork store's own record is untouched and still
forks. **A store this build creates is therefore in the *fresh* state of OW-2's table:
valid, empty, at format 4, and not a fork candidate.** T-OW-4 runs on it (§11).

**The per-wiki record keeps the landed JSON shapes** — the `OntologyTypeDeclaration` /
`OntologyPropertyDeclaration` / `OntologyConstraintDeclaration` / `OntologyVersionEntry`
serde shapes (`src/ontology.rs:179-224`, `:641-686`) — with **two additions**: every
declaration gains `wikiId` and the `forked`/`forkedAt` provenance pair (§5.2 step 3). It
is not a compatibility risk: **no per-wiki record exists before the fork**, so there is
no older per-wiki form to parse, and the store-level record's declarations are read by
the fork (which rewrites them) and by nothing else afterwards. The `wikiId` on a
*declaration* is denormalised from the record's key; it is **not** a second source of
truth, and §6.4's validator asserts the two agree.

### 4.2 Identity, uniqueness, and what is derived

| thing | identity | uniqueness enforced by | derived? |
| --- | --- | --- | --- |
| store-level record | `name` alone | `MERGE … ON CREATE` (one literal) | no |
| per-wiki registry | `(name, wiki_id)` | `MERGE` under `ontology_lock` + relate's single-writer lease + §6.4 duplicate detection (**no DDL** unless `C-4(b)`) | no |
| type declaration | `(wiki, entity, name)` | the record's own array + the declaration's transaction | no |
| property declaration | `(wiki, entity, type, name)` | same | no |
| constraint declaration | `(wiki, entity, type, property, kind)` | same + relate's native create gate | no |
| annotation row | `(wiki, entity, label, identity)` | the `MERGE`'s identity pattern; `ANNOTATION_IDENTITY_COLUMNS` = **11** | no |
| compiled native constraint | the name `ont_<entity>_<w>_<type>_<prop>_<kind>` | relate's catalog | **derived, rebuildable from the declaration** |
| `versions` log (per wiki) | append-only, bounded 256 | the record | no |
| store-level `migrations` log | append-only, bounded 256 | the store-level record (**one copy**, M-1) | no |
| store-level `wikis[]` / `distinct` | — | — | **derived per read** (one label scan) |
| status `ontology` | — | — | **derived per read** from the same producer |
| the wiki term `<w>` | derived from `wiki_id` (OW-5) | collision check at declare/fork | **derived, echoed on the wire only** |

**No new stored index.** The `wikis[]` and `distinct` projections scan the
`ontology_registry_wiki` label; the annotation reads scan one wiki-scoped label. If a
`(wiki, type)` count index is ever wanted it is a derived, rebuildable artifact under
`gnosis.md` §4.2.7.2's rule — not this proposal.

### 4.3 The in-memory shape

The three `Mutex<Vec<…>>` snapshots (`store.rs:4512-4525`) become
`Mutex<BTreeMap<WikiId, WikiRegistry>>` (or an equivalent lazy per-wiki load), because
three callers read them and every one of them is wiki-scoped after this proposal:

- `ontology_registry()` → the store-level body (sum + `distinct` + `wikis[]`) — one pass
  over the map;
- `ontology_status()` → the same values, so the route and the status cannot disagree
  (the landed property, `ontology-surface-spec.md` §6.5);
- `should_registry(wiki)` → that wiki's `node_types`/`properties` (OW-10);
- the boot validator → per wiki (OW-6);
- `validity_snapshot(wiki)` → **new**, non-mutating (OW-14, H-9);
- the dirty flag → **per wiki** (`ontology_dirty: BTreeSet<WikiId>`), so one wiki's write
  never re-sweeps a sibling's annotations. The L8 budget (≤250 ms at 1k, ≤5 s at 10k per
  sweep) is **per wiki** afterwards, which is strictly cheaper in a multi-wiki store and
  unchanged single-wiki.

---

## 5. Migration

### 5.1 The format, the kind, and the range

- **`registrySchemaVersion` 3 → 4.** Format 4 is: the per-wiki record layout (OW-1), the
  wiki-bearing preimage (OW-3/4/5), the wiki-scoped label and compiled name (OW-5), the
  `wiki_id` column on annotations (OW-6, identity columns **11**), the `forked` provenance
  flag (§5.2), and the `wikiScope` migration kind.
- **The readable range becomes `1..=4`**: `REGISTRY_SCHEMA_VERSION_LEGACY` stays **1**;
  `REGISTRY_SCHEMA_VERSION_CURRENT` and `…_MIGRATED` become **4**. A store recorded at
  1/2/3 is advanced at open; a **4 → 4** record is written by a later per-wiki hard
  remove or rename (the R9 rule, unchanged).
- **`REGISTRY_SCHEMA_VERSION_MIGRATED` is a gate, not a number (H-7).** Moving it to 4
  would make the *unmodified* `migrate_legacy_annotation_labels` — which runs whenever
  the recorded format is below `CURRENT` (`store.rs:876`) — fire on **every format-3
  store** and write a `labelScope 3 → 4` record: exactly what OW-11 forbids, and it
  would consume the fork's own precondition before the fork ran. **The function is
  therefore replaced, not re-gated:** the open path calls the **fork** at the same call
  site (`store.rs:866-884`), the fork performs the entity-scope and wiki-scope relabel in
  one pass (§5.6), the old entry point is deleted, and `…_MIGRATED` remains the *upper
  bound of the readable range* — the thing it already meant — rather than a trigger.
  T-OW-51 pins it: **a format-3 store forks in one pass, with exactly one `wikiScope`
  record and no `labelScope`.**
- **A new migration kind `wikiScope`** joins `hardRemove|rename|labelScope`
  (`src/ontology.rs:693-720`). It is the **only** new `kind`; the `versions` `op` set
  stays `add|tombstone` (`ontology-surface-spec.md` §6.1's rule that a migration is not a
  third `op`). Because the kind enum is closed and deserialized **with `?`**
  (`store.rs:985-990`), an older build cannot read a store that carries one — the
  downgrade property of §5.5.
- **The payload** (additive beside the landed three):

  ```
  { kind:"wikiScope", at, schemaVersionFrom:3, schemaVersionTo:4,
    wikiScope: {
      terms:        [{wikiId, wikiTerm}],
      forked:       [{wikiId, types, properties, constraints, instances, version, forked}],
      hashes:       { from:"legacy", rewrittenDeclarations:<n>, rewrittenLogEntries:<n>,
                      namesReconciled:<n> },
      labels:       { moved:<n>, legacyLabels:[...],
                      nativeConstraints:[{name, outcome:"dropped"|"inert", detail}],
                      recreated:[...], reconciled:[{from, to, wikiId, entity, type, property, kind}] },
      refusedTerms: []            // non-empty only on a refusing open
    } }
  ```

  It is the **operator** record — read by `RelateStore::ontology_migrations()`, adding
  **no `GET` key and no route** (`ontology-surface-spec.md` §6.3's posture).

### 5.2 The fork algorithm (one transaction, at open, before the validator)

**Preconditions** (OW-2's *pre-fork* row, and only it): the store-level record exists,
reads `registry_schema_version ≤ 3`, carries **no `layout`**, and **no**
`ontology_registry_wiki` record exists. A **fresh** store (format 4, `layout` present) is
**not** a fork candidate and is valid; a *contradictory* store is refused (§5.4).

1. **Enumerate the wikis.** Every `:Wiki` row **union** every `wiki_id` appearing on a
   `:Doc` row. The union is **defensive, not measured**: the landed create path refuses a
   document without its wiki (`create_document_tx` calls `require_wiki_on`,
   `store.rs:5064`), so the two sets are equal on any store this build wrote. The union is
   there because a **hand-edited or older store** can hold a `:Doc` whose `:Wiki` row was
   removed while its rows remain, and a fork that dropped those wikis' vocabulary would
   strand their data — the one error a fork cannot make. Zero wikis ⇒ no per-wiki record
   is written, the format still moves and the record still states the move (zero counts).
2. **Derive every term** (OW-5) and **refuse the open** if two live wikis normalise onto
   one term — the one case the normalisation rule cannot resolve without renaming a
   wiki, which is out of scope (`refusedTerms` names both).
3. **Copy every declaration to every wiki** — `types`, `properties`, `constraints`,
   `version`, `versions` (bounded 256) — each declaration **flagged
   `forked:true, forkedAt:<the migration's `at`>`** (H-3). **The rule is copy-all, and the
   three reasons are decisive:**
   - *fork-per-use* (only the types a wiki's instances use) **strands every type that has
     no instances but is the target of a `should` rule**, turning a live rule's
     `appliesTo.resolvable` from `true` to `false` and silently changing what the
     incomplete view reports — an old read changing its answer, which a fork must never
     do;
   - *fork-per-instance with a refusal for a type that has instances in two wikis* makes
     old data **unreadable** in one of the two wikis (the type exists in A, not in B, but
     B holds annotations of it) — the fork would produce a `valid:false` wiki from a
     `valid:true` store, which is data loss by migration;
   - *copy-all* loses **nothing**, and leaves **no wiki holding a vocabulary it did not
     already have** — every wiki could read every declaration before the fork (the
     registry was store-global), and every wiki still can.
   **The costs, stated rather than minimised:** (i) **disclosure** — each wiki inherits,
   as a flagged copy, vocabulary another wiki authored, which its artifact can then carry
   off the installation (**C-1**); (ii) **size** — *N × M declarations*, and there is
   **no declaration cap anywhere** in the engine (only the 256-entry log bound,
   `MAX_VERSION_ENTRIES`; M-10), so "bounded" would be a false comfort: the cost is
   `N × M` and is carried by the bench obligation (§11.3), with a per-wiki declaration cap
   named as a follow-up, not assumed.
4. **Rewrite every content hash** to the wiki-bearing preimage (OW-3/4/5) — on the
   **declarations** *and* on the **`versions` log entries**, which carry a `contentHash`
   too — and count both for `hashes.rewrittenDeclarations` / `rewrittenLogEntries`
   (§1.3 item 4: a stale preimage would make every redeclaration a `409`). **This is a
   field rewrite, never a re-declaration (M-6):** no `add` entry, no `version` bump, no
   log growth.
5. **Re-label every annotation row** by its *document's* wiki: read the row's identity,
   resolve the document (a node annotation's `doc_id`; an edge's `src_doc`), then

   ```cypher
   MATCH (v:<legacy label> { …identity… })
   SET   v:<wiki-scoped label>, v.wiki_id = $wiki
   REMOVE v:<legacy label>
   ```

   — a re-label, so identity and values are preserved (the M2/B1 shape). A row whose
   document cannot be resolved is an **orphan**: it has no wiki to be assigned to, so it
   cannot be relabelled and is **reported at the store level**, not deleted
   (`ontology-surface-spec.md` §6.4's orphan rule, unchanged: *"orphans are reported …
   not silently deleted"*).
6. **Drop and recreate the native constraints, and reconcile the served names in
   place.** Every legacy compiled name (`ont_<type>_…`, `ont_<entity>_<type>_…`) is
   dropped through the one measured `DROP CONSTRAINT … IF EXISTS` site and recreated as
   `ont_<entity>_<w>_<type>_<prop>_<kind>`, each recorded `dropped`/`inert` — **inert is
   the honest fallback** (a relate policy refusal leaves the old name owning the schema
   and the record says so; `ontology-surface-spec.md` §5.4's inert rule, unchanged). The
   **served declaration `name`** is rewritten in the same pass, **without** appending an
   `add` entry (M-6) — the L5 path is **not** reused, because L5's own contract is "one
   bump per reconciled name", which would make every wiki's `version` and the store's
   `version` (the max) depend on the migration. A constraint that cannot be recreated
   under the new name **does not silently vanish**: the declaration is served with the
   constraint and the record's `inert` entry names it — the declaration is never dropped
   to make the migration green.
7. **Write the per-wiki records**, amend the store-level record (`layout:'per-wiki'`,
   `registry_schema_version:4`, **no declaration fields**, `migrations` carrying the new
   record), append the `wikiScope` record, and bump the format — all in the same
   transaction.

**Idempotency:** a reopen after step 7 sees the *forked* state ⇒ no-op. A reopen after a
**rollback** sees the *pre-fork* state ⇒ a clean first attempt.

**The budget, and why it is a constant (N-2).** The fork's acceptance budget is the
compile-time constant **`FORK_WALL_CLOCK_CEILING`** — ≤ 5 s per 10 000 annotations on the
reference box. It is **not configurable**: no configuration read, no environment
variable, no `GNOSIS-SERVER-*` key, no sixth configuration form, and **no configuration
census movement**. It is a **bench acceptance criterion**, not a runtime gate — the fork
**records** its elapsed time (`tookMs`) in the `wikiScope` record and in the open's
diagnostic, and a measured overrun is a **return to this gate** (§11.3), never a refused
open: a compile-time constant cannot adapt to a store, and a runtime refusal would brick
precisely the large stores the fork is riskiest for.

**Atomicity, re-homed (H-6).** The claim is that the whole fork is **one relate
transaction**, whose redo log carries the created constraints
(`WriteTarget::CreateConstraint`) and the dropped ones (`RedoOp::DropConstraint`), so a
process death mid-fork leaves the store to relate's own recovery — pre-fork or forked,
never half. That is a claim about the **vendored crate's** durability model (rev
`2e1b4ad`; the source is a git dependency and is **not in this worktree**), and it is
proven by the **file-level kill cell** (T-OW-52), not by a snapshot facility:
`src/store/durable.rs` — and with it `swap_snapshot`, the `gnosis-store.json` writer and
the boot-time fault seam — was **deleted in `7cd23b8`**, so a boot-time fault injection
point must be **named as owed work** if the unit wants a deterministic (rather than
kill-based) test (§11.3).

### 5.3 What the operator sees

An operator gets five independent views, and they are stated so that "the migration
worked" is checkable without reading `src/`:

1. **`ontology_migrations()`** — the `wikiScope` record's `forked[]` (per-wiki counts and
   the `forked` flags), `hashes.*`, `labels.moved`, `nativeConstraints[]`,
   `reconciled[]`.
2. **`GET /ontology`** — the store-level `wikis[]` array with each wiki's `version`,
   `valid`, `term` and four counts; `distinct`; `registrySchemaVersion: 4`.
3. **`GET /wikis/:id/ontology`** — one wiki's full body, including `wikiTerm`,
   `errors`, and each declaration's `forked` flag.
4. **`GET /engine/status`** — `ontology.wikis[]`, and `Degraded` (with the fixed
   sentence) iff any wiki is invalid.
5. **`SHOW CONSTRAINTS`** — the physical truth: the legacy `ont_*` names are gone, the
   wiki-scoped ones are present, and an `inert` entry in the record names any constraint
   that could not be replaced.

**A `state_report`-style summary, spelled:** the record answers *what moved* (per-wiki
copies, flags, relabelled rows, hash rewrites), the reads answer *what is now true*, and
`SHOW CONSTRAINTS` answers *what is enforced*. A migration that claims a relabel without
the row count, or a recreate without the catalog, is not acceptable — the M1/M2
precedent ("the drop is asserted against the schema, never against our own record
alone").

### 5.4 Refusals: the nine-row state table, and the half-forked store

**The open classifies the store-level record *before* it does anything else**, and the
table is exhaustive over the four properties that matter (B-1's fix — the *fresh* row is
why a new store opens at all; N-3 added the ninth, whose only tell is the per-wiki
records):

| `registry_schema_version` | `layout` | declarations on the store record | per-wiki records | verdict |
| --- | --- | --- | --- | --- |
| **4** | **`'per-wiki'`** | **absent** | **none** | **fresh — valid, not a fork candidate** |
| 1, 2 or 3 | absent | present (possibly `'[]'`) | none | **pre-fork — fork (§5.2)** |
| 1, 2 or 3 | absent | absent | none | **pre-fork (a store that never ran the ontology unit) — fork, zero counts** |
| 4 | `'per-wiki'` | absent | some | **forked — valid** |
| **1, 2 or 3** | **absent** | **present** | **some** | **corruption — refuse** (a per-wiki record set cannot predate format 4: the format lags the layout, and the pre-fork declarations were never retired) |
| 4 | absent | any | any | **corruption — refuse the open** (a format-4 store's layout is not optional) |
| ≤ 3 | `'per-wiki'` | any | any | **corruption — refuse** (the format lags the layout) |
| any | `'per-wiki'` | present | any | **corruption — refuse** (half-forked; never guess which side is authoritative) |
| any | unknown | — | — | **corruption — refuse** |

| further condition | outcome |
| --- | --- |
| two live wikis normalise to one wiki term | **refuse the open**, `refusedTerms` names both; a wiki rename is out of scope |
| an annotation row whose document cannot be resolved (orphan) | **not fatal** — reported; the row is left in place (§6.4's orphan rule) |
| two per-wiki records for one wiki | **data inconsistency** for that wiki (`valid:false`), not a refused open (the store is readable; the record says which wiki) |
| a `DROP CONSTRAINT` policy refusal | **inert**, recorded with relate's own text; the open proceeds and the declaration is served with the record naming it |
| any other DDL or write fault | **rollback** (relate's transaction); the open refuses; the next open is a clean first attempt |

### 5.5 Rollback, and the downgrade rule (rewritten from the measured parser)

- **Rollback is operational, and that is now stated as the whole story.** There is **no
  snapshot facility and no boot-time fault seam** on the relate path:
  `src/store/durable.rs` was deleted in `7cd23b8`, taking `swap_snapshot`, the snapshot
  writer and the injectable boot fault with it. The rollback procedure is therefore:
  **copy the store directory before the first open under a format-4 build**, and restore
  that copy if the open refuses. That is an operator action, recorded here, and any
  in-process rollback is the **transaction's** (relate's), not a snapshot's.
- **The downgrade rule, stated from the parser (H-5).** A **pre-4 binary** cannot read a
  store that carries a `wikiScope` record: `parse_registry_json_array::<
  OntologyMigrationRecord>(…)` is called **with `?`** (`store.rs:985-990`) against a
  **closed three-variant enum** (`src/ontology.rs:693-720`), so the unknown `kind` is a
  parse failure, and a parse failure is a **refused open** — not a `valid:false`, not a
  degraded read. **What a pre-4 binary *can* do** is open a store that is **fresh** under
  this build (format 4, `layout`, no declarations): there the version is *above its
  readable range*, which is the `ontology-surface-spec.md` §6.1 **data inconsistency** —
  it serves `valid:false` with the legacy floor and **still allows declarations** (the
  repair path). That is the residual **R-OW-7**'s new home: **not** the forked store
  (which refuses) but the fresh-4 store (which degrades and accepts writes into a record
  this build ignores). The operational rule is unchanged in spirit and narrower in fact:
  **do not run a pre-4 binary against a format-4 store.** The format number detects the
  first mistake, and the migration-kind enum refuses the second.
- **`unfork` is refused in v1** and priced as A-OW-6: a re-globalising migration would
  have to reconcile N declarations of one name into one — refusing on disagreement, which
  is exactly the case the fork exists to allow. It would be a lossy migration by
  construction.

### 5.6 The landed migrations this subsumes, and the per-wiki story for each

A store can arrive at this proposal in four states, and the fork must be correct for all
four. The rule is: **`wikiScope` is the only producer, and it performs every earlier
migration's work in its own pass** (H-7).

| arriving state | what the fork does | what happens to the landed record |
| --- | --- | --- |
| **format 3** (entity-scoped labels, the `labelScope` migration already run) | fork + wiki-scope relabel + hash/name rewrite | `labelScope` records stay **readable** in the log; no new one is written |
| **format 1 or 2** (the pre-B1 shared `:Ont_<type>` label, possibly pre-A1 type-scoped constraint names) | fork + **entity-scope** relabel **and** wiki-scope relabel in one pass (the row's own `entity` discriminator still decides `node`/`rel`), + hash/name rewrite + legacy-name reconcile (pre-A1, A1, pre-B1 and B1 forms) | the store never records a separate `labelScope`: **`wikiScope`'s `labels.legacyLabels` names every legacy form it moved**, so the move the 3→3 record used to state is stated here at 1/2 → 4 |
| **fresh (format 4, `layout`, no declarations)** | **nothing** — valid, not a fork candidate | none |
| **forked / half-forked** | **no-op** / **refused open** (§5.4) | unchanged |

- **`labelScope` is subsumed, not deleted.** Its `kind` stays in the enum and its records
  stay readable — a log entry is history and deleting it would be a second, silent
  migration. What changes is that **no build after this proposal produces one**, and the
  **function that produced it is deleted** rather than re-gated: `migrate_legacy_annotation_labels`
  fires on "recorded format below `CURRENT`" (`store.rs:876`), which at `CURRENT = 4`
  would fire on every format-3 store and write a `labelScope 3→4` — the opposite of this
  clause. The fork takes its **call site** (`store.rs:866-884`), so the open order is
  unchanged: load → fork → validate.
- **The two constants' semantics are unchanged and their values move together**:
  `REGISTRY_SCHEMA_VERSION_CURRENT` is what a **new** store's record is born at (4), and
  `REGISTRY_SCHEMA_VERSION_MIGRATED` is the **upper bound of the readable range** (4) —
  the R9 distinction survives, and neither is a trigger.
- **A `3 → 4` on a later per-wiki hard remove or rename is still `4 → 4`** (the R9 rule:
  a migration on a store already at the current format records the same number, because
  the record shape it writes is the one it already carries).
- **The per-wiki story for each landed record payload:** `removed` gains `wikiId`;
  `renamed` gains `wikiId` and its `moved` counts only that wiki's relabelled rows;
  `labelScope` is produced no more; `wikiScope` is new and carries `terms`, `forked`,
  `hashes`, `labels`. All four remain readable by `ontology_migrations()`; a record with
  no `wikiId` is a pre-proposal record and is read as store-wide (it was).

### 5.7 What this reopens, named and dated (M-7)

The ruling does not only reopen decisions; it reopens **invariants and consumer
obligations** that were written *against* the store-global registry — and one landed
sentence of the ontology contract itself, which **N-1** (revision 3) forces. They are
named here so a reader does not discover them by contradiction.

| reopened item | what it said | what is in force if this proposal is ruled | dated marker required in |
| --- | --- | --- | --- |
| `ontology-surface-spec.md` **§3.4** | ***"an identical redeclaration is the read-only no-op"*** — no commit, no token, no version bump | **narrowed, not repealed (N-1):** still true for the **pure** no-op; a declare that finds **`forked:true`** is a **provenance write** — it clears the flag and returns a token, with **no version bump and no hash change**. The contract's sentence becomes *"an identical redeclaration is the read-only no-op **unless it clears a provenance flag**"* | `ontology-surface-spec.md` §3.4 (a dated marker beside the sentence) |
| `wiki-export-review.md` **`D-EX-5`** | the artifact carries **counts + version + `registry_schema_version` only** | the wiki's **full definitions**, `valid`/`errors`, `definitions`, per-declaration `forked` | that record's §8 (a dated supersession, not an edit) |
| `wiki-export-review.md` **`D-EX-6`** | instances **out** of v1 | instances **in**, as the `instance` item kind | that record's §8 |
| `wiki-export-review.md` **`INV-EX-9`** | *"the ontology summary is store-scoped metadata, **not a state claim about this wiki's rows**"* | **exactly the opposite**: the block **is** this wiki's registry, and its `version`/`counts` **are** a claim about this wiki's declarations | that record's §6 |
| `wiki-export-review.md` **`WX-11(d)`** | *"`counts` describes **the wiki**, not the page"* — with the ontology block explicitly **outside** that claim | the ontology block **joins** the claim (it is the wiki's), while `watermark`'s byte-claim is **extended** to the pair of tokens | that record's §3 |
| `wiki-export-review.md` **`WX-3`** | the watermark is **one** committed token | the pin is **`(watermark, ontology_version)`**, both required, either moving ⇒ discard-and-restart | that record's §3 (a dated marker beside the token's definition) |
| `wiki-import-review.md` **`WI-9`** | the import writes **nothing** to the ontology | it writes the wiki's declarations **and** annotations, in the one transaction | that record's §3 |
| `wiki-import-review.md` **§10.1** | the import's projection **excludes** ontology rows and reports them as absent | the projection **includes** them, and reports an **inert** constraint as a projection difference | that record's §10 |

**And the round trip is a projection, not a byte-identity (M-7, OW-15):** canonical
declarations, names, labels and instance rows reproduce; the **enforced** schema may
differ where a constraint was inert; the `versions`/`migrations` history is copied, not
re-derived. A unit that claims more than that has over-claimed.

---

## 6. Wire surface

### 6.1 The route table delta

| # | verb + path | handler | mutating | request | success body |
| --- | --- | --- | --- | --- | --- |
| 47 | `GET /wikis/:id/ontology` | `wiki_ontology_read_handler` | no | none (no body) | plain JSON, the wiki's registry (OW-7) |

**Row numbering, stated once and then fixed (H-1).** This proposal lands **after**
settings (row 44 at their merge), export (45) and import (46), so its row is **47** on the
**post-import base** (46 rows / 39 distinct paths / 40 registrations). Revision 1 wrote
its numbers at `main` (41/35/36/40) and offered a "becomes 43 if the export lands first"
case; **that case is deleted** — the base is the post-import tree, and if a later unit
lands before this one the unit re-derives the absolute number at red time. The **delta** is
invariant: **+1 row, +1 distinct path, +1 registration, +1 non-exempt AUTH row, +4
executed**.

Appended after the last landed row, so every landed row keeps its position and bytes. The
guards, **by name** (lines are hints, L-4): `route_bijection_table_size`
(`tests/gnosis_server_conformance.rs`) asserts the table length — **46 ⇒ 47**;
`route_bijection_paths_pairwise_distinct` and
`route_bijection_handlers_pairwise_distinct` stay true (the new path carries one verb, one
handler); `route_bijection_pregrowth_rows_keep_their_positions`
(`tests/a2_override_routes_conformance.rs`) asserts the append rule; and
`src/server.rs::route_bijection`'s **own doc block** states the census figures (41 / 35 /
36 / 40 on this branch) and moves in the same unit (L-3). **A dangling reference to note:**
`route_bijection_pregrowth_rows_keep_their_positions`' docstring points at
`tests/u4_cursor_paged_reads_conformance.rs:2445-2466`, and **that file is not present on
this branch** — a pre-existing test-record defect, recorded here so a reader does not go
looking for it. **`ENGINE_ENDPOINTS` stays 11** (this is not a CRUD path and not an
override row).

**The six landed ontology rows do not move.** `GET /ontology` keeps row 23 and its
position; the three declaration rows (24/25/26) and the two instance rows (27/28) keep
their paths, methods and handler names; their **args** gain `wikiId` (declarations **and**
the instance read, OW-8/OW-9) or nothing (the instance write).

### 6.2 Bodies and spellings

- **New bodies stay camelCase** (`ontology-surface-spec.md` §3.2's rule for new wire
  bodies); the export's ontology block stays **snake_case** (the WX-5(v) divergence,
  unchanged).
- **`wikiId` is camelCase on the wire and `wiki_id` in the store** — the landed
  `wiki_id`/`wikiId` split, unchanged.
- **`wikiTerm`** is a new camelCase key on the per-wiki body; the export's block spells it
  `wiki_term`, and the store-level `wikis[]` entry spells the same value `term`.
- **`GET /ontology`** keeps every landed key and gains **`distinct`** and **`wikis`**
  (§OW-7). Its `registrySchemaVersion` moves to **4**.
- **`ontology_version`** is a new required key on every export page (OW-14), beside the
  landed decimal `watermark`.
- **An unknown query param is ignored** (the U4 rule); a stray `wikiId` on
  `GET /ontology` does not filter (§OW-7) — but on `GET /ontology/instances` it is
  **required** (OW-9) and its absence is a `400`.

### 6.3 Refusals: no new §11 row, and the placement rule

| case | outcome | home |
| --- | --- | --- |
| absent/empty/non-string `wikiId` on a declaration | 400 `validation_error` naming `wikiId` | `payload.error` in the F2 envelope |
| absent/empty `wikiId` on `GET /ontology/instances` | 400 `validation_error` naming `wikiId` | **top level** (a plain-JSON read) |
| unknown `wikiId` (either) | 404 `wiki_not_found` | the landed row |
| declaration into a wiki whose registry is `valid:false` | **allowed** (repair path, `ontology-surface-spec.md` §6.4) | — |
| instance write into a `valid:false` wiki | 503 `engine_unavailable` | the landed class |
| instance write whose type is tombstoned **in that wiki** | 400 `validation_error` | `ontology-surface-spec.md` §6.3 |
| a `should` rule naming a type absent **from its own wiki** | 400 `validation_error` | `engine-wire-contract.md` §14.11 clause 3 |
| a wiki-term normalisation collision | 400 `validation_error` naming both wikis | OW-5 |
| durable commit failure | 503 `persistence_unavailable` | §11's 22nd row |

**`StoreError` stays 24 variants, `code_table()` stays 24 rows, `wire_code()` gains no
arm.** "Unknown wiki" is the landed `wiki_not_found`; "no wiki term" is a
`ValidationError`. No new code — the discipline `ontology-surface-spec.md` §3.6 already
fixed.

### 6.4 Consumer obligations, stated

1. **`GET /ontology`'s `counts` counts copies, not names (M-4).** After copy-all, one type
   declared in one wiki exists in N, so a store-wide `nodeTypes: 3` on a 3-wiki store can
   mean **one** distinct type. `distinct` is the by-key count and is the number to read
   for "how many kinds of thing does this store know"; `counts` is the number of
   **declaration rows** the store holds. A consumer that needs one wiki's ontology calls
   `GET /wikis/:id/ontology`. **C-6** is where the user chooses whether the shape stays
   (both keys) or narrows (copies only, documented).
2. **The status key's `counts` is the copy sum** (OW-13) — `distinct` is **not** on the
   status key, because that key is frozen at one additive sub-key.
3. **A consumer must not infer** that two wikis sharing a type name share a declaration:
   they are two rows, and one may be `forked` while the other is authored.
4. **`ontology_version` is required** on an export page and must be compared with
   `watermark` as a **pair** (OW-14).
5. **The wire appendix** (`engine-wire-contract.md` §14.7) gains **one clause** for the
   new route and the `wikis[]`/`distinct` keys, in the same unit as the route, per the F2
   additive-goldens rule. This branch does not edit it.

---

## 7. Census

### 7.1 Every figure that moves (primary table: the post-import base)

| figure | before | after | why |
| --- | --- | --- | --- |
| `route_bijection()` rows | **46** | **47** | OW-7's appended read |
| distinct paths | **39** | **40** | one new path |
| live `router()` `.route(` | **40** | **41** | one registration |
| non-exempt AUTH rows | **45** | **46** | the new read is non-exempt |
| AUTH executed | **287** | **291** | four new AUTH cells (§7.3) |
| AUTH caps | **400** | **400** | re-budgeted across the **seven** pinned terms (§7.3) |
| `registrySchemaVersion` | **3** | **4** | OW-5/OW-16 |
| readable format range | `1..=3` | `1..=4` | §5.1 |
| migration `kind` set | 3 | **4** (`wikiScope`) | OW-16 |
| `ANNOTATION_IDENTITY_COLUMNS` | **10** | **11** | OW-6 (B-2) |
| per-wiki registry records | 0 | **one per wiki** | OW-1 |
| annotation labels | `Ont_<entity>_<type>` | `Ont_<entity>_<w>_<type>` | OW-5 |
| compiled constraint names | `ont_<entity>_<type>_<prop>_<kind>` | `ont_<entity>_<w>_<type>_<prop>_<kind>` | OW-5 |
| export item kinds | 2 (`document`, `fact`) | **3** (`+instance`) | OW-14 |

**Unmoved, and asserted as unmoved:** `INIT_CONSTRAINTS` **7** (8 only under `C-4(b)`);
`RESERVED_ROUTE_COUNT` **22**; `RESERVED_WIRE_CODE_COUNT` **22**; §11 code table **24**;
`StoreError` **24**; closed `/changes` `kind` set **21**; `ENGINE_ENDPOINTS` **11**;
`BATCH_METHODS` **8**; `MAX_VERSION_ENTRIES` **256**.

**`RESERVED_ROUTE_COUNT` / `RESERVED_WIRE_CODE_COUNT` do not move, and no code is
added.** The reserved 22/22 are the *pre-ontology* set the constants pin
(`src/ontology.rs:124`, `:307`); the ontology family appended its rows beside them and
this proposal appends one more beside them. **Prefer none, and none is needed:** every
refusal above is an existing class (§6.3).

### 7.2 The test sites that count, assert or assume the global registry, **by name**

The durable artifact is this list, not the numbers. **Line numbers are hints**: they were
accurate at the base named in §0 and *will* drift; the unit locates each site by name and
re-derives the literal (L-4).

**Route / auth census:**

- `tests/auth_transport_conformance.rs` — `TOTAL_ROWS` `46 ⇒ 47`, `NON_EXEMPT_ROWS`
  `45 ⇒ 46`, `ROUTER_ROUTE_CALLS` `40 ⇒ 41`, `DISTINCT_PATHS` `39 ⇒ 40`,
  `TWO_VERB_PATHS` **unchanged** (the new path carries one verb), and the
  request-encoding class sums gain **one** in the plain-JSON read class.
- `tests/props_auth.rs` — `NON_EXEMPT_ROWS` `45 ⇒ 46`, `AUTH_EXECUTED_TOTAL`
  `287 ⇒ 291`, and the **seven** pinned caps (the `pinned_caps` array, hint `:3807`)
  re-derived so their **sum** still reaches `AUTH_CAP_TOTAL` **400** (M-3: the five
  `B_AUTH_IM44..48` are **not** the whole vector — `[97,40,31,45,92,40,55]` at this base,
  `[89,40,31,61,84,40,55]` on this branch, each summing 400).
- `tests/gnosis_server_conformance.rs` — `route_bijection_table_size` `46 ⇒ 47`; the
  pairwise-distinct guards stay true.
- `tests/a2_override_routes_conformance.rs` — the append-rule guard
  (`route_bijection_pregrowth_rows_keep_their_positions`) stays true; its docstring's
  pointer to `tests/u4_cursor_paged_reads_conformance.rs` is a **dangling reference** on
  this branch (§6.1).
- `src/server.rs::route_bijection`'s **doc block** — states 41 / 35 / 36 / 40 on this
  branch and moves with the route (L-3).

**The registry's store-global assumption:**

- `tests/ontology_surface_conformance.rs` — **88** `.ontology_registry()` calls (102
  across the six files), every store-wide count/name/version assertion retargeted to a
  wiki; the **six direct** `:Meta{name:'ontology_registry'}` reads/writes move to the
  per-wiki record (or deliberately keep the store-level record to exercise §5.4);
  `reserved_set_matches_the_tree` **unchanged** (the reservation is store-global);
  `ontology_read_empty_registry_is_version_zero` and
  `ontology_read_lists_every_reserved_builtin` retargeted to the per-wiki body;
  `registry_survives_reopen` becomes **per wiki**;
  `legacy_shared_label_annotations_are_migrated_at_open` gains the wiki-scoped label as
  the **second** legacy form (and becomes the **fork**'s cell, T-OW-51);
  `hard_remove_migration_record_is_durable`,
  `a_migration_never_touches_the_reserved_seven` and
  `status_is_never_ready_on_an_invalid_registry` gain the wiki term.
- `tests/props_ontology.rs` — the direct `:Meta{name:'ontology_registry'}` seed (hint
  `:2745`) moves to the per-wiki record; every declaration/idempotency property gains the
  wiki term in its generator.
- `tests/a2_residual_cleanup.rs` — the fresh-store `registrySchemaVersion == 3` assertion
  becomes **4**; the direct `:Meta` format write moves to the store-level record; the
  `REGISTRY_SCHEMA_VERSION_CURRENT` and `counts.node_types` assertions follow the new
  constants.
- `tests/a2_fact_hardening.rs` — the `counts.node_types` assertions gain a wiki.
- `tests/ontology_wire_conformance.rs` — every `GET /ontology` body assertion gains
  `distinct` and `wikis[]`, and the format 4; the declaration bodies gain `wikiId`; the
  instance read gains its required `wikiId`.
- `tests/ontology_live.rs` — the live `nodeTypes` literal and the live declaration
  sequence gain the wiki argument.
- `tests/blind_ontology_facts_greens.rs` — the `registrySchemaVersion` key sets, the
  four-count literals and the schema-version pins move.
- `tests/wire_conformance.rs` — the three V-8 literals and
  `health_report_shape_frozen` gain `ontology.wikis[]`.
- `tests/auth_transport_conformance.rs`, `tests/props_auth.rs`,
  `tests/blind_auth_transport_greens.rs` — the three live key-set assertions gain the
  sub-key.
- **`tests/wiki_export.rs`** *(on the **export unit's tree**, `spec/wiki-export` — **not
  carried by this branch**, so the unit re-derives it)* — the `ontology` key set is
  pinned to exactly `{counts, registry_schema_version, version}`; OW-14 **replaces** that
  set (the block grows definitions, `valid`, `errors`, `definitions`, `wiki_term`,
  `wiki_id`) and the page gains `ontology_version`.
- **`tests/blind_wiki_export_greens.rs`** *(same tree)* — asserts
  `registry_schema_version == 3` in the exported block; moves to 4 and to the per-wiki
  block.
- **the should-have view sets** (`tests/should_have_view.rs`,
  `tests/blind_should_have_view_greens.rs`) — `typeResolvable` is computed against the
  rule's **own wiki** (OW-10); the existing cells that pass on a single-wiki store stay
  valid, and the unit adds the two-wiki case (T-OW-24/T-OW-25).
- **`src/relate/port.rs`** — the five public ontology signatures
  (`declare_ontology_type`, `declare_ontology_property`, `declare_ontology_constraint`,
  `assign_ontology_instance`, `list_ontology_instances`) gain the wiki term; the
  `list_ontology_instances` signature is the accessor OW-9 requires.
- **`src/relate/store.rs`'s pre-write duplicate check** (hint `:4100-4140`) — builds its
  label predicate from `(entity, type)` and must take the wiki term (L-2, the reviewer's
  seventh site).
- **`tests/batched_writes.rs`** and **`tests/props_batch.rs`** — the batch's ontology ops
  ride the same declaration/instance paths, so their `wikiId` plumbing moves with the
  routes (no `BATCH_METHODS` change).

**Explicitly unmoved (assert them unmoved):** `tests/blind_should_have_rules_greens.rs`
(`CHANGE_KINDS` 21), `tests/props_er01.rs`, `tests/should_have_rules.rs` (no new
`/changes` kind); every `INIT_CONSTRAINTS`-7 assertion; the `RESERVED_*` constants; the
`INIT_CONSTRAINTS` row of `reserved_set_matches_the_tree`.

### 7.3 The budget, and how the caps are held

Four new AUTH cells (the new read × the four request classes it can meet: authenticated
200, 401, 404 unknown wiki, 200 empty-wiki). `287 ⇒ 291`. The caps are held at **400** by
re-budgeting the **seven** pinned terms so their **sum** is unchanged — the `P-IM-47`
precedent (a cap row moves, the total does not), with the vector named **in full** because
the five `B_AUTH_IM*` constants are not the whole of it (M-3). The **unit** re-derives every
literal at red time; this document states the *sites*, and a reader who finds a site
missing from §7.2 has found a gap in **this** record.

---

## 8. Invariants

| # | invariant | home |
| --- | --- | --- |
| **INV-OW-1** | **One wiki, one registry, one vocabulary.** A declaration in wiki A is invisible to every read, rule, validation and write in wiki B — no route, projection, status key or migration path crosses the boundary except the fork (once) and an export/import of A's own artifact. | OW-1, OW-3–OW-6 |
| **INV-OW-2** | **No declaration is lost, and no old read changes its answer** across the fork. Every type in the pre-fork record exists in every post-fork wiki; every rule that resolved `true` still resolves `true`; every annotation reads under the same identity with the same values; and every `version` and `versions` length is **unchanged** (the fork is a field rewrite, not a re-declaration). | OW-16, §5.2 |
| **INV-OW-3** | **A physical rule governs only its own wiki's rows.** For any two wikis holding the same `(entity, type)` with different declarations, neither wiki's compiled `unique`/`exists`/`key` is violated, refused or made inert by the other's rows. | OW-5, OW-6 |
| **INV-OW-4** | **Reserved means reserved, in every wiki.** The 4/9 kinds, the field set, the 7 constraints, the 22 reserved routes and 22 reserved codes are identical in every wiki's reading; no wiki shadows, redefines or drops one. | OW-1, §2.3, `ontology-surface-spec.md` §5.5 |
| **INV-OW-5** | **The format is one number.** Every per-wiki body and the store-level body serve the same `registrySchemaVersion`; no wiki invents a format; a value above the readable range is `valid:false`, never a silent accept. | OW-2, §5.1 |
| **INV-OW-6** | **Idempotency survives the fork.** For every type, property and constraint that existed pre-fork, an identical redeclaration post-fork is `200 applied:false` — never a `409` — because the hash preimage moved **with** the rewrite, on the declarations **and** on the log. | OW-3, OW-4, OW-5, §5.2 step 4 |

> **ERRATA 2026-12-24 — INV-OW-6 and T-OW-7 versus N-1's provenance write.**
> The first identical redeclaration of a **forked** declaration is **not**
> `applied:false`: it is the provenance write (OW-8's second arm / OW-16), which
> **commits**, returns a token with `applied:true` and
> `derived:{unchanged:true}`, clears `forked`, and leaves the hash, version and
> log untouched. Only the **second** identical declare is the pure no-op and
> reads `applied:false`. INV-OW-6's "an identical redeclaration post-fork is
> `200 applied:false`" is therefore **narrowed** to "… is either the provenance
> write (first) or `applied:false` (second)", and T-OW-7 asserts the second
> declare. The 409 claim is unchanged: a stale hash would still be a bogus
> `409`.
| **INV-OW-7** | **`valid` is per wiki, and `Degraded` is store-level.** A wiki's `valid:false` never refuses a sibling's instance write; the engine still reads `Degraded` while any wiki is invalid. | OW-6, OW-13 |
| **INV-OW-8** | **The wire is unmoved except where named.** No new §11 code, `StoreError` variant, `/changes` kind, `ENGINE_ENDPOINTS` row or batch method; the six landed ontology routes keep their rows, paths, methods and handler names. | §6 |
| **INV-OW-9** | **The artifact is the wiki's, and its provenance is visible.** An export of wiki W contains W's declarations (each flagged `forked` or not), W's instances and no *other* wiki's authored vocabulary — **except** the flagged pre-fork copies C-1 permits; a re-export after a successful import reproduces the same canonical declaration block. | OW-14, OW-15, C-1 |

---

## 9. Risks and alternatives

### 9.1 Risks

| # | risk | mitigation |
| --- | --- | --- |
| **R-OW-1** | **The hash rewrite is skipped or partial**, so every redeclaration of a pre-fork type is a `409` and the declaration surface appears broken. | INV-OW-6 is a cell over an arbitrary pre-fork store (P-OW-2); `hashes.rewrittenDeclarations` + `rewrittenLogEntries` are asserted equal to the declaration and log-entry counts at fork. |
| **R-OW-2** | **The relabel misses a row** (an edge annotation whose `src_doc` is in another wiki, a node annotation on a document deleted between reads), leaving a legacy label a later read never scans. | The relabel reads the **whole** `Ont_*` label space, not a per-wiki subset; the record's `moved` is the statement's own `count(v)`; a post-migration scan asserts zero legacy labels remain; orphans are reported, not deleted. |
| **R-OW-3** | **A native constraint cannot be recreated** under the wiki-scoped name, so a wiki silently loses enforcement. | `inert` is recorded with relate's own text and served beside the declaration; the migration never drops a declaration to go green; a cell asserts the inert entry is present and the declaration still reads; **and the round trip is a projection, not byte-identity** (§5.7), so an inert constraint is a reported difference rather than a silent one. |
| **R-OW-4** | **Two per-wiki records for one wiki** (no native uniqueness unless `C-4(b)`), so a write lands in one and a read serves the other. | `MERGE` under `ontology_lock` on a single-writer-leased store; the boot validator and every validity read detect duplicates and serve `valid:false` naming the wiki; a cell seeds the duplicate. **`C-4` is where the user may close it with DDL.** |
| **R-OW-5** | **Wiki-term collisions** (`wiki-1`, `wiki_1`, `Wiki-1` normalise to one term) make two wikis share a label and reintroduce the coupling OW-5 removes. | The normalisation rule plus a collision refusal at declare and at fork; a cell drives the collision through both paths. |
| **R-OW-6** | **The fork copies N × M declarations with no cap anywhere** (M-10), and relabels every annotation, so a large store's open becomes slow or memory-heavy. | The relabel is one statement per label (the M2/B1 shape, `SET`/`REMOVE`, no per-row loop); the record counts what it moved; **a bench is owed** (§11.3) with a stated budget; **a per-wiki declaration cap is a named follow-up**, not an assumption; and **C-3** is where the user rules whether the open may block for as long as it takes. |
| **R-OW-7** | **A pre-4 binary against a format-4 store.** On a **forked** store it **refuses the open** (the closed migration-kind enum, parsed with `?`, §5.5). On a **fresh** format-4 store it opens, serves `valid:false` (above-range ⇒ data inconsistency) and **can accept declarations into a record this build ignores**. | The forked case is closed by the enum; the fresh case is a **recorded residual** with the operational rule "do not run a pre-4 binary against a format-4 store". The format number detects the mistake; nothing prevents it. |
| **R-OW-8** | **`GET /ontology`'s `counts` changes meaning** (one registry's counts → a sum of N copies), so a consumer's "the store has 3 types" can mean one distinct type on a 3-wiki store. | `distinct` is served beside it (M-4); the obligation is stated (§6.4 item 1); the goldens move in the same unit; **C-6** is where the shape is ruled. |
| **R-OW-9** | **The per-wiki `should` registry** breaks a rule that a *store-wide* enumeration used to satisfy — a rule in A targeting a type only B declared. | That declare becomes a **400 in A** — the intended correction — but it is a **behaviour change for existing rules**: the fork copies every declaration to every wiki, so **no existing rule loses its target** (INV-OW-2); only a *new* rule in A naming a type A does not hold is refused. Stated so "existing" and "new" are visibly different. |
| **R-OW-10** | **`D-EX-5`/`D-EX-6` reopening invalidates a landed, approved contract** (export gate 1 CLOSED, 2026-12-22), four of its invariants/obligations (`INV-EX-9`, `WX-11(b)/(d)`, `WX-3`), and an in-flight unit. | The reopening is **explicit, dated and enumerated** (§5.7), the old decisions stay verbatim as records, and the export unit's own census/goldens are re-derived in the unit that lands the change — the item stream's `kind` openness makes the addition **non-breaking by construction** (§1.3 item 8). |
| **R-OW-11** | **The fork's disclosure**: copy-all hands every wiki a flagged copy of vocabulary another wiki authored, and OW-14 then ships it off the installation — the exact class F-5 removed the body for. | **Stated, priced, and put to the user as C-1**: the `forked` flag and the `definitions` marker make it **visible**, and a consumer can filter; the alternative (fork-per-use) strands rule targets (A-OW-3). A unit must not describe the artifact as "this wiki's own vocabulary" without the marker. |
| **R-OW-12** | **The two-token pin can be read as one**: a consumer that compares only `watermark` is non-conformant and can splice an instance write into a page boundary. | OW-14 makes `ontology_version` **required** on every page and states the discard-and-restart rule for either token; T-OW-49 drives an annotation write between two pages and asserts the splice is detected. |

### 9.2 Alternatives (priced, and refused or parked)

| # | alternative | why it is not taken |
| --- | --- | --- |
| **A-OW-1** | **`?wikiId=` on `GET /ontology`** instead of a new path | Zero census movement — and the wiki becomes an **optional filter** on a store-level path, so an omitted parameter silently means "all wikis". Every other per-wiki read in the engine is path-scoped (§1.3 item 7); the cheapness buys the one ambiguity the ruling exists to remove. **Parked, not refused:** if the route census is the binding constraint this is the fallback, and its cost is the ambiguity. (The instance read takes the *required*-argument form, which is why it is not this case — OW-9.) |
| **A-OW-2** | **Store-global constraints, per-wiki types/properties** (format stays 3, no physical migration) | Cheapest of all — and wrong: one wiki's `exists`/`key` judges a sibling's rows (OW-5's reason). It is the M1 defect at the wiki axis, and B1's landing is the precedent that says a shared physical artefact must carry the discriminator. |
| **A-OW-3** | **Fork-per-use** (each wiki gets only the types its instances use) | Smaller records and **no disclosure** — and it **strands a type that has no instances but is a `should` rule's target**, flipping a live rule's `resolvable` to `false` and silently changing what the incomplete view reports. An old read changing its answer is exactly what a fork must not do (INV-OW-2). **This is C-1's priced alternative**, and if the user takes it the fork rule changes in §5.2 step 3. |
| **A-OW-4** | **Refuse the fork when a type has instances in two wikis** | "Cleanest" and worst: one of the two wikis becomes `valid:false` **because of the migration**, i.e. data loss by migration. |
| **A-OW-5** | **A store-global index record** listing per-wiki registries | A second stored place where "which wikis have an ontology" lives; either authoritative (so the per-wiki records are not) or derived-and-drifting. `gnosis.md` §4.2.7.2, and `WX-6`'s own warning. |
| **A-OW-6** | **An `unfork` migration** (re-globalise by union) | It must reconcile N declarations of one name into one, refusing on disagreement — the case per-wiki scope exists to permit. Lossy by construction; rollback is the directory copy (§5.5). |
| **A-OW-7** | **Make the annotation label `<wiki>` only** (`Ontw_<wiki>`) with no type segment, one label per wiki | Fewer labels, and it destroys the per-type read (`GET /ontology/instances?type=…` would scan every annotation in the wiki) and every per-type constraint (a constraint is label+property, so two types' `email` collide). Refused. |
| **A-OW-8** | **Reconcile `schemaId` with the ontology namespace** | Makes the engine interpret a consumer schema — refused by `WIKI-COMPILATION-REFUSED` (`engine-wire-contract.md` §14.12) — and creates a second source of truth for "what this wiki's schema is" (OW-17). |
| **A-OW-9** | **Carry the ontology in export/import in v2** (definitions now, instances later) | Legitimate and cheaper: it leaves a restored wiki **without its annotations**, which is the half-backup `D-EX-7` refused — now for the part the ruling just made wiki-specific. **This is C-5's alternative.** |
| **A-OW-10** | **A `:Change` row per annotation write** (instead of the two-token pin) | It would make the watermark alone sufficient — at the cost of the closed kind set 21 ⇒ 22, three test families re-censused, and `ontology-surface-spec.md` §3.4's "no feed row for ontology writes" broken for instance writes. **Refused, not forbidden** (OW-14 prices it); a unit that finds the pair insufficient returns to this gate. |

---

## 10. The six decisions — **DECIDED 2026-12-23, all as recommended**

**Ruled.** The user decided all six on **2026-12-23**, each as recommended; the decision
record at the top of this file is the one-line version and this section is the priced one.
**The "recommended" column is the ruling**; the alternative column is **retained verbatim
as the dated record of what was not taken** — it is no longer a live option, and a later
unit that wants one of those alternatives needs a **new gate-1 review**, not a quotation of
this table. **No code is authorised by the ruling**: the unit needs its own go-ahead (§12).

The nine `D-OW-n` questions of revision 1 are **settled** (§10.2) — they are the contract
above, not questions.

| # | question | **DECIDED 2026-12-23 — as recommended** | the alternative as priced, retained as the dated record |
| --- | --- | --- | --- |
| **C-1** | **May a per-wiki artifact carry the pre-fork *global* vocabulary?** Under copy-all, wiki A's registry holds flagged copies of declarations **wiki B authored**, and OW-14 ships them. This is F-5's class (the artifact leaves the installation), created by the only migration rule that loses nothing. | **Yes, with provenance and a filter**: every copied declaration carries `forked:true` + `forkedAt`, the artifact carries the flags and a derived block-level `definitions:"own"\|"inherited"`, and a consumer may filter to `"own"`. The store **records** the disclosure (`wikiScope.forked[]`), and `GET /wikis/:id/ontology` shows each declaration's flag. **Cost:** an extra field on every declaration, a redeclaration clears it, and a consumer that ignores the marker sees inherited vocabulary as the wiki's own. | **(a) Accept with a new, named F-5 exception** and no flags: cheapest, and the artifact can no longer distinguish "A declared this" from "A inherited this" — the disclosure is then **unbounded in time**, because nothing changes when B later hard-removes its copy. **(b) Fork-per-use** (A-OW-3): no disclosure at all, and a `should` rule's zero-instance target becomes unresolvable — a live rule's `resolvable` flips and the incomplete view silently reports less. **(c) `definitions` marker only** (no per-declaration flag): one bit for the whole block, so a wiki with one inherited type is marked "inherited" forever, including for the vocabulary it authored. |
| **C-2** | **Does the instance read get a wiki term, and in which form?** After copy-all every type name is in every wiki, so `GET /ontology/instances?type=…` is ambiguous on **every** multi-wiki store, and revision 1's "require `documentId` when ambiguous" made "all `Person` instances in this wiki" a permanent `400`. | **One required argument**: `GET /ontology/instances?wikiId=…&type=…`, absent ⇒ 400 naming `wikiId`. **Census: nothing moves** (no new row). The accessor `list_ontology_instances(wiki, …)` is its implementation and is no longer lib-only. **Cost:** a breaking argument change for the shell (the same class as the declaration `wikiId` requirement), and the route family is split — reads take the wiki as an argument while the new registry read takes it as a path segment. | **(a) One route** `GET /wikis/:id/ontology/instances`: +1 row (47 ⇒ 48 if the registry route lands first), +1 path, +1 registration, +1 AUTH row, +4 executed; and the family becomes symmetric with the registry read. **(b) Keep `documentId` required when ambiguous** (revision 1): zero census, and the engine cannot answer the question the surface exists for — refused. **(c) Serve `type` unqualified across all wikis** (a union, with each item's `wikiId`): one route, and it re-introduces a cross-wiki read on a per-wiki surface — refused. |
| **C-3** | **May the fork take the store offline for an unbounded time?** The fork is one transaction at open; it copies N × M declarations (**no cap exists**, M-10) and relabels every annotation; the store is unavailable while it runs. | **Yes, with a stated budget — and the budget is a compile-time constant, not a configuration form (N-2, revision 3):** the acceptance criterion is ≤ **5 s per 10 000 annotations** on the reference box (the L8 precedent's shape), pinned as **`FORK_WALL_CLOCK_CEILING`** — a **fixed constant**, *not configurable*, with **no configuration read**, **no `GNOSIS-SERVER-*` key**, **no sixth configuration form and no configuration census movement**; the bench reports the **margin** against it (measured ÷ ceiling), and the fork **records its own elapsed time** (`tookMs`) in the `wikiScope` record and the open's diagnostic so an operator sees the cost. **The ceiling is a bench acceptance, not a runtime gate** — a compile-time constant cannot adapt to a store, and a runtime refusal would refuse the open for precisely the large stores the fork is riskiest for; a store that exceeds the budget is a **return to this gate** for the unit, not an unopenable store. **Cost:** an operator with a large store must fork offline in a maintenance window once, and the elapsed time is reported rather than bounded at run time. | **(a) No budget at all**: simplest, and a multi-minute open is indistinguishable from a hang — the state a disaster recovery is least able to diagnose. **(b) A paged, resumable fork**: no long transaction, and it produces exactly the **half-forked** store §5.4 must refuse — refused. **(c) A per-wiki declaration cap first** (e.g. 64 types / 512 properties): bounds the work, and it is a **new contract surface** with its own refusals, which this proposal does not own. **(d) A sixth configuration form** for the ceiling: operationally tunable, and it moves the closed configuration set, `P-TP-6`'s witness and the `GNOSIS-SERVER-*` decision row — a configuration census this proposal does not own. |
| **C-4** | **May `INIT_CONSTRAINTS` grow 7 ⇒ 8, to put a native `UNIQUE` on the per-wiki registry's `(name, wiki_id)`?** Today the one-record-per-wiki rule rests on `MERGE` + `ontology_lock` + relate's single-writer lease, and a hand-edited duplicate is reported rather than prevented. | **No — keep 7.** The guarantee is real for every path this build writes, the duplicate is detected and reported per wiki (`valid:false`, naming the wiki), and the reserved table stays untouched (`reserved_set_matches_the_tree`, the `ontology-surface-spec.md` §1.4 prose table, the §5.5 reserved list all stay byte-identical). **Cost:** a hand-edited store can hold two records for one wiki until the next validity read; the operator repairs it. | **Yes, add it.** Cost, in full: `INIT_CONSTRAINTS` **7 ⇒ 8**, the `ontology-surface-spec.md` §1.4 table and its prose, `reserved_set_matches_the_tree` and the §5.5 reserved list all move; a store created before the eighth constraint gains it lazily at open (`IF NOT EXISTS`), which is a **new open-time DDL step on every store**; and the reserved set's "22/22, 4/9, seven" identity becomes "eight" in every record that states it. It is **legal** — §1.6 forbids changing the seven, not adding beside them (M-2) — and it is the only way to make the uniqueness a *physical* guarantee. |
| **C-5** | **Do export and import carry the ontology in v1 — definitions *and* instances, or definitions now and instances later?** | **Both, in v1**: the `instance` item kind, the per-wiki instance accessor (required by OW-9 anyway), and the pinned `(entity, type, documentId, nodeId\|edgeKey)` order. The round trip becomes available as a **projection** (§5.7). `D-EX-5`/`D-EX-6`/`WI-9`/`INV-EX-9`/`WX-11(d)` become dated records. **Cost:** the accessor work `D-EX-6` priced (a wiki term, a pinned order, a count), one more item family in the artifact, and the two-token pin (OW-14). | **(a) Definitions now, instances later** (A-OW-9): cheaper, and a restored wiki has **no annotations** — half a backup for exactly the part the ruling made wiki-specific, which `D-EX-7` refused in principle. **(b) Both in v2**: the export/import units then land against a store-global assumption that is false, forcing a second reopening. **(c) Neither**: the artifact would carry counts of a registry that is no longer the store's — not even the old contract. |
| **C-6** | **May `GET /ontology`'s `counts` change meaning to "the sum of per-wiki copies"** (so one type in a 3-wiki store reads 3), with a new `distinct` object carrying the by-key count? | **Yes — `counts` = copies, plus `distinct` = by key.** Both are derived per read; the existing keys keep their type; a consumer that wants "how many kinds of thing" reads `distinct`, and one that wants "how many declaration rows" reads `counts`. **Cost:** one more additive key, and the consumer obligation is a **meaning change** for `counts` that a consumer must be told about (§6.4). | **(a) `counts` = copies only, documented**: smallest surface, and every consumer that reads `counts.nodeTypes` as "the store's types" is silently wrong by a factor of N. **(b) `counts` = distinct only** (the current *reading*, new arithmetic): the key keeps the meaning a reader expects, and it can no longer answer "how much vocabulary does this store hold" — the number the export's summary used to give. **(c) Drop `counts` from the store-level body** and serve only `distinct`: breaking for every existing consumer and golden. |

**What is *not* offered, and why.** The user is not being asked whether the ruling applies
— it is ruled. Nor are the nine settled questions re-opened: they are the contract above
(§10.2). The six above are the ones where two defensible answers remain **after** the
contract is fixed, and each is priced so the cost of the alternative is visible.

### 10.1 What each answer changes, mechanically

**As ruled.** The middle column is what **is** in force from 2026-12-23; the right column
is what a later gate-1 review would have to re-open.

| decision | **as ruled 2026-12-23** | if the alternative were taken instead (**not in force**) |
| --- | --- | --- |
| **C-1** | OW-16 step 3 keeps `forked`, OW-14 keeps `definitions`; **no census movement** | (a) delete the flag and the marker — OW-16/OW-14 lose a field, no census movement; (b) **rewrite OW-16 step 3 and §5.2's three reasons**, re-open A-OW-3, and accept `resolvable` flips; (c) keep the block marker only |
| **C-2** | OW-9 as written; **no census movement** | (a) **+1 route** (row 47 ⇒ 48, paths 40 ⇒ 41, router 41 ⇒ 42, AUTH 46 ⇒ 47, executed 291 ⇒ 295) and OW-9's argument becomes a path segment |
| **C-3** | §5.2 gains the fixed `FORK_WALL_CLOCK_CEILING`, the recorded `tookMs`, and §11.3's bench margin as the acceptance (no configuration census moves) | (a) the budget disappears and R-OW-6 becomes an unbounded risk; (c) a new contract surface this proposal does not own; (d) a sixth configuration form moves the closed configuration set, `P-TP-6`'s witness and the `GNOSIS-SERVER-*` row |
| **C-4** | OW-1's uniqueness sentence stands; `INIT_CONSTRAINTS` stays 7 | `INIT_CONSTRAINTS` **7 ⇒ 8**, `reserved_set_matches_the_tree`, the §1.4 table, §5.5's list and every "seven" in this record move |
| **C-5** | OW-14/OW-15 as written; §5.7's reopening stands | (a) OW-14 drops the `instance` kind and OW-15 drops the annotation path; §5.7 keeps `D-EX-6` standing |
| **C-6** | OW-7 keeps `distinct` + `wikis[]`; §6.4 item 1 stands | (a) `distinct` is deleted; (b) `counts`' arithmetic becomes by-key; (c) `counts` leaves the store-level body (breaking) |

### 10.2 The nine questions of revision 1, settled (dated record, 2026-12-23)

Revision 1 asked nine questions (`D-OW-1`…`D-OW-9`). They are **closed by this revision's
contract**; each is recorded here with where its answer now lives and what changed in
revision 2.

| revision-1 question | settled as | where | what revision 2 changed |
| --- | --- | --- | --- |
| **D-OW-1** registry key shape | per-wiki record + one store-level format/log record | OW-1, OW-2 | the store-level record's **creation** state is now specified (B-1); the per-wiki record loses the format and the log (M-1); the "forbidden DDL" reasoning is corrected (M-2) |
| **D-OW-2** identity + hash term | wiki term first in every key and preimage; hashes rewritten at fork | OW-3, OW-4, OW-5 | the rewrite now covers **log entries** and **served names**, and is a **field rewrite, not a re-declaration** (M-6) |
| **D-OW-3** the shared-type migration rule | copy every declaration to every wiki | §5.2 step 3 | the **disclosure** is now stated and given to the user (C-1); the "bounded" claim is withdrawn (M-10) |
| **D-OW-4** `GET /ontology`: wiki term or route | a per-wiki **route** (`GET /wikis/:id/ontology`) | OW-7, §6.1 | row number restated at the post-import base (H-1); the instance **read** gets its own answer (C-2) |
| **D-OW-5** are constraints wiki-scoped | yes — label and name carry the wiki term, format 4 | OW-5 | the **eighth init constraint** is now a decision (C-4) rather than a claim that DDL is forbidden |
| **D-OW-6** annotation scope | `wiki_id` on the row; the wiki derived from the document | OW-6 | the identity-column table **10 ⇒ 11** and both sweeps (B-2) |
| **D-OW-7** export/import in v1 | definitions **and** instances | OW-14, OW-15 | the pin is now **two tokens** (H-2); the validity read is **non-mutating** (H-9); the round trip is a **projection** (§5.7); the choice is re-put as **C-5** |
| **D-OW-8** `should`-have resolution | the rule's own wiki | OW-10 | T-OW-24 rewritten because it was unreachable (M-5) |
| **D-OW-9** settings namespace | stay separate | OW-17 | the **artifact asymmetry** is now stated: the ontology travels and the `schemaId` does not (M-9) |

### 10.3 The rulings, recorded (2026-12-23)

**The six are decided, all as recommended, and the record is exact:**

- **Nothing moved.** No clause id (`OW-1`…`OW-17`), no invariant (`INV-OW-1`…`INV-OW-9`), no
  cell (`T-OW-1`…`T-OW-54`), no census figure (§0, §6.1, §7.1, §7.3), no migration kind and
  no record format changed when the rulings were written down. The ruling decided the
  questions **in favour of the contract this file already carried**, which is why recording
  it is a status change and not an amendment.
- **`C-4` closes the eighth-constraint question in the negative**, so `INIT_CONSTRAINTS`
  stays **7**, `reserved_set_matches_the_tree` and the `ontology-surface-spec.md` §1.4
  table stay byte-identical, and no open-time DDL step is added. The per-wiki registry's
  uniqueness rests on `MERGE` + `ontology_lock` + relate's single-writer lease, with a
  duplicate reported per wiki (R-OW-4) — a stated residual, not a gap.
- **`C-2` keeps the census still**: the instance read gains a **required** `wikiId`
  argument and no route, so the `C-2` alternative's `+1 row / +4 executed` does **not**
  apply. This is the only decision whose alternative would have moved a census figure, and
  it was not taken.
- **`C-5` widens the unit, not the contract**: the export/import amendments are inside this
  unit's scope, in the order fixed by the decision record (registry + fork + routes → export
  block + `instance` kind → import restore of both), and the export/import records' own
  supersessions land with those steps (§5.7).
- **Sequencing:** the import unit is being implemented now on `feat/wiki-import-unit`, so
  this unit lands **after** it, at **row 47** on the **post-import base**; §7.1's table is
  the projection to re-derive at red time, and the **41-base** figures remain the dated
  record of revision 1.

**What the ruling does not do:** it does not authorise code (§12), it does not land any
`§5.7` supersession (those land with the export/import steps), and it does not change the
`gnosis.md` amendment owed under `GNOSIS-OWNS-ITS-CONTRACT`.

---

## 11. Test-shape plan

### 11.1 Red-first cells (behavioural, one clause each)

Every cell is written **before** the code, from this document alone, and each names the
clause it reddens. **54 cells: 49 behaviour cells, 4 AUTH cells (T-OW-16's four request
arms) and 1 census cell** (T-OW-19, the reservation/census assertion; L-5).

| cell | what it drives | clause |
| --- | --- | --- |
| **T-OW-1** | **after** the fork, a **new** declaration into wiki A serves in `GET /wikis/A/ontology` and **not** in `GET /wikis/B/ontology`; B's body is unchanged by it. (The fork's copy-all is T-OW-40's claim, so this cell must be built **after** a fork — otherwise "B is empty" would contradict INV-OW-2.) | OW-1, INV-OW-1 |
| **T-OW-2** | the same `(entity, name)` declared in A and B with **different** property sets is two declarations; neither is a `409`; both serve | OW-1, OW-3 |
| **T-OW-3** | **two arms, split in revision 3 (N-1).** **(a) Pure no-op:** an identical declaration of an **authored** type in A and in B is the **token-less read envelope** in each — no `applied` key, no version bump, nothing written. **(b) Provenance write:** the same declare against a **`forked:true`** declaration returns the **mutating** envelope with a token, **`applied:true`**, `derived:{unchanged:true}`, the flag cleared, and **no** change to `version`, `contentHash` or the log; a **second** identical declare is then arm (a). | OW-1, OW-3, OW-8 |
| **T-OW-4** | **on a FRESH store** (created by this build, no fork): the store-level record carries `layout:'per-wiki'`, `registrySchemaVersion:4`, `migrations:[]` and **no** declaration fields; the open **succeeds**; the wiki body is empty at format 4; and the fresh store is **not** a fork candidate (no per-wiki record is written). **This is the B-1 cell.** | OW-2, §4.1 |
| **T-OW-5** | a store-level record in a **contradictory** state ⇒ the open **refuses** — **one arm per row of §5.4's table**, including the **(≤3, no layout, declarations present, per-wiki records present)** row, whose only tell is the per-wiki records | OW-2, §5.4 |
| **T-OW-6** | the same type name in A and B with different `valueType` for one property serves two bodies; the annotation of each wiki validates against **its** declaration | OW-3, OW-4 |
| **T-OW-7** | a redeclaration after the fork is `200 applied:false` (the hash rewrite, declarations **and** log) — **the R-OW-1 cell** | OW-3, INV-OW-6 |
| **T-OW-8** | a `required:true` property declared in A is refused when an **A** instance lacks it, and **never** counted against a B instance | OW-4 |
| **T-OW-9** | a property declared in A with a default materialises on A's rows only | OW-4 |
| **T-OW-10** | A's `Person.email exists` and B's `Person` rows: **A's rule never refuses a B write** — the INV-OW-3 cell (the two-entity matrix's shape, at the wiki axis) | OW-5 |
| **T-OW-11** | a raw write to A's wiki-scoped label is refused by A's native constraint; a raw write to B's label is governed by **B's** schema only; and the pre-write duplicate check does not compare across wikis | OW-5 |
| **T-OW-12** | `wikiTerm` normalisation: `wiki-1` ⇒ `wiki_1`; a second wiki normalising to the same term is **400 naming both** | OW-5 |
| **T-OW-13** | a node annotation in A stores `wiki_id`; a B annotation of the **same document** is impossible (the document decides); a foreign-wiki request shape does not decode | OW-6, OW-9 |
| **T-OW-14** | a `Crosslink` edge annotated from its source wiki where the target wiki does not hold the type | OW-6 |
| **T-OW-15** | A's registry invalid ⇒ A's instance writes `503`, **B's succeed**; `GET /engine/status` still reads `Degraded` | OW-6, OW-13, INV-OW-7 |
| **T-OW-16** | `GET /wikis/:id/ontology` serves the wiki body (with `wikiTerm` and each declaration's `forked` flag); an unknown wiki is **404 `wiki_not_found`** | OW-7 |
| **T-OW-17** | `GET /ontology` keeps every landed key, gains `distinct` and `wikis[]`, sums the **copies**, and a stray `?wikiId=` **does not filter** | OW-7, §6.2 |
| **T-OW-18** | the reserved seven are refused as names **in every wiki**; `INIT_CONSTRAINTS` still 7 | OW-5, INV-OW-4 |
| **T-OW-19** | **census cell:** `reserved_set_matches_the_tree` re-derived — 4/9/7/22/22 unmoved with the new route present | §2.3, §7.1 |
| **T-OW-20** | a declaration with **no** `wikiId` is 400 naming it (not a transport `invalid_envelope`); an unknown `wikiId` is 404 | OW-8 |
| **T-OW-21** | two concurrent identical declarations in one wiki serialise to one apply + one no-op (the L7 rule, per wiki) | OW-8 |
| **T-OW-22** | `GET /ontology/instances` **with** `wikiId` serves that wiki's page for a type declared in both, and **without** it is 400 naming `wikiId` (the H-4 cell) | OW-9 |
| **T-OW-23** | an instance write into a wiki with two registry records is `503` and the duplicate is named | OW-6, R-OW-4 |
| **T-OW-24** | **on a post-fork store**, B declares a **new** type `T_B`; a rule in A naming `T_B` is **400** (A does not hold it); after A declares `T_B`, the rule is accepted and `resolvable:true`. **The M-5 rewrite:** the reachable producer is the post-fork store, not the pre-fork one, where a B declaration *is* visible to A. | OW-10 |
| **T-OW-25** | the incomplete view's `typeResolvable` is computed against the rule's wiki: a type tombstoned in A is `false` there and **`true` in B** | OW-10 |
| **T-OW-26** | a tombstone in A refuses A's new instances and leaves A's reads and **all** of B untouched | OW-11 |
| **T-OW-27** | a per-wiki hard remove with zero **A** instances succeeds, drops **only** A's compiled constraints, records `wikiId`, and leaves B's native backstop enforced | OW-11 |
| **T-OW-28** | a per-wiki rename moves A's annotation rows to A's new label, leaves B's rows, records `wikiId`, and does **not** refuse on the eleventh identity column (B-2) | OW-11 |
| **T-OW-29** | the fork is **atomic at the process level**: a fault during the relabel leaves **no** per-wiki record, no relabel and no format move | OW-16, §5.2 |
| **T-OW-30** | the fork is idempotent: a second open is a no-op (no second record, no version bump, no log growth) | OW-16 |
| **T-OW-31** | `GET /engine/status`'s `ontology.wikis[]` and `GET /ontology`'s `wikis[]` agree byte-for-byte for the same store | OW-13 |
| **T-OW-32** | a store with no wiki registry projects `{version:0, valid:true, counts:0…, wikis:[]}` | OW-13 |
| **T-OW-33** | the export carries A's definitions — each with its `forked` flag — and the derived `definitions` marker; and **no** *unflagged* B name/type/property/constraint (C-1's default) | OW-14, INV-OW-9 |
| **T-OW-34** | the export's `instance` items are ordered by the pinned tuple and page-partition exactly once | OW-14 |
| **T-OW-35** | export → import → export reproduces the **canonical declaration block** byte-identically, and a re-declaration of any of it is `applied:false`; an `inert` constraint is reported as a **projection difference**, not claimed as enforced. **The M-7 cell: a projection, not byte-identity.** | OW-14, OW-15, §5.7 |
| **T-OW-36** | an artifact declaring a **reserved** name is refused 400 with nothing written | OW-15 |
| **T-OW-37** | an artifact whose `wiki_term` collides with a live wiki is refused **before** any write | OW-15 |
| **T-OW-38** | an `instance` item whose `type` is absent from the artifact's ontology block is 400 with nothing written | OW-15 |
| **T-OW-39** | the import's custom constraints are **created** (not assumed), and a duplicate inside the artifact is 400 | OW-15 |
| **T-OW-40** | the fork copies **every** declaration to **every** wiki, **flags each `forked:true`**, and a zero-instance type that is a rule's target still resolves `true`. **Then (N-1):** a redeclaration of one flagged declaration **clears that declaration's flag** — it is the provenance write of T-OW-3(b), token and `applied:true`, no version bump — and, **once the last flagged declaration has cleared**, that wiki's `definitions` marker becomes **`"own"`**; a **second** identical declare is the **pure no-op** (T-OW-3(a)), and the flag stays cleared. | OW-16, INV-OW-2, C-1 |
| **T-OW-41** | the format is one number: every per-wiki body and the store body serve `registrySchemaVersion: 4`; a legacy store reads `3` until the open moves it | OW-2, INV-OW-5 |
| **T-OW-42** | a legacy store's annotations are relabelled to the wiki-scoped labels with `wiki_id` set; **zero** legacy labels remain; the record's `moved` equals the rows moved | OW-16, R-OW-2 |
| **T-OW-43** | a `should` rule in A whose type A hard-removes reports `resolvable:false` and no candidates; the rules view still serves it | OW-10, OW-11 |
| **T-OW-44** | a declaration into an **invalid** wiki is **allowed** (the repair path) while an instance write is `503` | `ontology-surface-spec.md` §6.4 |
| **T-OW-45** | the settings `schemaId` namespace is untouched: a `(wikiId, settingKey)` record neither reads nor is read by any ontology path; no route joins them; and the artifact carries no `schemaId` (M-9) | OW-17 |
| **T-OW-46** | the export's ontology block is **snake_case** while `GET /wikis/:id/ontology` is camelCase — the divergence asserted, not tolerated | §6.2 |
| **T-OW-47** | a half-forked store (per-wiki record **and** a store-level record still carrying declarations) **refuses the open** | §5.4, R-OW-7 |
| **T-OW-48** | **a post-fork store WITH annotation rows reads `valid:true`**: `wiki_id` is an identity column, not an undeclared property, in **both** the validator and the rename's stored-column check. **The B-2 cell.** | OW-6, §7.2 |
| **T-OW-49** | an **annotation write between two pages** changes `ontology_version` while `watermark` stands still ⇒ the consumer's pair comparison detects it and **discards and restarts**; the concatenation neither skips nor duplicates an item. **The H-2 cell.** | OW-14 |
| **T-OW-50** | the export leaves the **dirty flag** and the **cached error list** untouched: `validity_snapshot(wiki)` computes into a local value and writes nothing. **The H-9 cell.** | OW-14 |
| **T-OW-51** | a **format-3** store forks in **one pass**, writing exactly **one** `wikiScope` record and **no** `labelScope`; a format-1 store does the same with the entity-scope relabel folded in. **The H-7 cell.** | OW-16, §5.6 |
| **T-OW-52** | **file-level kill**: spawn a server on a seeded format-3 store, `SIGKILL` it during the fork, reopen, and assert the store is either **pre-fork** (clean retry) or **forked** (one record, consistent) — never half. **The H-6 cell**, substituting for the deleted boot-time seam. | §5.2, §5.5 |
| **T-OW-53** | `GET /ontology/instances` without `wikiId` on a **single-wiki** store is still 400 naming `wikiId` (the argument is required, not conditional) | OW-9 |
| **T-OW-54** | the fork records its elapsed time (`tookMs`) in the `wikiScope` record and in the open's diagnostic; **`FORK_WALL_CLOCK_CEILING` is a source constant** with **no** configuration key, environment read or `GNOSIS-SERVER-*` entry anywhere (a source-level assertion, the reserved-set precedent), so the **configuration census does not move**. **The N-2 cell.** | OW-16, C-3 |

**Count:** **54 cells**. **4 AUTH cells** (T-OW-16's 200/401/404/empty-wiki arms) are the
reason executed moves `287 ⇒ 291`; **1 is a census cell** (T-OW-19); the remaining **49**
are behaviour cells.

### 11.2 The property layer (five rows; the shape `PBT-GATE-MANDATORY` wants)

| row | property | why it is the right one |
| --- | --- | --- |
| **P-OW-1** | **isolation** — for any store, any set of wikis, any declarations and any instance writes, **no** read, validation, rule evaluation or write in wiki W observes a declaration or annotation of wiki V ≠ W; and the only exception (the fork) is a **single, recorded, pre-read** event whose copies are **flagged** | INV-OW-1/INV-OW-3 cannot be established by one hand-picked pair; a generator finds the *combination* that leaks — the sibling's `exists`, the shared name, the shared property — and the fork exception must be tested in both directions (before: visible; after: flagged and per-wiki) |
| **P-OW-2** | **fork soundness** — for any pre-fork store (any declarations, any annotation set, any wiki set, any legacy label mix): the fork is atomic, idempotent, loses no declaration, changes no read's answer, **changes no `version` or log length**, rewrites every hash (declarations and log) so every redeclaration is `applied:false`, and leaves zero legacy labels | INV-OW-2/INV-OW-6; the migration is a total function over an arbitrary store, and a single example cannot cover the legacy-label × entity × wiki matrix — this is the row that catches R-OW-1, R-OW-2 and M-6 |
| **P-OW-3** | **determinism** — two cold reads of an unchanged wiki (and of the store) are byte-identical for arbitrary insertion orders, wiki-id sets and declaration orders; `wikis[]` is ordered `wikiId` ascending, never insertion- or hash-map-ordered | §6.2, OW-7, OW-13; a map-backed per-wiki registry is the obvious implementation and the obvious place for order leakage |
| **P-OW-4** | **idempotency and conflict, per wiki** — for any declarations: same key + same content is `applied:false` with no version bump; same key + different content is `409`; **no** pair across two wikis is either, whatever the content | OW-3/OW-4/OW-5, INV-OW-6; the cross-wiki "no conflict" direction is the new claim and the one an implementation gets wrong by hashing without the wiki |
| **P-OW-5** | **read-only** — for any number of reads of either surface, no observable state moves (version, `valid`, dirty flag, migration log, catalog, feed length, cursor, floor), **including the export's validity snapshot** | INV-OW-7 and `ontology-surface-spec.md` §6.5; `GET /ontology` already revalidates and clears a dirty flag today, so "a read is read-only" is exactly the kind of premise an example cannot falsify — and H-9 shows a *new* read could break it |

**Determinism of the fixtures:** fixed wiki ids and a fixed build order, fixed declaration
ids/names, a deterministic clock for `at`/`createdAt`/`forkedAt`, and the **same** expected
bodies that the goldens carry, so a body drift is a real failure and not fixture noise.

**Caps:** each row carries its own `≤`-budget; a sketch that fits the standing
**`Σ caps ≤ 400`** is `[90, 90, 70, 80, 70] = 400`. **The typed register lands with the
unit** (`P-OW-n` is a free id namespace in this repo) and the audit follows it. The caps
are stated here so a later "the layer is thin" claim has a number to argue with.

### 11.3 Obligations the unit owes beyond the cells

- **The bench that matters** (R-OW-6, C-3): a seeded store with **N wikis × M declarations
  × K annotations**, forked at open, with the wall clock, the row counts and the
  constraint count recorded — the L8 precedent (15.67 s → 0.17 s at 1k annotations) is the
  baseline, and the budget (`FORK_WALL_CLOCK_CEILING` = ≤ 5 s per 10 000 annotations across
  all wikis on the reference box, C-3/N-2) is stated rather than discovered. **The bench
  reports the margin** — measured ÷ ceiling — and an overrun reopens this gate rather than
  being absorbed. **M-10 is why the bench is the only place the N × M cost is bounded**:
  the engine has **no declaration cap**, and a per-wiki cap is a named follow-up, not an
  assumption.
- **A boot-time fault seam, or the kill cell instead** (H-6). The deterministic alternative
  to T-OW-52 is a `#[cfg(test)]` injection point at the fork's transaction boundary; the
  deleted `src/store/durable.rs` took the last one (`7cd23b8`), so **naming one is owed
  work** and T-OW-52 is the kill-based substitute until it exists.
- **A live-battery row** (`R-L12`, the next free id): a booted server, two wikis, a
  declaration in each with the same type name and different properties, an instance in
  each, an export of one (paged past an annotation write, T-OW-49), an import into a fresh
  store, and a byte-comparison of the re-export's canonical declaration block — over real
  HTTP with the Bearer token.
- **A `docs/HANDOFF.md` notice**: the consumer obligation that `GET /ontology`'s `counts`
  are **copies** and `distinct` is the by-key count (§6.4 item 1), that the per-wiki read
  is the new route, that `GET /ontology/instances` now **requires** `wikiId`, and that an
  export page's pin is the **pair** `(watermark, ontology_version)`.
- **The wire appendix** (`engine-wire-contract.md` §14.7) gains **one clause** for the new
  route and the `wikis[]`/`distinct` keys, in the same unit as the route, per the F2
  additive-goldens rule. This branch does not edit it.
- **`docs/decisions.md`'s `ONTOLOGY-WIKI-SCOPED` row** is **APPROVED AT GATE 1 —
  IMPLEMENTATION PENDING AUTHORISATION** (six `C` items decided, 2026-12-23) and moves to
  **ACTIVE** only at the unit's close-out — never at the ruling, and never at the reviewer
  loop's `EMPTY` (Appendix A records it as approved, not as landed).
- **The five dated supersessions of §5.7** land in the export/import records in the same
  pass that lands the change, never as silent edits.

### 11.4 What was not measured (UNVERIFIED), and four citation corrections

- **No `cargo` was run** (the rules forbid it). Every wall-clock claim is an obligation,
  not a measurement: the fork's cost (R-OW-6), the per-wiki sweep (the L8 budget carried
  forward from `ontology-surface-spec.md` §6.4), the in-memory `BTreeMap` shape, the
  export's page cost under the new item family, and **the relate transaction's behaviour
  under `SIGKILL`** (T-OW-52).
- **Three relate behaviours are read, not executed.** (i) Whether `unique` on a property a
  row does not carry permits multiple such rows — OW-5's **reason** does not depend on the
  answer (it stands on `exists`/`key` alone), but the sentence that names `unique` as
  "arguably tolerable" does; a unit must measure it before repeating that phrase.
  (ii) Whether a label with a normalised term (`Ont_node_wiki_1_Person`) is accepted by
  the vendored relate's identifier grammar, and at what length; the term's `[a-z0-9_]`
  charset is chosen to be the safe subset, and the unit proves it with adversarial names
  (the `§5.3`/O4 precedent). (iii) `WriteTarget::CreateConstraint` and
  `RedoOp::DropConstraint` — cited as the redo model the fork's atomicity rests on — come
  from the relate crate at rev **`2e1b4ad`**, a **git dependency** whose source is **not
  in this worktree**; the claim is the review's, restated, and the unit must read it.
- **Four citations, and their state on this branch.** (a) `engine-wire-contract.md` has
  **no §14.13 and no §14.14** here: its §14 region ends at **§14.12** (`:2659`) with
  §14.11.1 as the last nested appendix. (b) `wiki-import-review.md` **is not on `main`**;
  it lives at **`b3b05f0`**. (c) `tests/wiki_export.rs` and `tests/blind_wiki_export_greens.rs`
  — named in §7.2 — are on the **export unit's tree**, not this one. (d)
  `tests/u4_cursor_paged_reads_conformance.rs` — named by a landed docstring — **does not
  exist** here.
- **The shell's consumption is cross-repo and UNVERIFIED** from this role: whether the
  shell reads `GET /ontology` at all, whether it can adopt `GET /wikis/:id/ontology` and
  the required `wikiId` on the instance read in the same release, and whether its ontology
  UI is per-wiki today. §6.4's consumer obligations are contract statements, not a
  migration plan for a consumer this repo cannot read.

---

## 12. Gate state

**`APPROVED AT GATE 1 — IMPLEMENTATION PENDING AUTHORISATION.`** *(the dated record: all
three stages have since landed — 1 on 2026-12-24, 2 on 2026-12-24, 3 on 2026-12-24; see
the per-stage DONE rows in `docs/next-steps.md` and the §14.16/§14.14/§14.15 appendixes.)*
The six decisions were
ruled as recommended on **2026-12-23** (§10, §10.3), so §3–§6 **are the contract**. **No
code is authorised by that approval**: the implementation needs its own go-ahead, and
nothing exists yet — not the registry split, not the hash term, not the label term, not the
route, not the migration, not the export/import delta. There is no per-wiki record, no
`wikiScope` kind, no `GET /wikis/:id/ontology`, no test.

- **The contract is in force for consumers as a specification, not as a shipped surface.**
  A consumer may now implement against it (the route, the required `wikiId` on the
  instance read, the `wikis[]`/`distinct` keys, the two-token export pin), but the
  engine does **not** serve any of it until a unit lands, and the in-force **behaviour**
  is still `ontology-surface-spec.md` §9.1 **Q2** (one global registry per engine store)
  with `engine-wire-contract.md` §14.7's five clauses as they stand.
- **Sequencing (decided by the ruling).** The **import unit** is being implemented now on
  `feat/wiki-import-unit`; this unit lands **after** it, so its route is **row 47** and the
  census base is the **post-import tree** (46 / 39 / 40 / 45 / 287; caps 400 as the seven
  terms). §7.1's table is that **projection**; the unit re-derives every literal at red
  time against the tree it lands on, and the **41-base** figures stay as revision 1's dated
  record (H-1).
- **`C-5` fixes the order inside this unit**, and the export/import amendments are **in its
  scope**:
  1. **the registry split + the store-level record + the fork + the routes** — the per-wiki
     read (`GET /wikis/:id/ontology`), the declaration `wikiId`, the instance-read `wikiId`,
     the `forked` flag and its provenance write, the `wikiScope` migration, the eleventh
     identity column, and the goldens that move with them;
  2. **the export's ontology block + the `instance` item kind + the two-token pin** — plus
     the export record's dated supersessions (`D-EX-5`, `D-EX-6`, `INV-EX-9`,
     `WX-11(b)/(d)`, `WX-3`);
  3. **the import's restore of both** — plus the import record's dated supersessions
     (`WI-9`, §10.1).
- **This is a contract change with a migration, not a parameter.** It moves a key, a hash
  preimage, a compiled name, an annotation label, an identity-column table, a record
  format, a route, an instance-read argument, two landed export decisions, one landed
  import clause, **four of their invariants/consumer obligations** (§5.7) and **one sentence
  of the ontology contract itself** (`ontology-surface-spec.md` §3.4, narrowed by N-1) —
  for data that already exists. It therefore owes: the spec gate's reviewer loop (validity
  ∥ critique → architecture → change-analysis) over **this file**; a canonical `gnosis.md`
  amendment (§4.2's closed model is **not** touched, but §4.9's rules and a new per-wiki
  ontology paragraph are — §4.9.2 already says rules are wiki-scoped, so the amendment is
  an **ontology** paragraph beside it); and, **for the reopened clauses**, the dated
  supersessions of §5.7, never silent edits.
- **What the next action is.** The user's go-ahead for the unit, then step 1 above. Each
  step is delegable only after its own contract exists and its reviewer loop returns empty
  (`AGENTS.md` §Process gates 2–3). **The gate-1 reviewer loop has returned `EMPTY`** —
  that is what the approval records — but an `EMPTY` loop plus a ruling is still not an
  authorisation of code.

---

## Appendix A — `docs/decisions.md`: the `ONTOLOGY-WIKI-SCOPED` row (APPROVED AT GATE 1 — IMPLEMENTATION PENDING AUTHORISATION)

The row that lands with this document. It **creates the decision-table record** for the
ruling — `docs/decisions.md` did not carry one before (the ruling lived in the import
pass's record and tracker section) — and marks it **APPROVED AT GATE 1 — IMPLEMENTATION
PENDING AUTHORISATION**, with the six `C` items recorded as decided. It does **not** make
it ACTIVE, which is the unit's close-out.

| Decision | Date | What it pins |
| --- | --- | --- |
| **`ONTOLOGY-WIKI-SCOPED` — APPROVED AT GATE 1, IMPLEMENTATION PENDING AUTHORISATION** | 2026-12-23 (ruling and gate-1 approval, six `C` items decided); proposal at gate 1, revision 3 | **The ruling (verbatim, 2026-12-23, during the import review): *"Ontologies should be wiki-specific anyway."*** It **supersedes `ontology-surface-spec.md` §9.1 Q2** (*one global registry per engine store*) and, by consequence, §3.4's *"the ontology is global (Q2)"*, §3.1's store-wide body, and `engine-wire-contract.md` §14.7 clause 5; it **reopens** `wiki-export-review.md` **D-EX-5**/**D-EX-6**/**INV-EX-9**/**WX-11(b)/(d)**/**WX-3** and `wiki-import-review.md`'s **WI-9**/**§10.1**, all of which were decided **on the store-global assumption in terms** (§5.7 of the proposal). **The proposal is `docs/specs/ontology-wiki-scoped-review.md`** (**REVISION 3**: 17 clauses OW-1…OW-17, 9 invariants, 54 red-first cells, a 5-row property layer, and **six decisions, C-1…C-6, all ruled as recommended on 2026-12-23**; the nine `D-OW-n` questions of revision 1 are **settled** in its §10.2). **Status: APPROVED AT GATE 1 — IMPLEMENTATION PENDING AUTHORISATION. The approval authorises no code** and none exists; the in-force **behaviour** is still Q2 until a unit lands, and the unit needs its own go-ahead (§12). **This is a contract change with a migration** (registry key, content-hash preimage, compiled constraint name, annotation label, **the identity-column table 10 ⇒ 11**, record format 3 ⇒ 4, one appended route, a required argument on the instance read, two reopened export decisions, one reopened import clause and **four reopened invariants/obligations**), **not a parameter**. |

## Appendix B — `docs/pending.md`: the `ONTOLOGY-WIKI-SCOPED` section

The section that lands with this document, above the `WIKI-EXPORT` section, in the
tracker's own voice: the ruling, the one-sentence contract, the **six decisions ruled as
recommended on 2026-12-23**, **the plain statement that no code is authorised** by the
approval, the census the unit owes at the **post-import base** (rows `46 ⇒ 47`, paths
`39 ⇒ 40`, registrations `40 ⇒ 41`, AUTH `45 ⇒ 46`, executed `287 ⇒ 291`, caps `400` as the
seven pinned terms, **`registrySchemaVersion` `3 ⇒ 4`**, `ANNOTATION_IDENTITY_COLUMNS`
`10 ⇒ 11`, everything else unmoved), the reopening of
`D-EX-5`/`D-EX-6`/`INV-EX-9`/`WX-11`/`WI-9` with a dated supersession pointer, the
**sequencing** (after the import unit, row 47), and the revisit trigger ("the user's
go-ahead for the unit; then step 1 of §12").
