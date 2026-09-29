# `AG-UG-1` — GATE 6: LIVE battery over the staged guide set (report, 2026-09-28)

- **Role:** live-scenario runner (gate 6). **Date:** 2026-09-28.
- **Layer verified (RCA-12):** **assembled renderer + live app/engine** — the app was launched and
  driven through its own MCP surface and the Chromium DevTools Protocol, with the prebuilt Gnosis
  engine running beside it. **Never the envelope layer.** A live PASS is **ADDITIVE**: it retires no
  `source-verified` row and makes no whole-set app-green claim.
- **Why this battery ran rather than parking:** the app **does** launch in this session. Verified:
  `DISPLAY=:0`, `/dev/shm` writable, Electron present, `dist/main/main.cjs` prebuilt, and a launch
  produced `[provident-mcp] http transport ready on http://127.0.0.1:3787/mcp` ·
  `[provident-main] renderer ready — MCP backend armed`. The parked-by-default failure mode
  (RCA-11) therefore did **not** apply.

## What was driven

- **Launch (battery-run):** `cd <astrographer> && ./node_modules/.bin/electron . --no-sandbox
  --disable-dev-shm-usage --remote-debugging-port=9222 --user-data-dir=…/Gnosis/archive/live-probe/ud-fresh`
  — scratch user-data under this workspace; the Astrographer tree was **never modified**.
- **Engine:** the prebuilt `target/debug/gnosis-server` of **this** repository, on `:8080`, printing
  its per-boot `gnosis-server: transport token: …` line.
- **Drivers:** the app's MCP JSON-RPC endpoint (`POST http://127.0.0.1:3787/mcp`, `provident.*` tools
  incl. `get_rendered_html` / `list_targets` / `get_node_state` / `focus` / `dispatch`) and CDP on the
  same renderer (DOM reads, `elementFromPoint` hit-tests, sampled pixels of compositor screenshots).

## Coverage over the 43 `live-unverified` evidence rows

| Verdict | Count | Representative evidence |
| --- | --- | --- |
| **PASS** | **24** | `-webkit-app-region: drag`; `enabledPanes:["doc-nav","search"]` with exactly two pane frames; the tab strip's `landing` tab; the painted `Settings` button; the modal's open/`Esc`/scrim close semantics and its `grid-template-areas`; `▾/▸ Documents` collapse; `RAG stores main — default: yes — persistence: provident-rag.json — corpus: (project root) — status: …`; the advanced-search fieldset + label flip to `Hide advanced search`; `Open in a tab` → a new active `Search: search-2` tab; a garbage store file → fresh-looking app with `(no documents)` + `status: failed-corrupt`, file untouched; a garbage registry → one `main` store, `status: loaded`; `token: (none) · enabled: [read, dispatch, code] · journal: ∞`; `corrupt: false · quarantined: [] · loaded: []`; the rename confirmation + `Confirm`/`Cancel` **⟨RECONCILED 2026-09-28 — the ledger's row count is unchanged by the extension below; the twenty-fifth PASS row this pass adds to the lists is `C10-085` (the modal's rendered open/`Esc`/scrim behaviour), and `C08-008` moves into the PASS list from the NOT-DRIVABLE list, where its id had been carried twice (`K-11`).⟩** |
| **FAIL** | **5** | `C01-025` fresh landing paints `Available wikis` + `main` (never `Getting started`/`No documents yet.`); `C02-045` all four `.gutter[data-zone]` are `display:none`/`0×0` and unhittable, no resize cursor anywhere; `C08-011` `Refresh engine status` **does** re-probe (`State: Unavailable · Version 0.1.0 · store up/graph up/lexical up/vector down/embedding down/reranker down · lastError: null`, then placeholder again after the engine was killed); `C10-042` the Debug panel paints raw source text instead of its census line; `C10-069` the loopback-token gate did **not** reject `tools/call` with **no** token or a **wrong** token. (Page `03`'s four `FAIL (F-7)` cells are the one finding annotating dependent rows — `C03-004` is this list's row, its three dependent rows carry the same finding.) **⟨RECONCILED 2026-09-28 — the list's count above is the coverage table's reading; the row-level ledger below carries the three dependent rows too, so its FAIL total is 8.⟩** |
| **NOT-DRIVABLE** | **14** | the OS-owned import dialogs (no `xdotool`/`wmctrl`; CDP cannot see native dialogs); no result/link fixtures for the search/hover rows; no document could be opened (a rendered `data-document-id` row did not open on a real click); the engine `Ready`/409 states; the tab strip's own painting; the token input's substituted value read only with no token set; census arithmetic rows. **⟨RECONCILED 2026-09-28 — the row-level ledger below lists the rows this pass places in this verdict: 17 not-drivable `live-unverified` rows plus the two `source-verified` rows `C05-041` and `C04-027` that the pages carry as `not driven`, i.e. 19 rows the ledger records as not-drivable. The `14` in this cell is the coverage table's own arithmetic, left visible.⟩** |
| **no ledger verdict — the page reads `n/a`** | **11** | rows the battery's ledger carries no verdict for: pure source or census-arithmetic readings, and the page-created row `C05-044` (the management controls over a corrupt registry) — recorded `n/a` per the gate-5 ruling `K-10`: a page-created row with no ledger row is never minted into the battery's counts, and its own live observation is carried in page `05`'s prose ⟨AMENDED 2026-09-28 — gate-7 proofread pass: this cell read **7** while the ledger's own note below and the arithmetic `54 − 43` both give **11**; the count is corrected here to the ledger's own reading. Ten of the eleven read `n/a` on their pages; the eleventh, page `05`'s `C05-041`, reads `not driven (<row id>)`, so the page cell and this table's arithmetic disagree on that one row — recorded in `README.md`'s inventory for the supervisor's ruling, not re-minted here.⟩ **⟨RECONCILED 2026-09-28 — the ruling has been given and applied: the ledger was extended so that all eleven rows carry a verdict (see the appendix's reconciliation), and `C05-041` is now a ledger row (NOT-DRIVABLE), so this cell's `11` is the count of rows that *were* silent, not a count that remains.⟩** |

**The two lists below are the authoritative row-level ledger (`⟨AMENDED 2026-09-28 — gate-5
bookkeeping rulings⟩`, `K-11`), and this pass made the coverage table above and this appendix agree
row by row.** They are stated so the arithmetic closes against the lists themselves:
**24 PASS + 5 FAIL + 14 NOT-DRIVABLE = 43 ledger rows**, and the eleven rows the ledger does **not**
carry — the page-created and census-arithmetic ones, `C05-044` among them — read `n/a` on their page
(`R-3`). Where a page's prose or the coverage table had disagreed with these lists, the disagreement
was corrected in the final bookkeeping pass and the superseded figure stays visible in the page's own
note line. A page may not mint a verdict for a row these lists do not carry.
**⟨RECONCILED 2026-09-28 — the row-level ledger is extended, and its own totals equal its rows.⟩**
The supervisor's ruling (`R-3`, as applied to `K-11`/`K-16`): every row any page gives a verdict is
listed here, and the ledger's own totals equal its rows. The arithmetic, stated explicitly:
**43 rows carried + 11 rows the ledger was silent about = 54 rows**, which is exactly the number of
`live-unverified` rows the eleven pages' `status` columns carry (`24 + 5 + 14 = 43`, and
`43 + 11 = 54`). Measured over those 54 rows, the pages' own verdict cells read **24 PASS · 8 FAIL ·
17 NOT-DRIVABLE · 3 `n/a`** — **24 + 8 + 17 + 3 = 52** `live-unverified` rows with a verdict, and the
remaining **2** of the 54 are `live-unverified` rows the pages leave at `n/a` without a verdict count
(`C10-053` is the one such row, its cell `n/a` on page `10`). The ledger's own lists carry, beside
those 52, **two rows whose page `status` is `source-verified` and which the pages also give a verdict**:
`C01-026` (`PASS`) and `C05-041` (`not driven`) — so **52 + 2 = 54 verdict rows**, and the ledger's
verdict totals are **25 PASS · 8 FAIL · 18 NOT-DRIVABLE · 3 `n/a` = 54** (25 = 24 `live-unverified` +
`C01-026`; 18 = 17 `live-unverified` + `C05-041`). `C10-053`, which the earlier PASS list carried with
no page verdict to support it, is **withdrawn from the lists** and reads `n/a` (its superseded PASS
instance stays visible below). The eleven rows that had no ledger verdict are placed in the lists
below:
`C03-005`, `C03-006`, `C03-031` → FAIL (the three dependents of finding `F-7`, which the coverage
table's own FAIL paragraph names as page `03`'s four `FAIL (F-7)` cells); `C10-085` → PASS (the modal's
rendered open/`Esc`/scrim behaviour, the reading the coverage table's representative PASS evidence for
the modal describes, and the `PASS` page `10` already carries); `C05-041`, `C00-022`, `C00-023`,
`C07-024`, `C07-033`, `C07-037`, `C07-047` → NOT-DRIVABLE; and `C05-044` → **`n/a`**, its page note
saying why (a page-created row this ledger carries no verdict for at all, so under `R-3` the page mints
none). The double-count the record itself flagged (`K-11`) is closed here: `C08-008` is carried by the
PASS list — which states a row's **verdict**, and the coverage table's own PASS evidence for page `08`
names that row — and its second instance in the NOT-DRIVABLE list is marked below as the duplicate it
is rather than counted again; page `08`'s cells now follow the PASS list (`C08-008` `PASS`,
`C08-006` `n/a`). One cell this ledger does **not** carry is left where the page prints it and is
counted nowhere here: page `07`'s `C07-046` carries a `PASS` cell on a `source-verified` row (the
boot-time status read) and the coverage table's PASS list does not name it, so it is **outside this
ledger's verdict rows** and is recorded on that page as a source-verified cell the ledger is silent
about — which is why the set's PASS *cells* (26) and this ledger's PASS *rows* (25) are different
measures, both stated where they are printed (`R-3`, `AC-51`). The `C10-053` and `C07-046` items are
carried forward as recorded, not re-argued: the first is withdrawn from the lists for want of a page
verdict, the second is a page cell the ledger does not attribute. Nothing else is re-argued and no
finding is softened: the findings (`F-1`…`F-10`) and the live observations are exactly as this report
first recorded them.


## Findings

- **`F-1` (page, `01`)** the fresh-landing strings are wrong: the landing branches on whether a store
  exists and the implicit registry always supplies one.
- **`F-2` (page, `01`+`02` prose)** the `+` control does **not** open a tab while a store is focused
  (hit-tested real click; the new-tab path is a no-op branch).
- **`F-3` (page + app, `02`)** resizing is **unreachable** in the assembled app: the gesture selector
  matches only four `display:none` elements.
- **`F-4` (page, `01` vs `04`)** a fresh store reads `failed-missing` while `01` called it "not an
  error".
- **`F-5` (page, `08`)** the "no re-probe" claim is contradicted by live observation.
- **`F-6` (page + app, `07`)** enabling the `gnosis` permission group opened the app's MCP gate for
  `gnosis.*` (a tool went `not found` → callable) while the engine **panes still painted** "…the
  gnosis group is not enabled".
- **`F-7` (app, qualified; page consequence in `03`)** a rendered `data-document-id` row did not open
  the document on a real click.
- **`F-8` (app, `10`)** `secure-panels.ts` pushes the **function** `this.debugText` as `content`, so
  the Debug panel paints source text to the user.
- **`F-9` (app, `10`)** the MCP loopback-token gate did not enforce: a `tools/call` returned HTTP 200
  with no token and with a wrong token.
- **`F-10` (cross-repository)** the shell builds both engine proxies with **no** bearer token while
  this repository's engine requires its per-boot transport token — a token-protected engine is
  unreachable from the shell. (This repository's `docs/HANDOFF.md` already records the shell-side
  adoption as **owed upstream**; dossier row `A-6`.)

## Shutdown and what this battery does NOT prove

- **Shutdown verified.** The battery's Electron process and `gnosis-server` were both terminated;
  ports `3787`, `8080`, `9222`–`9225` answered no connection afterwards. No process of the battery's
  remained.
- **Not proven:** native chrome (the title-bar overlay half of `C01-024`; `import -window root` fails
  on this host — only the drag region was verified); the native `View → Panes` submenu order and
  `File → Import…` (the same toggles were exercised through the Settings pane); a real corpus import;
  multi-store rename/confirm outcomes; the engine's `Ready` and 409 paths. Visual PASSes rest on
  rendered-box measurements, `elementFromPoint` hit-tests and sampled screenshot pixels — not human
  vision.
- Scratch artifacts (gitignored): `archive/live-probe/` (`cdp.mjs`, `drive.py`, `rendered_html.txt`,
  screenshots, run logs, `ud-*` user-data dirs).

## Appendix — the ROW-LEVEL ledger (every `live-unverified` evidence row, by verdict)

Filed 2026-09-28 by the supervisor from the runner's coverage table, so that a later pass can apply
the live evidence per row (the first fix pass could not recover these ids from any file — a filing gap,
now closed).

**PASS (25 rows):** `C01-024` · `C01-026` · `C01-027` · `C01-028` · `C01-029` · `C01-030` · `C02-042` ·
`C02-043` · `C02-044` · `C02-046` · `C03-032` · `C03-033` · `C04-028` · `C05-042` · `C05-043` ·
`C06-008` · `C06-047` · `C08-008` · `C09-029` · `C10-011` · `C10-044` · `C10-048` · `C10-054` ·
`C10-056` · `C10-085`. **⟨AMENDED 2026-09-28 — gate-5 bookkeeping rulings⟩** this list is the ledger's
own record for which **row** got which verdict (`R-3`). The rows this pass moved are recorded here:
`C02-047` — carried in the NOT-DRIVABLE list below in the earlier appendix, and **not** also a PASS
(the double-count `K-11` recorded) — and `C02-045`, which was wrongly carried in this list and is a
**FAIL** (`F-3`) on page `02`, matching the coverage table's own FAIL row for it.
**⟨RECONCILED 2026-09-28 — the ledger extended (`K-11`, `K-16`); superseded figures stay visible.⟩**
Two ids are added, and the list's own count is restated with them: **25** PASS rows. The list formerly
carried `C10-053` — which no page gives a verdict to and which the coverage table's own PASS list does
**not** name (page `10`'s `C10-053` cell reads `n/a`) — so `C10-053` is **withdrawn from this list**
and its row is read `n/a` on page `10` after all, the superseded PASS instance staying visible here. The
two additions are **`C10-085`** (the modal's rendered `is-open`/`is-closed` swap with `Esc` and the scrim
— the row the coverage table's representative PASS evidence for the modal describes, and the `PASS` cell
page `10` already prints; its own instance in the NOT-DRIVABLE list below was the `K-11` double-count,
now removed) and **`C08-008`** (the `lastError:` line — the row the coverage table's PASS evidence for
page `08` names as `State: Unavailable` was read live, and the row page `08`'s cells now carry as its
`PASS`; its own instance in the NOT-DRIVABLE list below is the same `K-11` duplicate, now removed, and
`C08-006` — the state line — reads `n/a` under the `K-12` ruling). So the list reads 25 rows, and
**24 (the coverage table's arithmetic) + `C10-085` = 25**. `C01-026` is carried with its page's
`source-verified` status and a `PASS` cell, as page `01` prints it.

**FAIL (8 rows):** `C01-025` (fresh-landing strings) · `C02-045` (gutters `display:none`; resize
unreachable, finding `F-3`) · `C08-011` (`Refresh engine status` does re-probe) · `C10-042` (Debug
panel paints raw source text, `F-8`) · `C10-069` (the loopback-token gate did not reject a
missing/wrong token, `F-9`). **Page `03`'s four `FAIL` cells** — `C03-004`, `C03-005`, `C03-006` and
`C03-031` — are the one finding `F-7` annotating dependent rows (§5.3(8)); the ledger's row verdict
for `C03-004` is carried on the page as a `FAIL (F-7)` cell together with its three dependent rows,
which is why a page's `FAIL` **cells** and this list's **row** verdicts are different measures and
both are stated where they are printed.
**⟨RECONCILED 2026-09-28 — the three dependent rows are added to the list.⟩** The list formerly carried
the five rows above and the paragraph explained that `C03-004`'s three dependents were carried as
page **cells** only; under `R-3` as ruled (every row a page gives a verdict is listed), the three
dependent rows are **added to this list**: **`C03-005`** · **`C03-006`** · **`C03-031`** (the surface's
handler set, the write path behind it, and the surface's own handler inventory — page `03` prints all
three as `FAIL (F-7)` cells and the coverage table's own FAIL paragraph names them as page `03`'s four
`FAIL (F-7)` cells). The list therefore reads **8** FAIL rows, and **5 + 3 = 8**; `C03-004` is
unchanged, and no finding is added — `F-7` remains one finding annotating four rows.

**NOT-DRIVABLE (18 rows):** `C00-022` · `C00-023` (census arithmetic) · `C02-047` (the tab strip as
painted) · `C02-048` (drag-to-zone gesture) · `C03-034` (the surface's live DOM and the write it
triggers) · `C03-035` (the representation repaint) · `C03-036` (the commit warning) · `C03-037` (the
shared-node strip) — the last four because no document could be opened (finding `F-7`) · `C04-026` ·
`C04-027` (OS-owned native dialogs) · `C05-041` (the store listing's own read-only-ness — a
`source-verified` row whose live surface exists but was not exercised) · `C06-026` · `C06-037` (no
results, no links to hover) · `C07-024` · `C07-033` · `C07-037` · `C07-047` (the engine's own
`Ready`/409/`lastError` states and the day-one status arm — page `07`'s four not-driven rows) ·
`C08-015` (a failed query's empty state) · `C08-016` (the 409 round trip) · `C10-086` (the token
input's substituted value, read live only with no token set). That is the list of **eighteen**, and
the pages carry each of them as their own `not driven (<row id>)` cell — **seventeen** of them
`live-unverified` rows and one (`C05-041`) a `source-verified` row the page also gives that verdict.
**⟨RECONCILED 2026-09-28 — the list is extended and its double-count removed.⟩**
The superseded state stays visible: this list formerly carried **fourteen** ids in the earlier
appendix and **sixteen** in the amended one (the earlier list's own count of `14` never equalled its
own ids, which is the arithmetic defect this pass closes), and it carried `C08-008` — which the PASS
list carries as a **verdict**, so that instance is the `K-11` duplicate and is **withdrawn** here, its
superseded instance remaining visible in the paragraph above. The rows **added** are `C05-041` (the
coverage table's own NOT-DRIVABLE paragraph already names it), `C00-022`, `C00-023`, `C07-024`,
`C07-033`, `C07-037` and `C07-047` (the ids the pages carry as `not driven (<row id>)` for which this
list held no row). `C02-048`, `C04-027`, `C05-041`, `C07-024`, `C07-033`, `C07-037` and `C07-047` were
among the ids the coverage table's `14`-row arithmetic did not count, which is why the coverage table's
`14` is left visible as its own reading and this list's row count is stated as **18**. So
**the amended list's 16 ids, left visible, − `C08-008` (moved to PASS) + `C05-041` + `C00-022` +
`C00-023` + `C07-024` + `C07-033` + `C07-037` + `C07-047` = 22 ids**, of which **18 are
`live-unverified` rows and exactly one of those 18 (`C05-041`) is a `source-verified` row** the page
also carries as `not driven` (a `not driven` verdict is live evidence, never a status change, so its
`status` cell stays `source-verified` exactly as page `05` prints it). Because of that one row the
arithmetic is stated in both measures: **over the 54 `live-unverified` rows, 17 are NOT-DRIVABLE**
(`18 − 1`), and **over the 54 ledger verdict rows — which include the `source-verified` rows `C01-026`
and `C05-041` — 18 are NOT-DRIVABLE**. The closing arithmetic is **25 PASS + 8 FAIL + 18 NOT-DRIVABLE +
3 `n/a` = 54** ledger verdict rows.

- **`C05-044` is recorded `n/a` on page `05` per `R-3`** (`K-10`): the ledger above carries **no**
  verdict for that page-created row, so the page mints none and the live observation itself is carried
  in its "store registry is corrupt" section. This report's own ledger is unchanged by that: it
  neither adds the row nor counts it.

**`n/a` (3 rows):** `C05-044` (the page-created row the ledger carries no verdict for at all — its
page's own note says so, and the live observation stays in page `05`'s prose) · `C08-006` (the state
line, read `n/a` under the `K-12` ruling: the ledger's `PASS` verdict for page `08` sits on `C08-008`,
so the state-line row's own observable — the substituted `State:` form and the closed state set — is
a plain source reading with no live surface of its own, `R-2`) · `C10-053` (the `RAG stores` section's
heading/handler declaration, withdrawn from the PASS list for want of any page verdict — page `10`'s
`C10-053` cell reads `n/a` and always did). **⟨RECONCILED 2026-09-28⟩** this list is new: the earlier
appendix carried no `n/a` row at all and this report's coverage table counted the page-less rows as
`11` "no ledger verdict"; after the extension those eleven rows all carry a verdict, so the only rows
in the ledger's own `n/a` verdict class are the three above, and **3 + 18 + 8 + 25 = 54** closes the
ledger's arithmetic against its rows.

**Counts:** 24 PASS + 5 FAIL + 14 not-drivable = **43** — this report's coverage table and its
appendix, agreeing row by row. The eleven pages' own `status` columns carry **54** `live-unverified`
rows in total, and the **11** rows this ledger did not carry read `n/a` on their pages (`R-3`). A
NOT-DRIVABLE row is **not** a failure and **not** a pass; it stays `live-unverified` in its page's
evidence table with the reason recorded on the page.
**⟨RECONCILED 2026-09-28 — the ledger's own totals, closing against its rows.⟩** The ledger's row
verdicts are **25 PASS · 8 FAIL · 18 NOT-DRIVABLE · 3 `n/a`**, and **25 + 8 + 18 + 3 = 54** — 54 verdict
rows over the 54 `live-unverified` rows the pages' `status` columns carry (`43` carried + `11` added =
`54`), with the two `source-verified` rows `C01-026` (`PASS`) and `C05-041` (`not driven`) counted inside
the PASS and NOT-DRIVABLE totals rather than beside them, so **25 = 24 `live-unverified` + `C01-026`
(the coverage table's own 24 PASS rows, plus the one row the coverage table's PASS list does not name)**
and **18 = 17 `live-unverified` + `C05-041`**. The superseded figures stay visible: `24 + 5 + 14 = 43`
(the coverage table's arithmetic, still its own reading), the eleven rows it was silent about, and
`C10-053` — withdrawn from the PASS list for want of any page verdict, its cell `n/a` on page `10` —
alongside `C07-046`, page `07`'s `source-verified` `PASS` cell, which this ledger does not attribute and
which is therefore counted in no total here. The pages' own cells over all 473 rows, stated beside the
ledger's measures rather than as the same measure, read **25 PASS · 9 FAIL · 17 not driven · 421 `n/a`** `⟨DEFECTS-REVIEW FIX 2026-09-28, finding 7 — this third reading is superseded in fact and is kept visible here: its terms sum to **472**, not to the **473** rows it describes, and it states the set-wide `n/a` count beside a `live-unverified`-row tally. The pages' cells in force read **26 PASS · 9 FAIL · 20 not driven · 418 `n/a` = 473**; the three measures — the coverage table's `24 / 5 / 14 = 43`, this ledger's `25 / 8 / 18 / 3 = 54` and the pages' `26 / 9 / 20 / 418 = 473` — are told apart in the finding-7 reconciliation block at the end of this appendix.⟩`
for the `live-unverified` verdict columns of the eleven pages' `live evidence` columns (the extra `PASS`
being `C07-046`'s `source-verified` cell, and the extra `FAIL` cells being the page-`03` dependents the
ledger counts as one finding's four rows) — see `README.md`'s inventory, where both measures are stated.
`C05-044` is recorded `n/a` on page `05` per `R-3` (`K-10`), and the observation itself stays in the
page's prose; this ledger carries no verdict for it and counts it nowhere.

---

**⟨DEFECTS-REVIEW FIX 2026-09-28, finding 7 — this appendix's own totals reconciled: the three measures, each stated with its own meaning, none presented as another.⟩** Nothing was run and no verdict in this record is changed; the block below is read from the coverage table above, from the appended row-level ledger, and from the eleven pages' own `live evidence` columns as they now stand. **The three measures are different objects and are stated separately:**

1. **The coverage table's arithmetic — the battery's own reading of its run over the 43 `live-unverified` rows its ledger enumerated:** **24 PASS · 5 FAIL · 14 not-drivable = 43**. This is the table's own count of the run the runner drove; it is **not** a count of the pages' cells and **not** the extended ledger's totals, and it stays visible at the top of this report as its own reading. (Its `14` is the coverage table's arithmetic; the NOT-DRIVABLE paragraph on that table already records that the ledger's not-drivable row list is longer.)
2. **The row-level ledger's own arithmetic — the attribution authority under `R-3`, after the ledger's extension:** **25 PASS · 8 FAIL · 18 NOT-DRIVABLE · 3 `n/a` = 54** verdict rows. This is a count of **row verdicts**: `25` = 24 (the coverage table's PASS rows, plus `C10-085`) and `18` = 17 not-drivable `live-unverified` rows + the `source-verified` row `C05-041`; the `3 n/a` rows are `C05-044`, `C08-006` and `C10-053`. It is **not** a count of the pages' cells: a page may carry one cell per row, and a single finding may annotate several dependent rows.
3. **The pages' own cell counts — the eleven pages' `live evidence` columns, which is what `README.md`'s inventory quotes:** **26 PASS · 9 FAIL · 20 not driven · 418 `n/a` = 473 claim cells**, with the per-page addends `README` 0/0/2/25 · `01` 6/1/0/23 · `02` 4/1/2/41 · `03` 2/4/4/28 · `04` 1/0/2/25 · `05` 2/0/1/41 · `06` 2/0/2/43 · `07` 1/0/4/44 · `08` 1/1/2/35 · `09` 1/0/0/35 · `10` 6/2/1/78 — 6+4+2+1+2+2+1+1+1+6 = **26** PASS · 1+1+4+0+0+0+0+1+0+2 = **9** FAIL · 2+0+2+4+2+1+2+4+2+0+1 = **20** not driven · 25+23+41+28+25+41+43+44+35+35+78 = **418** `n/a`, and 26 + 9 + 20 + 418 = **473** = the claims column. Read per row class, the **54 `live-unverified`** rows carry **25 PASS · 9 FAIL · 19 not driven · 1 `n/a`** (= 54) and the **419 `source-verified`** rows carry **1 PASS** (`C07-046`) · **0 FAIL** · **1 not driven** (`C05-041`) · **417 `n/a`** (419 + 54 = 473). **This measure is not the ledger's:** `25` PASS cells sit on `live-unverified` rows and match the ledger's PASS list id for id, and the twenty-sixth PASS cell is `C07-046` — the one row this ledger does not attribute — while `C05-041` is the one `not driven` cell outside the `live-unverified` set. The FAIL cells (nine) span five findings, because one finding may annotate several dependent rows; the ledger's FAIL rows (eight) are a different object.

**The superseded third reading, kept visible.** The appendix above closes with the set's cell figures read as *“**25 PASS · 9 FAIL · 17 not driven · 421 `n/a`**”* — a reading whose terms sum to **472**, not to the **473** claim rows they describe, and which mixed the set-wide `n/a` count with a `live-unverified`-row tally. It is superseded by measure 3 above (`⟨DEFECTS-REVIEW FIX 2026-09-28, finding 7⟩`), and it must not be restored. Two further figures in the same paragraph are superseded in fact with it: its *“the extra `PASS` being `C07-046`'s `source-verified` cell”* attribution is right about `C07-046` but its companion clause treats the set's PASS **cells** as if they were the ledger's PASS **rows**; and the ledger's own note that *“`C01-026` is carried with its page's `source-verified` status”* does not match the page — page `01`'s `C01-026` row reads **`live-unverified`** (page `01`'s census carries seven `live-unverified` rows, `C01-024`…`C01-030`). That last correction moves **no** ledger total — **25 · 8 · 18 · 3 = 54** stands as this ledger's own arithmetic — it changes only which row class the page puts `C01-026` in, and therefore the `live-unverified`/`source-verified` split of the pages' cells stated in measure 3. **Nothing else in this record is re-argued**, no row's verdict is re-minted, and **nothing in this report is app-green or live-green**: five live rows FAILED and are recorded as findings.

⟨**DEFECTS-REVIEW FIX 2026-09-28, finding 7 — end of the reconciliation. The three measures above stay distinct: the coverage table's `24 / 5 / 14 = 43` is the battery's own run reading, the ledger's `25 / 8 / 18 / 3 = 54` is its row-verdict arithmetic, and the pages' `26 / 9 / 20 / 418 = 473` is its cells' sum.**⟩

