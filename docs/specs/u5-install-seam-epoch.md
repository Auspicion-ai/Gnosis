# `U5-INSTALL-SEAM-EPOCH` — the install-seam epoch invariant + the un-park conversion — behavior contract (typed §5.x register + the two-lane cell set)

- **Unit:** **`U5-INSTALL-SEAM-EPOCH`** — a **two-lane** unit with **no rebuild vehicle**: **Lane A** = the
  install-seam epoch invariant, enforced **inside `compose_boot_indexes`** (`src/store/durable.rs:1465-1528`
  — ***(PROOFREADER gate, 2026-09-27: THE M1–M5 LANDING MOVED EVERY COORDINATE BELOW ITS INSERTION POINTS, AND THIS
  FILE'S `src/store/durable.rs` CITATIONS ARE RE-DERIVED FROM THE LANDED TREE. The pre-landing spelling of every
  corrected range is kept IN PLACE as its dated record; **no clause, rule, pin or cell changes meaning** — only the
  convenience numbers move, and the clause names (which §13 item 1 already names as the anchors) still name the same
  sites. Measured: `compose_boot_indexes` is `:1465-1528` (the pre-landing `:1450-1486`); `install_validated_cache` is
  `:1789-1802` (pre-landing `:1740-1753`); `ValidatedCache` is `:1296-1310` with `Ready` at `:1305-1309` (pre-landing
  `:1293-1308`/`:1302-1305`); the `.swap_snapshot(` call is `:1798` (pre-landing `:1749`); the M-2 read is
  `:1372`/`:1373` (pre-landing `:1362`/`:1365`).)***
  **capture → stamp-with-the-derived-epoch → verify-before-install → `Ok(None)`**, with the bin's `vectors:`/
  `epoch:` binding (`src/bin/gnosis_server.rs:1209-1213`, swap `:1227`) **byte-identical**; **Lane B** = the
  **un-park conversion** (D-D1's landing gave the bin a seedable durable store, so U6's NOT-DERIVABLE cells become
  spawnable). **Five `src/` edits, all in one file** (`src/store/durable.rs`, M1–M5); **one amended `tests/` cell**
  (`blind_u6_e05`) **plus one comment-only `tests/` block** (T2); a docs/tracker duty set.
- **Authority (gate 1 — CLOSED, `APPROVE-WITH-CONDITIONS` for this unit):**
  `archive/reviews/2026-09-27-u5-honesty-freshness-gate1-stage1.md` (both legs `MUST-RESHAPE` — the refuted
  charter and the install-seam race finding),
  `…-u5-honesty-freshness-gate1-stage1-round2.md` (the trigger table: `a`–`f`, only `c` survives and it adds
  nothing; the critique's six findings),
  `…-u5-install-seam-gate1-stage3-architecture.md` (`APPROVE-WITH-CONDITIONS` — the invariant's three edits, the
  `Ok(None)` discard outcome, the cache/persist exclusion, the no-CAS posture, the harness contract, the
  live-vs-lib cell table),
  `…-u5-install-seam-gate1-stage4-change-analysis.md` (**the GATE-1 VERDICT RECORD** — §2.1 M1–M5, §2.2 the
  VERIFIED-UNMOVED set, §2.3 the amended `tests/` list, §2.4 the docs set D1–D11, §3 the red-set shape, §3.4/§3.5/
  §3.6 the mandatory assertions, the forbidden forms and the four corrections, §4 the obligation adjudication, §5
  the register/PBT obligations, §6 the SEMANTICS block, §9 the open items). **The stage-4 record is the authority
  for this file's obligation list**; where this file's reading differs from a figure in that record, the difference
  is printed in place and this file's printed enumeration governs. **One in-force difference from that record is
  carried by the round-2 dated marker at §2.2(iii):** stage 4 §3.6(c) *recommended* verify-then-install; this file
  now **pins** it as the enforcement order (round-1 critique finding 2 — the landed install at
  `src/store/durable.rs:1526` sits in the same arm as the build (the pre-landing `:1483`, kept as the dated record of
  the round-1 ground), so a return-site-only verify installs a discarded
  index), and the pinned order governs.
- **Status of the unit:** **SPEC AUTHORED — NOT AUTHORIZED.** Gate 1 is closed; a passing **spec** gate makes the
  unit **delegable, never authorized** — the user's go-ahead for its **code** is separately owed
  (`AGENTS.md` §"Autonomy after the spec gate"). ***(PROOFREADER gate, 2026-09-27 — THIS STATUS LINE IS THE
  SPEC-GATE-TIME READING AND IS SUPERSEDED IN FACT; it is kept as its dated record. In force: the user's go-ahead
  was given, **gates 3–6 have run** — TDD red `4 rows / 31 executed` → **green 4/4 rows HELD** at the pinned
  `[19, 4, 4, 4]`, gate 5 blind-greens **14 GREEN / 0 RED**, gate 6 live **8 PASS / 0 FAIL / 6
  NOT-VERIFIED-LIVE** — and the unit is at **doc-review (gate 8) / close-out**; the code is **LANDED**. The unit's
  own tracker row (`docs/next-steps.md`'s U5 `## OPEN` cell) carries the in-force gate record.)***
- **The one-paragraph statement of the defect this unit closes.** At boot the vector index is composed from a corpus
  walk (`src/store/mod.rs:7957-7967`) whose embed loop runs **after** the walk (`:7972-7985`), while the install
  stamps `let epoch = self.epoch();` **after** the build it is installing (`src/store/durable.rs:1745` — the
  PRE-LANDING coordinate, kept as the dated record of the defect's spelling; that read no longer exists in the
  landed tree — `install_validated_cache` `:1789-1802` takes the derived epoch as its `:1793` parameter and stamps
  `:1797`). A mutation
  that commits **during** that window is therefore counted by the walk as "old" and then stamped with the **new**
  epoch, so `vector_index_is_fresh` (`src/store/mod.rs:951-953`, consulted at `:6082`, `:7015-7018`, `:6178-6181`,
  `:7102`) reports **fresh** and `mode=vector` answers **200 with the new node missing** (a mid-build **node** delete
  yields a **phantom hit**). The bin cannot repair it (`:1209-1213` re-binds `epoch: store.epoch()` and `:1227`
  swaps unconditionally — **both re-measured this pass and CORRECT on the landed tree**). **The invariant this unit enforces: *no index-bearing snapshot may be composed or
  installed with an epoch other than the epoch of the corpus it was derived from.***

---

## 0. What this unit is, in one paragraph

Lane A makes the seam's stamp **the derived epoch** and makes the seam **return `Some` only while `store.epoch()`
still equals it — verifying BEFORE it installs, so a discard installs nothing at all** (§2.2(iii)/(iv)), so the
bin's own re-stamp (`epoch: store.epoch()` at `:1211`) becomes **true instead of false** without a single bin byte
moving. Lane B converts the cells U6's contract declared NOT DERIVABLE — which D-D1's landing made spawnable — into
**live spawned-bin observations** over a lib-seeded durable store, replacing `blind_u6_e05` (not un-ignoring it) and
lifting the battery's `R-L3` (iii)/(v) parks **in fact** by re-deriving their reasons. Everything else is a
**docs/tracker duty set** and a **typed register**. **No runtime rebuild or refresh vehicle is added** (§1.2).

---

## 1. What this unit owns — and, in terms, what it does NOT

### 1.1 Owned — the complete surface, in `file:line` terms

**A · `src/store/durable.rs` — the ONLY `src/` file that moves** (five edits, M1–M5; ≈ 15–25 changed lines):

| # | artifact (function + site) | `file:line` | the edit |
| --- | --- | --- | --- |
| **M1** | `install_validated_cache` — its **signature** and its **stamp** | `:1789-1802` (signature `:1789-1794`, the `derived_epoch: u64` parameter at `:1793`; the deleted `let epoch = self.epoch();` stood at the pre-landing `:1745`; the stamp `snapshot.epoch = derived_epoch;` at `:1797`) ***(PROOFREADER gate, 2026-09-27 — re-derived from the landed tree; the pre-revision spelling `:1740-1749` (signature `:1740-1744`, `:1745`, stamp `:1748`, `.swap_snapshot(` `:1749`) is kept here as the dated record. The landed fn has **no** residual `self.epoch()` read anywhere in its body.)*** | the private fn gains the **derived epoch** parameter; the pre-landing `:1745` is **deleted** — the stamp becomes the passed-in derived epoch. The one `.swap_snapshot(` call in this file (`:1798`; pre-landing `:1749`) is **kept exactly once** (the census at `tests/dd1_gate4_host_findings.rs:2088-2092`) |
| **M2** | `compose_boot_indexes` — the **validated-load branch** | `:1474-1494` (the `if let Ok(ValidatedCache::Ready { vectors, embedding_cache, epoch })` at `:1476-1480`, with its capture comment at `:1474-1475`; the verify `if store.epoch() != epoch { return Ok(None); }` at `:1486-1488`; the install at `:1492`; `return Ok(Some(vectors));` at `:1493`) ***(PROOFREADER gate, 2026-09-27 — re-derived; the pre-revision spelling `:1459-1469` (the `if let Ok(ValidatedCache::Ready { … })` at `:1459-1462`, the install at `:1467`, the return at `:1468`) is kept as the dated record.)*** | the capture is the epoch the **M-2 term read**; a **re-read compared against it precedes the install at `:1492`**, so a `store.epoch()` that differs **returns `Ok(None)` without installing** — the branch's install call is not executed, and the store's snapshot is untouched (§2.2(iii)/(iv)) |
| **M3** | `compose_boot_indexes` — the **rebuild branch** | `:1495-1528` (the capture comment `:1498-1504`; `let derived_epoch = store.epoch();` at `:1505`; `let built = build_boot_vector_index(store, provider).await?;` at `:1506`; the `if let Some(vectors) = built.as_ref()` arm at `:1507-1527`, its verify `if store.epoch() != derived_epoch { return Ok(None); }` at `:1513-1515`; the install at `:1526`; `Ok(built)` at `:1528`) ***(PROOFREADER gate, 2026-09-27 — re-derived; the pre-revision spelling `:1470-1485` (the mismatch comment `:1470-1471`, the build `:1472`, the install `:1483`, `Ok(built)` `:1485`) is kept as the dated record. **The build call's own new coordinate is `:1506`, and the load branch's install is `:1492`, NOT `:1467`** — the `:1483` install spelling this file carries in its §2.2(iii)/(iv), `P-TP-12` and §14 markers is superseded by `:1526`.)*** | a read taken immediately before `:1506` is the capture; **the verify precedes the install:** on `store.epoch() != derived_epoch` the arm returns **`Ok(None)` from inside the `if let Some(vectors) = built.as_ref()` block at `:1507-1527` and never reaches `:1526`** — no install, no `swap_snapshot`, no `cache.load_entries` (§2.2(iii)/(iv), §3.4) |
| **M4** | `ValidatedCache::Ready` + `load_validated_cache`'s M-2 read | the **private** enum `:1296-1310` (`Ready` at `:1305-1309`, the `epoch: u64` term at `:1308`); the M-2 read/binding at `:1372`; the M-2 comparison `artifact.corpus_epoch != epoch` at `:1373`; the construction `:1395-1399` ***(PROOFREADER gate, 2026-09-27 — re-derived; the pre-revision spelling M-2 term `:1363-1367` and construction `:1387-1390` is kept as the dated record.)*** | `Ready` gains the epoch (a **private** enum ⇒ no census moves); `:1373`'s `artifact.corpus_epoch != epoch` comparison is against a **bound** epoch carried out of the call; `load_derived_artifacts`'s match at `:1429-1433` is **byte-unchanged** (`Ready { .. }`; pre-landing `:1420-1424`) |
| **M5** | the seam's **doc-comment trichotomy** | `:1450-1464` (*"total in the same **four** values …"* — the fourth-cause clause and the `Ok(None)` value-sharing sentence, inside `compose_boot_indexes`'s doc block `:1436-1464`) ***(PROOFREADER gate, 2026-09-27 — re-derived; the pre-revision spelling `:1446-1449` is kept as the dated record.)*** | gains the **fourth cause** of `Ok(None)` (§3.3). Source text in the edited file; **no** witness pins this comment (stage 4 §2.2 row 12: every `compose_boot_indexes` occurrence in `tests/` is a call, a `use`, or prose) |

**B · `tests/blind_u6_vector_index_freshness_greens.rs` — the ONE amended cell.** `blind_u6_e05_not_verified_the_spawned_stderr_marker_half`
(`:1858-1888`: an 11-line doc comment `:1858-1868`, a **`#[tokio::test]` attribute at `:1869`** and the 3-line
`#[ignore = "NOT DERIVABLE …"]` **attribute at `:1870-1872`** — *the pre-revision cell read the `#[ignore]` range as
`:1869-1872`, which wrongly includes `#[tokio::test]`; the doc-comment mention of `#[ignore]` at `:1866` is prose,
not an attribute (round-3 critique NOTE 13), and the superseded range is kept here as its dated record* — and a
16-line body `:1873-1888`). ***(PROOFREADER gate, 2026-09-27 — THE PRE-LANDING SPAN ABOVE IS KEPT AS ITS DATED
RECORD; THE LANDED CELL IS `:1858-1964`.** Measured on the tree this pass: the replacement's doc comment is
`:1858-1895` (the pre-revision 11 lines plus the `B-1`/`B-2`/`B-3` clause list), the `#[tokio::test]` attribute is at
`:1896`, the fn `blind_u6_e05_the_marker_the_failed_build_status_and_the_fs8_probe_on_a_seeded_boot` at `:1897`, and
its body runs `:1898-1964`; the `#[ignore]` attribute is **absent** (§11's *"the amended cell's `#[ignore]`s removed"*
row is the count that certifies this). The **B-4** half the unit added is the **appended** cell
`blind_u6_e05b_the_all_ok_boot_serves_the_seeded_corpus_and_prints_no_marker` at `:2283-2356` (§4.5's
`R-L3`-hits + marker-absence witness), and the appended harness (`u5ise_seed_durable_store`, `U5iseRoot`,
`U5iseSeed`, `Stub::start_with_embed_failure`, the `B-4` stub variant) occupies `:1966-2281` — so §1.1 B's "ONE
amended cell" is the pre-landing accounting (see §11's row, corrected in the same pass).)*** Its premise (*"the landed bin boots an **empty in-memory store**, so a
spawn makes **zero** `embed` calls"*) is **false in fact** since D-D1, and its body spawns with **no store path** —
un-ignoring it as-is would run an empty-store spawn and **fail**. It is **REPLACED** (body + reason + the removed
attribute), not un-ignored. Plus: `tests/blind_u6_vector_index_freshness_greens.rs` gains a **lib seeder helper** and
the stub's **new constructor** (§4.6), which must **not** change `Stub::start`'s signature — the constraint lives at
**§4.6 `:769-787`** (its three landed call sites) and at **§10 item 4 `:1203-1207`** (four existing call sites), and
the attribute's own line range is pinned at **§1.1 B's parenthetical above (the `#[ignore]` attribute is
`:1870-1872`, NOT `:1869-1872`; `:1869` is the `#[tokio::test]` attribute, and the doc-comment mention of
`#[ignore]` at `:1866` is prose, not an attribute — round-3 critique NOTE 13).** *(The pre-revision sentence
cross-referenced "§7.3" and "§7.4" here; §7.3 is the `e05`/battery obligation list and §7.4 is the
`docs/defects.md` coordinate cell, so both pointers were wrong and are re-pointed above — the superseded spelling is
kept as this parenthetical's dated record.)*

**C · `tests/props_gnosis_server.rs` — the ONE comment-only block.** §2.3 **T2** (`:10095-10141`, the ⚠ block at
`:10105-10119`) states the **same superseded premise** as T1 on the `P-IM-19` row. **Decision (§9.1): it IS amended
in-unit as a comment correction** — a dated marker appended to the block, **zero assertions move** and the row's
`6 executed` cases (`:10138-10141`) stay green. The unit's own claim therefore reads **"one amended cell + one
comment block (0 assertions)"**, ***(PROOFREADER gate, 2026-09-27 — THE COORDINATES ABOVE ARE RE-MEASURED AND HOLD
ON THE LANDED TREE: the DATED MARKER (2026-09-27, T2 amendment) is the **single physical line `:10119`**, the ⚠ block
it terminates is `:10105-10119`, the row's `6 executed` sizing is `:10138-10141`, and the ⚠ block's own text still
asserts the pre-D-D1 premise at `:10111-10113` with the dated correction appended at `:10119` — the "ONE physical
line so no cited coordinate in this file shifts" claim in that marker is therefore honest and **no
`tests/props_gnosis_server.rs` coordinate moves**.)*** never the stronger and false "exactly one `tests/` cell". ***(PROOFREADER gate,
2026-09-27 — THE LANDED FILE ALSO CARRIES ONE **APPEND-ONLY** CELL THIS PRE-LANDING ACCOUNTING DOES NOT NAME:
`blind_u6_e05b_the_all_ok_boot_serves_the_seeded_corpus_and_prints_no_marker` (`:2283-2356`), which is §4.5's `B-4`
witness (the all-`Ok` boot's seeded hits plus the marker's absence), appended at the file's new last line (`:2356`)
per §10 item 6's insertion rule, with the harness (`u5ise_seed_durable_store`, `U5iseRoot`, `U5iseSeed`,
`Stub::start_with_embed_failure`, the `B-4` stub variant) at `:1966-2281`. **The two claims do not conflict and both
are kept:** the **amended** cell is `e05` (one), `e05b` is a **new appended** item rather than an amendment, and the
unit's own sentence — *"one amended cell + one comment block (0 assertions)"* — is a claim about cells whose bytes
were **edited**, which stays true. §11's `tests/`-cells row carries the same correction.***)***

**D · The docs/tracker duty set** — `docs/specs/durable-store-spec.md` (§3.1 `:1403` + §2.5 `:368`/`:821`),
`docs/specs/p2-gnosis-server-live-pending-battery.md` (`:127`, `:132`, `:133`, `:141`, `:150-151`, `:214`, `:264`,
`:494-499`, `:564`), `docs/defects.md` (`:104`, `:105`, `:106`, `:107`, `:108`, `:102`, `:110`), `docs/pending.md`
(`:98`, `:99`), and the stale coordinates of §9.5. **The unit's own tracker `## OPEN` row and its DONE row are the
doc-review gate's (gate 8), not the code pass's** — this file carries their **content** (§12).

### 1.2 Not owned — the non-goals, each with its protecting instrument

1. **The runtime rebuild/refresh vehicle is WITHDRAWN — and this clause is the withdrawal record.** No trigger, no
   route, no timer, no background task, no writer actor, no second install site. **In force and untouched:**
   `D-D1` **Q3**'s denied option **(C)** (`docs/specs/durable-store-spec.md:2443` — *"Option **(C)**
   (incremental/lazy) is **not** granted"*), `:644-645`'s *"this unit pins **no rebuild-on-change** vehicle"*,
   **`GR-3`**'s maintenance park (`docs/pending.md:99`, whose writer-actor conjunct alone remains), the route-growth
   park (`docs/pending.md:105`), and **`WRITER-ACTOR-JOURNAL`** (`docs/decisions.md:111`). The unit is **not** the
   vehicle's unit, and a reader must not take it as one. **A future vehicle unit owes the CAS + single-flight
   decision then** (stage 3 §5's named deferral).
2. **`U5-ADV-2` stays ACCEPTED** (`docs/defects.md:105`) — **no node cap, no total budget, no deadline, and no new
   configuration read**. The bin's closed configuration set stays **five** — the CLI read at
   `src/bin/gnosis_server.rs:66` (`parse_port`'s `std::env::args()`, the FIRST configuration-read coordinate; the
   pre-revision spelling `:49` is **re-pointed** here because `:49` is inside the `use` block's
   `gnosis::wire::graph::{…}` import, not a read — round-3 validity NEW-4), plus `:1031-1032`, `:1047`, `:1102`;
   Lane B **uses** the fifth read and adds none (`P-TP-6`'s closure witness is unmoved).
3. **`P-9` stays foundation-owned** (`docs/defects.md:102`, `:110`); **no** engine-side guard, no `encode_result`
   edit, no F2 file in scope.
4. **`U5-ADV-5` stays OPEN with its store-wide owner** (`docs/defects.md:108`) — **no** lock-policy work, no
   `unwrap_or_else(|e| e.into_inner())` sweep, no special-casing.
5. **`U5-ADV-3`'s golden move is user-deferred** (`docs/defects.md:106`; `docs/pending.md:111`) — **no** §11/V-8.2
   golden move, no `last_error` rewording.
6. **No route** (the 21-row `route_bijection()` census and `ROUTER_ROUTE_CALLS = 18` are unmoved); **no**
   `Cargo.toml` change; **no** new dependency.
7. **No second install site** (`.swap_snapshot(` per file stays `durable.rs` **1**, bin **1**, eval **1**,
   `src/store/mod.rs` **0** — `tests/dd1_gate4_host_findings.rs:2088-2110`).
8. **No background task, timer, thread or writer-actor** (`src/store/mod.rs:2675`).
9. **No CAS**, no new `Store` method, no second public item (`docs/specs/durable-store-spec.md:1430`'s *"the `Store`
   gains **no** method"* / *"exactly one public item"* clause is **NOT MOVED**).
10. **No retry, no bounded re-walk, no re-capture loop.** A discard is final for that call.
11. **No new diagnostic spelling** — the discard is **silent** (§3.3). `d05`'s once-only marker pin
    (`tests/blind_u6_vector_index_freshness_greens.rs:1510-1514`) and its order pin (`:1515-1522`) are untouched.
12. **No decision reopen, and therefore no `docs/decisions.md` row is owed** (§9.7).
13. **`lexical` is out of scope** (§2.1); the **hybrid 200-with-empty-vector-leg** (`src/store/mod.rs:7101-7105`) and
    the **model-drift** residual (`docs/defects.md:109`, `U6-RESID-1`) stay exactly as adjudicated elsewhere.
14. **`T1–T10`** remain the TestWriter's undis-charged obligation on the U5 surface (`docs/defects.md:110`); this
    unit takes none of them.
15. **`docs/specs/p2-gnosis-server.md:3179`** (`build_boot_vector_index`'s **three-valued** contract) is
    **deliberately NOT moved**: M1–M5 do not touch the build, and its totality statement remains true (§3.3).
16. **The unit's own tracker row, its `## OPEN` status word and its DONE row** are the **doc-review gate's** (gate 8).

---

## 2. The invariant — stated once, with its exact scope

> **No index-bearing snapshot may be composed or installed with an epoch other than the epoch of the corpus it was
> derived from.**

### 2.1 Scope — which snapshots, which epochs, which branches; and why `lexical` is out

1. **"Index-bearing snapshot"** = every `DerivedIndexes` value with `vectors: Some(_)` that reaches either (a) the
   store's derived snapshot through `install_validated_cache` (`src/store/durable.rs:1789-1802`, reached only from
   `:1492` / `:1526` — the pre-landing `:1740-1753` / `:1467` / `:1483` spellings are kept as this line's dated
   record), **or** (b) the bin's composed snapshot through the seam's return value
   (`src/bin/gnosis_server.rs:1209-1213`, swapped at `:1227`).
2. **"The epoch of the corpus it was derived from"** = on the **validated-load branch**, the epoch the **M-2 term**
   (`:1372`/`:1373`) validated `artifact.corpus_epoch` against; on the **rebuild branch**, `store.epoch()` as read
   **immediately before** the corpus walk starts at `:1506`.
3. **Both seam branches are in scope** (`:1476-1494` and `:1506-1528`; pre-landing `:1459-1468`/`:1470-1485`); **the bin is in scope only as a consumer of
   the seam's return value**, and it moves **no byte** (its re-stamp is made true by the seam, not by an edit).
4. **`lexical` is OUT OF SCOPE, and provably so:** the boot keeps `DerivedIndexes::default()`'s `lexical: None`
   through `..boot_snapshot` (`:1139`, `:1212`), and the lexical leg is derived **at read time**
   (`src/store/mod.rs:6152`, `:6970`, `:7086`) — so **no `lexical` term carries an epoch-bearing index** and the
   invariant has nothing to constrain there.
5. **`embedding_cache` and the persisted artifact are OUT OF SCOPE as *carriers*** (they cannot carry an epoch):
   the cache is keyed by **text** (`EmbeddingCache::get(text)` / `insert(text, …)`,
   `src/store/mod.rs:984-1017`, `:2843-2854`), and the persisted artifact's corpus term is written from
   `self.epoch()` by `persist_boot_derived_cache` (`src/store/durable.rs:892-895`) — whose **early return on
   `vectors.is_none()`** (`:828-832`) is what makes the persist consequence safe (§3.5).
6. **The build itself is NOT an install site** and is unconstrained by the invariant: `build_boot_vector_index`
   **reads the store and writes nothing to it** (`src/store/mod.rs:7934-7936`) — no `swap_snapshot`, no journal
   entry, no epoch move, no provider wiring.

### 2.2 The three edits — capture / stamp-with-the-derived-epoch / **verify-BEFORE-install** (the (iii) name is revised below)

**(i) CAPTURE.** Two capture points, one per branch; **one enforcement point**.
- **Load branch:** the capture is **the M-2 read itself.** `load_validated_cache` binds the read (`let epoch =
  store.epoch();` at `:1372`) and compares `artifact.corpus_epoch != epoch` at `:1373`; the epoch **that comparison obtained** is **carried out of
  the call** in the private `ValidatedCache::Ready` (M4). **The carried value must be the value the M-2 term
  validated against — bound to that read itself, and to no later read.** A capture re-taken after the M-2 term (a
  second `store.epoch()` read, however adjacent) is a **WRONG** implementation and is **not** tolerated: (iii)'s
  verify compares against the **carried** value, **never** against the M-2 read at `src/store/durable.rs:1372`, so a
  later capture can differ from that comparison **while the corpus moves** and the verify still passes — the very
  defect this unit closes, reintroduced on the one branch that has no behavioural witness (§3.6). **The tolerance
  the pre-revision clause granted is WITHDRAWN, and its ground is named rather than left implicit; the pre-revision
  spelling (*"a later read is also acceptable only because (iii)'s verify makes any divergence discard"*) is
  superseded here and kept as this marker's dated record.** (The only other window on this branch is §2.5
  item 2's pre-bind one, in which no mutator shares the `Arc<Store>` at all; that window explains why a mis-bound
  capture can survive *production*, and it is **not** a tolerance for a second capture — the binding requirement
  above is unconditional.) The TestWriter's `P-TP-12` limb 1 asserts the
  carried-field-and-comparison shape. **The compare against the carried value PRECEDES the install call at
  `:1492`** ((iii)/(iv); pre-landing `:1467`): a `store.epoch()` that has moved returns `Ok(None)` with nothing installed and the cache
  untouched.
- **Rebuild branch:** a read of `store.epoch()` taken **immediately before** `build_boot_vector_index` is called at
  `:1506`, bound to a local and passed to the install. ***(Load-branch coordinates re-measured this pass:
  `:1372`/`:1373` and the install at `:1492`; the pre-landing `:1365`/`:1467` spellings are kept above as the dated
  record.)***

**(ii) STAMP WITH THE DERIVED EPOCH.** `install_validated_cache`'s `let epoch = self.epoch();` (`:1745`) is
**deleted**; the stamp `snapshot.epoch = derived_epoch;` (`:1797`) uses the **passed-in derived epoch** (the
parameter at `:1793`). The store's own
derived snapshot is therefore **honest at every instant** — even an install that races the M-2 read reads **not
fresh** rather than falsely fresh. **The one `.swap_snapshot(` call in the file is kept exactly once** (`:1798` —
pre-landing `:1749`, kept as the dated record);
M2/M3 change its *caller's argument*, never the call count.

**(iii) VERIFY BEFORE THE INSTALL. This clause is REVISED by the round-2 dated marker below, and the revision is the
operative reading.** **One** re-read of `store.epoch()` — compared against the derived epoch — per branch, and on a
mismatch the seam returns **`Ok(None)` WITHOUT INSTALLING**:
- **load branch:** the re-read (`:1486-1488`) precedes the branch's install (`src/store/durable.rs:1492`), and the branch's
  `return Ok(Some(vectors))` at `:1493`;
- **rebuild branch:** the re-read (`:1513-1515`) precedes the branch's **install call** at `:1526`, and on a mismatch the arm
  returns `Ok(None)` **without ever reaching that call**. **The words this clause carried ("verify at the return
  site", `Ok(built)` at `:1485`) are superseded in fact and are kept as the dated record:** `:1526` sits inside the
  same `if let Some(vectors) = built.as_ref()` arm as the build (`:1507`), so a verify placed only at the return site would
  let a **discarded build be installed** — stamped with the **pre-walk** epoch — before the discard. The invariant
  would hold at the return type and be **false at the store**, and a fixture asserting
  `Arc::ptr_eq(snapshot_before, store.snapshot())` across a discard would redden a *correct* implementation.

> ***(ROUND-2 DATED MARKER (2026-09-27) — `U5-INSTALL-SEAM-EPOCH` SPEC-GATE ROUND-1 FINDINGS, the one structural
> repair. Supersedes the pre-revision spelling of this clause (`…verify-at-the-return-site…`, and the M3 row's
> `:1485`-only verify form, and the pre-revision `P-TP-12` limb 3, which read *"each of the two return sites is
> preceded … by a reread"*). NOTHING is deleted; the superseded wording is kept where a finding quoted it.***
>
> **The ordering, stated once and in force: capture (`:1505`, the read preceding the build call) → `build_boot_vector_index` (`:1506`) →
> re-read `store.epoch()` (`:1513`) → on mismatch `Ok(None)` (`:1514`), INSTALLING NOTHING → on equality the install
> (`install_validated_cache`, `:1526`).** The same order holds on the load branch with the branch's own capture
> (`:1372`'s validated epoch, compared at `:1373`) and its install (`:1492`). ***(PROOFREADER gate, 2026-09-27 — the
> coordinates in this round-2 marker are re-derived from the landed tree; the pre-landing `:1472`/`:1483`/`:1365`/`:1467`
> spellings and the arm range `:1473-1484` are kept as this marker's dated record. The **landed** arm range is
> `:1507-1527`.)*** **Grounds, grounded:**
> `src/store/durable.rs:1507-1527` is the arm that both holds the build and calls the install (the round-1
> headline, both legs; the pre-landing `:1473-1484` is kept as the dated record); stage 4's own §3.6(c) recommendation is *"pin verify-then-install"*
> (`archive/reviews/2026-09-27-u5-install-seam-gate1-stage4-change-analysis.md:295-303`); the store-side identity
> precedent is `tests/dd1_gate4_host_findings.rs:825-828` (`Arc::ptr_eq` on the snapshot across a pure-report
> seam call, read off `:793-797`'s public `swap_snapshot` pre-install). **Consequences, each now true as written
> rather than aspirational:** this file's §2.2(iv) below; §2.4's cache row; `P-IM-50`'s and `P-SM-14`'s store-side
> limbs; and `A-1`/`A-2`'s `Arc::ptr_eq`-on-discard assertions (§3.1 clause 5, §3.2 clause 5).

**This is the single rule; the captures are identification, the verify-before-install is the rule, and the
`Ok(None)` is its only arm.** Two properties are normative:
- **Idempotence/silence:** the discard emits **no** `eprintln!`, **no** `Err`, **no** state change, **no** new
  literal, and **no** wire code. It is indistinguishable from the no-provider answer **at the return type** — which
  is accepted, because the honest observable is the **flag + the refusing leg + the refusal class** (never the
  return value alone; §6 forbidden form 6).
- **The discard is a *false-negative* direction on a mid-walk commit.** Because `build_boot_vector_index`'s walk is
  **non-atomic** (one shard read guard at a time, all released before the embed loop —
  `src/store/mod.rs:7957-7967`, `:7972-7985`), the walk may *observe* a mid-walk commit while the captured epoch is
  older. That is a **safe false-negative** (honest `vector:false` + 503), and it is the accepted residual behaviour
  (§10 item 4) — **not** a cell and **not** a defect.

**(iv) THE STORE-SIDE RULE — what a discard leaves behind. (NEW: added by the round-2 revision, and it is the
in-clause home both round-1 legs found missing.) A discard leaves the store's derived snapshot EXACTLY as it
found it — byte-identical in value, `Arc`-identical in identity, and `vectors: None` iff it was `None` before the
call.** Three limbs, each stated as an equality a cell can read:

1. **Nothing is installed.** `install_validated_cache` (`src/store/durable.rs:1789-1802`; pre-landing `:1740-1753`) is reached only from the
   load branch's `:1492` and the rebuild branch's `:1526` (pre-landing `:1467`/`:1483`), and the mismatch arm returns `Ok(None)` **before**
   `:1526` on the rebuild branch and before `:1492` on the load branch — so neither call is reached on a discard.
   **The install is not merely skipped in effect; it is not executed.**
2. **Therefore no side effect either.** `swap_snapshot` does **not** run
   (`src/store/mod.rs:2789-2791` — the blind `*self.derived.write().unwrap() = Arc::new(new)`), so the snapshot's
   `Arc` identity is unchanged. **This half is EXECUTED and asserted** — `A-1` clause 5 / `A-2` clause 5 read it
   through the public `snapshot()`.
   **The `EmbeddingCache::load_entries` half — `src/store/durable.rs:1799-1801` (pre-landing `:1750-1752`), which runs after the swap inside
   the same private fn — is a NON-EXECUTED ARGUMENT, demoted by the round-3 finding (round-3 critique 2 / RCA-12),
   exactly as `P-IM-51`(c) was struck (§3.6 item 1).** The argument, stated: with the verify preceding the install
   call the fn is not reached at all on a discard, so `embedding_cache` is unchanged too. **Why it is not asserted:
   the mechanism claim has no falsifiable instrument at its declared layer.** The store's cache is a **private**
   field (`embedding_cache: RwLock<EmbeddingCache>`, `src/store/mod.rs:2128`) whose only whole-contents reader,
   `entries()`, is **`pub(crate)`** (`:1002`) and therefore invisible to a `tests/` cell; and the value the install
   would hand to `load_entries` on this fixture is **the store's own cache contents**
   (`src/store/durable.rs:1521-1525`, a self-load; the pre-landing `:1478-1482` is kept as the dated record), so an "unchanged cache" observation cannot distinguish a
   discarded install from an executed one. **A register may not quantify over a state no cell can drive** — the
   ground `P-IM-51`(c) was struck on. (The warm-cache route through `embed_text`/`cache_get`,
   `src/store/mod.rs:6941-6951` at `:6946`, is a real observable but it is a **query-leg** route: it would measure
   the cache across a `mode=vector` probe, not across the seam call this row is about, and it would import a second
   layer into a lib limb. **No cell asserts it, and none is required; the exclusion's safety ground stands
   independently** — §2.4's cache row: the cache is **text-keyed** and cannot carry an epoch.)
   (The pre-revision wording of §2.4's cache row, which reasoned that a discarded install *had* mutated the cache,
   is superseded by this clause and kept as its dated record there.)
3. **`vectors.is_none()` is preserved, not created.** On a discard the store keeps whatever it already had: a
   store whose snapshot was index-free (the state every Lane A fixture opens in,
   `src/store/mod.rs:2259`'s `DerivedIndexes::default()`) stays index-free — `vectors.is_none()` — and a store that
   already carried an index-bearing snapshot keeps it **untouched** (the "stale index left in place" shape, and it
   is *correct*: the seam's business is what it composes and installs, never the retroactive repair of state
   another writer installed — the repair vehicle is **withdrawn**, §1.2 item 1). **THE BLESSED EPOCH RELATIONSHIP
   IS PINNED, because the pre-revision wording's two phrases were opposites (round-3 critique NOTE 11):** the
   preserved index sits on an epoch that is **older than the store's current epoch** — the mutation that drove the
   discard moved `store.epoch()` past the epoch the preserved index was installed under. **The blessed state
   therefore NEVER reads fresh:** `vector_index_is_fresh` is the equality `vectors.is_some() && snapshot.epoch ==
   store_epoch` (`src/store/mod.rs:951-953`), so on this shape `vectors.is_some()` holds and the second term is
   **FALSE**, and every refusal leg built on it refuses. **A snapshot whose epoch equals the *current* epoch would
   read fresh — that state is NOT blessed here and is not a discard state at all;** the discard's own
   `store.epoch() != derived_epoch` inequality is exactly what excludes it (§2.2(iii)). *(The pre-revision clause's
   *"on the **moved** epoch"* and *"the **stale** index left in place"* are the two readings the pin above
   reconciles; the wording is kept here as its dated record.)*

**Where this rule is asserted:** `A-1` clause 5 and `A-2` clause 5 (§3.1/§3.2) assert it in its
`Arc::ptr_eq`-plus-`vectors`-shape form across a real discard, and `A-3` clause 4 asserts the same identity across
a **non**-discard (the inverse). **It is not a register limb nobody executes** — this is the round-1 critique
finding 3's required home. **Limb 2's cache half is the one exception and is disclosed as such in place above: it
is a NON-EXECUTED ARGUMENT with no falsifiable instrument, and no cell asserts it** (round-3 critique 2 / RCA-12).
**The other two limbs are not affected by that demotion:** the identity rule (clause 1 and limb 1) and the
`vectors`-shape rule (limb 3) are read out of the public `snapshot()` and are asserted as printed.

### 2.3 The returned-value shape — the trichotomy and its FOURTH cause

`compose_boot_indexes` returns `Result<Option<VectorIndex>, StoreError>` (`src/store/durable.rs:1465-1468`; the
pre-landing `:1450-1453` is kept as the dated record). After
M5 it is **total in four values**, and the fourth is the discard:
***(PROOFREADER gate, 2026-09-27 — MEASURED: the landed doc comment at `:1450-1464` reads *"total in the same
**four** values the seam can produce"* and names all four causes; the word *"four"* occurs **exactly once** in the
tree in that sense (the only other occurrence of the phrasing is this file's §2.3 prose), so M5's obligation holds
as written. The pre-revision spelling *"three values"* no longer appears anywhere in `src/`.)***

| # | value | meaning | cause |
| --- | --- | --- | --- |
| 1 | **`Ok(None)`** | nothing to install | **no provider** (`build_boot_vector_index`'s `:7947-7949`) |
| 2 | **`Ok(Some(vi))`** | the composed index (loaded **or** rebuilt) | the happy path, on either branch |
| 3 | **`Err(StoreError::EmbeddingUnavailable)`** | a `Reachable` provider whose **rebuild failed** | the build's own `Err` (`src/store/mod.rs:7980-7983`) — the boot prints the **pinned-once** `P-IM-19` marker on it (`src/bin/gnosis_server.rs:1189-1191`) |
| 4 | **`Ok(None)`** *(new cause)* | **the store moved and the index was discarded** | (iii)'s verify found `store.epoch() != derived_epoch` |

**Two things MUST be said in the same breath, so neither is misread:**
- **The `Ok(None)` *value* is shared by causes 1 and 4. Only the fourth cause is new; the value is not.** A cell
  asserting `Ok(None)` **alone** is satisfied by removing the provider — forbidden (§6 form 6).
- **`build_boot_vector_index`'s own contract stays THREE-valued** and `docs/specs/p2-gnosis-server.md:3179` is
  **deliberately not moved** (§1.2 item 15). The fourth cause belongs to the **seam**, and M5's comment is where it
  is stated — `durable-store-spec.md` §3.1/§2.5 gain it as text (§9.2), the build's row does not.

### 2.4 Effect, site by site

| site | what the invariant does |
| --- | --- |
| **validated-load branch** (`:1476-1494`) | the loaded index is installed **only** with the epoch its `corpus_epoch` validated against, and is returned **only** while `store.epoch()` still equals it; otherwise `Ok(None)` (index-free, honest). **Order: the verify (`:1486-1488`) precedes the install at `:1492`** (§2.2(iii)/(iv)) |
| **rebuild branch** (`:1506-1528`) | the built index is installed with the **pre-walk** epoch (the read taken immediately before `:1506`) and returned only under that same epoch; otherwise `Ok(None)`. **Order: the verify (`:1513-1515`) precedes the install at `:1526`, so a discarded build is never installed** (§2.2(iii)/(iv)) — and the store's previous snapshot is left **untouched** (`Arc`-identical, `vectors` unchanged) |
| **the bin's composition / stamp / swap** (`:1209-1213`, `:1227`) | **no byte moves.** Because the seam returns `Some` only while `store.epoch()` equals the index's derived epoch, `epoch: store.epoch()` at `:1211` **is** the derived epoch — the re-stamp becomes **true rather than false**. `build_ok = built.is_ok()` (`:1183`) stays `true` on a discard, so a `Reachable` provider still yields `Ready` + `embedding:true` + `vector:false` — the adjudicated honest shape |
| **`persist_boot_derived_cache`** (`src/bin/gnosis_server.rs:1236` → `src/store/durable.rs:892-895`) | **EXCLUDED**, and its hazard is closed **by construction**: on a discard the bin's snapshot has `vectors: None`, and `persist_derived_cache_payload` returns early on `vectors.is_none()` (`:828-832`, re-measured this pass: the guard at `:828`, the early `return` at `:831`, inside `fn persist_derived_cache_payload` `:815`) — so **nothing is written under a moved epoch** and the next boot rebuilds. Consequence, stated: a raced boot is a **lost persist, never a false "validated" artifact** |
| **the in-process embedding cache** (`install_validated_cache`'s `:1799-1801`) | **EXPLICITLY EXCLUDED with its reason measured — and, after the round-2 revision, it is not even touched on a discard.** The `cache.load_entries(embedding_cache)` at `:1799-1801` (pre-landing `:1750-1752`) runs **after** the swap inside `install_validated_cache`, so because the rebuild branch's verify now precedes its install call (§2.2(iii)), **a discard never reaches it** — the "the raced boot leaves the cache exactly as it found it" claim is now true by construction rather than approximate. **The "not reached" half is a NON-EXECUTED ARGUMENT and is not register-asserted (round-3 critique 2 / RCA-12, §2.2(iv) limb 2), because the cache is a private field** (`embedding_cache: RwLock<EmbeddingCache>`, `src/store/mod.rs:2128`) **whose only whole-contents reader `entries()` is `pub(crate)`** (`:1002`), **and the entries the install would load are the store's own** (`src/store/durable.rs:1521-1525`; pre-landing `:1478-1482`) — so the mechanism claim cannot be falsified from a `tests/` cell. (The pre-revision reasoning — *"a discarded install has already mutated the cache; the exclusion is still safe because …"* — is kept as the dated record and is superseded on the ordering, not on the safety ground.) The safety ground stands independently and **is** what a cell may rely on: the cache is **text-keyed** (`src/store/mod.rs:984-1017`), so an entry **cannot carry an epoch** and cannot make a foreign-epoch index read fresh; and the build calls `provider.embed(&text)` **directly** (`src/store/mod.rs:7980-7983`) and **never** `embed_text`/`cache_put` — so **stage 1 round 2's finding 9(iv) is REFUTED on the landed tree** and is **not** inherited (the build's only side effect is the local `entries` map it drops on `Err`) |
| **the `Loaded`-path window** (`:1372`/`:1373` read → `:1797` install) | **sealed twice**: the stamp becomes the epoch read at `:1372` (so an install that races the M-2 read is honest-by-construction — the snapshot reads **not fresh**), **and** the branch's verify-before-install turns a raced load into `Ok(None)` — **installing nothing** — so the bin cannot re-stamp it (pre-landing `:1365` → `:1748`, kept as the dated record) |
| **non-site — `load_derived_artifacts`** (`src/bin/gnosis_server.rs:1181`) | **not** an enforcement site: it installs nothing and reports only. Its report may transiently read `Loaded` while `compose_boot_indexes` discards; **that divergence is the landing of the pre-existing spec-vs-code divergence at `durable-store-spec.md:1405` (the `compose_boot_indexes` §3.1 row; the pre-revision `:1403` is kept as the dated record, and see §7.1's PROOFREADER marker: **the divergence is STILL UNMARKED in that file this pass**) and must be corrected in the SPEC TEXT, never converged in the code** (§9.3) |

### 2.5 The primitive posture — no CAS, and why the residual window is empty in production

1. **`swap_snapshot` is unconditional** (`src/store/mod.rs:2789-2791`, a blind
   `*self.derived.write().unwrap() = Arc::new(new)`), and the store-side pin is **0** for `.swap_snapshot(`
   (`tests/dd1_gate4_host_findings.rs:2106-2110`). **"Re-read the epoch immediately before the return and re-check"
   is SUFFICIENT**; the read-time **equality** predicate reports any losing race honestly
   (`src/store/mod.rs:951-953`), and every refusal leg re-reads it.
2. **The residual check-then-act window is real but EMPTY on the only landed caller:** between the seam's verified
   return and the bin's composition+swap, a mutation **cannot** land, because **the `Arc<Store>` is not shared with
   any mutator until `router(store)` at `src/bin/gnosis_server.rs:1263`, which is after the swap at `:1227`.** The
   pre-bind uses are `:1130` (`Arc::new`), `:1182` (the seam), `:1236` (persist), `:1238`
   (`set_embedding_provider`) and `:1240` (`set_engine_state`). **The race is therefore constructible only at the
   lib seam** — a test provider holding a `Weak<Store>` whose `embed` commits. **This is why Lane A cannot be a
   live cell and Lane B cannot be a lib cell** (§8).
3. **A CAS is REFUSED on cost *and* on coverage:** it would move `src/store/mod.rs`'s `.swap_snapshot(` census
   (**0 → 1**) or replace `durable.rs`'s single install call, amend `durable-store-spec.md:1430`'s *"the `Store`
   gains **no** method"* clause, and cost a register row — **and it still cannot cover the bin's unconditional swap
   at `:1227`**, which is the very re-stamp that defeats a seam-only fix.
4. **Single-flight holds by construction:** `compose_boot_indexes` has **one** call site in `src/`
   (`src/bin/gnosis_server.rs:1182`), inside the one boot region, on the single boot thread pre-bind. N concurrent
   triggers cannot stack N corpus walks because **no second trigger exists**. Any future multiple-trigger vehicle
   must serialize and must own the CAS/lock decision (§1.2 item 1).

---

## 3. Lane A — the lib-level cell set (at the `compose_boot_indexes` seam)

**Fixture shape (all five cells).** An `Arc<Store>` built in-process through the **public** API; a provider that
holds a `Weak<Store>` and whose `embed` performs the cell's mutation (A-1/A-2) or fails on the *k*-th call (A-4).
The seam is driven as `gnosis::compose_boot_indexes(&store, Some(&provider))`. **`mode=vector` is driven through
the store's own public query surface**, and the refusal class is read as
`Err(StoreError::VectorIndexUnavailable)` ⇒ `server_status(&err) == Some((503, "vector_index_unavailable"))`.

**TWO PRECONDITIONS ON THE LANE A STORE — pinned here because the FS-14 assertions are otherwise UNREACHABLE
(round-1 validity finding 1 / critique finding 13).** Every store `Store::new()`/`open_store` produces opens
**`EngineState::Unavailable`** (`src/store/mod.rs:2260`), and the pre-READY gate at `:5940-5942` fires **before**
the freshness leg (`:7015-7018`, `:6178-6181`). Therefore:

1. **`store.set_engine_state(EngineState::Ready)`** (`src/store/mod.rs:2795`) — **mandatory before any `mode=vector`
   probe.** **Without it:** `A-1` clause 4's refusal is **FS-8** — `Err(StoreError::EngineUnavailable)` ⇒
   `(503, "engine_unavailable")`, **never** `(503, "vector_index_unavailable")` — and `A-3` clause 5's hits clause is
   **unreachable** (no leg runs at all). Landed precedent for the exact move:
   `tests/blind_u6_vector_index_freshness_greens.rs:250-255` (`ready_store` = `set_embedding_provider` +
   `set_engine_state(EngineState::Ready)`), whose `b07` (`:1074-1109`) is precisely the FS-8-before-freshness
   control that shows what these two clauses read **without** the precondition.
2. **`store.set_embedding_provider(provider)`** (`src/store/mod.rs:2816`) — **mandatory for every `mode=vector`
   probe that must reach the vector leg.** The query leg takes its query vector from the **store's own** provider
   (`src/store/mod.rs:7019-7021`), i.e. it **embeds through `embed_text`** (`:6941-6951`, the `provider.embed(text)`
   at `:6949`), not from the seam's `Some(&provider)` argument, which wires nothing: without it the leg answers
   `Err(StoreError::EmbeddingUnavailable)` — a **third** class, and neither cell's assertion.
   **The wiring is the fixture's, and `A-1`/`A-2`'s mutating provider may be the same object** (the mutation happens
   in the seam's `embed`, which the store-side provider is not driving on the discard paths).
   **BUT NOT ON `A-3`, AND THIS IS A PIN RATHER THAN A LICENCE (round-3 critique 4):** on `A-3` the query's own
   embedding goes through the **store's** provider, so if that provider were the mutating one the query itself would
   **commit** a mutation — breaking `A-3`'s quiescent-store premise and `A-3` clause 3's *"epoch UNCHANGED"* reading.
   **`A-3`'s store provider is therefore BENIGN: a constant-vector provider that commits nothing** (the landed
   `CountingProvider` shape, `tests/blind_u6_vector_index_freshness_greens.rs:144-146`). And on every cell that
   drives a `mode=vector` probe **after** a discard (`A-1` clause 4, `A-2` clause 3, `A-3` clause 5 (the hits clause)) the epoch pair
   the cell compares is read **across the seam call** — before the seam call and again as the seam returns —
   **never** after the query; the query is an observation, not part of the epoch measurement.

**The pinning is what makes the two clauses single-valued: with 1+2, `A-1` clause 4's class is FS-14 and `A-3`
clause 5 answers; without them the cells fail on the wrong observable; and with 2 wired to a mutating provider on
`A-3`, the cell false-reds on its own query.**

### 3.1 `A-1` — the mid-build WRITE cell

**A-1's CORPUS PRECONDITION (round-3 critique NOTE 16 — previously stated only as an aside in §3.3's `topK`
row): the seeded corpus carries ≥ 1 EMBEDDABLE node** (a node with `value: Some(_)`), so the provider's `embed` is
actually called during the build's embed loop (`src/store/mod.rs:7946-7949`, `:7972-7985`). **Without it the
injected mutation never fires** — the build returns `Ok(Some(empty))` with **zero** `embed` calls — **and this
cell's post-fix reading is un-GREEN-able:** clause 1 has no committed mutation to observe, clause 2's `Ok(None)` is
satisfied by the *no-provider* cause, and clauses 3/5 would read a snapshot the seam never touched. *This is the
same condition as §4.1 clause 3 for the Lane B spawn, stated here as an `A-1` precondition rather than left to be
inferred from a parameter row.*

Assertions, **in this order** (the order is a requirement, not a style):

1. **The MANDATORY epoch-delta assertion FIRST.** The provider's `embed` performs **one committed mutation** — **the
   admissible vehicle is a real public mutation call made in-thread from `embed`, e.g. `create_wiki` through
   `RagStore` (`create_wiki` with the fixture's caller + name; the landed precedent is
   `tests/blind_u6_vector_index_freshness_greens.rs:1828-1835`, which commits exactly this call through the bin's
   CRUD route and observes the epoch move — round-3 validity NEW-5 names it)** — whose
   own result is `Ok`-shaped, **and** `store.epoch()` has **moved past** the captured value. **The mutation need not
   change the corpus**; a corpus-unchanged `create_wiki` still **commits** and therefore still moves the epoch
   (*the delta is real by construction:* `publish_commit_head` stores the new `seq` into the epoch inside the
   commit's journal critical section — `src/store/mod.rs:2579-2581` — so **any** committed mutation moves `epoch()`,
   `:2377-2379`). *Without this clause
   the cell is satisfiable by not writing at all.* **This clause is a NON-VACUITY PRECONDITION, not evidence that
   the derived epoch was bound** (round-1 critique NOTE 9): it proves the race was real and the mutation committed,
   and the *binding* of the derived epoch is evidenced by `A-3` (which catches "always discard") and by
   `P-TP-12`'s shape limbs — never by this clause. A lazy implementation that discards on **any** inequality without
   binding a derived epoch passes clause 1.
2. `compose_boot_indexes(…)` returns **`Ok(None)`** — and **the pre-fix observable of this assertion is
   `Ok(Some(index))`**: on the landed tree the seam returns `Ok(Some(..))` (load `src/store/durable.rs:1493`,
   rebuild `:1528`) and installs unconditionally (`:1492`/`:1526`) — the pre-landing `:1468`/`:1485`/`:1467`/`:1483`
   quad is kept as the dated record — so **the red-stage reading of clause 2 is
   `Ok(Some(..))`, never a compile failure and never an `Err`** (round-1 validity NOTE 13 — this is the pin that
   makes the three discard cells' single-valued status derivable; the *value* `Ok(None)` is shared with the
   no-provider cause, so clause 2 alone is **forbidden** as the discard's witness — §6 form 6).
3. `vector_index_is_fresh(&store.snapshot(), store.epoch())` is **`false`**, **and**
   `get_engine_status().subsystems.vector` is **`false`**.
4. A `mode=vector` query returns **`Err(StoreError::VectorIndexUnavailable)`** and
   `server_status(&err) == Some((503, "vector_index_unavailable"))` — **on the `EngineState::Ready` +
   wired-provider store of the fixture paragraph above** (without those two preconditions this assertion reads
   FS-8 and the clause is unsatisfiable).
5. **THE STORE-SIDE RULE (§2.2(iv)), asserted directly: `Arc::ptr_eq(&snapshot_before, &store.snapshot())` is
   `true`** — with `snapshot_before` taken immediately before the call — **and `store.snapshot().vectors` is
   `None`, and `store.epoch()` equals the *post-mutation* epoch (i.e. the mutation moved it and the discard moved it
   no further).** *This is the assertion the pre-revision spec left to nobody:* a discarded build **is** installed
   under an install-before-verify shape, and only the `Arc`-identity form catches it. Landed precedent for the
   identity assertion across a pure-report seam call: `tests/dd1_gate4_host_findings.rs:825-828` (read off the
   public `swap_snapshot` pre-install at `:793-797`).

**Expected values, printed so the red set is single-valued:** on the landed (pre-fix) tree the cell fails at
assertion 2 — the seam returns `Ok(Some(index))` and the store's snapshot reads **fresh**, so assertion 3, assertion
4 and assertion 5 fail as well (the store's snapshot is index-bearing, `Arc`-different, and its `vectors` term is
`Some`). **`A-1` is RED today.** **The negative-control note:** assertion 1 is *not* a pass condition on its own; the
cell passes only with 2+3+4+5.

### 3.2 `A-2` — the mid-build NODE delete cell (the corrected shape — stage 4 §3.6(a))

**The mutation is a NODE-level delete, and `A-2`'s query carries the SAME WIKI SCOPE as every other hits-asserting
clause — the seeded document's own `WikiId` (§3.3's parameter clause), NOT an unscoped query (round-3 critique 3:
the pre-revision spelling read *"on an UNSCOPED query"* while §3.2 clause 4 deferred to §3.3's scoped pin, so the
same clause was pinned two contradictory ways — the unscoped reading is DROPPED and the pre-revision spelling is
kept as this marker's dated record).** `vector_leg` builds its candidate list from the
index's keys and **wiki-scopes each entry** through `document_wiki_id` (`src/store/mod.rs:7659-7664`, the fn itself
at `:7634-7641`); on **this** fixture that scope is **harmless and equivalent to no scope at all**, because **the
document SURVIVES the mutation** (clause 4 below): `document_wiki_id` still resolves for every candidate the index
carries, so the scope term drops nothing (`:7663-7667`). **What the scope distinction really buys is the deletion
LEVEL, and that is what must be pinned:** a whole-**document** delete would make `document_wiki_id` resolve to
`None` and the wiki-scoped loop would drop every entry — *filtered out*, not served as a phantom — **the cell would
prove nothing.** Pin the shape accordingly:

**THE EXACT MUTATION ROUTE, its base revision and its seeded state (round-1 validity finding 8 — previously
unpinned, and the only node-removal vehicle):** the mutation is **`RagStore::update_document`'s graph
replacement** — `update_document(&doc, UpdateDocumentRequest { base_revision, graph, title: None, tags: None })`
(`src/store/mod.rs:3604-3635`; the landed fixture pattern is
`tests/blind_u6_vector_index_freshness_greens.rs:214-226`) — where the replacement `graph` **omits the seeded
node and keeps exactly one `DocHead` + one `DocEnd` edge** (`valid_provident_graph`, `:3622-3627`), so
`prune_cascaded_relation_edges` (`:3635`) has nothing to cascade. Four facts pinned in the same breath:

1. **This is the only node-removal vehicle in this fixture's reach.** There is **no node-level delete method**
   (grep: no `delete_node`-class seam). `RagStore::delete_document` **does** exist (`src/store/mod.rs:1420`, impl
   `:3761`) — **and it is a DOCUMENT-level delete, which is precisely why it cannot drive this cell:** removing the
   document makes `document_wiki_id` (`:7634-7641`) resolve to `None`, and the wiki-scoped candidate loop then drops
   every entry (`:7663-7667`) — the **filtered-out** shape the paragraph above already refutes. *(Round-1 finding
   8's gloss — "there is **no** `delete_document`" — is therefore **refuted as worded**: the method exists in the
   `RagStore` trait and is impl'd; what does not exist is a node-level delete. The required change, pinning the
   route, is applied either way, and the gloss is corrected here rather than carried.)*
2. **`base_revision` = the seeded document's current `revision`**, read off `get_document(&doc)` immediately before
   the call (the landed shape: `tests/blind_u6_vector_index_freshness_greens.rs:214-224`). A **stale**
   `base_revision` is refused with `Err(StoreError::ConflictError)` (`src/store/mod.rs:3653-3662`), which would
   leave the corpus unmutated, the race undriven, and the cell vacuously green — the epoch-delta clause
   (clause 1) is what catches that, which is why it is first.
3. **The seeded document's `DocState` is `Draft`** — the initial state of a freshly created document
   (`src/store/mod.rs:82-89`) — and **no `publish_document` call is part of the fixture**: the vector leg's
   candidate list reads the index and the wiki, never `DocState` (`:7659-7667`).
4. **The document SURVIVES the mutation.** Only its graph's node set changes; `document_wiki_id(&doc)` therefore
   **still resolves** to the seeded wiki — **which is exactly why the pinned wiki scope (`A-2`'s opening paragraph,
   §3.3's `wiki scope` row) drops no candidate and the phantom-hit form below stays reachable.** **The scope is
   therefore NOT a free choice and NOT two readings: the cell runs the pinned scoped query and nothing else** — the
   resolution is single-valued **because the document survives**, not because both scopes are admissible.

**THE ASSERTIONS, in order** (the epoch-delta clause first, exactly as `A-1`):

1. **The epoch-delta assertion first** (exactly `A-1`'s clause 1 — and a **non-vacuity precondition**, not evidence
   of the derived epoch's binding: round-1 critique NOTE 9; a `ConflictError`-refused mutation leaves
   `store.epoch()` unmoved and fails this clause).
2. `compose_boot_indexes(…)` returns **`Ok(None)`** — whose **pre-fix observable is `Ok(Some(..))`** (exactly
   `A-1` clause 2's pin; §3.1).
3. **The "no result resolves to a missing snippet" form:** *either* the query refuses FS-14 (**on the
   `EngineState::Ready` + wired-provider fixture of §3's preamble**), **or** (defensively) **no returned hit
   carries the deleted `(documentId, nodeId)`** **and** **every returned hit's snippet is non-empty**. The snippet
   term is what catches the phantom: `node_snippet` returns
   `read_node(..).ok().and_then(|n| n.value).unwrap_or_default()` (`src/store/mod.rs:7533-7539`), so a hit for a
   node that no longer exists resolves to `""`.
4. **The query's decisive parameters are pinned in §3.3's parameter clause** (query text, the provider's returned
   vector strategy, the wiki scope, `topK`), **plus this cell's own non-vacuity clause: the seeded corpus carries
   ≥ 2 embeddable nodes, all of them indexed — so the deleted node's identity is separable from a surviving
   neighbour's, and "no returned hit carries the deleted `(documentId, nodeId)`" is a falsifiable claim rather
   than a claim about an empty set.** Without it a constant-vector fixture with a single node would satisfy the
   clause vacuously.
5. **THE STORE-SIDE RULE (§2.2(iv)), exactly as `A-1` clause 5 asserts it: `Arc::ptr_eq(&snapshot_before,
   &store.snapshot())` is `true`, and `store.snapshot().vectors` is `None`, and `store.epoch()` is the
   post-mutation epoch.** The same identity assertion, on the delete shape: **a pre-installed snapshot OVERWRITTEN
   BY THE DISCARDED BUILD would leave `vectors: Some(..)` and an `Arc`-different snapshot**, which is the
   counter-implementation this clause excludes. *(The pre-revision wording read *"a pre-installed index-bearing
   snapshot would leave `vectors: Some(..)` and an `Arc`-different snapshot"*, which conflated two different things
   — a fixture that **pre-installs** its own index-bearing snapshot `Arc`-identically through
   `swap_snapshot`/`snapshot_with` (`tests/blind_u6_vector_index_freshness_greens.rs:160-166`), and the seam
   installing a **discarded build** on top of it. Only the second is the defect; the first is a fixture artefact
   that clause 5 does not and cannot exclude. **The pre-revision spelling is kept as this dated record — round-3
   validity NEW-6 / critique NOTE-6.**)*
   **And the preserved-prior-state blessing of §2.2(iv) limb 3 is unchanged:** a store that **already** carried an
   index-bearing snapshot whose epoch is older than the current `store.epoch()` **keeps it untouched** on a discard
   — `Arc::ptr_eq` **true**, `vectors: Some(..)`, and therefore **not fresh** (`src/store/mod.rs:951-953`'s second
   term is false). **That case is a distinct, blessed state and is not what clause 5's `vectors is None` term
   asserts;** clause 5's fixture opens index-free, which is why its `vectors` term is `None`.

**Expected values:** the pre-fix implementation returns a **phantom hit whose snippet is `""`**; post-fix, no such
hit is reachable (the query refuses or answers without it). **`A-2` is RED today**, on clause 2 first.

### 3.3 `A-3` — the NO-RACE control (and its **inverse** epoch delta)

On a **quiescent** seeded store (no mutation anywhere in the seam call). **THE FIXTURE'S PROVIDER IDENTITY AND THE
CLAUSE ORDER ARE PINNED (round-3 critique 4): `A-3`'s store provider — the one wired through
`store.set_embedding_provider` (§3's preamble clause 2) and read by the query leg at `src/store/mod.rs:7019-7021`
— is a BENIGN, non-committing provider, never `A-1`/`A-2`'s mutating object; and the epoch pair is read
ACROSS THE SEAM CALL (before it and as it returns), BEFORE the query clause (clause 5) is driven.** With those two
pins the
cell is single-valued; without them the query's own embedding would commit a mutation and clause 3's *"UNCHANGED"*
reading would false-red a correct implementation:

1. `compose_boot_indexes(…)` returns **`Ok(Some(_))`** — this is what proves the capture did **not** fire
   spuriously, and it is the cell that catches an **over-eager "always discard"** implementation.
2. The store's snapshot is **index-bearing and fresh**: `vector_index_is_fresh(&store.snapshot(), store.epoch())`
   is **`true`**.
3. **The inverse epoch delta: `store.epoch()` is UNCHANGED across the seam call** — the pair read before the call
   and as the call returns (round-3 critique 4). This is the assertion that would catch an implementation which
   moves the store's epoch to satisfy the invariant. **This clause is read BEFORE the query below**, so the query
   cannot contribute to it.
4. **The same identity fact as `A-1` clause 5 and `A-2` clause 5, in its non-discard direction:
   `Arc::ptr_eq(&snapshot_before, &store.snapshot())` is `FALSE`** — the seam **did** install on this path, so the
   snapshot the store held before the call is **not** the snapshot it holds after. This is the positive control for
   those two clauses: a suite in which every seam call left the `Arc` identical would be asserting an install that
   never happens.
5. `mode=vector` answers **`Ok`** **and its hits include the seeded node** — with the parameters of the clause
   below. **This observational clause runs LAST, after the epoch pair and the identity read above** (round-3
   critique 4's order pin).

**THE PARAMETER CLAUSE — what makes "hits include the seeded node" single-valued (round-1 validity finding 9 /
critique finding 15).** Every clause in this file that asserts **hits** (`A-3` clause 5, `A-2` clause 3,
`B-4` clause 2) reads the same five pinned parameters: *(The pre-revision list named `A-1` clause 4 as a hits
clause; it does not assert hits — it asserts the FS-14 **refusal** and produces no hit at all, so it is dropped
from this list and the list is NOT renamed — round-3 critique NOTE 14.)*

| parameter | the pin |
| --- | --- |
| **query text** | `"alpha"` (the fixture's own corpus text is distinct from it, so the query is not a degenerate echo) |
| **the provider's returned vector** | a **constant `[1.0, 0.0, 0.0]` for every `embed` call** — corpus text and query text alike (the landed U6 shape: `tests/blind_u6_vector_index_freshness_greens.rs:140-146`'s `FN_VECTOR`, used for both the index (`index_of`, `:148-156`) and the query embedding (`:144-146`)) |
| **wiki scope** | **the seeded document's own `WikiId`** (`RagQueryOptions { wiki_id: Some(wiki), … }`, the landed `opts`, `tests/blind_u6_vector_index_freshness_greens.rs:230-237`) — so `document_wiki_id` resolves on every candidate (`src/store/mod.rs:7663-7667`) |
| **`topK`** | **`Some(10)`**, explicitly set (the landed `opts`; the absent-`topK` default is also `10`, `src/store/mod.rs:5943`) — and the fixture's **embeddable-node count is 1 or 2**, so the hit set is never truncated by the cap. **(`A-1`'s ≥ 1-embeddable-node corpus precondition is stated as `A-1`'s own precondition in §3.1, not left to this row — round-3 critique NOTE 16; `A-2`'s ≥ 2-node requirement remains `A-2` clause 4's.**) |
| **the seeded node's embedding** | **the seeded node's `(documentId, nodeId)` identity must appear in the returned hits — asserted as MEMBERSHIP, never as a rank or a count.** With a constant provider vector the scores are **equal**, and rank order falls to the index's own deterministic tie-break (`src/store/mod.rs:7685-7690`: score, then `documentId`, then `nodeId`) — so the assertion is *"the seeded identity is among the hits"*, which a constant-vector fixture satisfies and a fixture that dropped the seeded node from the index cannot. **Non-vacuity:** the hit set must be non-empty, so "hits include the seeded node" is never satisfied by an empty leg. |

**Preserved-green reading:** this cell is **GREEN today and after a correct fix**. A red `A-3` at red-stage means
the capture fired on a static-epoch store — never that a fourth defect exists.

### 3.4 `A-4` — the no-partial-publish / discard-atomicity cell

A fail-on-*k*-th-th-`embed` provider (**k = 1** and **k = n**, n = the embeddable-node count):

1. `compose_boot_indexes(…)` returns **`Err(StoreError::EmbeddingUnavailable)`** for both k values.
2. **The previous snapshot is `Arc::ptr_eq`-identical** to the snapshot held before the call — i.e.
   `swap_snapshot` **never ran** on the failure path. **The build publishes nothing, so the store's own epoch must
   also be untouched by the build itself** (`build_boot_vector_index`'s contract says it writes nothing —
   `src/store/mod.rs:7934-7936`).
3. The flag stays **honestly `false`** (`get_engine_status().subsystems.vector == false`); **never** a partially
   populated `VectorIndex`.
4. Plus the **two no-fire boundaries**: `None` provider ⇒ **`Ok(None)`**; an all-`Ok` provider ⇒ **`Ok(Some(_))`**.

**Preserved-green reading:** the atomicity half is GREEN today (the build drops its local `entries` map on `Err`,
`src/store/mod.rs:7978-7986`); the cell exists so the fix **cannot** introduce a partial publish (as retry/repair
in place would).

### 3.5 `A-5` — the persist-exclusion cell

On a **temp durable directory** (`StoreConfig::durable(path)` with an identity configured):

1. Drive a **discard** at the seam (A-1's or A-2's fixture).
2. **Clause 1's own store-side rule applies here too (§2.2(iv)):** across the discard the store's snapshot is
   `Arc`-identical and `vectors` is `None` — so the bin-shaped persist that follows reads `vectors.is_none()`.
3. `persist_boot_derived_cache()` writes **nothing** — the `vectors.is_none()` early return
   (`src/store/durable.rs:828-832`) is the mechanism; assert the absence of a written derived artifact **by the
   observable the public API gives, never by a file name or a layout** (§8A.4's **G-4**,
   `docs/specs/durable-store-spec.md:1411` (the pre-revision `:1409` is kept as the dated record)) — i.e. by clause 4's `open_store` reading, which is a
   `DerivedLoadOutcome` and not a path probe.
4. The **next** `open_store` on that path reports **`DerivedLoadOutcome::Rebuilt { class }`** — i.e. a **lost**
   persist, **never** a false "validated" artifact. **The expected class is pinned: `Rebuilt { M-4 }`** — the
   cache-absent class, since nothing was ever written on this path
   (`src/store/durable.rs:1325-1331`'s `NotFound` ⇒ `Mismatch(DerivedMismatch::M4)` — the pre-landing `:1321-1327` is kept as the dated record; the fixture's first
   `open_store` reports the same class). **A different class is a finding, not a licence to relax the assertion**;
   the pre-revision spelling's bare `Rebuilt { class }` is superseded here and kept as its dated record.

**Expected today-status: `A-5` IS RED BEFORE THE FIX — it is NOT a preserved-green cell (round-1 validity finding 2
and critique finding 1, both legs, corrected here).** The measurement, grounded: on the landed (pre-fix) tree the
seam's raced fixture returns **`Ok(Some(index))`** (`src/store/durable.rs:1507-1527` — the pre-fix arm; the
pre-landing `:1473-1485` is kept as the dated record) and therefore **installs**
(`:1526`; pre-landing `:1483`), so the store's snapshot **does** carry an index and the bin-shaped persist step **does write** an
artifact, under the **then-current** epoch (`persist_derived_cache(self.epoch(), …)`, `:892-895`) — the epoch that
the same call also reports. The next `open_store`'s M-2 term (`:1372`/`:1373`, `artifact.corpus_epoch != epoch`)
therefore **matches**, and the outcome is **`DerivedLoadOutcome::Loaded`**, **not** `Rebuilt { M-4 }`. **`A-5` is
behaviourally the same fixture as `A-1`/`A-2`** (it drives the same race through the same seam) and it first fails
on **clause 4**; clauses 2 and 3 fail in the same pre-fix run. **The pre-revision claim that `A-5` is "GREEN today"
is inverted and is kept only as the dated record it is.** A red `A-5` at red-stage therefore does **not** mean
"something was persisted under a moved epoch" — it means the discard did not happen, which is the defect.

### 3.6 The load branch has **NO** cell — and this is disclosed as such

**Stated plainly so no TestWriter promises a cell that cannot be written:** the load branch's window (the M-2 read
at `src/store/durable.rs:1372` → the install/return `:1492`/`:1493`; the pre-landing `:1365` window is kept as the
dated record) contains an `fs::read` (`:1325`), a `serde_json::from_slice`
(`:1358`) and a per-vector rebuild (`:1386-1394` — the pre-landing `:1378-1386` is kept as the dated record), and **no provider call** — so there is **no injectable point**
(A-1/A-2 inject through `embed`, which the load branch never reaches), and a **sleep-driven concurrent race is a
forbidden form** (§6 form 2 — it is also the reason the landed `commit_seam`,
`src/store/mod.rs:2542-2561`/`:2579-2582`, is **not** admitted as this unit's instrument: see the disclosure
below). **The honest treatment: the load-branch change is BY-CONSTRUCTION HARDENING** — the stamp becomes the epoch
M-2 validated against — carried as **argument** plus **at most one source-text presence/order witness** (`P-TP-12`,
§5.1), **never** as a behavioural cell. **Stage 4's own risk 3 is thereby carried, not hidden:** a spec that
promised "both branches witnessed" would be promising something it cannot deliver.

**THE LOAD BRANCH'S DISCARD/ORDERING HAS NO BEHAVIOURAL WITNESS — stated at the fixture, not only in the register
(round-1 validity finding 3 / critique findings 10 and 14). THE CLAIM IS QUALIFIED BY ROUND-3 CRITIQUE NOTE 15: the
pre-revision *"the load branch has NO behavioural witness at all"* was FALSE CORPUS-WIDE — the branch's **happy
path** is witnessed today by two landed cells, `tests/dd1_gate4_host_findings.rs:833-839` (
`compose_boot_indexes` over a store whose cache VALIDATES ⇒ `Ok(Some(..))` ⇒
`store2.snapshot().vectors.is_some()`, "the ONE installation site installs the validated cache") and
`tests/props_dd1.rs:3574-3612` (the load row's `Ok(Some(_))` arm: **zero** `embed` calls, the re-stamped epoch, and
the persisted payload's `[1.0, 2.0]` present in the installed snapshot's entries) — so the unqualified sentence is
superseded here and kept as this marker's dated record. **The accurate claim, and the one that governs: what has no
behavioural witness is the load-branch DISCARD and its ORDERING (verify-before-install) — the raced case — not the
branch in every state.* Three consequences a TestWriter must not have to infer:

1. **`P-IM-51` limb (c) — the pre-revision row's *"a load-branch discard (driven where reachable) ⇒ the store's
   snapshot is not index-bearing"* — is STRUCK, and it is now a NON-EXECUTED ARGUMENT, not a register limb.**
   The register's `∀` must quantify over states a TestWriter can drive; "driven where reachable" resolved to
   nowhere, and §10 item 2 forbids writing the cell. The **argument** stands where it belongs — in §2.2(iii)/(iv)
   (a load-branch mismatch returns `Ok(None)` **before** its install call, so the store is not index-bearing) —
   and it is evidenced by **no** run.
2. **The load-branch verify has no observable at the seam.** `Ok(None)` is shared with the no-provider cause
   (§2.3), and on this branch there is no second in-process witness: the seam's return is the only value the
   branch produces, and it is indistinguishable from cause 1. **Therefore no assertion anywhere in this unit is
   evidence for the load-branch ordering** — only `P-TP-12`'s code-shape limbs are, and they are
   presence/order claims that prove no behaviour (§6 form 3).
3. **Where the load branch's red-stage observable would be, if it had one — stated so the absence is explicit:**
   on the landed tree the branch would return `Ok(Some(vectors))` at `src/store/durable.rs:1493` after installing
   at `:1492` (the pre-landing `:1468`/`:1467` pair is kept as the dated record). **No cell asserts it, and none may be written** (§10 item 2).

**THE TWO FIXTURE-INSTRUMENT DISCLOSURES (round-1 critique NOTEs 11 and 12).**

- **`commit_seam` is NOT admitted as this unit's instrument, and the reason is stated.** The landed
  `RagStore::commit_seam(Option<CommitSeamHook>)` (`src/store/mod.rs:2542-2561`, `#[doc(hidden)] pub`, never
  installed in `src/`) fires `"head-published"` inside the journal critical section **immediately before**
  `epoch.store` (`:2579-2582`), so it could park a committing thread with **no sleep** — a stronger instrument than
  a `Weak<Store>`-holding provider whose mutation happens to land in `embed`. **It is nevertheless not this unit's
  fixture, on three grounds, each checkable:** (a) it parks a **committing thread**, i.e. it needs a second
  thread and a spawn point that the Lane A cells do not otherwise have — and the load branch's window contains no
  hook the seam fires, so it would not reach the branch this unit cannot drive anyway; (b) the provider-mediated
  mutation is **deterministic and in-thread** (the `embed` call is inside the seam call the cell makes), so the
  race is reproducible from this file alone with no concurrency primitive, which is what §5.4 item 1's "corpus
  reproducible from this file alone" requires; (c) admitting a second fixture instrument would widen the unit's
  surface without adding coverage — the `Arc::ptr_eq`-on-discard assertions (§2.2(iv)) now catch the shape both
  instruments exist to expose. **The honest ranking, stated: the commit seam is the *stronger* instrument for
  parking a committing thread; the mutating provider is the *sufficient* one for the epoch-delta the invariant
  turns on, and it is the one this unit pins. A later unit wanting a parked-committer race may admit the seam and
  owes its own cell.**
- **`tests/` CAN build an index-bearing snapshot — round-1 critique NOTE 12's *"entries private, so `tests/` can
  only build `VectorIndex::default()`"* is REFUTED AS WORDED, with the evidence, and the load-bearing consequence
  it was reaching for is kept.** **Refuted:** `VectorIndex`'s `entries` field is **public** — `pub struct VectorIndex
  { pub entries: HashMap<(DocumentId, NodeId, FieldType), Vec<f32>> }` (`src/store/mod.rs:903-911`) — and the landed
  U6 fixture builds a **populated** index by struct literal in a `tests/` file:
  `tests/blind_u6_vector_index_freshness_greens.rs:150-156` (`index_of`, `VectorIndex { entries: map }`), consumed
  by `snapshot_with` at `:160-166`. So the assertion the NOTE expected to be impossible is written and landed
  today. *(The `gate4_04` precedent does use `VectorIndex::default()` at
  `tests/dd1_gate4_host_findings.rs:793-797` — but that is a bare `open_store`/purity fixture with no index
  requirement, not proof of a language-level constraint.)* **Kept, and it is the part the cells must be read
  with: `A-1`/`A-2`'s assertions are INSTALL-SHAPE CONSEQUENCES.** The pre-state those two cells observe is what the
  **seam** installed (or failed to install) during the call under test — not a fixture-authored index — so `A-1`
  clause 3's "reads not fresh" and clause 5's `Arc`-identity are consequences of the install-then-verify shape
  rather than independent checks of the store's own bookkeeping. **A test helper that pre-installs its own
  index-bearing snapshot (the `:793-797` shape, or `index_of` through `swap_snapshot`) tests the state it just
  wrote, not the seam's behaviour, and is therefore not a substitute for `A-1` clause 5.**

### 3.7 The mandatory epoch-delta clause — where and why, and where it does NOT bind

**The epoch-delta assertion is a MANDATORY FIRST CLAUSE of `A-1` and `A-2` ONLY** (a mutation that never committed
satisfies "discard" trivially). **`A-3` carries its own stated limb — the INVERSE delta** (the epoch is
*unchanged* where nothing mutates — this is the cell that catches an over-eager always-discard). **`A-4` carries
its own stated limbs — `Arc::ptr_eq` identity plus an unmoved store epoch** (the build itself moves nothing,
`src/store/mod.rs:7934-7936`) — and **`A-4` asserts NO delta:** its own clause requires **no** mutation to commit,
so a TestWriter told that "the delta is mandatory for all four states" would either mutate (breaking the
atomicity reading) or fail the cell. **The pre-revision spelling of `P-IM-50`, which read the delta as binding
"∀ of the four states R-1…R-4", is corrected in place at §5.1 and kept as its dated record there.** Together the
limbs make the two flagship cells non-vacuous — **this is stage 4's risk 2, closed by construction rather than by
intention.** **And the delta is a NON-VACUITY PRECONDITION, never evidence that a derived epoch was bound
(§3.1 clause 1; round-1 critique NOTE 9).**

---

## 4. Lane B — the live cell set (two spawns over a lib-seeded durable store)

### 4.1 The seed helper's preconditions (preconditions, not conveniences) — FIVE, plus the spawn-env clause

1. **Lib-constructed.** `open_store(&config)` (definition `src/store/durable.rs:1235`; re-exported at
   `src/lib.rs:188-191`) + the **public mutators** (`RagStore`, `src/store/mod.rs:1394-…`; the landed fixture
   pattern is `tests/dd1_gate4_host_findings.rs:159` `mk_wiki` / `:277` `mk_plain_doc`, the latter explicitly *"one
   value node + one valueless node"*, and `tests/blind_u6_vector_index_freshness_greens.rs:168-228` `seed_corpus`,
   whose steps 1–4 are `create_wiki` → `create_document` → `update_document` with the node corpus → return the
   `(wiki, document, node)` identity triple). **NO file-layout knowledge** — §8A.4's **G-4**
   (`docs/specs/durable-store-spec.md:1411` — PROOFREADER gate, 2026-09-27: the landed row coordinate; the pre-revision `:1409` is kept as the dated record).
2. **Derived cache ABSENT** so the boot takes the **rebuild** fallback rather than a zero-`embed` `Loaded`. The
   cache is written only by `persist_boot_derived_cache` (`src/store/durable.rs:892-895`, called only from
   `src/bin/gnosis_server.rs:1236`, which runs **inside the spawned bin's own boot**, after the cell's seed) and by
   the floor-advance seam; the **seeder** calls **neither**, so the artifact is absent on disk when the spawn starts
   ⇒ **M-4** ⇒ rebuild (`src/store/durable.rs:1325-1331` — the `NotFound` ⇒ `Mismatch(DerivedMismatch::M4)` arm;
   the pre-landing `:1321-1327` is kept as the dated record — fallback `:1506`, pre-landing `:1472`). **A matched key short-circuits to
   `Loaded` with ZERO `embed` calls ⇒ no marker can fire and the cell goes silently vacuous** — this precondition is
   what makes the conversion non-vacuous. **Observable, so the TestWriter can self-check the precondition: a
   `Loaded` boot on this fixture is a *fixture failure*, and `B-4` clause 2's positive hits assertion is what
   distinguishes a real rebuild from a vacuous `Loaded`.**
3. **≥ 1 embeddable node** (a node with `value: Some(_)`): zero embeddable nodes ⇒ `Ok(Some(empty))` with **no**
   `Err` ⇒ **no marker** (`src/store/mod.rs:7946-7949`, `:7986`).
4. **THE SEEDED PATH MUST BE DURABLE-AND-RESTORABLE (NEW — round-1 validity finding 6).** `B-2`'s row asserts
   `durability == "durable"`, and that value requires **both** a configured durable path **and** a healthy handle
   (`src/store/mod.rs:2728-2741`: `durable_path` `Some(_)` **and** `durable_healthy()` ⇒ `StoreDurability::Durable`;
   an unhealthy handle reads `"disabled"`, and no path reads `"in-memory"`). **Therefore the seeder's
   `StoreConfig` must be `durable(path)` with the identity configured, the path must be one the spawn can open and
   restore, and the cell must not assert `"durable"` over an in-memory fixture** — the landed in-memory precedent
   for what that mistake looks like is `tests/props_gnosis_server.rs:6340`.
5. **Both spawns must carry the EXACT `extra` env pairs (NEW — round-1 validity finding 6, second half), and the
   engine state/provider wiring of the spawned boot is the BIN's own — pinned here so no cell invents it
   (critique finding 13).** The bin writes both after its swap: `set_embedding_provider` at
   `src/bin/gnosis_server.rs:1238`, `set_engine_state(state)` at `:1240`, swap at `:1227`. **The seeder's
   in-process store is a DIFFERENT store and opens `EngineState::Unavailable`** (`src/store/mod.rs:2260`): if a
   seeder queries **its own** store (no Lane B cell requires it), it must apply §3's two Lane A preconditions
   verbatim — `set_engine_state(EngineState::Ready)` (`:2795`) and `set_embedding_provider` (`:2816`) — or its
   query reads FS-8 and its leg is unreachable. The path reaches the bin through the **EXISTING fifth read**
   (`GNOSIS_SERVER_STORE_PATH`, `src/bin/gnosis_server.rs:1102`) — never a new one. `Spawned::start` **strips**
   `GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL`, the knob and `GNOSIS_SERVER_STORE_PATH`
   (`tests/blind_u6_vector_index_freshness_greens.rs:496-503`) **before** applying `extra` (`:506-508`), so a value
   the cell needs must be supplied in `extra` or it is absent. **The env `extra` set, pinned per spawn:**

   | spawn | `extra` pairs (all of them) | why each |
   | --- | --- | --- |
   | **spawn 1** (`B-1`/`B-2`/`B-3`) | `("GNOSIS_SERVER_STORE_PATH", <the seeded durable path>)`, `("GNOSIS_SERVER_OLLAMA_URL", &stub.url())`, `("GNOSIS_SERVER_OLLAMA_MODEL", "stub:latest")`, and — only if the cell bounds the probe — `(KNOB, <ms>)` | the path is the fifth read; **without the URL the bin fabricates no provider at all** (`OllamaProvider::from_env` is `None` unless `GNOSIS_SERVER_OLLAMA_URL` is set, `src/bin/gnosis_server.rs:1030-1033`), so `BootProvider::Absent` ⇒ no probe, no provider, **no `embed`, no marker, no `Err` branch** ⇒ `B-1`/`B-2`/`B-3` false-red for a reason the spec must name; the model must be the **same string** the seeder passed to `with_provider_identity` — **not because an M-3 mismatch is reachable here (the absent cache takes M-4 first, `src/store/durable.rs:1325-1331` vs `:1377-1379`), but as HYGIENE: a later cell that exercises M-3 can be written without re-seeding (round-3 critique NOTE 10; the M-3 reason is dropped as the load-bearing ground and kept only in this corrected form)** |
   | **spawn 2** (`B-4`) | the same three (path, URL, model) | same reasons; an all-`Ok` stub makes the build succeed without the knob |

   **The knob is not required by either spawn** (its absence resolves to the lib default, `30 000` ms,
   `src/bin/gnosis_server.rs:1005-1007`); it is listed because a cell that bounds the probe must pass it in
   `extra`, exactly as the landed `e04` does (`tests/blind_u6_vector_index_freshness_greens.rs:1751-1756`).
   **THE MODEL-IDENTITY PAIR IS HYGIENE ON THIS FIXTURE, NOT A LOAD-BEARING REASON — round-3 critique NOTE 10
   corrects the spawn-1 row's M-3 rationale.** On the pinned fixture the cache artifact is **ABSENT**
   (clause 2 above), so `load_validated_cache`'s `fs::read` is `NotFound` and the load takes **M-4** at
   `src/store/durable.rs:1325-1331` (the pre-landing `:1321-1327` is kept as the dated record) — **before** the M-3 identity term is ever evaluated at `:1377-1379` (pre-landing `:1369-1371`). **The
   provider identity therefore cannot mismatch on this fixture, and "the model must be the same string … or the
   boot's M-3 term mismatches" is FALSE as a reason** (it would hold only on a fixture that WROTE a derived
   artifact — i.e. one that violates clause 2's cache-absent precondition, and such a fixture is a fixture failure
   by clause 2's own self-check, not an M-3 scenario). **Keep the pair anyway, as hygiene:** it makes the seeder's
   store and the spawned boot agree on one identity, so a later cell that *does* exercise the M-3/M-2 terms can be
   written without re-seeding, and it costs nothing. **The pair is pinned as hygiene and the M-3 reason is dropped
   from the "why each" column accordingly.**
   **Landed precedents for the path-in-`extra` form:** `tests/blind_dd1_durable_store_greens.rs:1798-1843`
   (`:1807`, `:1830`).

### 4.2 `B-1` — the `P-IM-19` marker on **spawned stderr**, and the order claim REMOVED

Spawn the bin with the spawn-1 `extra` set of §4.1 clause 5 (path + stub URL + model) over a store satisfying
§4.1, with the stub in a **fail-on-1st-`embed`** mode (k = 1).

- **Assert:** the spawned stderr **contains** the `P-IM-19` literal
  `gnosis-server: boot vector-index build failed: ` (`tests/blind_u6_vector_index_freshness_greens.rs:95`;
  producer `src/bin/gnosis_server.rs:1189-1191`).
- **Assert the spawn bound and the service:** the spawn reaches `200` on `/engine/status` (i.e. the boot did not
  die), which is also what makes `B-2`/`B-3` on the same boot meaningful.
- **THE RUNTIME-ORDER CLAIM IS WITHDRAWN (round-1 critique finding 4). The pre-revision clause asserted *"the marker
  line precedes the process's later status evidence"*; there is no such observable, and the claim is kept as the
  dated record it is.** Grounded: `Spawned::start` **pipes stdout** (the hand-over token, read at
  `tests/blind_u6_vector_index_freshness_greens.rs:504`, used at `:512`) and **redirects stderr to a file**
  (`:505`, read back by `stderr_text()` at `:597-599`); the `/engine/status` response body is **neither** stream.
  The two things the withdrawn claim tried to order therefore arrive on **different channels**, and the assertion as
  worded was vacuous. **And the "no second stderr line on this boot" claim this sentence carried is FALSE on the
  Lane B fixture — corrected by the live gate (gate 6, 2026-09-27):** the suppression at
  `src/bin/gnosis_server.rs:1200` is `M-4 && epoch() == 0`, i.e. the **fresh-store** case only, while the §4.1
  fixture's seeded store sits at a non-zero epoch — so that boot prints **two** stderr lines, the `P-IM-19`
  marker **and** `gnosis-server: derived cache mismatch (M4), rebuilding the index`
  (`:1199-1203`), exactly as the live run observed. **This does not license an order assertion** (the two lines
  are on the *same* channel, but the contract pins no order between them and `B-1` asserts presence + service
  only) — it removes the reason this parenthetical gave for the withdrawal, not the withdrawal. **The order pin therefore stays SOURCE-TEXT ONLY**, where it already lives and already
  works: `d05`'s byte-offset comparison inside one source string
  (`tests/blind_u6_vector_index_freshness_greens.rs:1515-1522`, with its once-only marker pin at `:1510-1514`) —
  both **untouched** (§1.2 item 11). **`B-1` asserts presence and service, and asserts no order.**
  ***(PROOFREADER gate, 2026-09-27 — THE LIVE GATE'S FINDING ON THIS PARENTHETICAL IS DISCHARGED, AND THIS MARKER IS
  THE DISCHARGE RECORD: `docs/specs/u5-install-seam-live-report.md` §5.1 reported that the *"there is no second stderr
  line on this boot"* sentence this clause carried was falsified by the live bytes (the spawn-1 boot printed **two**
  lines — the `P-IM-19` marker and the `derived cache mismatch (M4)` class line — because the suppression at
  `src/bin/gnosis_server.rs:1200` is `M4 && epoch() == 0` while the Lane B fixture's seeded store sits at `epoch = 3`).
  **The clause above now states exactly that** (*"is FALSE on the Lane B fixture — corrected by the live gate (gate 6, 2026-09-27)"*) and keeps the removed sentence's ground (*"it removes the reason this parenthetical gave for the
  withdrawal, not the withdrawal"*), so the finding's recommended edit is IN FORCE in this file and needs no further
  landing. **What the marker adds, measured this pass:** the two producer coordinates the live report cites are
  **correct** (`:1199-1203` the M-4 class line, `:1200` the suppression condition — `if !(*class ==
  gnosis::DerivedMismatch::M4 && store.epoch() == 0)`), and the code's own comment at `:1196` reads *"a store that has
  already committed — a fresh store's absence is normal"*, which is the same split stated from the code side. **No cell
  of this unit asserts the parenthetical's old sentence, and `B-1` still asserts presence + service and no order.***)***

### 4.3 `B-2` — the build-failure **status** on that same boot (the corrected literal)

**The build-failure branch is `Degraded` + `vector:false` + `embedding:true`** — pinned **element-wise** at
`tests/props_gnosis_server.rs:6325-6342` (`u5_failed_build_status`: `state == Degraded`, `store/graph/lexical ==
true`, `vector == false`, **`embedding == true`**; `durability: "in-memory"` at `:6340` — see the ⚠ block below), with the **order** at `:6349-6355`
(`fn apply_boot_u5_failure` `:6349`: `swap_snapshot` → `set_embedding_provider` → `boot_wiring(BootProvider::Unreachable, &snap)`, the provider **wired** because the probe succeeded; **verified this pass — the two coordinates are exact on the landed tree**). The
element-wise assertion on that boot:

| field | expected |
| --- | --- |
| `state` | `"Degraded"` |
| `subsystems.store` / `.graph` / `.lexical` | `true` / `true` / `true` |
| `subsystems.vector` | **`false`** |
| `subsystems.embedding` | **`true`** — the probe succeeded, so the provider **is** wired even though the build failed |
| `subsystems.reranker` | `false` |
| `lastError` | the generic fixed V-8.2 sentence `a non-core subsystem (embedding/reranker) is unavailable` ***(U11, 2026-12-09 — the living literal is now `the configured embedding provider is unreachable`; this table is the unit's dated record, and the in-force golden is `engine-wire-contract.md` §12 V-8.2's dated amendment.)*** |
| `durability` | **NOT part of the element-wise pin — see the ⚠ block below.** On the Lane B boot the expected value is **`"durable"`**, and it is **DERIVED, not copied**: the durable-and-restorable path of §4.1 clause 4 is configured and the handle is healthy (`src/store/mod.rs:2728-2741`: `durable_path` `Some(_)` ⇒ `durable_healthy()` ⇒ `StoreDurability::Durable`; an unhealthy handle reads `"disabled"`; no path reads `"in-memory"`) |

> **⚠ CORRECTION CARRIED FROM STAGE 4 (§3.6(b)) — DO NOT COPY THE `wire_conformance.rs:1177` GOLDEN.**
> **The landed byte literals at `tests/wire_conformance.rs:1177` and
> `tests/blind_u6_vector_index_freshness_greens.rs:1759-1766` (`e04`) are the PROBE-FAILURE (`Unreachable`) branch
> and they carry `embedding:FALSE`.** `e04`'s literal is produced by a 1 ms bound against a ~300 ms probe, i.e. the
> provider was **never wired**. **A TestWriter that copies either literal writes a red cell for the wrong reason.**
> On the Lane B boot the provider **was** reached (`/api/tags` answered a 2xx), so `embedding` is **`true`**. **Stage
> 3's citation of `wire_conformance.rs:1177` / `e04`'s `:1759-1766` for this branch is superseded by this clause**;
> those two literals stay **unmoved** and are **not** this unit's cells (`wire_conformance.rs:1175-1180` is named
> NOT MOVED in stage 4 §2.2 precisely because the Lane B cell must not reuse it).

> **⚠ THE PIN IS SEVEN FIELDS, AND `durability` IS OUTSIDE IT — the round-2 correction, because the pre-revision
> sentence here read *"the only further difference from the element-wise pin is `durability:"durable"`"* and that
> sentence is FALSE against the very witness it cites (round-1 validity finding 5).** Grounded, verbatim: the
> element-wise pin at `tests/props_gnosis_server.rs:6325-6342` (`u5_failed_build_status`) sets
> `state`, `subsystems.{store,graph,lexical,vector,embedding,reranker}` and `last_error` — **seven field terms** —
> and then sets **`durability: "in-memory".to_string()`** at **`tests/props_gnosis_server.rs:6340`**, because that
> helper is an **in-memory-store fixture** that no durable path backs. Consequences, stated so no TestWriter has to
> infer them:
> 1. **The seven fields are pinned element-wise and are copied from `:6325-6342` exactly.** They are the whole of
>    the element-wise pin.
> 2. **`durability` is NOT one of them, and a TestWriter may NOT copy `:6340` and expect `"durable"`.** On the
>    spawned Lane B boot the status reads **`"durable"`**, because §4.1 clause 4's precondition (a configured,
>    healthy durable path) is satisfied there and violated in the fixture at `:6340`.
> 3. **The two readings are both correct for their own boot** — `"in-memory"` for the in-memory fixture,
>    `"durable"` for the spawned durable boot — and the *reason* is `src/store/mod.rs:2728-2741`'s two-term
>    projection, not a difference in the code under test. The pre-revision "only further difference" sentence is
>    superseded and kept as the dated record above.
> 4. **`lastError` is the generic V-8.2 sentence** and is copied from `:6339`; **no golden moves** (`U5-ADV-3`
>    stays user-deferred, §1.2 item 5).

**Note on the generic sentence:** `U5-ADV-3`'s golden move is **user-deferred** (§1.2 item 5) — this cell asserts
the **current** sentence and moves no golden. The status surface's own `last_error` does not distinguish the
discard either; that is `P-8`'s family and is out of scope.

### 4.4 `B-3` — the FS-8 probe on that same boot

On the **`B-1`/`B-2` boot** (state `Degraded`, i.e. **not** `Ready`), `mode=vector` ⇒ **`503`
`engine_unavailable`** — **FS-8, never FS-14**. **`FS-8` precedes freshness** on a non-`Ready` store (the
pre-READY gate: `src/store/mod.rs:5940-5942`; the landed witness
`tests/blind_u6_vector_index_freshness_greens.rs:1074-1109`; the battery's own F-1 doc-drift note at
`docs/specs/p2-gnosis-server-live-pending-battery.md:133`). **The expected `body["payload"]["code"]` is
`"engine_unavailable"`** and the status is `503`.

**Why this is not redundant with the Lane A FS-14 chain:** Lane A's `A-1` asserts FS-14 on a **lib** store whose
state is `Ready` — **because §3's fixture preamble pins `set_engine_state(EngineState::Ready)` and
`set_embedding_provider`; without those two preconditions `A-1` clause 4's class is `engine_unavailable` and `A-3`
clause 3's hits clause is unreachable** (round-1 validity finding 1 / critique 13). `B-3` asserts that the **same
failed-build boot** answers FS-8 because it is `Degraded`. The two refusal classes are different observables on
different layers, and conflating them is the mistake the battery's F1 note records.

### 4.5 `B-4` — `R-L3` (iii)'s hits assertion on a successful build over a seeded store

A **second spawn** over a seeded store (same §4.1 preconditions, same spawn-2 `extra` set of §4.1 clause 5) with an
**all-`Ok`** stub:

1. `/engine/status` reads `state:"Ready"` and **`subsystems.vector == true`**.
2. `mode=vector` ⇒ **`200` whose hits INCLUDE the seeded node** — **asserted as HITS, never as the flag alone**,
   and **with the parameters of §3.3's parameter clause** (query text `"alpha"`; a **constant `[1.0, 0.0, 0.0]`**
   from the stub for both the corpus and the query; the seeded document's own wiki scope; `topK = 10`; membership of
   the seeded `(documentId, nodeId)` asserted, never a rank, with a non-empty hit set). **Why the parameters are
   pinned here too (round-1 critique finding 15):** with `topK` unpinned the default `10`
   (`src/store/mod.rs:5943`) plus an unpinned embedding geometry makes "hits include the seeded node" either
   trivially true (every vector identical ⇒ membership still asserted, rank undefined) or geometry-dependent
   (a truncated or filtered hit set). §4.1 pins only *≥1 embeddable node*; the parameter clause is what makes this
   clause single-valued.
   *Rationale, pinned:* an empty corpus also yields `Ok(Some(empty))` and reads `vector:true` **with zero `embed`
   calls** (`src/store/mod.rs:7946-7949`, `:7986`) — that is exactly the battery's `R-L3` (v) park reason, so
   `vector:true` alone does **not** prove a seeded-corpus build (§6 form 8).
3. **And the marker is ABSENT from that spawn's stderr** — the half that kills an "always print" implementation.
   **Absence alone is not evidence that no build ran** (a spawn that never reached the build also shows absence):
   it is admissible **only paired with clause 2's positive hits assertion** (§6 form 7).

**`R-L3` (iii)/(v) are thereby un-parked IN FACT, and the criteria themselves are NOT re-scored** (§9.4).

### 4.6 The new `Stub` constructor (a CONSTRUCTOR, not a signature change)

- **Constraint (a cost trap closed):** `Stub::start(tags_delay, embed_delay)`
  (`tests/blind_u6_vector_index_freshness_greens.rs:618-648`) has **four call sites** in that file — `:1707`
  (`e03`), `:1748` (`e04`), `:1810` (`e06`), `:1874` (`e05`, being replaced). **Changing its signature would touch
  three landed cells and falsify the one-amended-cell claim.** **The unit therefore adds a SEPARATE constructor**
  (e.g. `Stub::start_with_embed_failure(tags_delay, embed_delay, fail_at: usize)`), leaving the three landed
  cells' bytes untouched. **Precedent (a mode, not a signature change, in three targets):**
  `tests/props_gnosis_server.rs:5906-5986` `U5EmbedMode::FailAt(n)` (used at `:9758-9759`, `:10150-10153`);
  `tests/blind_u5_boot_vector_index_greens.rs:110` `Behavior::FailOnCall(usize)` (used at `:1273`, `:1294`);
  `tests/u5_boot_vector_index_conformance.rs:101` `EmbedMode::FailAt(n)` (used at `:643`, `:1203-1204`).
- **Required mode: `k = 1` ONLY, on the spawned stub** (the first `embed` fails ⇒ the boot's `Err` branch with zero
  successes). **The pre-revision requirement of *"`k = n`"* on this constructor is DROPPED (round-1 validity finding
  7):** nothing drives it. `A-4`'s `k = n` axis lives on the **lib** provider (§3.4, where `n` = **that fixture's
  embeddable-node count**, a value the fixture defines because it seeds its own corpus); a **spawned** boot's corpus
  is the seeder's, whose embeddable count this file does not fix, and an un-driven harness mode is dead code that a
  later reader would mistake for coverage. **Stated explicitly, so the two axes are not conflated: `k = n` is a
  lib-level axis only.** A later unit wanting the *k*-th-failure axis on a live boot may add it with a cell that
  drives it — and that cell must pin the seeded corpus's embeddable count.
- **The failure mode's SHAPE (stage 4 §3.6(d)):** `OllamaProvider::embed` **ignores the HTTP status** — it calls
  `resp.json()` and then requires `body["embeddings"][0]` to be an array (`src/bin/gnosis_server.rs:1067-1079`), so
  the *k*-th `embed` must answer with a body **lacking `embeddings`** (or malformed JSON) **to be treated as a
  failure at all**. **A stub returning an error status WITH a well-formed `embeddings` body would not reliably fail
  either** — the landed stub answers **`200`** on every path (`tests/blind_u6_vector_index_freshness_greens.rs:702-707`)
  and varies only the **body**, which is the shape to copy: **vary the body, keep the 200.**
- **The `/api/tags` requirement, stated as what the probe actually reads (round-1 critique finding 5 — the reason
  it gives is REFUTED, and the rule it asks for is pinned).** **Refuted:** the pre-revision gloss said the probe
  *"reads the tags **body** (`src/bin/gnosis_server.rs:1084-1092`)"*. It does not. That fn builds
  `{base}/api/tags`, sends the GET, and maps the result to **`r.status().is_success()`**
  (`src/bin/gnosis_server.rs:1084-1092`, the mapping at `:1091`) — **the body is never parsed**, so any 2xx answer
  satisfies `is_available()` regardless of its bytes. **Pinned anyway, and why:** what the probe *requires* is a
  **2xx status on `/api/tags`**; a non-2xx (or a timeout) makes `is_available()` `false` ⇒ `BootProvider::Unreachable`
  with **no provider passed** (`:1144-1150`) ⇒ **no `embed`, no marker, no `Err` branch** ⇒ `B-1`/`B-2`/`B-4` all
  false-red. **The stub's landed tags answer is `200 OK` with the JSON body
  `{"models":[{"name":"stub:latest","model":"stub:latest"}]}`** (`tests/blind_u6_vector_index_freshness_greens.rs:692-694`,
  written as `HTTP/1.1 200 OK` with a `Content-Length` at `:702-707`) — **that body shape is copied as the landed
  fixture, and it is NOT validated by the bin.** A TestWriter may therefore vary the tags body freely **provided the
  status stays 2xx**; it may **not** vary the status.
- **The rule that keeps the harness honest:** **the stub's own counter is NEVER the assertion.** The cell's
  assertion is the **observed status / leg outcome and the hits**, never `stub.embed_calls()` (§6 form 4).

---

## 5. The typed §5.x register — 4 rows, the unit's own layer

**Home:** this file (**`docs/specs/u5-install-seam-epoch.md` §5**), **not** `p2`'s layer and not any sibling's —
the `SSE-RESPONSE-SURFACE`/`AUTH`/`A1`/`A2`/`U4`/`D-D1` precedent (a unit register beside the unit contract). **No
`p2` register row is claimed and no `p2` cap moves:** `p2`'s layer stands at **`310 ≤ 400`** with its own total, so
these rows belong to this unit's spec alone.

### 5.1 The register

| id | kind | the property, in falsifiable terms | evaluator / instrument | `strat:` | tag | cap | layer |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **`P-IM-50`** | IM | **On the rebuild branch, no index-bearing snapshot is COMPOSED or INSTALLED with an epoch other than the epoch of the corpus it was derived from — and a discard installs NOTHING, leaving the store's snapshot untouched.** ∀ of the four states **R-1 mid-build write** (§3.1), **R-2 mid-build node-delete** (§3.2), **R-3 quiescent/no-race** (§3.3), **R-4 fail-on-*k*-th atomicity** (§3.4), each with **its own stated first limb** — **the epoch-delta clause binds R-1 and R-2 ONLY** (a committed mutation whose own result is `Ok`-shaped and `store.epoch()` moved past the captured value; R-1/R-2 **first**, as a **non-vacuity precondition**, never as evidence the derived epoch was bound); **R-3's first limb is the INVERSE delta** (`store.epoch()` UNCHANGED across the call); **R-4's first limbs are `Arc::ptr_eq` identity plus an unmoved store epoch** — **R-4 asserts NO delta and requires NO committed mutation** (the pre-revision spelling, which bound the delta to "∀ of the four states R-1…R-4", is superseded here and kept as the dated record: it would have made a TestWriter mutate in R-4, breaking its atomicity reading). Then: **R-1 ⇒ `Ok(None)` (whose pre-fix observable is `Ok(Some(..))`) AND `vector_index_is_fresh == false` AND `subsystems.vector == false` AND THE STORE-SIDE RULE — `Arc::ptr_eq(snapshot_before, store.snapshot())` is TRUE with `store.snapshot().vectors == None` and `store.epoch()` at the post-mutation epoch (§2.2(iv))**; **R-2 ⇒ the same chain, with *no returned hit carries the deleted `(documentId, nodeId)`* AND *every returned hit's snippet is non-empty* (or the query refuses FS-14)**; **R-3 ⇒ `Ok(Some(_))` AND fresh AND the query's hits **include the seeded node** AND `Arc::ptr_eq(...)` is FALSE** (the install did happen — the positive control); **R-4 ⇒ `Err(EmbeddingUnavailable)` AND the previous snapshot `Arc::ptr_eq`-identical AND the flag honestly `false`**, plus the two no-fire boundaries. **A cell satisfied by a mutation that never committed FAILS this row; a row satisfied by "always discard" FAILS R-3; a row satisfied by install-before-verify FAILS R-1's and R-2's store-side limb (and no other limb catches it).** | **lib (in-process)** at the `compose_boot_indexes` seam, over an `Arc<Store>` with a `Weak<Store>`-holding (or fail-on-*k*-th) provider, driven through the **public** store API (`gnosis::compose_boot_indexes`, `Store::snapshot`/`epoch`/`swap_snapshot`, `vector_index_is_fresh`, `get_engine_status`, the query surface) | `strat:install-seam-rebuild-epoch` | `U5ISEPIM50` | **48** | **lib** |
| **`P-IM-51`** | IM | **The fourth `Ok(None)` cause is the whole consequence chain, and on the racing path the store keeps what it had.** ∀ of: (a) a **discard** at the seam ⇒ the **flag** false **and** the **refusing leg** `Err(VectorIndexUnavailable)` **and** the **refusal class** `(503, "vector_index_unavailable")` — **all three, never `Ok(None)` alone** (§2.3 causes 1 vs 4 are indistinguishable at the return type) — **on an `EngineState::Ready` store with the provider wired (§3's fixture preamble)**; (b) on a **temp durable dir**, a discard ⇒ `persist_boot_derived_cache()` writes **nothing** and the **next `open_store` reports `Rebuilt { M-4 }`** (a **lost** persist, never a false "validated" artifact); (c) **live**: on a **seeded durable** boot the `P-IM-19` marker is on **spawned stderr** (**presence and service only — NO runtime order, §4.2**) and the boot **serves 200**; the build-failure status is **element-wise on the SEVEN pinned fields** `Degraded` + **`vector:false`** + **`embedding:true`** + core `true` + `reranker:false` + the generic `lastError`, **with `durability:"durable"` derived-and-NOT-copied (§4.3)**; `mode=vector` on that boot ⇒ **`503 engine_unavailable`**; and on a **second, all-`Ok`** spawn ⇒ `vector:true` **and** a `200` whose **hits include the seeded node** (with §3.3's parameter pin) **and** the marker **absent**. **THE PRE-REVISION LIMB (c) — *"a load-branch discard (driven where reachable) ⇒ the store's snapshot is not index-bearing"* — IS STRUCK (round-1 validity finding 3 / critique finding 14): it is a NON-EXECUTED ARGUMENT with NO behavioural witness (§3.6), and the register's `∀` must not quantify over a state no cell can drive. The argument stands in §2.2(iii)/(iv), where it belongs.** | **lib + spawned-bin**: (a)–(b) in-process over the seam and the public store API; (c) a spawned `gnosis-server` over a **lib-seeded, cache-absent, ≥1-embeddable-node, durable-and-restorable** store with the stub, asserted on **spawned stderr**, the **status body** and the **`mode=vector` probe** | `strat:install-seam-discard-consequences` | `U5ISEPIM51` | **36** | **lib + spawned-bin** |
| **`P-SM-14`** | SM | **No index-bearing snapshot with a foreign epoch is ever OBSERVABLE, the store's snapshot identity/state is what a discard PRESERVES, and the flag/leg/status projection stays element-wise consistent with it.** ∀ observations: for every `DerivedIndexes` value reachable from the store's `snapshot()`, `vectors.is_some()` ⇒ `snapshot.epoch == store.epoch_at_install` (the derived epoch) **as an equality** — **and `store.epoch_at_install` is NOT an observable of the store, which round-3 critique NOTE 9 required to be said: the term denotes the CARRIED derived epoch, and the instrument is the SEAM-VERIFIED EPOCH (the value the seam's own re-read compared, in the discard case) versus the INSTALLED STAMP read as `store.snapshot().epoch`; for the legitimately-stale case — a preserved prior index whose epoch is older than the current `store.epoch()` — the instrument is the PUBLIC PREDICATE `vector_index_is_fresh(&store.snapshot(), store.epoch())` (`src/store/mod.rs:951-953`) together with `subsystems.vector` and the refusing leg, i.e. the flag/leg read and never an `epoch_at_install()` accessor — no such method exists and none is added (§1.2 item 9)**; **a discard leaves the snapshot `Arc::ptr_eq`-identical and its `vectors` term UNCHANGED — `None` if it was `None` (so `vector_index_is_fresh` is false **by its `is_some()` short-circuit**, `src/store/mod.rs:952`), and *untouched* if another writer had installed one** (§2.2(iv) limb 3; asserted in `A-1` clause 5 / `A-2` clause 5 with the `A-3` clause 4 positive control); **no discard runs `EmbeddingCache::load_entries`** (`src/store/durable.rs:1799-1801` — the pre-landing `:1750-1752` is kept as the dated record — is not reached, §2.2(iv) limb 2) — **AND THIS LIMB IS NOW A NON-EXECUTED ARGUMENT, DEMOTED BY ROUND-3 CRITIQUE 2 / RCA-12 EXACTLY AS `P-IM-51`(c) WAS STRUCK (§3.6 item 1), because it has no falsifiable instrument at its declared layer: the cache is a private field (`src/store/mod.rs:2128`) whose only whole-contents reader `entries()` is `pub(crate)` (`:1002`), and on the only discard a cell can drive, the entries the install would hand over are the STORE'S OWN (`src/store/durable.rs:1478-1482`, a self-load) — so the mechanism claim cannot be falsified from a `tests/` cell. No cell asserts it; the argument stands in §2.2(iv) limb 2, where it belongs. The warm-cache route through `embed_text`/`cache_get` (`src/store/mod.rs:6941-6951`) is NOT admitted as a substitute: it is a query-leg route and would measure a different layer's window.**; the status projection's four sites agree element-wise (`subsystems.vector` at `:6082`, `vector_query`'s refusal at `:7015-7018`, `vector_search`'s refusal at `:6178-6181`, the fusion consult at `:7102-7105` with its refuse **suppressed**); and **no** path writes an epoch mask or a `last_error` for a discard. A state where the snapshot is index-bearing **and** the flag is derived `true` **while** `store.epoch()` differs from the installed epoch FAILS this row; **a discard that leaves the snapshot `Arc`-different, or leaves `vectors: Some(_)` where it was `None`, FAILS it too.** | **lib (state/semantics)**: the store's own `snapshot()`/`epoch()`/`get_engine_status()` reads plus the four consultation sites' outcomes, driven in-process; **no source-text limb** | `strat:install-seam-state-consistency` | `U5ISESM14` | **30** | **lib** | ***(LAYER SCOPE, 2026-09-27 — gate-4 adversarial finding F7: the ROW's identity clause is asserted **AT THE SEAM CALL** (`A-1`/`A-2` clause 5, S-1/S-3), i.e. the store's snapshot is `Arc`-identical and index-free **at the moment the seam returns**. **The bin layer is a different shape and must not be read as contradicting it:** after the seam discards, the bin's own unconditional `swap_snapshot` (`src/bin/gnosis_server.rs:1227`) installs the composed `vectors: None` snapshot stamped with `store.epoch()`, so the store's snapshot identity **does** change on a raced boot. No invariant is breached (an index-free snapshot makes the freshness implication vacuous, `src/store/mod.rs:951-953`) and §2.4's bin row states the honest shape; this clause exists so the row is not read at bin layer as “the snapshot is untouched”.***)***
| **`P-TP-12`** | TP | **The enforcement site's ARGUMENT shape is present, in order — an occurrence/order witness, never a freshness claim.** Limb 1: the load branch **carries the derived epoch out of `load_validated_cache`** into the install call (the private `ValidatedCache::Ready` carries an epoch term **and** the `:1372`/`:1373` M-2 comparison (the pre-landing `:1365` is kept as the dated record) binds against the value the caller uses). Limb 2: the **rebuild** branch's install call **passes a value read before `build_boot_vector_index(` is called** — i.e. the capture read's offset **precedes** the build-call's offset in the function text. Limb 3 (**the round-2 revision — this limb is the shape witness for VERIFY-BEFORE-INSTALL**): on **each** branch, in the same function body, a re-read of `store.epoch()` compared against the derived epoch is followed by a mismatch arm that yields an `Ok(None)` **form** (`return Ok(None)` / `Ok(None)`), **and that arm's offset PRECEDES the branch's own install call's offset** — on the rebuild branch the install call is `store.install_validated_cache(…)` inside the `if let Some(vectors) = built.as_ref()` arm, so the pinned order is *mismatch-arm `Ok(None)` < install-call*. **TWO ROUND-3 QUALIFICATIONS (critique 8), and they are the limb's operative reading:** **(a) a DIRECTLY-CALLED PREDICATE HELPER IS ADMITTED** — the re-read/compare/mismatch may live in a helper fn the branch calls directly, provided the call to that helper's offset precedes the branch's install call's offset; **the limb does not require the re-read and the mismatch arm to sit in the same function body as the install call** (the pre-revision spelling demanded *"in the same function body"*, which reddents a behaviourally identical helper-factored implementation — that spelling is superseded and kept as this parenthetical's dated record). **(b) THE PER-BRANCH PAIRING'S RESOLUTION RULE IS THE `if let Some(vectors) = built.as_ref()` ANCHOR AT `src/store/durable.rs:1507`** (the pre-landing `:1473` is kept as the dated record) — required because the body now holds **two identically-spelled install calls** (`:1467` load, `:1483` rebuild): the rebuild branch's install call is the `store.install_validated_cache(…)` occurrence **inside the anchored `if let Some(vectors) = built.as_ref()` block** (which is the block the round-2 marker already cites as the arm that both holds the build and calls the install), and the load branch's is the occurrence **outside** it; an unanchored "nearest install call" resolution is NOT admissible. *(The pre-revision limb 3 read *"each of the two return sites is preceded … by a reread"* — a weaker form that is satisfied by an install-before-verify shape; it is superseded by this limb and kept as its dated record.)* Limb 4 (**negative control**): the seam's body carries **no** `let epoch = self.epoch();`-shaped stamp inside the install fn — i.e. `install_validated_cache`'s text no longer contains the `self.epoch()` stamp. **Limb 4 is admitted with its evasion disclosed (round-1 critique NOTE 10):** `Store::epoch(&self)` is **public** (`src/store/mod.rs:2377`), so the same semantic mistake spelled elsewhere (`Store::epoch(self)`, a differently-named local) passes limb 4 unobserved — **a shape pin whose evasion is free, admissible here only because it is a NEGATIVE control and because the load branch has no behavioural witness at all (§3.6); no cell may read limb 4 as evidence of any behaviour.** **All limbs read COMMENT-STRIPPED source text** (the house instrument, `strip_comments`, `tests/blind_auth_transport_greens.rs:113`/`:230-232`), so a doc comment can neither satisfy nor falsify a limb; **regions are located by SYMBOL ANCHOR** (`fn compose_boot_indexes(`, `fn install_validated_cache(`, `enum ValidatedCache`), never by printed line number, and a limb that resolves to an empty region is a **reported instrument failure**, never a silent RED. | **source-text (shape only)**: one witness over `src/store/durable.rs`, four limbs, **4 cases**; **admissible ONLY for presence/order** — it proves **no** behaviour and may **never** be read as a freshness claim (§6 form 3) | `strat:install-seam-enforcement-shape` | `U5ISETP12` | **18** | **source-text occurrence/order** |

> ***(ROUND-2 REGISTER RECONCILIATION (2026-09-27) — the round-1 arithmetic defect, both legs. The pre-revision
> §5.1 table carried **THREE** data rows (`P-IM-50` 48 + `P-IM-51` 36 + `P-SM-14` 30 = **110**) while §0, §5.1's own
> header, §5.2, §5.4 item 6, §5.5, §10 item 5, §11 and §12 item 3 all priced **FOUR** rows with a fourth cap `18`
> (`Σ 132`). `P-TP-12`'s row is now **IN the table above**, and every one of those clauses agrees with the table
> **before** the executed-Σ literal is pinned from it (§5.4 item 7). Nothing else in the layer moved: the ids, the
> tags, the `strat:` ids, the caps and the seed are unchanged.***

### 5.2 The arithmetic (reproduced from §5.1's own terms)

```
P-IM-50 48 + P-IM-51 36 + P-SM-14 30 + P-TP-12 18
  = 48 + 36 + 30 + 18
  = 132  ≤ 400  ✔
```

- **Σ caps = `132 ≤ 400`** ✔ — inside stage 4's estimate band (`≈ 105–140`).
- **Every row ≤ 100** ✔ (max **48**); **rows = 4 ≤ 8** ✔ (the repo-wide precedent ceiling: `A1` 7, `A2` 8,
  `D-D1` 8, `U5` 8, `U6` 6, `AUTH` 7, `U4` 7, `SSE` 3).
- **Kind tally: `IM × 2 · SM × 1 · TP × 1 = 4` rows.**
- **Why four and not three:** the two lanes have **different layers and different spawn forms**, the
  state/semantics projection (`P-SM-14`) is a distinct observable from the seam's behaviour (`P-IM-50`) and from
  the consequence chain (`P-IM-51`), and `P-TP-12` is the **only** row that witnesses the enforcement site's
  **argument shape** — which §3.6 makes load-bearing, because the load branch's **discard/ordering** has **no**
  behavioural witness (the branch's happy path **is** witnessed, `tests/dd1_gate4_host_findings.rs:833-839` and
  `tests/props_dd1.rs:3574-3612` — round-3 critique NOTE 15, §3.6); merging any pair would let one limb's green
  hide another's regression — the `A2`/`AUTH` practice prices
  limbs separately for exactly this reason. **The four-row tally is verified against §5.1's table itself
  (4 data rows), not inferred: this was the round-1 arithmetic defect, and the reconciliation marker sits under
  the table.**
- **No pure/envelope row is possible or owed (§5.5).** Caps and executed counts are kept in **separate constants**
  (§5.4 item 2), so no budget guard is a constant-vs-constant tautology.

### 5.3 The `tag` and `strat:` id rule

The four `tag`s (`U5ISEPIM50`, `U5ISEPIM51`, `U5ISESM14`, `U5ISETP12`) are **pairwise distinct**, are **mixed into
the seed** through the landed `row_seed(tag) = splitmix64(SEED ^ tag)` discipline, and carry the unit prefix
`U5ISE` — which collides with no `A1`, `A2`, `U2`–`U6`, `D-D1`/`D-D2`, `AUTH`, `U4` or `SSE` tag. The four `strat:`
ids are **pairwise distinct** and no cell BEGINS with its own `strat:` id (each sits in its own column).

### 5.4 The execution plan and the fourth (budget-discipline) witness

1. **Seed (the deterministic pinned-seed discipline):** **one** pinned `SEED` for this layer,
   `SEED = 0x9E37_79B9_7F4A_7C15` (the value `p2`'s U6 layer, `props_u4.rs` and the `SSE` layer already carry),
   with each row's tag through `row_seed(tag)`. **No entropy source, no clock, no `rand::random`, no ambient
   state** — the corpus is reproducible from this file alone.
2. **Caps and executed counts in SEPARATE constants** (the H6 rule): the caps are literal constants
   (`[48, 36, 30, 18]`); each row's executed count is accumulated at runtime.
3. **`stop-after-5`:** a row aborts and reports at most **5** distinct counterexamples; its verdict line is
   `[<Property-id>][<Strategy-id>] HELD` / `BROKEN: <≤5 counterexamples>`, followed by
   `[<Property-id>] generated cases: N HELD=true|false`.
4. **One case = one generated instance** (the `AUTH` counting convention): a sweep, a matrix or a `∀`-over-a-set is
   **ONE case**, with its per-element comparisons executed as **sub-checks inside that case**.
5. **Skips are reported, never silent.** Every case's expected today-status is **single-valued** in this file
   (§11), so a skipped case is a reported failure.
6. **The fourth witness (a function, not a register row).** The unit's property target carries
   `fn u5ise_layer_budget_discipline()` asserting: **`caps.len() == 4`**; the **exact cap vector `[48, 36, 30, 18]`**
   element-wise (so a later edit cannot move one cap without moving the arithmetic); **`Σ caps == 132`** as a
   **literal**; **every cap ≤ 100**; every **executed** count `> 0` and `≤` its own row's cap; and the **executed
   Σ** against a pinned literal. It asserts **no other unit's** cap total, and **this unit's `132` does NOT join
   the `1592` binary ledger** — **a later pass must NOT reconcile that ledger.** **The ledger's IN-FORCE home is
   `docs/specs/p2-gnosis-server.md:2897`** — §9.5.3's totals table, whose `1592` row reads
   `400 + 400 + 127 + 355 + 310` (D-D1 first, then U2/U3/U5/U6) — **and that `file:line` is the one a TestWriter
   reconciling this clause must use** (round-1 validity NOTE 11: the SSE precedent's `p2:2818` spelling is a
   **stale convenience**, and this file's pre-revision *"§9.5.1's totals"* carried **no line at all**). The
   ledger's own executable witness is `tests/props_dd1.rs:721-726`. **No sibling witness's `caps.len()` and no
   sibling witness's cap-vector assertion moves.**
7. **The executed Σ's literal is PINNED FROM THE RED-STAGE RUN and re-confirmed at greens** (the U4/U6/`AUTH`
   `*_EXECUTED_*` precedent): the red stage cannot satisfy `executed Σ > 0` against a literal before any cell
   exists, so **the literal IS the red run's own reading**, written into the witness as a constant at red time;
   the greens re-run **re-confirms the same literal**. **A green-stage executed count that differs from the
   red-stage literal is a row failure, not a licence to re-pin.** **PRE-FLIGHT, pinned: before the executed-Σ
   literal is written, the TestWriter must reconcile §5.1's table against every clause that prices the row set** —
   the table carries **exactly four** data rows (`P-IM-50`, `P-IM-51`, `P-SM-14`, `P-TP-12`), with caps
   `[48, 36, 30, 18]` and `Σ 132`, and §5.2, §5.4 item 6, §5.5, §10 item 5, §11 and §12 item 3 read the same
   figures. **A literal pinned from a table that disagrees with its own clauses is the round-1 arithmetic defect
   recurring.**

### 5.5 The zero-row exemption is **NOT** available — and no pure row is owed

- **Why the exemption is unavailable:** the invariant is a **time-ordering property over state transitions**
  (which value was installed under which epoch) — **register-expressible** and falsifiable today with **no new
  symbol**: the seam is lib-visible (`gnosis::compose_boot_indexes`) and the cells drive it in-process. The unit is
  **code-bearing**, so an exemption would require the argument that no invariant is expressible — **false by
  construction here**.
- **Why no pure/envelope row:** the only pure function in play, `vector_index_is_fresh(snapshot, store_epoch)`
  (`src/store/mod.rs:951-953`), is **already landed and already registered** (`P-IM-16`/`P-SM-8`). A row asserting
  *"freshness read off source text"* is **forbidden** (§6 form 3). **The register expresses the class — an
  invariant over states — not today's instance count.**
- **The register is NOT zero-row, and the dossier is.** The **dossier** is **zero-row** (the unit adopts **no
  externally-sourced identifier** — stage 4 §6's rationale, whose only correction is that FS-14's *numbering*
  originates in `docs/specs/gnosis.md:1038`, a copy this repo already honours while the unit changes **no**
  meaning). **These are two different things and neither is conflated.**
- **The register is FOUR rows and the table is the authority for the count — restated here because §5.5 is one of
  the clauses that priced four rows while the pre-revision table carried three (§5.1's reconciliation marker).**
  Any clause in this file quoting a row count, a cap vector or a Σ reads `4` / `[48, 36, 30, 18]` / `132`, and
  **none of them may be reconciled downward to the table by editing the table's neighbours.**

### 5.6 Is the user-flow-audit live gate triggered? — **NO** (measured)

`docs/specs/user-flow-audit.md` **does not exist in this tree** (stage 4 §5.5: a `glob **/user-flow-audit*`
returns **0 files**, and a docs-wide grep finds only records *saying* it is absent —
`docs/specs/dd1-durable-store-live-report.md:227`, `docs/specs/engine-transport-auth-live-report.md:409-410`,
`docs/specs/sse-response-surface.md:1780-1789`). Consequences, stated plainly: **(i)** no matrix exists to satisfy;
**(ii)** this unit has **no UI/MCP surface at all** (`AGENTS.md` D4 — Gnosis is a headless backend), so a "live"
cell here is a **spawned-bin HTTP observation, never a rendered app**; **(iii)** the `D-GP-UFA` duty is therefore
**not triggered** and **must not be claimed by this unit's spec**.

---

## 6. The TEN forbidden assertion forms (an explicit list)

1. An **`embed` call count** as evidence that a rebuild happened (a count is satisfied by a wrong index).
2. A **`sleep`-based latency bound**, or any sleep-driven race.
3. A **source-text freshness claim** (*"the bin stamps `store.epoch()`, therefore the index is fresh"*) — the
   source text **is** the defect's spelling. Source text is admissible **only** for presence/order (`P-TP-12`).
4. The **stub's own counter** as the assertion.
5. **Leaving `e05` `#[ignore]`d while reporting the un-park** (a false pass).
6. **`Ok(None)` alone** as the discard's witness — `Ok(None)` is also the *no-provider* answer
   (`src/store/durable.rs:1465-1468` is the seam's signature; **the `Ok(None)` itself is the no-provider *value*, and
   the no-provider *cause* is `build_boot_vector_index`'s `let Some(provider) = provider else { return Ok(None); }`
   at `src/store/mod.rs:7947-7949`; the pre-revision `src/store/durable.rs:1447` spelling is kept as the dated
   record**); assert the **flag** *and* the **refusing leg** *and* the **refusal class**.
7. **Marker absence** as evidence that no build ran — absence is satisfied by a spawn that never reached the
   build; pair it with `B-4`'s **positive hits assertion**.
8. **`vector:true` alone** on a seeded spawn — an empty corpus also yields `Ok(Some(empty))` and reads
   `vector:true` with **zero** `embed` calls; assert **hits**.
9. A **status literal copied from `tests/wire_conformance.rs:1177` or
   `tests/blind_u6_vector_index_freshness_greens.rs:1759-1766`** (both the **probe-failure** branch with
   **`embedding:false`**) — §4.3.
10. **Any new diagnostic spelling for the discard:** `d05`'s literal occurs **exactly once**
    (`tests/blind_u6_vector_index_freshness_greens.rs:1510-1514`) and its order is pinned (`:1515-1522`) — the
    discard stays **silent**.

**A red cell that requires breaking any of these ten is a wrong red cell.**

---

## 7. The obligation set — typed, same-unit, each with its home

### 7.1 The `:1403` signature divergence — **CORRECT THE SPEC TEXT, NEVER CONVERGE THE CODE**

`docs/specs/durable-store-spec.md:1405` (the pre-revision `:1403` is kept as the dated record; the row moved with
that file's own later insertions, and the **clause name** — §3.1's `compose_boot_indexes` row — is the anchor)
pins `compose_boot_indexes(…) -> Result<(DerivedLoadOutcome, DerivedIndexes), StoreError>`
with *"no `Option` wrapper"*, while the landed seam returns `Result<Option<VectorIndex>, StoreError>`
(`src/store/durable.rs:1465-1468`; the pre-landing `:1450-1453` is kept as the dated record) and the boot takes the outcome from a **second** call
(`src/bin/gnosis_server.rs:1181`). **Converging the code to the pin is REFUSED** — it would redden `gate4_02`'s
counts (`tests/dd1_gate4_host_findings.rs:578-603`) and its order (`:605-619`) and re-create the double-read the
H-6 finding closed. **Carrying it by name leaves a false in-force signature pin in a §3.1 table that a later
TestWriter would derive from** — the exact failure mode this unit exists to remove. **So: correct that row in-unit,
adding by name the landed signature and the two witnesses that forbid convergence.** The same clause text lands in
§2.5's load-or-rebuild sites (`:368`, `:821`).

> ***(PROOFREADER gate, 2026-09-27 — DISCHARGE AUDIT OF THIS SUBSECTION, MEASURED CELL BY CELL. **THREE OF THE FOUR
> `durable-store-spec.md` OBLIGATIONS OF §7.1/§7.2 ARE DISCHARGED; THE FIRST IS NOT, AND THAT IS A FINDING.***
> ***(DOC-REVIEW gate, gate 8, 2026-09-27 — THIS AUDIT'S TWO "NOT APPLIED" FINDINGS ARE NOW DISCHARGED IN FACT, AND
> THIS MARKER IS THE DISCHARGE RECORD (the audit above is kept verbatim as the pass-time reading; it is not
> contradicted in substance, only superseded by the later edits it could not see). Measured on the tree this pass:
> **(a) §7.1's `:1403`/`:1405` correction — APPLIED.** `docs/specs/durable-store-spec.md`'s §3.1 `compose_boot_indexes`
> row carries the dated **`U5-INSTALL-SEAM-EPOCH` RIDER** naming the landed signature
> (`Result<Option<super::VectorIndex>, StoreError>` at `src/store/durable.rs:1465-1468`), the boot's **second** call
> (`load_derived_artifacts` at `src/bin/gnosis_server.rs:1181`), and the two witnesses that forbid convergence
> (`tests/dd1_gate4_host_findings.rs:578-603`, `:605-619`) — the pre-landing pin's bytes are kept verbatim as its dated
> record. **(c) §7.2 item 3's `P-IM-25` clarifying clause — APPLIED** at that row's own dated rider (the derived-epoch
> stamp plus the discard reading beside the superseded sentence). **(b) §7.2 item 2's two §2.5 riders — DISCHARGED,
> with the clause restored at `:820` after the boot-readings note had replaced it in place.** **(d) §7.2 item 4's
> naming — DISCHARGED** (no `Store` method and no second public item; `install_validated_cache` is private at
> `:1789-1802`). **(e) §7.4 item 3's `:1409` coordinate — DISCHARGED** for the persist-writer row
> (`src/store/durable.rs:892`). **The audit's own `:1405` coordinate holds (measured); its `grep ⇒ 0 hits` reading was
> taken before the rider landed. The one cell this gate still finds stale in the same family is that file's
> `src/bin/gnosis_server.rs:893` boot-readings spelling, re-pointed by this pass at `docs/specs/p2-gnosis-server.md`
> (`:4013`, `:4572`) and left as a cross-file note for the file that owns those citations. No rule, pin, cap, row or
> cell of this contract moves by this marker.***)***
> **(a) §7.1's `:1403`/`:1405` correction — NOT APPLIED.** The row at `durable-store-spec.md:1405` still reads
> verbatim **`-> Result<(DerivedLoadOutcome, DerivedIndexes), StoreError>`** … *"no third term and no `Option`
> wrapper on either term"*, and **no dated marker naming the landed signature exists anywhere in that file** (grep
> for `Option<VectorIndex>`, `gate4_02`, `landed signature` ⇒ **0 hits in the file**). The false in-force pin this
> subsection exists to remove is therefore **still live in a §3.1 table a TestWriter reads**. **This is a FINDING for
> the supervisor**, reported rather than silently repaired here for one reason: §7.1 and that file's own row are
> owned by the durability line's text, and a `u5-install-seam-epoch`-labelled correction landing inside another
> unit's live §3.1 pin is a **same-unit obligation the landing pass did not carry**. **The landed facts the
> correction must print** (measured this pass): `pub async fn compose_boot_indexes(store: &Store, provider:
> Option<&Arc<dyn EmbeddingProvider>>) -> Result<Option<super::VectorIndex>, StoreError>` at
> `src/store/durable.rs:1465-1468`; the boot reads the outcome from a **second** call
> (`load_derived_artifacts(&store, &config)` at `src/bin/gnosis_server.rs:1181`); and the two witnesses that forbid
> convergence are `tests/dd1_gate4_host_findings.rs:578-603` (the §5.8(ii) forms (4a)–(4c) counts, including
> `vectors: built.ok().flatten()` exactly once) and `:605-619` (the `probe → load → compose → install` order plus
> the ONE `swap_snapshot(` count). **No rule, pin or cell of this contract moves by this audit.**
> **(b) §7.2 item 2 — DISCHARGED.** `durable-store-spec.md:371` and `:820` both carry the dated
> `U5-INSTALL-SEAM-EPOCH` RIDER stating *"`Ok(None)` from the seam ⇒ nothing index-bearing is installed"* (the
> §2.5 load-or-rebuild sites the item names).
> **(c) §7.2 item 3 — NOT DISCHARGED.** `durable-store-spec.md`'s `P-IM-25` row is at **`:1806`** (the item names
> `:1804`, a coordinate now two lines stale), and **it has not gained the clarifying clause**: it still reads
> *"Whichever path runs — validated load or rebuild — the installed snapshot's `epoch` is the store's restored
> `epoch`"* with no racing/discard qualifier, exactly the reading this item says must be prevented. **Finding, same
> class as (a), for the supervisor.**
> **(d) §7.2 item 4 — NOT DISCHARGED (naming only).** `durable-store-spec.md:1430`'s *"the `Store` gains no
> method"* / *"exactly one public item"* clause is correctly **NOT MOVED** (the landed `durable.rs` adds no `Store`
> method and no public item beyond the seam), and this unit's record names it here as the item requires — the
> absence is auditable: `src/store/durable.rs`'s only `pub fn`s are unchanged, and `install_validated_cache`
> `:1789-1802` is private.
> **(e) The `:1409` coordinate (§7.4 item 3) — DISCHARGED for the *persist writer* cell, and it is the ONE
> `durable-store-spec.md` row that carries the landed coordinate:** `durable-store-spec.md`'s
> `Store::persist_boot_derived_cache` row now names **`src/store/durable.rs:892`** (the landed `pub fn` opener;
> pre-landing `:830`), which is **correct** on this tree. What that file's own *other* `src/bin/gnosis_server.rs`
> in-force readings still show is the pre-U5 boot region (see the contract's §7.4 note).***

### 7.2 The fourth `Ok(None)` cause — into the two `durable-store-spec.md` clauses

1. **§3.1's `compose_boot_indexes` row (`:1405`; the pre-revision `:1403` is kept as the dated record)** — its own obligation list (1) run-the-load-decision /
   (2) install-and-return-on-a-full-key-match / (3) rebuild-and-install-on-any-mismatch / (4) `Err`-on-a-failed-
   `Reachable`-rebuild is **four outcomes with no fifth**, and the **code makes it incomplete**: the discard is the
   fifth. It gains the **fourth cause of `Ok(None)`**, worded as this file's §2.3 words it. ***(DISCHARGE STATUS,
   this pass: NOT APPLIED — see §7.1's PROOFREADER marker (a), which is the FINDING.***)*** ***(DOC-REVIEW gate, gate 8, 2026-09-27 — SUPERSEDED IN FACT: this item IS discharged. `docs/specs/durable-store-spec.md`'s §3.1 `compose_boot_indexes` row (`:1405`) now carries the unit's dated rider naming the **landed signature** (`Result<Option<super::VectorIndex>, StoreError>`, `src/store/durable.rs:1465-1468`), the boot's second call (`src/bin/gnosis_server.rs:1181`) and the seam's total four-valued return **including the fourth `Ok(None)` cause**, with the pre-landing pin's bytes kept verbatim as its dated record. See §7.1's own DOC-REVIEW marker.***)***
2. **§2.5's load-or-rebuild clauses (`:368`, `:821`)** — both gain the clause ***`Ok(None)` ⇒ nothing
   index-bearing is installed***. ***(DISCHARGED, this pass — with one REPAIR: the rider was present at `:371` but **had been REPLACED IN PLACE at `:820` by the same unit's boot-readings note**, so the clause was missing from one of the two sites this item names. This pass **restored it at `:820`**, with the fourth-`Ok(None)`-cause sentence added to both riders; `:371`'s rider was already in force.***)***
3. **`P-IM-25`'s wording (`:1806`; the pre-revision `:1804` is kept as the dated record)** — *"Whichever path runs — validated load or rebuild — the installed
   snapshot's `epoch` is the store's restored `epoch`"* — is **CLARIFIED, not falsified** (§2.2 row 13 of stage 4):
   the derived-epoch stamp **is** "the store's restored epoch" on the load branch (that is the epoch M-2 validated
   against), and the discard **strengthens** *"no restored-but-stale or partially-loaded index is ever
   observable"* (`vector: None`). Its **census half is untouched**. One clarifying clause lands so a racing
   fixture cannot make the row's wording read as `== store.epoch()` **at every instant**. ***(DISCHARGE STATUS, this
   pass: the clarifying clause is APPLIED in that file by this pass — see its `P-IM-25` row's dated
   `U5-INSTALL-SEAM-EPOCH` rider, which states the racing/discard reading beside the superseded sentence and keeps
   that sentence verbatim as its dated record.***)***
4. **`docs/specs/durable-store-spec.md:1432`** (*"the `Store` gains **no** method"* / *"exactly one public item"* /
   the boot-region `swap_snapshot(` count with its H-3 correction; the pre-revision `:1430` spelling is kept as the
   dated record) is **NOT MOVED** — **name it in this unit's
   discharge evidence so the absence is auditable** (no public item and no `Store` method is added by M1–M5).

### 7.3 `e05`'s replacement + the battery's park-reason re-derivation

1. **`tests/blind_u6_vector_index_freshness_greens.rs:1858-1888`** — `blind_u6_e05_…`: **REPLACE** the body, the
   doc comment and the `#[ignore]` reason (the attribute is **deleted**), per §4.1–§4.5. **Never** un-ignore as-is
   (the body spawns with no store path and would fail); **never** leave it ignored while claiming the un-park.
2. **The battery's `R-L3` park reasons (iii) and (v)**
   (`docs/specs/p2-gnosis-server-live-pending-battery.md:133`) become **un-parked IN FACT** — **the park reasons
   are re-derived; the criteria are unchanged and NOT re-scored**.
3. **The battery's §8 run record** (`docs/specs/p2-gnosis-server-live-pending-battery.md:494-499`) is re-derived —
   **and the re-derivation is a DATED APPEND, never an in-place edit of the executed-run record (round-1 critique
   finding 7).** Grounded: that cell is the **executed-run record** (`:494-499`: *"## 8. U5's live obligation
   (`R-L3`, gate 6) — the executed run, the parks, and finding F1 (2026-09-22) … This section adds no criterion,
   deletes none and re-parks nothing that was not already parked; it is the executed-run record the `R-L3` row's
   status cells point at"*), and the **file's own in-force discipline is additive** — every amendment marker reads
   *"every superseded sentence is kept IN PLACE and marked with a bold dated `REMAND-9` marker, nothing deleted"*
   (`:556`), `:560`, `:564`. **So: a NEW dated block naming THIS unit (`U5-INSTALL-SEAM-EPOCH`) is appended**, it
   states what the un-park changes **in fact** (the `R-L3` (iii)/(v) park reasons are re-derived, the criteria are
   NOT re-scored), and **the executed run's own sentences stay byte-unchanged, including its date.** **The
   park-reason wording is appended the same way** (a dated block, not a rewrite of the reason's own line), and
   §9 item 9 already assigns that wording to the landing pass.
4. **`R-L4`'s precondition + layer clauses** (`:141`, `:214`) — the false premise is **re-pointed**: `R-L4`'s
   precondition tail and its *"no durable store path required at all — the boot store is in-memory"* clause are
   superseded in fact. **NO `R-L4` criterion is re-scored** (stage 1 round 2 finding 20's instruction, confirmed).
5. **The false "in-memory boot store" premise — SIX sites, not four**
   (`:127`, `:132`, `:150-151`, `:214`, `:264`, `:564`). **`:564` is the worst:** REMAND-12 re-pointed the citation
   to *":833 (the boot's `Store::new()` call — the bin's ONLY store construction, **verified this pass**)"* — a
   **FALSE claim with a DEAD coordinate**: `Store::new()` occurs **0 times** in `src/bin/gnosis_server.rs`; the
   landed construction is `open_store(&config)` at `:1123` → `Arc::new(store)` at `:1130`. **All six must be
   re-derived with the true anchors**, each keeping its dated record.

### 7.4 The mis-aligned discharge cells, and the stale coordinates

1. **`docs/defects.md:104`** (`U5-ADV-1`) — the row's `DISCHARGED BY U6's LANDING` cell and its `OPEN` word are
   **mis-aligned: the later `DISCHARGED BY U6's LANDING` cell's text BELONGS ON `U5-ADV-1`'s ROW (it STANDS ON
   `U5-ADV-4`'s)** — *round-3 validity NEW-7's re-pointing: the pre-revision clause read the alignment the wrong
   way round ("the later `DISCHARGED` cell's text **belongs on `U5-ADV-4`'s row**") while quoting stage 3's own
   words to the contrary ("the later `DISCHARGED BY U6's LANDING` cell describes `U5-ADV-1`" of the `:107` row, and
   `:107`'s correction already says the pair is swapped), so the direction is now printed to match its own
   evidence; the superseded spelling is kept as this parenthetical's dated record* — so a reader cannot tell which
   row a `DISCHARGED` cell describes. **The
   re-derivation is the landing pass's; the `docs/defects.md:104` row's own text is far past the per-line window
   (§13 item 3), so this file pins the DEFECT CLASS and its coordinates, not the re-worded bytes.** Its stale
   coordinates, all re-verified: `build_boot_vector_index`
   `:5791` → **`src/store/mod.rs:7942`**; the derivation `:4638` → **`:6082`**; `snapshot`/`swap_snapshot` `:1858`
   → **`:2789`**; the composition `:866-885` → **`src/bin/gnosis_server.rs:1182` + `:1209-1227`**.
2. **`docs/defects.md:107`** — the **other** mis-aligned cell (its own correction already says the later
   `DISCHARGED BY U6's LANDING` cell describes `U5-ADV-1`), and **its correction's own evidence coordinate is
   stale**: the `P-IM-19` marker is at `src/bin/gnosis_server.rs:1189-1191`, not `:891`. Its own coordinates:
   `:416-419`/`:415` → **`:1210`** / **`:1183`**.
3. **The remaining stale coordinates** (each keeps its dated record): `docs/defects.md:105`'s
   `reqwest::Client::new()` `:779` → **`src/bin/gnosis_server.rs:1037`** (`client: provider_client(provider_request_timeout())`);
   `:106`'s `:4229-4233`/literal `:4230` → **`:6104-6108`/`:6105`** and boot `:425-432`/`:433-437` →
   **`:1219-1226`/`:1237-1240`**; `:108`'s *"U5's site is `src/store/mod.rs:5386`"* → **`:7959`**;
   `docs/specs/durable-store-spec.md:647`/`:2482`'s boot readings (`:885`/`:997`/`:951`/`:952`/`:960`/`:868` →
   landed `:1227`/`:1181`/`:1182`/`:1189`); `:1409`'s `persist_boot_derived_cache` *"at `:830`"* → **`:892`**;
   `docs/specs/p2-gnosis-server.md:4013`'s `open_store` *"`:893`"* → **`:1123`**, and `:4289`'s U5-time store
   coordinates; battery `:264`'s premise.
4. **`docs/pending.md`** — `:98` must say what this unit **does and does NOT discharge** (**no** rebuild/refresh
   vehicle); `:99` **stays PARKED** (GR-3's maintenance half; the writer-actor conjunct alone remains); `:105`
   (route growth) and `:111` (`U5-ADV-3`'s scheduled-later unit) are **unchanged**.

### 7.5 The unchanged status words — verbatim, with a naming clause

Each keeps its own disposition word and gains a clause naming **this unit as the one that does NOT move it**:

> **ONE ROW-PER-WORD CAVEAT, because two artifacts carry related words on `U5-ADV-2` (round-1 validity NOTE 12).**
> `docs/defects.md:105`'s row is **`OPEN`** and **stays `OPEN`**; the **narrowed residual it describes is
> `ACCEPTED`** by the `Q3 = ACCEPT (a)` answer, which is **a separate decision artifact** living at
> `docs/specs/p2-gnosis-server.md:415` and `:4338` — **not a status word on `:105`**. The spec names the answer's
> home rather than relabeling the row. *(This is the same class of "which row does this word describe" defect the
> unit's own §7.4 exists to remove; it is corrected here rather than carried.)*

| row | `file:line` | status word (**unchanged**) | what this unit does NOT do |
| --- | --- | --- | --- |
| `U5-ADV-2` | `docs/defects.md:105` | **`OPEN`** — **unchanged, and the row keeps its own word** (its `docs/defects.md:105` status cell opens *"**OPEN (2026-09-22, U5's adversarial pass; low).**"*). **The narrowed `Q3 = ACCEPT (a)` answer is a DIFFERENT artifact and lives elsewhere:** `docs/specs/p2-gnosis-server.md:415` (§9.5.6's Q3 resolution) and `:4338` (that section's Q-table row). **This unit asserts no `ACCEPTED` word on `:105`** (round-1 validity NOTE 12 — the pre-revision cell read the row's word as *"ACCEPTED (Q3 = ACCEPT (a))"*, which labels a word the row does not carry; the substance — nothing discharged, nothing reopened — is unchanged and is carried here) | no cap, no budget, no deadline, no sixth configuration read |
| `U5-ADV-3` | `docs/defects.md:106` | **OPEN** (user-deferred golden move; `docs/pending.md:111`) | no `last_error` rewording, no §11/V-8.2 golden move |
| `U5-ADV-5` | `docs/defects.md:108` | **OPEN** (store-wide owner) | no lock-policy work, no poison-site sweep |
| `P-9` | `docs/defects.md:102`, `:110` | **OPEN** (owner = the F2 wire foundation / the transport unit) | no engine-side guard, no `encode_result` edit, no `T6` probe |
| `P-9`'s owner text | `docs/defects.md:102`, `:110` | **foundation-owned** | the owner text is untouched (its verbatim clause must not be patched) |
| `U5-ADV-4` | `docs/defects.md:107` | **DISCHARGED** (U6's `P-IM-19` diagnostic) | nothing — only the row's mis-aligned cell + coordinate are re-derived (§7.4 item 2) |
| `U6-RESID-1` (model drift) | `docs/defects.md:109` | **OPEN — ACCEPTED RESIDUAL** | nothing; the hybrid 200-with-empty-leg (`src/store/mod.rs:7101-7105`) stays as adjudicated |

### 7.6 Is any `docs/decisions.md` row owed? — **NO, and the boundary is stated**

1. **The vehicle is WITHDRAWN**, so `D-D1` **Q3**'s denied option **(C)** (`docs/specs/durable-store-spec.md:2443`),
   `:644-645`'s *"no rebuild-on-change vehicle"*, **`GR-3`**'s maintenance park (`docs/pending.md:99`) and
   **`WRITER-ACTOR-JOURNAL`** (`docs/decisions.md:111`) all **stay in force** — **nothing is reopened, so there is
   nothing to record as a reopening.**
2. **The invariant is not a new decision:** it **enforces an already-pinned rule** — `U6-VECTOR-FRESHNESS-LANDED`
   (`docs/decisions.md:99`), whose predicate (`snapshot.vectors.is_some() && snapshot.epoch == store_epoch`) is an
   **equality**; the unit's stamp-and-verify makes that equality **true by construction** instead of restated.
3. **No new route/read/§11 row/variant/`Store` method** ⇒ no decision surface moves.
4. **`ENGINE-DURABLE-INDEX-PERSISTENCE` (`docs/decisions.md:103`)** says (i) the identity term retires the
   model-drift residual, (ii) a loaded snapshot's epoch is the restored epoch, (iii) a validated load is the fast
   path and a rebuild the fallback — the discard is **(iii) read in a state the row did not name** (a raced store ⇒
   nothing installable), so it amends **none** of (i)–(iii).
5. **`RESERVED-ERRVARIANTS-DISCIPLINE` (`docs/decisions.md:117`)** is untouched: **no variant is added, and none
   is fabricated.**
6. **THE BOUNDARY (a non-goal clause, §1.2 item 12):** a row **would be owed** the moment this unit chose a **new
   diagnostic spelling** (refused), a **retry** (refused), a **CAS / new `Store` method** (refused), or **reopened
   the vehicle** (withdrawn). **The spec must carry that boundary so a later pass cannot infer the boundary moved.**

### 7.7 The T2 adjudication (the second `tests/` false-premise item) — **IN-UNIT, comment-only**

**Decision: (a) — the `P-IM-19` row's ⚠ premise block is amended in-unit as a comment correction**
(`tests/props_gnosis_server.rs:10095-10141`, the ⚠ block at `:10105-10119`), in the **same pass as T1**, with a
**dated marker** in the file's own house style. **Zero assertions move** (the in-force assertions at `:10121-10141`
are lib-level + source-text, and the row's `6 executed` cases at `:10138-10141` stay green), so the amendment
**cannot redden**. **Rationale:** it is literally the same defect class this unit's docs duties exist to remove, and
leaving an unmasked false premise in `tests/` is the *"false premise kept as a live claim"* that stage 1 round 2's
finding 22 and stage 3's §6 both forbid. **Rejected alternative (b)** — declaring it a dated record without
amendment — is the fallback if the spec gate prefers a strictly one-file `tests/` change; the choice is **printed
here so no TestWriter has to guess.**

### 7.8 The register reservation, verified untaken

**Measured this pass — and the phrasing is EXACT, because the pre-revision spelling could not reproduce
(round-3 critique 7 / validity NEW-3): NO ARTIFACT OTHER THAN THIS FILE DEFINES THEM.** Grounded: the ids
`P-IM-50|P-IM-51|P-SM-14|P-TP-12` **are defined in exactly one place in the tree, `docs/specs/u5-install-seam-epoch.md`
§5.1's table** — so they are **untaken as rows** elsewhere. **The self-match is named rather than left implicit: a
`docs/specs/`-wide or `docs/`-wide grep for the four ids necessarily hits THIS FILE (four times, in its own register
table and the clauses that price it), because the file carrying this sentence is itself a `docs/specs/` artifact
that carries all four ids** — so the pre-revision claim *"a grep over `docs/specs/` returns ZERO matches"* is
**FALSE as written and was a mis-scoped measurement** (it excluded the file doing the measuring); the superseded
spelling is kept as this marker's dated record. **The other `docs/` occurrence, also measured, is
`docs/next-steps.md:1143`** (the U5 DONE row's gate-1 marker, which carries the phrase *"register reservation"*),
i.e. **the reservation note itself, not a definition**. The neighbouring taken ids, verified: `P-IM-49`/`P-SM-13`/
`P-TP-11` (SSE), `P-IM-44…48`/`P-SM-12`/`P-TP-10` (AUTH), `P-IM-38…43`/`P-SM-11`/`P-TP-9` (A2),
`P-IM-33…37`/`P-SM-10`/`P-TP-8` (A1), `P-IM-26…32` (U4), `P-IM-20…25`/`P-SM-9`/`P-TP-7` (D-D1),
`P-IM-16…19`/`P-SM-8`/`P-TP-6` (U6), `P-IM-10…15`/`P-SM-7`/`P-TP-5` (U5). **The ids are reserved by this file
before the TestWriter derives the red set.**

---

## 8. Layer statement (RCA-12)

### 8.1 The layers, split — and why each cell can only be where it is

| layer | in force here |
| --- | --- |
| **Envelope / pure layer** | **NO new pure row is possible or owed** (§5.5): the invariant is a **time-ordering property over state transitions**, not a pure function of values; the only pure function in play, `vector_index_is_fresh` (`src/store/mod.rs:951-953`), is **already landed and already registered** (`P-IM-16`/`P-SM-8`). |
| **Lib / behaviour layer** | **Lane A's cells live here** (`P-IM-50`, `P-SM-14`, and `P-IM-51`'s (a)–(b) — **the pre-revision (c) is struck, §5.1**): `compose_boot_indexes` driven **in-process** over an `Arc<Store>` with a mutating (or fail-on-*k*-th) provider, asserted on the seam's return value, the store's snapshot (**including its `Arc` identity and `vectors` term across a discard, §2.2(iv)**), the derived flag and the refusal class. **The race cell MUST NOT be a bin cell:** no route can write before the bind (`:1263` vs `:1227`), so a spawned cell for it would be **structurally vacuous**. **And the load branch's DISCARD/ORDERING is NOT in this layer at all** — it has no cell and no behavioural witness (§3.6); **its happy path is witnessed elsewhere and by other units' cells** (`tests/dd1_gate4_host_findings.rs:833-839`, `tests/props_dd1.rs:3574-3612` — round-3 critique NOTE 15). |
| **Assembled / bin layer (spawned)** | **Lane B's cells live here** (`P-IM-51`'s limb (c) — **re-lettered from the pre-revision (d) when the load-branch limb was struck, §5.1**): a spawned `gnosis-server` over a **lib-seeded** durable store with the stub, asserted on **spawned stderr** (marker **presence** and service — **no runtime order**, §4.2), the **status body**, and the **`mode=vector` probe**. **The marker/status cells MUST NOT be lib cells:** they are properties of **the boot**, and only a spawn over a **non-empty** corpus exhibits them. |
| **Source-text layer (shape only)** | **`P-TP-12`** — **at most one** occurrence/order witness over `src/store/durable.rs`, **four limbs**, whose limb 3 carries the **verify-before-install** order (mismatch-arm `Ok(None)` before the branch's install call, its per-branch pairing resolved by the `if let Some(vectors) = built.as_ref()` anchor at `src/store/durable.rs:1507`; pre-landing `:1473`). It proves the **code shape**; it proves **no** behaviour, and it may **never** carry a freshness claim (§6 form 3). **It is the load branch's ONLY witness of its ordering (§3.6).** |
| **Test-side meta layer** | The 4th budget witness (§5.4 item 6) — proves the caps/terms discipline, **nothing about the engine**. |

### 8.2 The mandatory DONE-row sentence (must appear in kind)

*"The greens here are **lib/behaviour-level** (the invariant's cells, driven in-process through the public store
API) **plus one source-text presence/order witness** (which proves shape, not behaviour) **plus spawned-bin live
cells** (the marker, the failure-branch status, the FS-8 probe and the seeded-corpus hits). **No green in this unit
is a 'pure/envelope' green**, and **no node-green may be reported as 'the app works'** — this repo has no UI and no
MCP surface, so a 'live' observation means a spawned `gnosis-server` answering over HTTP, never a rendered app; and
**no green at any layer proves freshness** — only the predicate's own text plus the observed flag/leg do."*

**The `[x]`-discipline clause.** **NO GREEN AT ANY LAYER PROVES THE INVARIANT; ONLY THE PIN'S TEXT DOES.** Every
claim in this file is a **contract** claim: the invariant is realized only by its **own wording** (§2) and by the
enforcement sites this file names; a `[x]` on a checklist of this unit's cells — at any layer, **including a live
spawned-bin green** — must **not** be read as *"the install seam is correct"*. The correct reading is *"the observed
assembly agrees with the pin the text already fixed."* **The layer split is load-bearing here because Lane A cannot
be a live cell and Lane B cannot be a lib cell** (§8.1).

---

## 9. Open / parked items carried forward, each with an owner and the trigger that closes it

| # | item | owner | the trigger that closes it |
| --- | --- | --- | --- |
| 1 | **The content-hash snapshot of the three upstream gate records is NOT computed.** Stage 4's §6 records the **method** (`sha256sum` of the two stage-1 records + stage 3 + the stage-4 record itself) but no hashes, because that role's wall carries no shell tool. | **supervisor** (or any writer with a shell) | the `sha256sum` outputs pasted into stage 4 §6's row. **Substitute anchors, given in kind:** the three records were read in full at **127 / 143 / 487 lines**, and stage 3's two transport markers (its header note `:3-8`, its `[TRANSCRIPTION REPAIR]` run-in `:261-264`) are present as its header describes. |
| 2 | **`install_validated_cache`'s parameter-list doc check is UNVERIFIED at the tails.** Stage 4 §9 item 3: the name occurs at `src/store/durable.rs:1404`, `:1467`, `:1483`, `:1740`; `tests/dd1_gate4_host_findings.rs:783`, `:2074` (both comments); `docs/specs/p2-gnosis-server.md:2172`; `docs/specs/durable-store-spec.md:52`, `:368`, `:821`, `:1402`, `:1403`, `:1430`, `:1585`, `:1679`, `:1690`. **Every readable prefix describes it by name; NONE pins a parameter list** — but those cells are long single-physical lines whose **tails are beyond the per-line read window**. ***(PROOFREADER gate, 2026-09-27 — THE `src/store/durable.rs` COORDINATES IN THIS ITEM ARE PRE-LANDING; the landed ones are `:1404` (unchanged, inside `load_derived_artifacts`'s doc block), `:1492`, `:1526`, `:1789` (and `:1796-1797` for the fn's own body references), and the `:1467`/`:1483`/`:1740` spellings are kept as this item's dated record. **The item's VERDICT now has a measured half:** the landed M1 signature is `install_validated_cache(&self, vectors: super::VectorIndex, embedding_cache: Vec<(String, Vec<f32>)>, derived_epoch: u64)` (`:1789-1794`), and stage 4's re-check question — whether any cell pins a *parameter list* — is answered for the two `tests/` comments by this pass's read (both are prose naming the fn, no parameter list), so M1's signature change is confirmed safe.***)*** ***(PROOFREADER gate, 2026-09-27 — SECOND HALF, MEASURED AND NOW CLOSED: the two `tests/` comment cells are **read whole** this pass and neither pins a parameter list — `tests/dd1_gate4_host_findings.rs:782-784` names the fn in the finding's prose (*"the chain `open_store` → `load_derived_artifacts` → `install_validated_cache` → `swap_snapshot`"*) and `:2074-2075` names it as census item 1 (*"`install_validated_cache`, the install the boot's composition reaches through the crate-root `compose_boot_indexes`"*), with no parameter list in either. So M1's signature change is **SAFE** on the evidence, and this item's *"UNVERIFIED at the tails"* reading holds only for the `docs/specs/` cells still past the read window.***)*** | **this spec + the doc-review gate (gate 8)** | a wider read of the named cells' tails. **M1's signature change is safe if and only if no cell pins a parameter list** — the landing pass must re-check the two `tests/` comments (`:783`, `:2074`) before editing. |
| 3 | **The battery's long rows' tails are UNVERIFIED.** `R-L4`'s row (`:141`) and several other long single-line cells in `docs/specs/p2-gnosis-server-live-pending-battery.md` exceed the per-line read window; §7.3 item 4's re-derivation rests on the **read** fragments (`:127`, `:132`, `:133`, `:150-151`, `:214`, `:264`, `:564`) plus stage 3's citations. | **the landing pass + the doc-review gate** | the discharge pass re-reads each row **cell-by-cell** (the battery's own long-row discipline) and lands the re-pointer. **No claim in this file depends on an unread tail.** |
| 4 | **The mid-walk false-negative is a RESIDUAL, not a cell.** The walk is non-atomic (one shard guard at a time, `src/store/mod.rs:7957-7967`), so a commit landing *during* the walk can be **seen** while the captured epoch is older — an honest `503`, the safe direction. | **this unit** (recorded, not fixed) | nothing owed; a **point-in-time walk** would contradict `SHARDED-RWLOCK-STORE` (`docs/decisions.md:109`) and is **refused** (stage 3 §2 alternative 4). Named so a later pass does not read the discipline as closing it. |
| 5 | **The discard loses the cause at the return type.** `Ok(None)` cannot distinguish *no provider* from *raced and discarded* (§2.3). Accepted deliberately. | **this spec** (decided: **silence**) | a future unit wanting operator visibility must choose a **distinct spelling** and accept the extra surface (stage 3 §2 option 10, **rejected**; §7.6 item 6's boundary is what governs). |
| 6 | **`docs/specs/gnosis.md:1038` carries FS-14's definition row** — the **upstream** half of that vocabulary (a copy of the Auspicion Suite's top-level contract). The unit changes **no meaning**, so **no dossier row is owed**; the numbering's *provenance* is upstream. | **the convention/canonical owner** (per the SSE precedent's §12 item 9) | an **upstream** `gnosis.md` amendment to FS-14's row, or a canonical read that makes the copy's authority explicit. |
| 7 | **`T1–T10` and `P-9`'s fired trigger remain undis-charged and are NOT this unit's** (`docs/defects.md:110`). | **the TestWriter / a foundation ask** | a unit that takes the T-list, or the F2 foundation acting on `P-9`. |
| 8 | **The runtime rebuild/refresh vehicle stays WITHDRAWN and unowned.** Without §1.2 item 1's clause, a reader of `docs/pending.md:98`/`:99` would read this unit as the vehicle's unit. | **this spec** (the clause lands) | a future vehicle unit, which owes the **CAS + single-flight** decision **then** (stage 3 §5's named deferral). |
| 9 | **The `R-L3` (iii)/(v) park reasons' exact post-edit wording** is the landing pass's, not this file's: this file pins the **facts** (the criteria are un-parked in fact; no criterion is re-scored) and the **sites**. | **the landing pass + the doc-review gate** | the re-derived rows land with their dated records. |
| 10 | **`tests/blind_u6_vector_index_freshness_greens.rs` is named by NO `docs/` artifact** (stage 1 finding 18) — the pre-revision claim, **CORRECTED HERE (round-1 critique finding 6): it is FALSE, and the file is named by four cells in three `docs/specs/` artifacts, whose coordinates pin its line offsets.** Grounded: `docs/specs/u6-vector-index-freshness-greens.md:9` (the executable-artifact bullet), `docs/specs/sse-response-surface.md:258` (the `:610-657` stub + the `:487-533` spawn helper), `:1564` (the stub at `:610-657`), `:1565` (`Spawned::start(extra)`, `:487-533`, its env-strip list `:496-503`, its token read `:512`), and `docs/specs/engine-transport-auth-spec.md:419` (the spawn-site census row, `:417`) — **of which this last cell's pin has ALREADY SHIFTED and cannot be protected (round-3 validity NEW-2; §10 item 6): what stands at `tests/blind_u6_vector_index_freshness_greens.rs:412-421` today is the `AUTH_TOKENS` registry (`static AUTH_TOKENS` at `:414`, its read/write fns at `:415-424`), not the `Spawned::start()` helper the auth spec's `:417` names, so that cell is already mis-pointed and NO insertion rule of this unit can preserve it.** *(Measured, with the limit disclosed: the auth spec cell `:419` still reads as the row-7 census entry, and the `AUTH_TOKENS` matches are in `tests/` — see §13 item 7; the mis-pointing is recorded rather than repaired, because repairing another unit's spec cell is outside this unit's write scope.)* **Consequence, and it is a cell obligation: the new lib seeder helper and the new `Stub` constructor must land AFTER the file's last pinned coordinate, and §10 item 6 now carries the rule.** The re-derivation's verdict table is this file's own `P-IM-51`/`B-1`…`B-4` rows. | **this unit + the doc-review gate** | this file names it as the `e05` home and the `d05`/`Stub`/marker-literal source, **and §10 item 6 pins where the new helper/constructor may be inserted so no cited offset shifts.** |

---

## 10. What the TestWriter derives (red-set readiness)

**Derive from §3 and §4 alone; §5 tells you the caps, the tags, the seed and the fourth witness; §7 tells you what
the landing pass edits; §6 tells you what you may not write.**

**The unit is CODE-BEARING, so the register is MANDATORY** (§5.5): four rows, caps `[48, 36, 30, 18]`, `Σ = 132 ≤
400`, the fourth budget witness, and a pinned executed-Σ literal written **at red time** and re-confirmed at
greens. **A DONE row will need:** the register's four rows HELD at their executed counts; the amended `tests/` cell
(`e05` **replaced**, attribute gone) and the T2 comment block; the docs discharge cells of §7; the RCA-12 sentence
of §8.2 **in kind**; and **an explicit tick per discharge cell** — because §7's items can go stale silently.

1. **Lane A's cells — five, lib-level, at the `compose_boot_indexes` seam** (§3.1–§3.5). **Counts:** `A-1` **6–7**
   assertions, `A-2` **6–7**, `A-3` **5–6**, `A-4` **4–6**, `A-5` **4–5** ⇒ **5 cells, ≈ 25–31 assertions** (with
   **`A-2`'s corpus at ≥ 2 embeddable nodes**, its clause 4's non-vacuity term). **Derive
   the epoch-delta clause FIRST in `A-1`/`A-2` ONLY**, the **inverse** delta in `A-3`, **`Arc::ptr_eq` + the unmoved
   epoch as `A-4`'s own limbs (its clause asserts NO delta — do not mutate there)**, the **store-side
   `Arc::ptr_eq`-plus-`vectors`/`vectors: is_none()` observable** as `A-1` clause 5 / `A-2` clause 5 (with `A-3`
   clause 5 as the positive control), and the `vectors.is_none()` early return's observable in `A-5` — **never by a
   file name or a layout** (G-4).
   **Expected today-status, single-valued (CORRECTED — round-1 validity finding 2 and critique finding 1):**
   **`A-1`, `A-2` and `A-5` are RED**; **`A-3` and `A-4` are GREEN today and after a correct fix**
   (preserved-green regression guards — a red `A-3` at red-stage means the capture fired spuriously; a red `A-4`
   means a partial publish). **`A-5` is out of the preserved-green set and is RED before the fix**, on its clause 4:
   the pre-fix seam returns `Ok(Some(index))` and installs (`src/store/durable.rs:1507-1527`; pre-landing `:1473-1485`), so the persist step
   writes an artifact under the then-current epoch (`:892-895`) and the next `open_store` reports **`Loaded`**, not
   `Rebuilt { M-4 }` — **a red `A-5` does NOT mean "something was persisted under a moved epoch"; it means the
   discard did not happen.**
2. **Lane A's load branch has NO cell** (§3.6). **Do not write one, and do not write a sleep-driven race.** The
   load-branch change is **by-construction hardening**; its only admissible witness is `P-TP-12`'s limbs, which
   prove **shape**. **`P-IM-51`'s load-branch limb is STRUCK, not merely unwritten** (§3.6 item 1; §5.1), and
   **the load branch's DISCARD/ORDERING has no behavioural witness** — no assertion anywhere in this unit is
   evidence for its ordering, and the register must not be read as if one were. *(The claim is qualified exactly as
   §3.6 and §11 now qualify it: the branch's **happy path** IS witnessed by `tests/dd1_gate4_host_findings.rs:833-839`
   and `tests/props_dd1.rs:3574-3612`; what is unwitnessed is the raced path — round-3 critique NOTE 15.)*
3. **Lane B's cells — four, live, over TWO spawns** (§4.2–§4.5). **Counts:** `B-1` **2** assertions (**marker
   presence + served `200`** — the pre-revision "order" assertion is **withdrawn**, §4.2), `B-2` **8** status fields
   (**seven** element-wise from the pin + **`durability`**, derived and not copied, §4.3), `B-3` **2** (status +
   code), `B-4` **4** (state/flag, status, hits, marker-absence) ⇒ **4 cells, ≈ 16 assertions over two spawns**.
   **Spawn 1** = seeded store + fail-on-1st-`embed` stub (`B-1`/`B-2`/`B-3`); **Spawn 2** = seeded store +
   all-`Ok` stub (`B-4`). **Both spawns pass the path through the existing fifth read**, in `extra` (the strip
   happens first, `:496-503`, applied at `:506-508`), and **both must carry the exact `extra` pairs of §4.1
   clause 5** — the path, `GNOSIS_SERVER_OLLAMA_URL` at the stub, and `GNOSIS_SERVER_OLLAMA_MODEL` matching the
   seeder's identity. **Expected today-status: ALL FOUR B CELLS ARE GREEN at the red stage, and a red B cell is a
   FIXTURE failure, not a defect finding — the discriminator is §4.1 clause 2's self-check (`Loaded` where the
   fixture demands a rebuild), the pinned row being §11's Lane B today-status row (round-3 critique 6).**
4. **The harness additions, in the exact shape that preserves the one-cell claim:** the **lib seeder** (§4.1's
   preconditions, **no** `persist_boot_derived_cache()`), the **new `Stub` constructor** (fail-on-*k*-th with
   **`k = 1` ONLY** on the spawned side — `k = n` is a **lib**-level axis, §4.6 and §3.4; **not** a signature
   change — four existing call sites), and the failure body **lacking `embeddings`**, with `/api/tags` answering a
   **2xx** (§4.6).
5. **The register's four rows** (§5.1) with the layer column honoured: `P-IM-50` (lib), `P-IM-51` (lib + spawned),
   `P-SM-14` (lib), `P-TP-12` (source-text, 4 limbs / 4 cases, comment-stripped, symbol-anchored, empty-region ⇒
   reported instrument failure). **Caps ≤ 100/row**, **Σ caps `132 ≤ 400`**, **cases ≤ cap and never `cases ==
   cap`**, **`stop-after-5`**, one `EXECUTED` constant per row, one pinned layer total.
6. **What must stay untouched and must therefore be asserted as unchanged where a cell already exists:**
   `gate4_02`'s boot-region counts and order (`tests/dd1_gate4_host_findings.rs:578-619`), `gate4_surface_guard`'s
   per-file `.swap_snapshot(` census (`:2088-2110`), `props_dd1`'s seam rows (`:2961`, `:3036-3067`, `:3085-3129`,
   `:3171-3189`, `:3240-3259`, `:3303-3315`, `:3574-3589`), `blind_u6_d04`/`d05`/`d06`/`d07`
   (`tests/blind_u6_vector_index_freshness_greens.rs:1481-1600`), `P-IM-18`'s bin half
   (`tests/props_gnosis_server.rs:9728-9732`, `:9996`, `:10046`, `:10053`), the five-read configuration closure
   (`tests/dd1_durable_store_conformance.rs:2016-2052`), the route census (`tests/props_auth.rs:394-408`,
   `:1302-1310`), the DD2 source-text witness over `durable.rs` (`tests/dd2_gate4_host_findings.rs:488-562`) and
   `props_a1`'s `durable.rs` probes (`tests/props_a1.rs:410-417`), and the `Stub`'s four landed call sites
   (`:1707`/`:1748`/`:1810`/`:1874` — §4.6; the pre-revision list read *"three"*, counting only the calls that
   survive `e05`'s replacement, so the count is corrected to the file's actual four — **round-4 convergence note,
   not a round-3 finding**).
   **A red cell that requires editing any of them is a wrong red cell.**
   **AND THE `docs/` CELLS THAT PIN `tests/blind_u6_vector_index_freshness_greens.rs`'s OWN LINE OFFSETS — the
   round-2 addition (round-1 critique finding 6), which the pre-revision list omitted entirely, EXTENDED by
   round-3 validity NEW-1.** This unit **adds**
   a lib seeder helper and a `Stub` constructor to that file, so its inserted lines would shift every cited offset:

   **THE PROTECTED LIST — every `docs/` cell that pins a coordinate in that file, each named with the range it
   pins (the list is closed and every member is load-bearing):**
   1. `docs/specs/u6-vector-index-freshness-greens.md:9` (names the file as the executable artifact);
   2. `docs/specs/sse-response-surface.md:258` — pins the file's **`:610-657`** (the stub) and **`:487-533`**
      (`Spawned::start(extra)`);
   3. `docs/specs/sse-response-surface.md:1564` — pins **`:610-657`** (and `:654`'s `embed_calls()`);
   4. `docs/specs/sse-response-surface.md:1565` — pins **`:487-533`**, its env-strip list **`:496-503`** and its
      token read **`:512`**;
   5. **`docs/specs/sse-response-surface.md:354`** — pins **`:610-657`** (the U6 `Stub::start(tags_delay,
      embed_delay)` shape, cited for the `S2` cell) **and that file's `:1705-1736` driver range — ADDED by round-3
      validity NEW-1, which found the live `docs/` pins above `:657` missing from this list**;
   6. **`docs/specs/sse-response-surface.md:367`** — pins **`:1731`** (the `embedding_unavailable` payload-code
      read) — **ADDED by round-3 validity NEW-1**;
   7. **`docs/specs/sse-response-surface.md:1862-1863`** — pins **`:480-664`** and **`:1695-1736`** (that file's
      own `tests/` reads for that round) — **ADDED by round-3 validity NEW-1**;
   8. `docs/specs/engine-transport-auth-spec.md:419` — pins **`:417`** (the spawn site inside the census table) —
      **and this cell's pin is ALREADY SHIFTED and cannot be protected: what stands at `:412-421` now is the
      `AUTH_TOKENS` registry, not the `Spawned::start()` helper (§9 item 10; round-3 validity NEW-2). It is listed
      so the list is complete, NOT because the rule below can save it.**

   **THE INSERTION RULE, pinned — and re-pinned by round-3 critique 5 / validity NEW-1, because the pre-revision
   form was unsatisfiable and self-contradictory: the new lib seeder helper and the new `Stub` constructor are
   APPENDED AFTER THE FILE'S LAST LINE (the pre-landing `:1889`; **the landed last line is `:2356` — see the
   PROOFREADER marker below**) — NEVER MID-FILE.** Grounded, and this is the whole
   argument: **every coordinate the protected list names — `:480-664`, `:487-533`, `:496-503`, `:512`, `:610-657`,
   `:654`, `:1695-1736`, `:1705-1736`/`:1731`, `:1481-1600` (the `d04`–`d07` block), `:1707`/`:1748`/`:1810`/`:1874`
   (the `Stub`'s four call sites), `:1858-1888` (`e05`) and the `d05` marker pins `:1510-1522` — lies ABOVE the last
   line, so ANY insertion anywhere in the file shifts at least one of them.** The pre-revision rule's
   *"appended after `:657`"* therefore contradicted the very bullet it sat in: it moved `:1481-1600`, the `Stub`'s
   four call sites, `e05` and the marker pins — every one of which this list forbids moving. **And its
   *"head-comment-adjacent helper region … only if past every coordinate here"* branch was impossible by
   inspection: that region (the head comment plus `Spawned` at `:480-533`) is not past the list — it CONTAINS
   `:487-533`.** The corrected rule is single-valued: **one append point, after the pre-landing `:1889`, which shifts nothing**
   (both the `docs/` offsets and the `tests/` offsets the landed cells hold). *(The pre-revision spelling is kept
   as this paragraph's dated record; round-3 validity NEW-1 supplied the missing cells 5–7 above.)*

   ***(PROOFREADER gate, 2026-09-27 — THE RULE WAS OBEYED, AND THE APPEND POINT'S NUMBER IS NOW A LANDED-TREE
   READING: the file is `2356` lines and the appended block occupies `:1966-2356` — the section banner `:1966-1977`,
   the item-position `use std::path::PathBuf;` `:1979`, `U5ISE_BLIND_SEQ`/`U5iseRoot`/`U5iseSeed`/
   `u5ise_seed_durable_store` `:1981-2112`, the `Stub::start_with_embed_failure` constructor and its serve fn
   `:2145-2260`, and the appended `B-4` cell `blind_u6_e05b_…` `:2283-2356`.** Every coordinate the protected list
   names is **UNMOVED** and re-measured this pass: `:480-533` (`Spawned`, `impl` at `:487`, `start` at `:488`), its
   env-strip list `:496-503`, the token read `:512`, the stub `:610-657` with `embed_calls()` at `:654`, the
   `d04`–`d07` block `:1480-1634` (the four fns at `:1482`/`:1509`/`:1540`/`:1578`), the `d05` once-only marker pin
   `:1510-1514` and its order pin `:1515-1522`, and the `Stub::start` legacy call sites `:1707`/`:1748`/`:1810`
   (plus the pre-landing `:1874`, inside the replaced `e05`, now `:1901` as `Stub::start_with_embed_failure`).
   **The amended `e05` is `:1858-1964` and its `#[ignore]` attribute is gone** — see §1.1 B's marker. **The rule
   itself is unchanged and remains the one a later unit must follow: append, never insert mid-file.***)***

   **The `Stub`'s existing four call sites and the `d04`–`d07` block (`:1480-1634`; the pre-landing list read
   `:1481-1600`, which truncated `d07`'s body — kept as the dated record) must not move at all; and the
   append point is the pre-landing `:1889`'s line end — i.e. the new items are the file's LAST items.** *A TestWriter that inserts
   the helper mid-file shifts a `docs/` offset and breaks a landed pin that this unit does not own.*
7. **The `e05` replacement is a REPLACEMENT, not an un-ignore** (§4, §7.3), and the T2 comment correction lands in
   the same pass (§7.7). **Do not write a cell that reads source text for freshness; do not assert an `embed`
   count; do not assert the stub's counter; do not reuse the `:1177`/`e04` status literal** (§6).
8. **The exact executed counts are the RED-STAGE RUN's own reading** (§5.4 item 7). This file prints the **shape**
   (`A-1…A-5`, `B-1…B-4`, `P-TP-12`'s four limbs) and the **caps**, not the executed Σ — the red run pins that
   literal, and greens re-confirm it.

---

## 11. Census and cross-references (each figure reproduces from its own terms)

| figure | value | how it reproduces |
| --- | --- | --- |
| the `src/` files moved | **1** (`src/store/durable.rs`) with **5** edits | §1.1's M1–M5 table |
| the `tests/` cells amended | **1 cell (assertions, `e05`) + 1 append-only cell (`e05b`, `B-4`) + 1 appended harness block + 1 comment block (0 assertions)** — ***(PROOFREADER gate, 2026-09-27: the pre-revision figure read *"**1 cell (assertions) + 1 comment block (0 assertions)**"* and is kept as the dated record; the landed file also carries the appended `B-4` cell `:2283-2356` and the harness block `:1966-2281` (§1.1 B's marker). The unit's own claim — *"one amended cell + one comment block"* — stays the claim about **cells whose bytes moved**; the appended items are new items, not amended ones.***)*** | §1.1 B/C, §7.3, §7.7 |
| the amended cell's `#[ignore]`s removed | **1** (the pre-revision file's only `#[ignore]` *attribute*, verified by grep at 1 match) — **the landed tree carries `0` `#[ignore]` attributes anywhere in `tests/`** ***(PROOFREADER gate, 2026-09-27: the two remaining `#[ignore]` text hits in `tests/` are **prose inside comments** — `tests/blind_u6_vector_index_freshness_greens.rs:1862` (the replacement's own doc comment saying the attribute is DELETED) and `tests/props_u5_install_seam.rs:80` — so the attribute count is `0`; the gate-5 report's *"No `#[ignore]` survives anywhere in the suite"* is thereby confirmed by measurement.***)*** | §1.1 B |
| the bin bytes moved | **0** | §2.4; the bin's re-stamp becomes **true** rather than edited |
| `.swap_snapshot(` per file (unchanged) | `durable.rs` **1**, bin **1**, eval **1**, `src/store/mod.rs` **0** | `tests/dd1_gate4_host_findings.rs:2088-2110` |
| the routes changed / added | **0 / 0** | §1.2 item 6 |
| the configuration reads | **5** — unchanged; the fifth is **used**, not added | §1.2 item 2 |
| the §11 rows | **22** — unchanged | §1.2 items 7/11 |
| the `StoreError` variants | **22** — unchanged | §1.2 item 11 |
| new `Store` methods / new public items | **0 / 0** | §1.2 item 9 |
| the register rows / caps | **4 rows**, `Σ caps = 132 ≤ 400`, max **48** | §5.1/§5.2 |
| the two-lane cell count | **5 lib (Lane A) + 4 live over 2 spawns (Lane B)**; plus **one source-text row** (`P-TP-12`, 4 limbs) at its own layer | §3, §4, §5.1 |
| the two-lane assertion count | **≈ 25–31 (Lane A) + ≈ 16 (Lane B) + `P-TP-12`'s 4 limbs** | §3.1–§3.5, §4.2–§4.5, §10 items 1/3/5 |
| the two-lane spawn count | **2** (over one lib-seeded durable store; spawn 1 drives `B-1`/`B-2`/`B-3`, spawn 2 drives `B-4`) | §4.2–§4.5, §10 item 3 |
| the load branch's behavioural cells | **0** — by-construction hardening, disclosed; **and no behavioural witness for its DISCARD/ORDERING** (the raced case), while the branch's **happy path IS** witnessed by two landed cells (`tests/dd1_gate4_host_findings.rs:833-839`, `tests/props_dd1.rs:3574-3612` — round-3 critique NOTE 15); `P-IM-51`'s load-branch limb is struck | §3.6, §5.1 |
| the store-side rule's asserting cells | **2 direct (`A-1` clause 5, `A-2` clause 5) + 1 positive control (`A-3` clause 4)** | §2.2(iv), §3.1, §3.2, §3.3 |
| the pinned today-status split — **Lane A** | **3 RED (`A-1`, `A-2`, `A-5`) + 2 GREEN (`A-3`, `A-4`)** | §3.1–§3.5, §10 item 1 |
| the pinned today-status split — **Lane B (round-3 critique 6: the pre-revision row priced ONLY the five Lane A cells)** | **`B-1` GREEN, `B-2` GREEN, `B-3` GREEN, `B-4` GREEN — all four B cells are GREEN at the red stage**, because each asserts an observable the landed bin already produces: `B-1` the `P-IM-19` marker on spawned stderr + a served `200`; `B-2` the `Degraded`/`vector:false`/`embedding:true` status; `B-3` the FS-8 `503 engine_unavailable`; `B-4` the all-`Ok` boot's `vector:true`, its seeded hits and the marker's absence. **A RED B CELL AT THE RED STAGE IS A FIXTURE FAILURE, NOT A DEFECT FINDING — and the discriminator is §4.1 clause 2's self-check: a `Loaded` boot on the cache-absent fixture means the seeder violated the precondition (or the stub/env pairs of §4.1 clause 5 are wrong), and the fixture — not the code under test — is what must be repaired. `B-4` clause 2's positive hits assertion is the same self-check in its positive form.** | §4.1 clauses 2/5, §4.2–§4.5, §10 item 3 |

---

## 12. Tracker / record obligations — the supervisor's, named so the sweep is complete

1. **The unit's own `## OPEN` row** (`docs/next-steps.md`) → `GATED / SPEC LANDED` (and, once the user authorizes,
   `CODE AUTHORIZED`), carrying: the two lanes, the **withdrawn vehicle**, and the **unchanged** dispositions.
2. **The DONE row** — one row with **an explicit tick per discharge cell** (§7.1–§7.8, §4.1–§4.6), the **RCA-12
   sentence of §8.2 in kind**, the register's four rows with their executed counts, and the **`[x]`-discipline
   reading of §8.2**.
3. **The PBT gate's record:** the new layer at **4 rows**, caps `[48, 36, 30, 18]` (`Σ = 132`), the executed corpus
   pinned at the red stage, and the **4th budget witness's** green (`fn u5ise_layer_budget_discipline`,
   §5.4 item 6).
4. **No `docs/decisions.md` row** (§7.6) — and if a later pass broadens the unit to a **new diagnostic spelling**,
   a **retry**, a **CAS/`Store` method** or the **vehicle**, that row becomes owed **in that pass**.
5. **No ledger reconciliation** (§5.4 item 6), and **no sibling witness's cap vector or `caps.len()` touched**.
6. **The tracker's doc pass** (gate 8) carries §7.4's coordinate re-points and §7.5's unchanged status words
   (**including `U5-ADV-2`'s row word staying `OPEN`, with the narrowed `Q3 = ACCEPT (a)` answer named at
   `docs/specs/p2-gnosis-server.md:415`/`:4338`**).
7. **The battery's re-derivation is an APPEND, not an edit** (§7.3 item 3): the dated block that names this unit
   lands beside that file's executed-run record, and **the run record's own sentences and date stay byte-unchanged**
   (`docs/specs/p2-gnosis-server-live-pending-battery.md:494-499`, whose file discipline is additive).

---

## 13. UNVERIFIED items — disclosed, not hidden

1. **`open_store`/`StoreConfig`'s `src/lib.rs` coordinate.** This unit's brief cites `src/lib.rs:188-191` for
   `open_store`/`StoreConfig`. **Measured this pass: `:188-191` is the crate-root RE-EXPORT block; the definition
   is `pub fn open_store` at `src/store/durable.rs:1235`, and `StoreConfig`'s constructors are at
   `src/store/durable.rs:103` (`in_memory`), `:113` (`durable(path)`), `:124` (`with_provider_identity`).**
   §4.1 cites the **definition** coordinates and prints the re-export site as convenience. **Clause names are the
   anchors; the numbers are the conveniences.**
2. **The two `tests/` comment occurrences of `install_validated_cache`** (`tests/dd1_gate4_host_findings.rs:783`,
   `:2074`) were **not** read at their tails — M1's signature change is safe **if and only if** neither pins a
   parameter list (§9 item 2).
3. **Stage 3's §9 item 9 reach disclosures** carry forward: the battery's long rows and several `docs/specs/` cells
   exceed the per-line read window. **No claim in this file depends on an unread tail**; the two claims that come
   closest (§7.3 item 4, §7.4 item 3) rest on the **read** fragments and are marked for cell-by-cell re-reading in
   the landing pass.
4. **The `R-L3` (iii)/(v) post-edit wording** is not pinned by this file (§9 item 9) — only the facts and the sites.
5. **The `e05` replacement's exact body** is the TestWriter's to derive from §4; this file pins the **preconditions,
   the assertions and the failure shapes**, not the bytes.
6. **The round-2 items below marked *Refuted-as-worded* are refuted from this role's read-only wall, on the cited
   `file:line` evidence, and each carries the required change anyway where a change was owing.** No refutation in
   this file rests on a cell this pass could not read; where a claim was unreadable it is marked UNVERIFIED in
   §13 items 1–3 rather than refuted.
7. **`P-IM-50`'S ROW TAIL IS PAST THE PER-LINE READ CAP — DISCLOSED BY ROUND-3 CRITIQUE NOTE 17, and it is an
   INSTRUCTION TO THE LANDING PASS, not a defect.** §5.1's `P-IM-50` cell is a long single-physical line whose
   closing sentence (*"A cell satisfied by a mutation that never committed …"*) **was not read whole by the round-3
   reviewer** and is likewise only partially visible to this pass. **The landing pass MUST read that row WHOLE —
   the entire cell, including its closing sentence — BEFORE the executed-Σ literal of §5.4 item 7 is pinned from
   §5.1's table**, so the literal is reconciled against the row's true extent rather than against a truncated read.
   *(This is the same class of reach limit as §13 item 3; no clause of this file turns on the unread tail, but the
   executed-Σ pre-flight of §5.4 item 7 does.)*
8. **The `docs/specs/engine-transport-auth-spec.md:419` pin's staleness is recorded, not repaired (round-3
   validity NEW-2).** The cell pins `tests/blind_u6_vector_index_freshness_greens.rs:417` as the spawn site. **As
   measured this pass, `:417` in that file is inside the `AUTH_TOKENS` registry** (`static AUTH_TOKENS` at `:414`,
   its read/write fns at `:415-424`; the `AUTH_TOKENS` grep hits are in `tests/`, `src/` has none), **while the auth
   spec's cell `:419` still reads as the row-7 census entry** — i.e. the two artifacts have drifted apart.
   **Disposition: §9 item 10 and §10 item 6 record that this cell's pin HAS ALREADY SHIFTED and CANNOT be protected
   by this unit's insertion rule** (an append after the pre-landing `:1889` — now `:2356` — shifts nothing, but it cannot restore a coordinate that
   is already wrong). **The repair belongs to whichever pass owns that spec cell; this unit neither edits it nor
   claims it, and no cell of this unit asserts the auth spec's pin.** ***(PROOFREADER gate, 2026-09-27 — RE-MEASURED
   AND STILL UNREPAIRED: `static AUTH_TOKENS` stands at `tests/blind_u6_vector_index_freshness_greens.rs:414` with
   its read/write fns `:415-424`, so `:417` — the coordinate `docs/specs/engine-transport-auth-spec.md:419` still
   pins — resolves inside the token registry and **not** to `Spawned::start()` (which is `:488`). The disposition
   above holds unchanged: recorded, not repaired, because that spec cell is outside this unit's write scope.***)***
9. **`docs/specs/sse-response-surface.md`'s three newly-listed cells (rows 5–7 of §10 item 6's protected list) were
   read at the cited lines this pass** (`:354`, `:367`, `:1862-1863`, each measured above), **so they are VERIFIED
   as pins rather than assumed** — the only member of that list carrying a disclosed defect is
   `engine-transport-auth-spec.md:419` (item 8 above).

---

## 14. The round-1 finding disposition (this file's own record of the remand) — 29 rows over both legs

**Authority for the numbering:** `archive/reviews/2026-09-27-u5-install-seam-spec-gate-round1.md` — validity 1–13,
critique 1–15, **plus the register/arithmetic defect both legs raise** (the critique leg's closing arithmetic check)
= **29 rows**, of which the MUST-FIX class is **validity 1–6** and **critique 1–3**. Every row is dispositioned
here; **silence is not a disposition.**

### 14.1 The structural repair (the round's headline) and its five dependent rows

**The repair, in force:** §2.2(iii) now pins **verify-BEFORE-install** on the rebuild branch (mismatch ⇒ `Ok(None)`
**before** the `src/store/durable.rs:1526` install call (the pre-landing `:1483` is kept as this record's dated
spelling), keeps the same order on the load branch, and §2.2(iv) is
the new **store-side rule** with its three limbs. The rows it clears:

| round-1 row | disposition | where |
| --- | --- | --- |
| **critique 2** (MUST-FIX — "the rebuild branch's install precedes the verify") | **APPLIED** — the ordering is pinned, not recommended | §2.2(iii) marker; §2.2(iv); §2.4's two branch rows; `M2`/`M3` in §1.1; `P-TP-12` limb 3 |
| **critique 3** (MUST-FIX — the store-side rule "exists only inside `P-SM-14`'s prose, and no cell asserts it") | **APPLIED** — §2.2(iv) is the in-clause home, **and `A-1` clause 5 / `A-2` clause 5 assert it directly** with `A-3` clause 4 as the positive control; `P-IM-50`/`P-SM-14` carry the limb | §2.2(iv); §3.1; §3.2; §3.3; §5.1 |
| **critique 8** (SHOULD-FIX — §2.2(iii)'s "no state change" is false while the cache load runs after the swap) | **APPLIED** — with the verify first, `:1799-1801` (the pre-landing `:1750-1752`) is **never reached** on a discard, so the clause is true; the pre-revision reasoning is kept as the dated record | §2.2(iii)'s idempotence bullet; §2.4's cache row; §2.2(iv) limb 2 |
| **critique 1** (counter-implementation 1 — install-with-a-stale-stamp; 7 — a pre-installed fresh index left in place) | **EXCLUDED NOW** — the identity assertion is the exclusion; **counter-implementation 2 ("verify-only") stays caught by `A-3` clause 1** | §2.2(iv); §3.1 clause 5; §5.1's `P-IM-50` closing sentence |
| **validity 13** (NOTE — no clause pins the seam's red-stage return for the three discard cells) | **APPLIED** — the pre-fix observable `Ok(Some(..))` is printed in `A-1` clause 2 and `A-2` clause 2 | §3.1; §3.2 |

### 14.2 Validity leg — findings 1–13

| # | class | disposition | where |
| --- | --- | --- | --- |
| **1** | MUST-FIX | **APPLIED** — `set_engine_state(EngineState::Ready)` (`src/store/mod.rs:2795`) + `set_embedding_provider` (`:2816`) pinned as §3's two preconditions, with the reachability consequence stated (FS-8 class and the unreachable hits clause) and the `blind_u6_b07` precedent cited. *(critique 13 duplicates it; dispositioned once, in place.)* | §3 preamble; §3.1 clause 4; §3.2 clause 3; §4.1 clause 4; §4.4 |
| **2** | MUST-FIX | **APPLIED** — `A-5` is **RED**, its first failure (clause 4) and its pre-fix reading (`Loaded`, not `Rebuilt{M-4}`) are pinned; the expected class is `Rebuilt { M-4 }`; §10 item 1 and §11 carry the 3-RED/2-GREEN split | §3.5; §10 item 1; §11 |
| **3** | MUST-FIX | **APPLIED** — `P-IM-51` limb (c) is **STRUCK** and demoted to a non-executed argument; the load branch's absence of any behavioural witness is stated at the fixture | §5.1; §3.6; §8.1; §10 item 2; §11 |
| **4** | MUST-FIX | **APPLIED** — the delta binds **R-1/R-2 only**; R-3's inverse delta and R-4's `Arc::ptr_eq` + unmoved epoch are separate stated limbs | §5.1 `P-IM-50`; §3.7; §10 item 1 |
| **5** | MUST-FIX | **APPLIED** — the pin is the **seven-field** pin and `durability` is **outside** it; `tests/props_gnosis_server.rs:6340`'s `"in-memory"` is disclosed as the fixture's own reading, and the value on the Lane B boot is **derived** | §4.3 table + the second ⚠ block; §4.1 clause 5; §5.1 `P-IM-51` |
| **6** | MUST-FIX | **APPLIED** — the durable-and-restorable precondition (§4.1 clause 4) **and** the exact per-spawn `extra` env pairs (clause 5), with the strip site `:496-503` and the apply site `:506-508` named | §4.1 clauses 4–5; §4.2; §4.5; §10 items 3–4 |
| **7** | SHOULD-FIX | **APPLIED** — the spawned stub's required mode is **`k = 1` only**; `k = n` is stated as a **lib**-level axis (`n` = A-4's fixture's embeddable count) | §4.6; §3.4; §10 item 4 |
| **8** | SHOULD-FIX | **APPLIED** (and one sub-claim **refuted**) — the route (`update_document`'s graph replacement, `:3604-3635`), `base_revision`, `DocState::Draft` and document survival are pinned; **the gloss *"there is no `delete_document`"* is REFUTED AS WORDED** — it exists (`src/store/mod.rs:1420`, impl `:3761`) and is a **document**-level delete, which is precisely why it cannot drive the cell | §3.2's four pinned facts |
| **9** | SHOULD-FIX | **APPLIED** — §3.3's parameter clause pins query text, provider vector strategy, wiki scope, `topK` and the membership form; `A-2` and `B-4` cross-reference it | §3.3; §3.2 clause 4; §4.5 clause 2 |
| **10** | NOTE | **APPLIED** — `P-IM-50`'s scope is stated once, as the rebuild branch, with the struck load-branch limb removed from the row so the two spellings no longer disagree | §5.1; §3.6 item 1 |
| **11** | NOTE | **APPLIED** — the `1592` ledger's in-force home is pinned at `docs/specs/p2-gnosis-server.md:2897`, and the stale `p2:2818` convenience is named as such | §5.4 item 6 |
| **12** | NOTE | **APPLIED** — `U5-ADV-2`'s row word stays **`OPEN`**; the narrowed `Q3 = ACCEPT (a)` answer is named as living at `docs/specs/p2-gnosis-server.md:415`/`:4338`; the pre-revision `ACCEPTED` label is kept as the dated record | §7.5 + its caveat block; §12 item 6 |
| **13** | NOTE | **APPLIED** — see the structural table above | §3.1 clause 2; §3.2 clause 2 |

### 14.3 Critique leg — findings 1–15

| # | class | disposition | where |
| --- | --- | --- | --- |
| **1** | MUST-FIX | **APPLIED** — `A-5` named **RED** with the grounded mechanism and the pinned class `Rebuilt { M-4 }` | §3.5; §10 item 1; §11 |
| **2** | MUST-FIX | **APPLIED** — see §14.1 | §2.2(iii)/(iv) |
| **3** | MUST-FIX | **APPLIED** — see §14.1 | §2.2(iv); §3.1; §3.2; §5.1 |
| **4** | SHOULD-FIX | **APPLIED** — the runtime-order claim is **withdrawn** (different streams: stdout piped for the token, stderr to a file, `/engine/status` over HTTP) and the order pin is left where it works, source-text only | §4.2; §1.2 item 11 (unchanged); §10 item 3 |
| **5** | SHOULD-FIX | **PARTLY REFUTED, RULE APPLIED** — `is_available` reads **`r.status().is_success()`** (`src/bin/gnosis_server.rs:1091`) and never the body, so *"the probe reads the tags body"* is **REFUTED AS WORDED**; the required rule is pinned as **a 2xx `/api/tags` is mandatory**, with the non-2xx consequence (no provider ⇒ no `embed` ⇒ no marker) and the landed body copied as a fixture | §4.6; §4.2 |
| **6** | SHOULD-FIX | **APPLIED** — the "named by NO `docs/` artifact" claim is **corrected**, the four naming cells (five pinned ranges) are listed, and the **insert-after-the-last-pinned-coordinate rule** is pinned | §9 item 10; §10 item 6 |
| **7** | SHOULD-FIX | **APPLIED** — the battery re-derivation is a **dated append** naming this unit, with the executed-run record byte-unchanged | §7.3 item 3; §12 item 7 |
| **8** | SHOULD-FIX | **APPLIED** — see §14.1's row for critique 8 | §2.2(iii); §2.4 |
| **9** | NOTE | **APPLIED** — the delta clause is stated as a **non-vacuity precondition**, never as evidence of the derived epoch's binding | §3.1 clause 1; §3.2 clause 1; §3.7 |
| **10** | NOTE | **APPLIED** — `P-TP-12` limb 4 is admitted **with its free evasion disclosed** (public `Store::epoch`, `src/store/mod.rs:2377`), and §3.6 item 2 (via the fixture disclosure) states the load branch has **no** behavioural witness | §5.1 limb 4; §3.6 item 2 |
| **11** | NOTE | **APPLIED** — the `commit_seam` (`src/store/mod.rs:2542-2561`/`:2579-2582`) is **not admitted**, on three stated grounds, with the honest ranking (it is the stronger instrument for parking a committer; the mutating provider is the sufficient one) and the note that a later unit may admit it | §3.6, the first fixture-instrument disclosure |
| **12** | NOTE | **PARTLY REFUTED, READING KEPT** — *"`entries` private, so `tests/` can only build `VectorIndex::default()`"* is **REFUTED AS WORDED** (`pub struct VectorIndex` with `pub entries`, `src/store/mod.rs:903-911`; the landed witness `tests/blind_u6_vector_index_freshness_greens.rs:150-156`); the load-bearing consequence — the cells are read as **install-shape consequences** — is kept | §3.6, the second fixture-instrument disclosure |
| **13** | NOTE | **APPLIED** — merged with validity 1 | §3 preamble; §4.1 clause 4; §4.4 |
| **14** | NOTE | **APPLIED** — `P-IM-51`(c) is struck as an obligation with no driving mechanism, and the argument's home is named | §5.1; §3.6 item 1 |
| **15** | NOTE | **APPLIED** — `B-4` clause 2's parameters are pinned via §3.3's parameter clause | §4.5 clause 2; §3.3 |

### 14.4 The register / arithmetic defect (raised by BOTH legs)

| row | disposition | where |
| --- | --- | --- |
| **The §5.1 table carried 3 rows while six other clauses priced 4 with `P-TP-12` cap 18 (Σ 132)** | **APPLIED** — `P-TP-12` is **in the table** as the fourth row; §5.2, §5.4 items 6–7, §5.5, §10 item 5, §11, §12 item 3 and §5.1's own header all read **4 rows / `[48, 36, 30, 18]` / `Σ 132`**; a pre-flight reconciliation rule now gates the executed-Σ literal | §5.1 + its reconciliation marker; §5.2; §5.4 items 6–7; §5.5; §10 item 5; §11; §12 item 3 |

### 14.5 What both legs found sound — PRESERVED, listed so the round-2 edit can be audited against it

The invariant's **statement and scope** (§2, §2.1) — including the `lexical` exclusion and the build-is-not-an-
install-site clause; the **`Ok(None)` fourth cause** and the build's untouched three-valued contract (§2.3, §1.2
item 15); the **no-CAS posture** and the empty pre-bind residual window (§2.5); the **ten forbidden forms** (§6);
the **layer split** and the `[x]` discipline (§8); the **caps arithmetic** and the four-row layer (§5.2); the
**scope discipline** — no route, no configuration read, no §11 row, no new `Store` method, no second install site,
no retry, no new diagnostic spelling, no decision reopen, `U5-ADV-2` accepted, `P-9`/`U5-ADV-3`/`U5-ADV-5` not
discharged, the **vehicle withdrawn** (§1.2's sixteen non-goals); the **obligation set** (§7.1–§7.8); the
**zero-row dossier** vs the non-zero register (§5.5); and the **user-flow-audit non-trigger** (§5.6). **Nothing in
this list changed in round 2.**

*(Round-2 record ends. The file above it is the same artifact, revised in place per the round-1 findings; nothing a
finding quoted was deleted.)*

---

## 15. The round-3 finding disposition (round-4 convergence pass) — 9 SHOULD-FIX rows over both legs + the
actionable NOTEs

**Authority for the numbering:** the round-3 legs' findings as carried by this pass's brief — the validity leg's
`0 MUST-FIX, 1 SHOULD-FIX, 6 NOTE` and the critique leg's `0 MUST-FIX, 8 SHOULD-FIX, 9 NOTE`, **plus the critique's
re-run of the ten counter-implementations and its new constructions (a)–(e)**. **The round-3 validity SHOULD-FIX
row is NEW-1, which the critique leg raised in the same class as its own finding 6 (the insertion rule and its
missing protected cells); both are dispositioned once, here and in place.** **ZERO MUST-FIX in round 3: the
structural repair (verify-BEFORE-install, §2.2(iii)/(iv)) held against every counter-implementation and is NOT
re-opened by this pass** — the entries below that touch it (critique 8, NOTE 11) are wording and shape pins, not
re-orderings. **Every row is dispositioned; silence is not a disposition.**

### 15.1 The nine SHOULD-FIX rows

| round-3 row | disposition | where |
| --- | --- | --- |
| **critique 1** — §2.2(i)'s stated tolerance for a load-branch capture taken later than the M-2 read is unsound (the verify compares against the CARRIED value, never against the M-2 read) | **APPLIED** — the tolerance is **WITHDRAWN**; the carried value is **bound to the M-2 read itself and to no later read**, and the residual pre-bind window is re-grounded on §2.5 item 2 rather than on the verify | §2.2(i) |
| **critique 2** — the `EmbeddingCache::load_entries` limb has no instrument at its declared layer (RCA-12): the cache is private, `entries()` is `pub(crate)`, and the loaded entries are the store's own | **APPLIED — DEMOTED, not instrumented.** The limb is a **NON-EXECUTED ARGUMENT** exactly as `P-IM-51`(c) was struck; the warm-cache proxy through `embed_text`/`cache_get` is named and **declined** (it is a query-leg route measuring a different layer); `P-SM-14` and §2.4's cache row carry the demotion, and the executed half (`swap_snapshot` identity) is untouched | §2.2(iv) limb 2; §2.4; §5.1 `P-SM-14`; §8.1 |
| **critique 3** — `A-2`'s query scope pinned two contradictory ways ("UNSCOPED" vs §3.3's seeded `WikiId`) | **APPLIED** — the scope is pinned to **the seeded document's own `WikiId`**; the unscoped reading is **DROPPED**, and the scope-vs-deletion-LEVEL distinction is what the paragraph now pins | §3.2 |
| **critique 4** — `A-3`'s provider identity and clause order unpinned; a mutating store provider makes the query itself commit and reddens clause 4's `UNCHANGED` reading | **APPLIED** — `A-3`'s store provider is **BENIGN (non-committing)**; the epoch pair is read **ACROSS the seam call, before the query**, which now runs LAST as an observational clause | §3 preamble clause 2; §3.3 |
| **critique 5 / validity NEW-1** — §10 item 6's insertion rule is unsatisfiable and self-contradictory, and its protected list omits the live `docs/` pins above `:657` | **APPLIED** — the rule is **"append after the file's last line (the pre-landing `:1889`; the landed last line is **`:2356`**, and the append was made there — PROOFREADER gate, 2026-09-27) — never mid-file"**, with the impossibility of the old branches grounded; the protected list grows from five cells to **eight** (adding `sse-response-surface.md:354`, `:367`, `:1862-1863`) | §10 item 6; §9 item 10; §13 item 9 |
| **critique 6** — Lane B's four cells' expected today-status is unpinned (a red B cell is indistinguishable from a fixture failure) | **APPLIED** — §11 gains a **Lane B today-status row: `B-1`…`B-4` all GREEN at the red stage**, with §4.1 clause 2's self-check named as the fixture-failure discriminator; §10 item 3 repeats it | §11; §10 item 3 |
| **critique 7 / validity NEW-3** — §7.8's zero-match measurement cannot reproduce (the measuring file carries all four ids) | **APPLIED** — restated as **"no artifact other than this file defines them"**, with the **self-match named** and the pre-revision spelling kept as its dated record | §7.8 |
| **critique 8** — `P-TP-12` limb 3's shape pin over-constrains (same-function-body) and rests on an unstated anchor (two identically-spelled install calls) | **APPLIED** — a **directly-called predicate helper is admitted**, and the per-branch pairing's **resolution rule is the `if let Some(vectors) = built.as_ref()` anchor at `src/store/durable.rs:1507`** (the pre-landing `:1473` is kept as the dated record) | §5.1 `P-TP-12` limb 3 |
| **validity NEW-1 / critique NOTE 12** — §1.1 B's two harness cross-references point at the wrong clauses (§7.3/§7.4) | **APPLIED** — re-pointed to **§4.6 `:769-787`** and **§10 item 4 `:1203-1207`**, with the superseded spelling kept as the dated record | §1.1 B |

### 15.2 The actionable NOTEs (each a one-line clause, each applied in place)

| round-3 row | disposition | where |
| --- | --- | --- |
| **critique NOTE 9** — `P-SM-14`'s `store.epoch_at_install` is not an observable | **APPLIED** — the instrument is **named**: the seam-verified epoch vs the installed stamp read as `snapshot().epoch`, plus the public `vector_index_is_fresh` (`src/store/mod.rs:951-953`) for the legitimately-stale preserved case; no `epoch_at_install()` accessor exists or is added | §5.1 `P-SM-14` |
| **critique NOTE 10** — §4.1 clause 5's M-3/model reasoning is false on the pinned fixture (absent cache ⇒ `NotFound` ⇒ M-4 returns before the M-3 term) | **APPLIED** — the identity pair is **hygiene**, the M-3 reason is **dropped as the load-bearing ground**, with `:1321-1327` vs `:1369-1371` cited | §4.1 clause 5 + its spawn-1 row |
| **critique NOTE 11** — §2.2(iv) limb 3's *"moved epoch"* and *"stale index"* are opposites | **APPLIED** — the blessed relationship is pinned (preserved index older than the current epoch) **and the blessed state never reads fresh**; the "reads fresh" state is explicitly NOT blessed | §2.2(iv) limb 3 |
| **critique NOTE 13** — §1.1 B's `#[ignore]` range includes `#[tokio::test]` | **APPLIED** — pinned to **`:1870-1872`** (attribute), with `:1869` named as `#[tokio::test]` and `:1866` as prose | §1.1 B |
| **critique NOTE 14** — §3.3's hits list includes `A-1` clause 4, which asserts the FS-14 refusal and produces no hits | **APPLIED** — dropped from the list (list not renamed) | §3.3 |
| **critique NOTE 15** — *"the load branch has NO behavioural witness at all"* is false corpus-wide | **APPLIED** — **qualified to the discard/ordering**, naming `tests/dd1_gate4_host_findings.rs:833-839` and `tests/props_dd1.rs:3574-3612` | §3.6; §10 item 2; §11 |
| **critique NOTE 16** — `A-1`'s corpus precondition is stated only as an aside in §3.3's `topK` row | **APPLIED** — stated as an **`A-1` precondition** in §3.1 (≥ 1 embeddable node, else the injected mutation cannot fire and the post-fix cell is un-GREEN-able), with the `topK` row now cross-referencing it | §3.1; §3.3 |
| **validity NEW-6 / critique NOTE 6** — §3.2 clause 5 conflates a fixture pre-install with the seam installing a discarded build | **APPLIED** — reworded to *"a pre-installed snapshot OVERWRITTEN BY THE DISCARDED BUILD"*, with §2.2(iv) limb 3's preserved-prior-state blessing kept | §3.2 clause 5 |
| **validity NEW-5** — §3.1 clause 1's committed-mutation vehicle is unnamed | **APPLIED** — the admissible call is named (`create_wiki`, the landed precedent `blind_u6_vector_index_freshness_greens.rs:1828-1835`), and a **corpus-unchanged mutation still moves the epoch** is stated | §3.1 clause 1 |
| **validity NEW-4** — §1.2 item 2's first configuration-read coordinate is inside the `use` block | **APPLIED** — re-pointed to **`:66`** (`parse_port`'s `std::env::args()`) | §1.2 item 2 |
| **validity NEW-7** — §7.4 item 1's mis-alignment is pointed the wrong way | **APPLIED** — it now reads *"belongs on `U5-ADV-1`'s row (it stands on `U5-ADV-4`)"*, matching the stage-3 words it quotes | §7.4 item 1 |
| **validity NEW-2** — §9 item 10's `engine-transport-auth-spec.md:419` pin (`:417`) is itself stale | **APPLIED** — the staleness is **recorded in place**: that cell's pin has already shifted and cannot be protected (the `AUTH_TOKENS` registry now stands at `:412-421`), and §10 item 6 lists it as complete-but-unprotectable | §9 item 10; §10 item 6; §13 item 8 |
| **critique NOTE 17 (disclosure)** — `P-IM-50`'s row tail is past the reviewer's per-line read cap | **APPLIED** — §13 states that the row's closing sentence is to be **read whole by the landing pass BEFORE the executed-Σ literal is pinned** from §5.1's table | §13 item 7 |

### 15.3 What round 3 found sound — PRESERVED, listed so this pass can be audited against it

**The structural repair itself** (§2.2(iii)/(iv) verify-BEFORE-install, the three-limb store-side rule, the
`Ok(None)` fourth cause, and the cells that assert the rule — `A-1` clause 5, `A-2` clause 5, `A-3` clause 4): the
critique leg's re-run of the **ten counter-implementations** reddened every one of them against this repair, and
**no row of this pass re-opens it.** Also untouched: the invariant's **statement and scope** (§2, §2.1, including
the `lexical` exclusion and the build-is-not-an-install-site clause); the **`Ok(None)` value-sharing** and the
build's three-valued contract (§2.3, §1.2 item 15); the **no-CAS posture** and the **empty pre-bind window**
(§2.5, whose item 2 is now also the load-branch tolerance's ground); the **ten forbidden forms** (§6); the
**layer split** and the `[x]` discipline (§8); the **caps** `[48, 36, 30, 18]` **Σ 132** and the four-row layer
(§5.2); the **scope discipline** (§1.2's sixteen non-goals — no route, no configuration read, no §11 row, no new
`Store` method, no second install site, no retry, no new diagnostic spelling, no decision reopen, the vehicle
withdrawn); the **obligation set** (§7.1–§7.8); the **zero-row dossier** vs the non-zero register (§5.5); and the
**user-flow-audit non-trigger** (§5.6). **Nothing in this list changed in round 4.**

*(Round-3 record ends. The file above it is the same artifact, revised in place per the round-3 findings; nothing a
finding quoted was deleted, and no section was restructured.)*

*(Record ends. Authored by `role_spec_writer` as the spec gate's artifact for `U5-INSTALL-SEAM-EPOCH`, then
**REVISED IN PLACE (2026-09-27, round 2)** against the round-1 findings (§14 is that pass's disposition record),
then **REVISED IN PLACE (2026-09-27, ROUND 4 — the convergence pass)** against the round-3 findings (§15 is the new
disposition record: nine SHOULD-FIX rows, the actionable NOTEs, and **zero MUST-FIX — the structural repair is not
re-opened**). This file remains each pass's only write: **no `src/`, `tests/`, tracker, battery, `Cargo.toml` or
`docs/specs/` byte other than this file was edited, and no `cargo` command was run.** The unit's code is **NOT
AUTHORIZED**.)*

---

*(**PROOFREADER PASS RECORD (gate 7), 2026-09-27 — the post-greens documentation audit of `U5-INSTALL-SEAM-EPOCH`,
landed before the doc-review gate (gate 8). This block is ADDITIVE and decides no rule, no pin and no cell; it
records what this pass re-derived and what it found.***

**1. What this pass did.** Every `file:line` citation in §1.1, §2.1–§2.5, §3.1–§3.7, §4.1–§4.6, §5.1–§5.5, §7.1–§7.8,
§9–§11, §12, §13 and §15 was re-derived against the landed tree (`src/store/durable.rs` **1803** lines, `src/store/mod.rs`
**8205**, `src/bin/gnosis_server.rs` **1296**, `tests/blind_u6_vector_index_freshness_greens.rs` **2356**,
`tests/props_u5_install_seam.rs` **3293**, `tests/props_gnosis_server.rs` **11391**,
`tests/dd1_gate4_host_findings.rs` **2112**), and every census figure §11 prints was re-measured. Where a coordinate
had moved, the landed value was substituted **in place** with a dated PROOFREADER marker naming the superseded
spelling as the record (this file's house rule: supersede, never delete). **No rule, pin, cap, seed, tag, register
row, cell, expectation or verdict changed meaning; the clause names are the anchors and the numbers are the
conveniences (§13 item 1's own rule).**

**2. The coordinate drift, stated once.** The M1–M5 landing inserted lines **above** the seam it edits (M4's `Ready`
epoch term, M1's signature parameter, the load branch's capture comment and verify, the rebuild branch's
`derived_epoch` binding and verify), so every citation that pointed **into or below** the seam moved, while
everything above `:1296` and the bin's boot region stayed put. The landed readings this file now prints:
`ValidatedCache` `:1296-1310` (`Ready` `:1305-1309`); the M-2 read `:1372` and comparison `:1373`; the `Ready`
construction `:1395-1399`; `load_derived_artifacts`'s match `:1429-1433`; the four-valued doc comment `:1450-1464`;
`compose_boot_indexes` `:1465-1528`; the load branch `:1476-1494` (verify `:1486-1488`, install `:1492`, return
`:1493`); the rebuild branch `:1505-1527` (build `:1506`, arm `:1507-1527`, verify `:1513-1515`, install `:1526`);
`install_validated_cache` `:1789-1802` (the `derived_epoch: u64` parameter `:1793`, the stamp `:1797`, the single
`.swap_snapshot(` `:1798`, `load_entries` `:1799-1801`). `src/store/mod.rs`'s own coordinates (`vector_index_is_fresh`
`:951-953`, `epoch()` `:2377-2379`, `swap_snapshot` `:2789-2791`, `embedding_cache` `:2128`, `entries()`
`pub(crate)` `:1002`, `cache_get`/`cache_put` `:2843-2854`, `embed_text` `:6941-6951`, the four consultation sites
`:6082`/`:6178-6181`/`:7015-7018`/`:7102`, the build `:7942-7987`) were **unmoved by this unit and verified**. The
bin's (`:66`, `:1031-1032`, `:1047`, `:1102`, `:1123`, `:1130`, `:1181-1183`, `:1189-1191`, `:1199-1203`,
`:1209-1213`, `:1227`, `:1236`, `:1238-1240`, `:1263`) were likewise verified. In
`tests/blind_u6_vector_index_freshness_greens.rs`, the pre-landing `e05` range `:1858-1888` is now the landed
`:1858-1964` and the append point `:1889` is now `:2356`; the protected list's coordinates (`:480-533`, `:496-503`,
`:512`, `:610-657`, `:654`, `:1480-1634`, `:1510-1522`, the `Stub::start` call sites `:1707`/`:1748`/`:1810`) were
re-measured **unmoved**, which is the evidence that §10 item 6's insertion rule was obeyed.

**3. The census figures §11 prints — re-measured, all holding.** `src/` files moved **1** (five edits);
`.swap_snapshot(` per file **`durable.rs` 1 / bin 1 / eval 1 / `src/store/mod.rs` 0** (with
`tests/dd1_gate4_host_findings.rs:2088-2110`'s four assertions verified verbatim); routes **0 changed / 0 added** (the
`fn router` still declares **18** `.route(` calls over the **21**-row `route_bijection()`); configuration reads **5**
(four `std::env::var(` reads at the bin's `:1031`/`:1032`/`:1047`/`:1102` plus `parse_port`'s `std::env::args()` at
`:66`); `StoreError` variants **22** and §11 rows **22**; `tests/` cells amended **1** (+ the appended `e05b` cell and
the appended harness — §1.1 B's marker); the register **4 rows**, caps `[48, 36, 30, 18]` **Σ 132 ≤ 400**, executed
`[19, 4, 4, 4]` **Σ 31** (both re-read off `tests/props_u5_install_seam.rs:205-232` and its row table);
`#[ignore]` attributes surviving in `tests/` **0**; the two-lane cells **5 Lane A + 4 Lane B + one source-text row**.

**4. The three findings this pass hands to the supervisor (not fixed here, with the reason).** **(a)** the false
in-memory-boot-store premise this unit's §7.3 item 5 says must be re-derived at **six** battery sites is still live at
five of them (`p2-gnosis-server-live-pending-battery.md:127`, `:132`, `:150-151`, `:214`, `:264`, `:396`); only
`:564`'s is corrected, inside the appended UN-PARK block. This pass did not edit the battery: the file's own
discipline is **append-only** for the executed-run record, and the six sites are the landing pass's named
obligation. **(b)** `docs/specs/durable-store-spec.md`'s §3.1 `compose_boot_indexes` row still carries the
**pre-landing** signature pin (*"no `Option` wrapper on either term"*), and its `P-IM-25` row lacked §7.2 item 3's
clarifying clause — the latter is **APPLIED by this pass** (a dated rider beside the superseded sentence), the former
is **NOT** (see §7.1's discharge audit). **(c)** `docs/specs/p2-gnosis-server.md:4013` and `:4572` still carry
`open_store(&config)` as `src/bin/gnosis_server.rs:893` and *"the landed bin boots an empty in-memory store
(`Store::new()`)"*; the in-force coordinates for the boot region are `:1123`/`:1130`/`:1181-1183`/`:1189-1191`/
`:1209-1213`/`:1227`, and the same re-measurement is now ridered into `durable-store-spec.md`.

**5. What this pass did NOT touch.** No `src/` or `tests/` byte (this role is read-only there); no other unit's rule,
pin or register row; and no `cargo` command was run — the suite/`fmt`/`clippy` figures this pass re-uses are the
gate-5 and gate-6 reports' measured readings, and the code-side figures are this pass's own read/grep measurements.**)*
