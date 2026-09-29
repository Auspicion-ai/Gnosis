# Unit AG-UG-1 — GREEN-SCENARIO ARTIFACT (blind test writer)

- **Role:** blind-test writer (gate 5). **Date:** 2026-09-28.
- **Pinned source of record:** Astrographer @ `376bbcd2d9388745593bad8a785b60a5836f8767`
  (branch `post-division-rebuild`, commit date `2026-09-28T22:27:44-05:00`), tree
  `/media/ryanr/Shared Files/Projects/Astrographer` — **read-only, unmodified by this pass**
  (`git status` re-read; no write of any kind). Gnosis @ `1c0ea1accab8ce682a3e8a4e1d9049e7f6bada2b`
  plus the working tree the eleven pages are staged in.
  **The guide set's own pin is `7df7571da78e8ae500b350c540a013a0e94e18dc` / `2026-09-28T21:47:05-05:00`;
  the tree's HEAD has moved on since.** Every source reading below was taken against the tree as it
  stands now; where the move matters to a verdict it is called out. This is itself a drift event and
  is recorded at `K-15`.
- **Blindness declaration:** **I did not author any page of this set, and I did not read `src/` before
  deriving the checklist.** The checklist below was derived from `docs/specs/ag-ug-1-user-guide-set.md`
  (§5.1–§5.12, §7) and from the pages' documented claims; every item was then re-derived independently
  from the pinned product source and the Gnosis specs. The pages' own evidence tables were **not**
  copied as the result.
- **Layer declaration (RCA-12).** This pass covers **two layers, and only two**: (i) the
  **documentation** layer — the contract §5.1–§5.12/§7 and the eleven staged pages, read as artifacts;
  and (ii) the **pinned source** layer — the Astrographer tree and this repository's Gnosis
  `docs/specs/engine-transport-auth-spec.md`, `docs/specs/engine-wire-contract.md`, `docs/specs/gnosis.md`
  and `docs/defects.md`. The gate-6 live battery's record is used **additively and only as a record**:
  this pass re-read the record and checked the pages against it; **it did not re-run the battery.**
  **What this pass does NOT prove:** nothing here is **app-green**, nothing here is **live-green** —
  not for a page and not for the set; the **assembled UI was not re-driven**; no Electron boot, no
  engine contact, no import, no DOM read and no screenshot was taken. A source reading is not a run,
  and a live record read second-hand is not a live run.
- **How the readings were taken:** `read`/`grep`/`glob` over the contract, the eleven pages and the
  pinned tree; plus four **counting scripts** (Python over the pages' own text) for the census,
  marker↔row and live-cell re-derivations. Counting scripts read the **documentation**, never `src/`;
  source readings were taken by reading the files named in each row. The numbers below are that
  output, not the pages' assertions.
- **PBT / register position:** **NOT APPLICABLE** — DOC-LAYER, **0 register rows, 0 attempts, 0
  property rows added**. **No generator was run or simulated, and no test file was written or
  modified by this pass.**
- **Trio position:** not owed and not re-measured (no Rust source, test, config or script touched by
  this pass); `cargo test` / `cargo clippy` / `cargo build` were **not** run.

---

## A. Pane census and scopes

| id | Documented clause | Scenario (setup → action → documented outcome) | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| A-1 | §5.1(1) row 2 / §5.10 `AC-7` — chapter 02's census is nine titles, byte-exact, in `orderPaneCatalog` order, each scope-annotated | read `registerPanes()` in `sidebar-panes.ts:1566-1609`, `gnosis-panes.ts:95-111`, `gnosis-crud-panes.ts:215-231`; sort by `orderPaneCatalog` (`app-menu.ts:65-73`: scope group, then `title.localeCompare`, ties by id) → compare with the census table at `02:65-77` | 9 rows, order/titles/scopes as the table | 9 registrations: `Documents`, `Gnosis Documents`, `Gnosis Query`, `Gnosis Wikis`, `Links`, `Search`, `Template` (all `app-graph`), `Gnosis Status`, `Settings` (both `operator`). Sorted order **exactly equals** the page's rows 1–9, spelling included | **PASS** |
| A-2 | §5.10 `AC-8` — exactly two registrations are `operator`-scoped, and they are named | count `scope: 'operator'` across the three registration sites; compare with `02:78` | `Settings`, `Gnosis Status` | exactly 2; both named on the page and nowhere else | **PASS** |
| A-3 | §5.10 `AC-9` — chapter 02 carries no pane semantics; no other page carries a second pane table | read all eleven pages for a second nine-row pane table | one census only | chapter 02 owns the only pane table; chapter 07's four-row engine-pane table is a subject chapter's own table, not a census | **PASS** |
| A-4 | §5.1(1) row 10b / §5.10 `AC-42` — the `View → Panes` submenu lists all nine and toggles visibility, **but** the two operator panes render only inside the settings modal | read `app-menu.ts:110-140` (`Panes` submenu from the catalog; `togglePane`) and `modal-state.ts:218-224` (`body.appendChild(panes)`, `body.appendChild(opPanes)`) → compare with `02:86-95` | both halves stated | both halves stated at `02:86-95`, with the install-time re-parenting named | **PASS** |

## B. Menu items and the absent accelerators

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| B-1 | §5.3(6) / `AC-16` — `File → Import…` on all platforms | read `app-menu.ts:118-136` | an unconditional `Import…` item | `{ label: 'Import…', click: … }`, unconditional | **PASS** |
| B-2 | §5.3(6) / `AC-16` — `File → Import folder…` on win/linux **only**, and both labels quoted per-OS | same site, the `darwin` branch | darwin emits one item; others emit two | `...(platform === 'darwin' ? [] : [{ label: 'Import folder…' … }])` — page 04 states the split and names the OS it was written against | **PASS** |
| B-3 | `AC-25` — no page promises accelerators | grep every page for `accelerator`; grep `app-menu.ts` for the property | no page promises one; no property in the template | no `accelerator` property anywhere in `app-menu.ts` (only `Quit` carries a `role`); chapter 09 states "no accelerators at all" | **PASS** |
| B-4 | `AC-25` — no in-page Find is promised | grep the pages and the tree for find-in-page | absent, and stated as a limit | no `findInPage`/Find control in `src/**`; chapter 09 lists it as a limit | **PASS** |

## C. Layout, zones, gutters

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| C-1 | §5.2/`AC-30` — zone names byte-exact | read `layout-state.ts:28-32` | `left`, `right`, `header`, `footer` | `export type LayoutZoneName = 'left' \| 'right' \| 'header' \| 'footer'`; `LAYOUT_PANE_ZONES = ['left','right','header','footer']` | **PASS** |
| C-2 | §5.3(5) — default sizes byte-exact | read `layout-state.ts:81-88` | `220/220/48/48`, stage `640`, top bar `36` | `DEFAULT_ZONE_SIZE = {left:220,right:220,header:48,footer:48}`, `DEFAULT_STAGE_SIZE = 640`, `DEFAULT_TOPBAR_SIZE = 36` — the page's quoted values are byte-equal | **PASS** |
| C-3 | §5.3(5) — clamp bounds byte-exact | read `layout-state.ts:74-78` | zone `160`–`640`; region `120`–`1200` | exactly that | **PASS** |
| C-4 | chapter 02's gutter story — the cursor rules exist, the elements are hidden, resizing is unreachable | read `index.html:95-99` (`.layout > .gutter { display: none; }`), `:199-208` (the cursor rules), `:281-290` (four `.gutter[data-zone]` authored as **direct children of `.layout`**) | four hidden gutters; cursor rules targeting hidden elements | confirmed: the four authored gutters are direct children of `.layout`, so the hide rule matches them and the cursor rules are unreachable | **PASS** |
| C-5 | `AC-7`/`AC-8` — "a zone with no enabled pane collapses to zero and the stage reclaims the space" | read `zoneTrackCssVars` (`layout-state.ts:275-290`) and the `:has(...is-empty:not(.is-revealed))` rules in `index.html:147-149` | `0px` track when empty and unrevealed | `vars['--zone-…-track'] = collapsed ? '0px' : size`, plus the matching `:has` rules | **PASS** |

## D. Tabs and the stage

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| D-1 | §5.3(5) — tab-strip strings byte-exact | read `tab-strip.ts` | `+`, `×`, active class, landing tab | `add.textContent = '+'`, `close.textContent = '\u00d7'`, `'tab is-active'`; `TAB_LANDING = { kind:'other', id:'landing' }` | **PASS** |
| D-2 | the `+` no-op (gate-6 `F-2` / §7 `X-14`) — pages must not assert `+` adds a tab while a store is focused | read `newTab()` in `tab-strip.ts` | a no-op branch with a focused store | the targetless branch falls through to the deferred "new draft" path with a store focused; pages 01/02 both state the no-op and carry `⟨GATE-6 LIVE FIX 2026-09-28⟩` | **PASS** |
| D-3 | §5.3(3) — the tab-strip's painted state is an assembled observable and must carry the marker | marker↔row re-derivation (§G) | one marker per `live-unverified` row | **11 body-level markers against 7 rows** on page 02; four rows-worth of extra markers | **FAIL** (see `K-6`) |

## E. Editing, commit, representation, undo

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| E-1 | `W-1`/`AC-32` — commit-on-blur, **no close guard**, no save control | grep `src/**` for `beforeunload`/`setDocumentEdited`; read `PAGE_EDIT_SURFACE_HANDLER_DEFS` | no guard; input+blur only | zero matches for `beforeunload`/`setDocumentEdited`; the surface's handler set is exactly `input`/`blur` (`pane-graph.ts:1341-1360`); chapter 03 states the warning and what is lost | **PASS** |
| E-2 | the representation button's label semantics (gate-4 `F-2`) | read `editorToolbarContent` (`pane-graph.ts:1545-1585`) | `content: label` where `label = representationModeLabel(current)`; `data-target-mode` carries the flip | confirmed exactly; page 03 states the button reads the form you are **in** | **PASS** |
| E-3 | §5.3(5) — toolbar/readout strings byte-exact | same site | `Editing: <label>`, `Undo`, `Redo` | `content: 'Editing: ' + label`; `content: 'Undo'`; `content: 'Redo'`; `disabled: undoDepth <= 0 / redoDepth <= 0` | **PASS** |
| E-4 | `AC-30` — history entry form and empty state | read `historyPaneContent` (`pane-graph.ts:1592-1650`) | `<kind> #<index>`, `(no history)`, current/redo markers | `content: \`${kind} #${index}\``, `'(no history)'`, `data-current`/`data-redo` | **PASS** |
| E-5 | chapter 03's commit-failure warning form | read `pageCommitWarningContent` (`pane-graph.ts:1505-1532`) | `⚠` + `Commit failed (<kind>): <message>` + ` (index <n>)` | `content: '⚠'` and `content: \`Commit failed (${kind}): ${message}${detail}\`` with `detail = ' (index ' + failedIndex + ')'` | **PASS** |
| E-6 | `AC-31`/`W-4` — `Mutate all` rewrites every owner; `Fork` is the alternative; the strip is unreachable today | read `cross-document-shared.ts:520-570` and search `interceptSharedCommit` | the strip renders, and is unreachable | the three labels/actions confirmed; `interceptSharedCommit` has **zero call sites** and is the only assigner of `pendingSharedCommit`, so the strip never renders. Page 03 states it as authored-but-unreachable | **PASS** |
| E-7 | §5.7(4)/§5.1(4) — no failure-string list outside chapter 08 | read chapter 03's commit-failure section for a kind table | at most a one-line pointer | the table is gone; the section still **names four kind strings plus the `not-authorized` type member in prose** and states no `index <n>` detail. Borderline, not a second *list* (no causes/remedies per string); recorded as a cleared-but-noted item | **PASS** (noted) |

## F. Import

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| F-1 | §5.3(6)/`AC-16` — the dialog filter quoted from source | read `app-menu.ts:36-44`, `import-directory.ts` dialog builder | `Markdown`, `md`, `markdown`; darwin `openFile+multiSelections+openDirectory` vs others `openFile+multiSelections` | `IMPORT_DIALOG_FILTERS = [{ name:'Markdown', extensions:['md','markdown'] }]`; the per-OS property sets as the page records them | **PASS** |
| F-2 | `AC-17` — the cap cited by derivation site; fail-loud handler vs unrendered UI, stated separately | read `import-directory.ts:14` and `main.ts:183-199` | `MAX_IMPORT_FILES` cited, no printed number; two halves separate; "silent" not used of the handler | page 04 cites the constant and **prints no number**; both halves stated separately; the word "silent" is used only of the *UI* half | **PASS** |
| F-3 | `AC-18` — one bad entry poisons the whole selection | read `resolveImportSelection`'s whole-poison rule | nothing imported | rule present; page 04 states it | **PASS** |
| F-4 | §5.9(3)/`S-14` — the absence of a renderer subscriber is **sourced, not asserted** | grep `IPC_IMPORT_RESULT` across `src/**` | defined once, broadcast once, subscribed nowhere in `src/renderer/**` | `src/shared/types.ts:862` + `src/main/main.ts:183-186` (`broadcastImportResult`) only; no renderer reference. Page 04 records the searched path set | **PASS** |

## G. Stores and on-disk data

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| G-1 | `AC-19` — the `userData` file set enumerated | grep the eight names across `src/main/**` | all eight exist under `app.getPath('userData')` | `provident-rag.json` (+ `provident-rag-<name>.json` via `derivePersistenceFile`), `provident-rag-stores.json`, `provident-vector-cache.json`, `provident-operator-settings.json`, `provident-security.json`, `provident-template.json`, `provident-modules.json`, `provident-engine-config.json` — all confirmed at their boot-wiring sites | **PASS** |
| G-2 | `AC-19` — what to back up, what "in-memory" means, recovery per `W-6`/`W-7`/`W-8` | read `rag-store.ts` persist path, `rag-store-registry.ts:180-200`, `:400-447`, `rag-store-registry-write.ts:289-320` | each failure mode has a remedy; the corrupt file is left in place; a write replaces it | `storeLoadStatus` returns `failed-missing`/`failed-corrupt`/`loaded`; the implicit fallback is synthesised in memory and **never written back**; a corrupt registry mutation throws `registry file unreadable (${path}); refusing to mutate a corrupt registry`. Chapter 05 states all of it | **PASS** |
| G-3 | `W-7` — management controls refuse to act on a registry they cannot read | read the refusal path | the controls refuse | confirmed in source; page 05 states the **observed** form (controls present and enabled, acting silently), which the battery's `C05-044` reading records | **PASS** |
| G-4 | `AC-10` (§5.1(4)) — the raw `status:` listing line belongs to `04`; the controls to `10` | read 04 §"The stores you can see" and 10 §5 | no second copy | 04 carries the listing line + one-line pointer; 10 carries the controls and their consequences; no full second copy | **PASS** |
| G-5 | §5.1(1a)/`AC-35` — **no prose count of an external enumeration** | scan every page body for spelled counts | no unsanctioned count | `04:69` prints **"one of the three values"** for the `status:` enumeration; `C04-022` records the union of three as the derivation site but the **prose count is unsanctioned** by §5.1(1a) (`NO — cite only` for every row but the panes) | **FAIL** (see `K-13`) |

## H. Search and links

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| H-1 | `AC-20` — each advanced-search field by its rendered label | read `advancedSearchFields` (`pane-graph.ts:1140-1290`) | the page's 12-row field table | `Mode`, `Max hops`, `Expand`, `Max parent context`, `Filter: node kind`, `Filter: edge type`, `Filter: target document id`, `Filter: target node id`, `Filter: state`, `Stores`, `Filter: document path prefix`, `Filter: tags (comma-separated)` — byte-equal, and the choice lists match; the two document-filter rows render because the host pins `advancedSearchDocumentFilters = true` (`sidebar-panes.ts:1593`) | **PASS** |
| H-2 | `AC-20` — the result-row action `Open in a tab` | read `searchContent` | the label and its behaviour | `content: 'Open in a tab'`, `SEARCH_EXPAND_TAB_HANDLER`; the page states the tab title form `Search: <queryId>` (matches `tab-state.ts titleFor`) | **PASS** |
| H-3 | `AC-30` — result-row / `(no results)` / Links-pane strings | read the same sites and `crosslinksContent` | `<documentId>/<nodeId> — <score> — <snippet>`, `(no results)`, `Outgoing crosslinks`, `Backlinks / outlinks`, `(none)` | all confirmed byte-equal; the substituted parts are labelled written forms | **PASS** |
| H-4 | chapter 06's plain-query submit gap (gate-4 §(b)) | grep the query box for a handler and for `Enter` | no handler on `pane-search-input`; `pane-search-submit` registered | confirmed; the page carries it as **UNVERIFIED** and invents nothing | **PASS** |
| H-5 | §7 `X-11` — the absent-`mode` ⇒ `Flat` default re-cited to `S-7`, never to `gnosis.md` | grep chapter 06's body, footers and rows for `gnosis.md` and for the absent-`mode` sentence | `engine-wire-contract.md` for the default | the body cites `docs/specs/engine-wire-contract.md`; the footer names `gnosis.md` only for the `graph`-mode semantics; `C06-045` re-cited to `S-7`. `gnosis.md` does not carry the sentence (grep) | **PASS** |
| H-6 | chapter 06's hover-preview timing | read `hover-preview.ts:16` | a half-second delay | `HOVER_PREVIEW_DELAY_MS = 500` | **PASS** |

## I. Engine states, flags and panes

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| I-1 | `AC-21` — the four states named as an independent axis | read `engine-wire-contract.md:1301-1325` and `gnosisStatusContent` | `Starting`/`Ready`/`Degraded`/`Unavailable`, no printed count of them | the four values confirmed in the contract and rendered as `State: ${report.state}`; chapter 07 names them in a table and does not print a count of states | **PASS** |
| I-2 | `AC-21` — the six flags as a **second** independent axis | read the contract's `EngineSubsystems` projection | `store, graph, lexical, vector, embedding, reranker`, names not counts | confirmed; chapter 07 names them and states capability ≠ liveness | **PASS** |
| I-3 | `AC-21` — the status surface is a boot-time snapshot, citing `P-8`, and no reranker exists | grep `docs/defects.md` `P-8`; grep the Gnosis tree for a reranker | `P-8` present; no reranker | `P-8` is an OPEN row whose own text pins the byte-identical `Ready` reading; `engine-wire-contract.md:1354` says "no reranker implementation exists anywhere in `src/`" | **PASS** |
| I-4 | `AC-21` — a stale vector index can coexist with `Ready` | read the contract's freshness predicate | the two axes can disagree | §U6's freshness predicate (`vectors.is_some() && epoch equal`) and the contract's own statement that `reranker:false` is unconditional support the page's claim | **PASS** |
| I-5 | `AC-14`/§5.4(5) — the day-one rule: the `gnosis` group is off by default, the exact string is quoted, the remedy points at the operator chapter | read `security.ts:145` and `gnosis-panes.ts:220-226` | `{ token: null, enabled: ['read','dispatch'] }`; the exact refusal sentence | `defaultSecurityConfig()` returns exactly that; the pane renders `Gnosis query unavailable — the gnosis group is not enabled`; page 07 quotes it verbatim and points at chapter 10 | **PASS** |
| I-6 | `AC-22` — the 409 surface quoted, with the re-read remedy | read `gnosisDocumentsContent`'s conflict arm | `Document conflict (409)`, `Conflict: <message>`, the re-read sentence | byte-equal at `pane-graph.ts:1815-1819`; page 07 quotes both and says to re-read and re-apply | **PASS** |
| I-7 | `W-2`/`AC-32` — engine `Delete` is unconfirmed | read `GNOSIS_DOCUMENTS_DELETE_BODY` | a single click, no confirmation | one `click` handler calling `gnosis.document.delete`, no confirm step; page 07 and chapter 08 state the warning | **PASS** |
| I-8 | §5.1(1a) — engine states/flags are "name them, do not count them" | scan chapter 07's body for spelled counts of states or flags | no count of either | "The four engine **panes**" (panes are in scope) is fine; the contract's "Three separate pieces" is a layout remark, not a count of the state or flag enumeration. No count of states or flags is printed | **PASS** |
| I-9 | §7 `X-17` — the shell builds its engine proxies with no bearer token | read `main.ts:443/452` and `engine-rag-store.ts`'s `auth` option | `{ baseUrl: resolveEngineBaseUrl() }` only; `auth` optional | confirmed exactly; page 07 and chapter 09 state the consequence and the cross-repo filing | **PASS** |
| I-10 | §7 `X-18` — the group/panes divergence is stated as the pages must state it | compare chapter 07/08/09 wording with the battery's `F-6` | the divergence stated, not smoothed | all three pages carry it under `⟨GATE-6 LIVE FIX 2026-09-28⟩` and treat it as a limit, not a green | **PASS** |

## J. Failure strings (chapter 08)

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| J-1 | §5.7(1)/`AC-33` — cap ≤ 40, exactly at the cap compliant | count the numbered entries | ≤ 40 | **32** numbered entries; census line says 32, cap 40 — the census equals the entries | **PASS** |
| J-2 | §5.7(4) — console-only diagnostics in a separate labelled sub-list; no console key in the main list | count `C1`…`C9` and check the sub-list label | 9 console entries, separately labelled | **9** console entries (`C1`–`C9`) under "Console-only diagnostics — not visible in the app"; no console key appears among the 32 | **PASS** |
| J-3 | `AC-48` — **each key is a string the app renders to the user** | for each of the 32 keys, grep the pinned source for the literal/prefix | every key renders | 28 keys are literals or explicitly-labelled `prefix + <substitution>` shapes that render. **Four are not rendered strings:** entry 11 (`State: Ready` **while queries still fail**), entry 13 (`<name>: up` **read as "everything is fine"**), entry 20 (**A click that does nothing**…), entry 26 (`Delete` **had no confirmation, and the document is gone**). Entries 11/13/20/26 are descriptive phrases, not user-visible strings | **FAIL** (see `K-9`) |
| J-4 | `AC-41`/§5.7(6) — the `Ready`-staleness entry cites `P-8` and promises no re-probe | read entry 11 and its row `C08-011` | `S-7`/`P-8` cited; no re-probe promise | `C08-011`'s artifact path is `docs/defects.md` with `symbol/label` naming `P-8`; the entry quotes `P-8` and states the shell's refresh **does** re-read the engine while the engine's own surface stays stale. No re-probe promise | **PASS** |
| J-5 | `AC-30` — every failure key byte-exact | grep every quoted literal | byte-equal | all quoted literals confirmed verbatim (the two `rag-store-*` families, the four `edit batch` sentences, `the document is not resident…`, the nine console lines, `(stores unavailable)`, `No documents — select a wiki`, `Wikis unavailable — engine not connected or absent`, `Documents unavailable — engine not connected or absent`, `No wikis`, `(no engine results)`, `(no results)`, `engine not ready: <state>`) | **PASS** |
| J-6 | §5.7(2)/`AC-30` — entry 24's key | compare entry 24 with the rendered line | the rendered line, byte-exact | entry 24 is keyed `Commit failed (not-resident): the document is not resident in this store (no store snapshot is loaded)` — but the app renders the **`message` only**, and the full line is `Commit failed (<kind>): <message>`; the key drops the slot. Shaped, not literal — defensible under the page's own shaped-key rule, but not the rendered string | **PASS** (noted) |
| J-7 | §5.7(7) — no second copy of the failure strings | grep the pages for a second list | none | chapter 03 reduced its kind table to a pointer (`C03-038`); chapters 07/09/10 quote strings as their own subjects with pointers | **PASS** |

## K. Operator panels, groups, token, endpoint, parity

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| K-1 | `AC-23` — the loopback-token and journal labels quoted | read `secure-panels.ts:196-235` | `Loopback token`, `Clear`, `Regenerate`, `Max journal entries`, `Apply` | all five byte-equal; the status line's `loading…` and the `(none)` placeholder confirmed | **PASS** |
| K-2 | §5.1(1) row 10a — the settings-modal mount pinned | read `index.html:281-301` and `modal-state.ts:196-224` | `#settings-modal`, `#settings-modal-scrim`, `#settings-modal-body`, and the re-parenting of `#panes`/`#operator-panes` | all four ids and both `appendChild` calls confirmed; `Esc` keydown, scrim click and toggle click each bound once | **PASS** |
| K-3 | §5.1(1a) — the permission groups are cited, never counted | read `security.ts:3` and `secure-panels.ts:93-104`; scan chapter 10's prose | no printed group count | `ToolGroup` has 9 members and `GROUPS` mirrors it; chapter 10 prints no group count and cites both sites — but it prints "**the same two groups**" twice as the default/fallback description | **FAIL** (see `K-14`) |
| K-4 | `AC-23` — the endpoint: transports, port, auth gate, `401` body | read `mcp-server.ts:1765`, `:2528-2563`; `main.ts transportFromArgs/portFromArgs` | `http`/`stdio`, default `3787`, `127.0.0.1`, `401` + the `-32001 Unauthorized` body | `this.port = opts.port ?? 3787`; `listen(this.port, '127.0.0.1')`; the gate rejects **before** the tool call with `401` and the quoted body | **PASS** (source shape) |
| K-5 | `AC-26` — the `gnosis.document.update` asymmetry is a parity row | read the parity table §7.1 and `ALL_TOOLS` | the tool exists; the GUI control is parked | both stated in one row, with the reason; `gnosis.document.update` is in `ALL_TOOLS` | **PASS** |
| K-6 | `AC-47` — the parity table re-derived from `ALL_TOOLS` + `TOOL_GROUPS`/`ToolGroup`, 1:1 in `ALL_TOOLS` order | extract the 59 tool names at `mcp-server.ts:1787-1868` and compare element-wise with §7.1's rows | identical list, identical order | **59 rows, order byte-identical to `ALL_TOOLS`, no extra and no missing name**; §7.2's carve-out row names `module.disable`/`module.enable`, which are in `TOOL_GROUPS` and absent from `ALL_TOOLS` | **PASS** |
| K-7 | `AC-27` — no page prints a tool count | scan chapter 10's prose | no number | no tool count printed anywhere; the table's own row count is the reading | **PASS** |
| K-8 | §7 `X-16` — the token gate's live failure is stated as a divergence, not as an enforced behaviour | read chapter 10 §6 and chapter 09 §10 | the divergence stated | both state that a `tools/call` was admitted with no token and with a wrong token, under `⟨GATE-6 LIVE FIX 2026-09-28⟩` | **PASS** |
| K-9 | §5.1(1)/§5.1(4) — the store-management controls and their consequences live only in `10` | read `sidebar-panes.ts:2743-2861` and chapter 10 §5 | the controls authored only in the operator pane | `Add store`/`Rename`/`Remove`/`Set default`/`Rename default` + the `Confirm`/`Cancel` strip are authored only in `buildOperatorManageSection`; chapter 10 carries them with the two-phase warning and what is lost | **PASS** |
| K-10 | `AC-24` — no page claims the shell manages/display/sends the engine's transport token | grep every page for the engine token | none | no page claims it; chapters 07/09/10 state the opposite, and `X-17`'s consequence is stated as a limit | **PASS** |
| K-11 | §5.3(7) — module/quarantine chain cited by derivation site | read `module-store.ts`, `secure-panels.ts` `#module-pane`/`#module-runner`, `main.ts` `IPC_MODULE_*` | the chain exists as named | confirmed: `createModuleStore`/`status()`, the four `IPC_MODULE_*` channels, `#module-runner`/`Run tool`, and `CapabilityRouter` in `extensions.ts` | **PASS** |

## L. Live-evidence recording (additive layer)

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| L-1 | `AC-51` — every chapter's fifth column header is exact, and every cell is a member of the closed set | parse every evidence row's last cell across the eleven pages | 5-column headers; cells in `PASS (…)`/`FAIL (…)`/`not driven`/`n/a` and nothing else | headers are exact on all chapters; **cells are not bare values**: 121 cells append a free-text sentence after the value (e.g. ``not driven (live row `C00-022` — the census-arithmetic row the battery did not drive)``, ``PASS (live row `C10-044` — read live as …)``). A bare `PASS`/`FAIL`/empty cell was **not** found | **FAIL** (see `K-8`) |
| L-2 | `AC-51` — a row whose observable is a plain source reading must say `n/a`; a row the battery could not reach must say `not driven` | classify every cell against the row's status | source reads → `n/a` | **130** `not driven` cells against the ledger's **14** not-driven rows; **94** source-verified rows across pages 01/03/04/05/06/07/08 are marked `not driven` although their observables are label literals and constants. Measured distribution: `n/a` **311**, `not driven` **130**, `PASS` **23**, `FAIL` **9** | **FAIL** (see `K-7`) |
| L-3 | `AC-52` — the ADDITIVE rule holds | compare every `status` cell before/after the live pass | no promotion, no retirement, closed set `{source-verified, live-unverified}` | **419** `source-verified` + **54** `live-unverified`; no `status` cell is outside the closed set, no live PASS promoted a row, and no census number is moved by a PASS cell | **PASS** |
| L-4 | `AC-53` — each of the five FAILed live rows is discharged with `⟨GATE-6 LIVE FIX 2026-09-28⟩` and no superseded assertion survives | locate each of `C01-025`, `C02-045`, `C08-011`, `C10-042`, `C10-069` | marker present; text corrected | all five carry the marker at the corrected claim and the corrected text no longer asserts the superseded behaviour (01's landing, 02's gutters, 08's re-probe, 10's debug panel, 10's token gate). The app-side divergences are registered at §7 `X-12`…`X-18` | **PASS** |
| L-5 | `AC-54` — the live layer described as what it is, and the README carries the one-line form | read §5.12 and the README's layer statement | existence+date, layer, counts, additive rule, three standing statements | §5.12 states all of them; the README restates them in one line and says "Five of its live rows FAILED" and "nothing here is app-green or live-green" | **PASS** |
| L-6 | `AC-38` — the census reconciles against the `status` column alone | sum the per-page censuses and compare with the chapters' tables | README inventory == chapters summed | **page rows 473 == README 473**; per-page claim totals all match. **But** the set-wide `live-unverified` count does not: measured **54**, README **50** (page 03 alone shows 10 where its own census says 6) | **FAIL** (see `K-1`, `K-3`) |
| L-7 | §5.3(8) — the FAIL cells name findings that exist in the gate-6 report | extract every finding id from the FAIL cells | every id is a real battery finding | the FAIL cells name only `F-7`, `F-1`, `F-3`, `F-5`, `F-8`, `F-9` — all real findings in the gate-6 report. **No invented id** | **PASS** |
| L-8 | §5.3(8)/the ledger — the pages' `not driven`/`PASS` rows agree with the ledger | compare the ledger's three lists with the pages' cells row by row | agreement | **Three row-level disagreements:** `C01-026` (ledger PASS list; page 01 says `not driven`), `C02-047` (ledger PASS list **and** report NOT-DRIVABLE list; page 02 says `not driven`, page 02's prose calls it a PASS), `C05-044` (page 05 says `not driven`, README says the report's not-driven list contains it; **the ledger contains it in no list at all**, and the ledger's PASS list carries `C02-045` — which the report's own coverage table and the page both mark **FAIL**) | **FAIL** (see `K-2`, `K-10`, `K-11`, `K-12`) |

## M. Page-skeleton and integrity checks

| id | Documented clause | Scenario | Expected | Actual | Verdict |
| --- | --- | --- | --- | --- | --- |
| M-1 | `AC-3` — every page carries the authority-boundary sentence verbatim | grep all eleven pages | one verbatim copy each | all eleven carry it; pages 05/06/09/10 add emphasis marks around it and keep the wording byte-identical | **PASS** |
| M-2 | `AC-5` — every page carries the HEAD pin and the four-question preamble | grep all eleven | pin + preamble present | all eleven carry repo/branch/SHA/commit-date and a preamble answering what/how/at-which-HEAD/what-not | **PASS** |
| M-3 | `AC-6` — every page carries the layer line | grep all eleven | `DOC-LAYER; source-verified only` | present on all eleven (page 09 in code span — same text) | **PASS** |
| M-4 | `AC-4`/§5.4(1) — every **chapter** carries a Track label from the closed set `{A, B}`; the README carries `A+B` and is exempt | read each chapter's Track field | `A` or `B` | 01–08 are `A`, 10 is `B`, README is `A+B` — but **09 is `A/B`**, which is outside the closed set. The contract's own §5.1(1) table gives 09 the reader "both", so the page followed the table and broke the label rule | **FAIL** (see `K-5`) |
| M-5 | `AC-1` — index + exactly ten chapters, no eleventh page | list `docs/user-guide/` | 11 files | `README.md` + `01`…`10` — exactly eleven files | **PASS** |
| M-6 | `AC-2` — the README names both tracks and both readers on its first screen | read README's first screen | two tracks, two readers | both named in the "two tracks and their readers" section within the first screen | **PASS** |
| M-7 | `AC-36` — every chapter's evidence table has the exact five-column header; `artifact path` resolves to an `S-` row; `S-8` cited nowhere | parse headers; grep for `S-8` and for engine-source citations | exact header; admissible paths | headers exact on all ten chapters; no page cites `S-8`; no page cites the engine's own `src/`; the `S-15`/`S-16`/`S-17` citations are present where §5.9(5) lists them | **PASS** |
| M-8 | `AC-37` — every `status` cell in the closed set | classify all 473 cells | closed set only | 419 + 54 = 473, closed set held | **PASS** |
| M-9 | `AC-39` — exactly one certifying gate per chapter, and the "gate 4 only if zero" proviso | read every page's gate declaration | one gate, coherent with the census | all eleven declare **gate 5**, each with the reason; no page says "all chapters verified" | **PASS** |
| M-10 | `AC-40` — marker↔row correspondence: exactly one `live-unverified` row per inline marker | count body markers vs `live-unverified` rows per page | 1:1 | **02: 11 markers vs 7 rows; 01: 4 vs 7; 03: 7 vs 10; 07: 6 vs 4; 10: 11 vs 9.** Only 04/05/06/08/09 reach 1:1 (04 has 4 markers for 3 rows, one of them a block marker). Pages 02, 07 and 10 assert in prose that the mapping is exact, which it is not | **FAIL** (see `K-4`, `K-6`, `K-10`) |
| M-11 | §5.2(5)/§5.2(6a) — no page declares a gate other than 5 while carrying `live-unverified` rows | same read | coherent | coherent on all eleven | **PASS** |
| M-12 | `AC-45`/`AC-46` — the reviewer's independent counts reconcile with the chapters | this pass's own census output | agreement | pane census reconciles exactly; claim totals reconcile exactly; `live-unverified` (54 vs 50) and the live-cell columns do not | **FAIL** (see `K-1`, `K-3`, `K-7`) |
| M-13 | `AC-49` — rows this pass could **not** reach from source alone, named, never silently passed | classify every row whose documented observable needs the assembled renderer or a live engine | each named | **27 rows named as not-blind-checkable:** `C01-025`, `C01-026`, `C01-028`, `C02-042`, `C02-047`, `C02-048`, `C03-035`, `C03-036`, `C03-037`, `C04-026`, `C04-027`, `C05-044`, `C06-026`, `C06-037`, `C07-024`, `C07-033`, `C07-037`, `C07-047`, `C08-015`, `C08-016`, `C10-042`, `C10-044`, `C10-048`, `C10-054`, `C10-056`, `C10-085`, `C10-086`. The remaining 27 of the 54 `live-unverified` rows **are** source-settled and were re-derived here: `C01-024` (the `BrowserWindow` options), `C01-027` (`FIRST_RUN_DEFAULT_APP_PANES`), `C01-029` (the strip's drag region and the toggle's placement), `C01-030` (the listing template), `C02-043` (the three bindings), `C02-044` (the grid areas), `C02-045` (the cursor rules and the hide rule), `C02-046` (the collapse control's content), `C03-032`/`C03-033` (`editorToolbarContent`/`historyPaneContent`), `C03-034` (`pageEditSurfaceBlur` → `commitPageEdit`), `C04-028` (the `RAG stores` section's authored shape), `C05-042`/`C05-043` (the corrupt-load and fallback chains), `C06-008` (the disclosure's label flip source), `C06-047` (`SEARCH_EXPAND_TAB_HANDLER`), `C07-016`/`C07-018` (`gnosisStatusContent`'s lines), `C08-006`/`C08-011` (the state line and the `P-8` citation), `C08-008` (`lastError` arm), `C09-029` (the `Panes` submenu and the modal class swap), `C10-011` (the security status line), `C10-069` (the `401` gate in source; the live divergence is separate). No `live-unverified` row was passed silently | **NOT-BLIND-DERIVABLE** (27 named) |

---

## CONTRADICTIONS

Every entry names the page, the clause, and what was measured. **A FAIL is not softened into a pass,
and no NOT-BLIND-DERIVABLE is promoted.**

- **`K-1` — the README's set-wide `live-unverified` total is wrong by four (page: `README.md`).**
  Clause: §5.2(4)/`AC-38` and the inventory table at `README.md:57-72` (set row `**50**`).
  Measured: summing each chapter's own evidence-table `status` column gives
  `2+7+7+10+3+3+4+4+4+1+9 = **54**`, not 50. Page 03 alone shows **10** `live-unverified` rows while
  its own census says **6**.
- **`K-2` — the README's per-page live-evidence columns do not match the pages (page: `README.md`).**
  Clause: `README.md:55-74` and §5.3(8). Re-derivation of each page's own fifth column:
  `01` 4/1/2/23 (README 5/1/1/23) · `02` 4/1/4/39 (README 4/1/3/40) · `03` 2/4/19/13 (README
  2/4/4/28) · `04` 1/0/23/4 (README 1/0/2/25) · `06` 2/0/33/12 (README 2/0/2/43) · `07` 1/0/20/28
  (README 0/0/3/46) · `08` 0/1/11/27 (README 1/1/3/34). Pages 05, 09, 10 and the README itself match.
  The README's **row 70** arithmetic closes on its declared numbers (24/9/36/404 = 473) but not on
  the pages' actual columns.
- **`K-3` — chapter 03's census contradicts chapter 03's own table (page: `03`).** Clause: §5.2(4)/
  `AC-38`. The census (`03:171`) says "total 38, `live-unverified` 6 (`C03-032`…`C03-037`)" and the
  fix note (`03:193`) says "exact for all six"; the table's `status` column carries **10**
  `live-unverified` rows — `C03-004`, `C03-005`, `C03-006` and `C03-031` are also `live-unverified`
  and each carries a `FAIL (live finding F-7)` cell. The page is therefore 38 rows / 28
  `source-verified` / 10 `live-unverified`, and this inflates the set-wide count by four.
- **`K-4` — chapter 03 does not carry a marker for three of its marked rows (page: `03`).** Clause:
  §5.3(3)/`AC-40`. `C03-032`, `C03-033` and `C03-034` are `live-unverified` and carry no inline
  `[live-unverified]` marker anywhere in the body; the page claims "one marker per row" twice.
- **`K-5` — chapter 09's Track label is outside the closed set (page: `09`).** Clause: §5.4(1) ("the
  label is `A` or `B` (closed set) for every chapter") and `AC-4`. The page carries `Track: A/B`.
  The page is following the contract's own §5.1(1) table, which gives chapter 09 the reader "both" —
  so the contract and the check disagree; the check is the binding rule and the page fails it
  literally.
- **`K-6` — chapter 02 over-marks (page: `02`).** Clause: §5.3(3)/`AC-40`. The body carries **11**
  `[live-unverified]` markers against **7** `live-unverified` rows; the page states "one marker per
  marked row" in its census and in the `C02-043`/`C02-047` notes.
- **`K-7` — 130 `not driven` cells where the closed set demands `n/a` (pages: `01`, `03`, `04`,
  `05`, `06`, `07`, `08`).** Clause: §5.2(3a) and `AC-51` ("a row whose observable is a plain source
  reading and whose cell does not say `n/a` FAILS"). Examples: `01` marks 23 source-verified rows
  `n/a` but `04` marks 23 source-verified rows `not driven` (menu-item labels, `MAX_IMPORT_FILES`
  citations, absence claims); `07` marks 20; `06` marks 33. The set's measured distribution is
  `n/a` 311 / `not driven` 130 / `PASS` 23 / `FAIL` 9, against the ledger's 14 not-driven rows and the
  README's declared 36.
- **`K-8` — the `live evidence` cells are not bare closed-set values (pages: all eleven).** Clause:
  §5.2(3a)/§5.3(8)/`AC-51` ("a cell that is empty, or carries … a free-text sentence, FAILS"). 121
  cells carry a value **plus** a free-text sentence. No page mints a fifth value, and no bare
  `PASS`/`FAIL` was found — the violation is the appended prose.
- **`K-9` — four chapter-08 entry keys are not user-visible strings (page: `08`).** Clause:
  §5.7(2)/(3) and `AC-48`/`AC-33`. Entries **11** (`State: Ready` while queries still fail), **13**
  (`<name>: up` read as "everything is fine"), **20** (A click that does nothing …) and **26**
  (`Delete` had no confirmation, and the document is gone) are descriptive phrases; the app renders
  none of them. The page's own preamble claims "every key on this page is a string the pinned
  Astrographer source renders to the user".
- **`K-10` — the ledger and the pages disagree on three specific rows (pages: `README.md`, `01`,
  `02`, `05`).** Clause: §5.3(8) and the ledger appendix. Measured: `C01-026` is in the ledger's
  **PASS** list but page 01 records it `not driven`; `C02-047` is in the ledger's **NOT-DRIVABLE**
  list (and the report's coverage table lists it there) yet the ledger's PASS list also carries
  `C02-045` and the page records `C02-047` as `not driven`; `C05-044` is recorded `not driven` on
  page 05 and the README (`README.md:74`) asserts the report's not-driven list **contains** it, but
  `C05-044` appears in **no** ledger list.
- **`K-11` — the ledger's own ledger is internally inconsistent (record: the gate-6 report).**
  Clause: §5.12(3)/(5). The appendix's PASS list contains `C02-045` — the row the report's own
  coverage table and page 02 both mark **FAIL (`F-3`)** — and the appendix's arithmetic
  (24 + 5 + 14 = 43) closes only because `C05-044` is counted nowhere and `C02-047` is counted
  twice. No page can be blamed for this; it is a record defect the pages faithfully mirrored.
- **`K-12` — chapter 08's live PASS is recorded on the wrong row (page: `08`).** Clause: §5.2(3a)/
  `AC-51`. The page's tally says "**1** carries a `PASS` (`C08-006`)" and the cell check agrees —
  but the ledger's PASS list for page 08 is `C08-008`, which page 08 records as `not driven`. The
  page's `0 PASS / 11 not driven` therefore cannot reconcile with the ledger's `1 PASS / 3 not
  driven` claim.
- **`K-13` — a prose count of an unsanctioned enumeration (page: `04`).** Clause: §5.1(1a)/§5.3(4)/
  `AC-35`. `04:69` prints "one of the **three** values in the table below" for the store-status
  enumeration; §5.1(1a) rules that enumeration "NO — cite only" (the derivation site is
  `src/shared/types.ts`'s `RagStoreLoadStatus`). Only the pane census may print a number.
- **`K-14` — a printed permission-group count (page: `10`).** Clause: §5.1(1a)/`AC-35`. `10:105`
  prints "the same **two** groups are the fallback … and the same **two** groups are the in-panel
  default". The count is correct (`defaultSecurityConfig()` returns `['read','dispatch']`) and the
  page otherwise refuses to count the enumeration, but §5.1(1a) rules the permission-group
  enumeration "NO — cite only", so the number may not be printed.
- **`K-15` — the pinned tree has moved since the pages were authored.** Clause: §5.8(2) (the drift
  rule) and `AC-5`. Every page pins `7df7571da78e8ae500b350c540a013a0e94e18dc` /
  `2026-09-28T21:47:05-05:00`; the tree's HEAD is now
  `376bbcd2d9388745593bad8a785b60a5836f8767` / `2026-09-28T22:27:44-05:00`. By the set's own drift
  rule the set is **stale and untrusted** until re-verified. This pass read the tree as it stands and
  found **no** source fact that changed under the pages' claims — but the recorded pin no longer
  matches, and that is the rule's own trigger.

---

## Verified-NOT-contradicted

Cleared by independent reading (each is a row above; listed compactly so a reader sees the coverage):

the authority-boundary line on all eleven pages · the HEAD pin and the four-question preamble on all
eleven · the layer line on all eleven · the eleven-file set and the absence of a twelfth page · the
README's two-tracks/first-screen requirement · the **nine-pane census** (titles, scopes, order) ·
`exactly two operator-scoped` · `orderPaneCatalog`'s scope→title→id rule · `View → Panes` listing and
toggling · the operator panes' modal re-parenting · the settings-modal frame, its three affordances
and the `is-open`/`is-closed` mirror · `File → Import…` (all OS) and `File → Import folder…`
(win/linux only) · the dialog filter `Markdown`/`md`/`markdown` and the per-OS property sets · the
absent accelerators · the zone names, default sizes and clamp bounds · the hidden gutters and the
unreachable resize · the empty-zone collapse · the tab strip's strings, the `landing` tab and the
no-op `+` · commit-on-blur with no close guard · the representation button's label semantics · the
toolbar's `Editing: …`/`Undo`/`Redo` · the history list's forms and `(no history)` · the
`⚠ Commit failed (…)` template · the shared-node strip and its zero call sites · `MAX_IMPORT_FILES`
cited without a number · the whole-selection poisoning · the unrendered `IPC_IMPORT_RESULT` seam ·
the eight `userData` file names · the backup/in-memory/recovery material and the three failure
statuses · the registry refusal `registry file unreadable (…); refusing to mutate a corrupt registry`
· the raw `status:` listing line's ownership · the twelve advanced-search labels and choice lists ·
`Open in a tab` and the search-tab title form · `Outgoing crosslinks`/`Backlinks / outlinks`/`(none)`
· the 500 ms hover delay · the four engine states and six flags as independent axes · `P-8` and the
no-reranker statement · the stale-vector-index claim · the day-one `gnosis` group default and the
exact refusal sentence · the 409 surface and its re-read remedy · the unconfirmed `Delete` · the
no-bearer-token engine proxy · the group/panes divergence as stated on 07/08/09 · the 32-entry census
and the 9-entry console sub-list · every quoted failure literal (28 of 32 keys, all 9 console keys) ·
`Loopback token`/`Clear`/`Regenerate`/`Max journal entries`/`Apply` · the endpoint's transport, port,
loopback bind and `401` body · the parity table's 59 rows re-derived 1:1 in `ALL_TOOLS` order and the
two group-map-only names · the `gnosis.document.update` carve-out · the store-management controls'
authority and two-phase confirmation · the module/quarantine chain's derivation sites · the additive
rule and the closed `status` set · the five `⟨GATE-6 LIVE FIX 2026-09-28⟩` discharges · §5.12's
statements and the README's one-line form · every `FAIL` cell naming a real battery finding.

---

## Attestation — the gate-5-owned acceptance checks

**The attestation is a claim-id list, never a verdict word, and never a summary judgement** (§5.3(1),
`AC-43`). Below, each check is discharged by naming the claim ids / artifact ids this pass actually
re-derived. **The set is NOT green, and nothing below is app-green or live-green.**

| Check | Attestation (claim-id / artifact-id list) | Verdict |
| --- | --- | --- |
| `AC-43` attestation form | this table's cells are claim-id and artifact-id lists (`C00-001`…`C00-027`, `C01-001`…`C01-030`, `C02-001`…`C02-048`, `C03-001`…`C03-038`, `C04-001`…`C04-028`, `C05-001`…`C05-044`, `C06-001`…`C06-047`, `C07-001`…`C07-049`, `C08-001`…`C08-039`, `C09-001`…`C09-036`, `C10-001`…`C10-087`; `S-1`…`S-17`; `W-1`…`W-8`; `X-1`…`X-18`); no cell is a verdict word | **PASS** |
| `AC-44` checklist derived from source, every contradiction filed | item families A–M above, each re-derived from `src/**` and the Gnosis specs; contradictions `K-1`…`K-15` filed with page + clause + measurement | **PASS** |
| `AC-45` claim census re-derived, mismatches are FAILs | `C00-022`, `C00-023`, `C01-027`, `C02-043`, `C03-004`…`C03-006`, `C03-031`…`C03-037`, `C04-026`…`C04-028`, `C05-042`…`C05-044`, `C06-008`, `C06-026`, `C06-037`, `C06-047`, `C07-024`, `C07-033`, `C07-037`, `C07-047`, `C08-008`, `C08-011`, `C08-015`, `C08-016`, `C09-029`, `C10-011`, `C10-042`, `C10-044`, `C10-048`, `C10-054`, `C10-056`, `C10-069`, `C10-085`, `C10-086` — re-derived; **mismatch found** (`C03-004`…`C03-006`, `C03-031` are `live-unverified` with no census count; set-wide 54 ≠ 50) → **FAIL**, filed as `K-1`/`K-3` | **FAIL** |
| `AC-46` pane census re-derived | `C02-001`…`C02-009` re-derived from `sidebar-panes.ts:1566-1609`, `gnosis-panes.ts:95-111`, `gnosis-crud-panes.ts:215-231` + `app-menu.ts:65-73` — nine titles, exact spelling, `orderPaneCatalog` order, scope annotations: **match** | **PASS** |
| `AC-47` parity table re-derived | `C10-072`, `C10-073`, `C10-074`, `C10-034`, `C10-052` — the 59 `ALL_TOOLS` names extracted at `mcp-server.ts:1787-1868` compared element-wise with §7.1: **identical, same order**; §7.2's `module.disable`/`module.enable` confirmed group-map-only | **PASS** |
| `AC-48` every troubleshooting key is a rendered string | `C08-001`…`C08-039` re-derived; **four keys are not rendered** (entry 11 `C08-011`, entry 13 `C08-013`, entry 20 `C08-022`/`C08-023`, entry 26 `C08-029`) → **FAIL**, filed as `K-9` | **FAIL** |
| `AC-49` not-blind-checkable rows reported with ids | `C01-025`, `C01-026`, `C01-028`, `C02-042`, `C02-047`, `C02-048`, `C03-035`, `C03-036`, `C03-037`, `C04-026`, `C04-027`, `C05-044`, `C06-026`, `C06-037`, `C07-024`, `C07-033`, `C07-037`, `C07-047`, `C08-015`, `C08-016`, `C10-001`-family modal observables (`C10-085`, `C10-086`), `C10-042`, `C10-044`, `C10-048`, `C10-054`, `C10-056` — **27 rows named, none passed silently** (the NOT-BLIND-DERIVABLE items in families A–M) | **PASS** |
| `AC-50` no app-green or live-green claim | the whole artifact; `README.md:107-109`, `07:446`, `08:12`, `09:8`, `10:8` all assert the opposite and none of them claims a green. This artifact asserts the same | **PASS** |
| `AC-51` fifth column present, cells in the closed set | `C00-001`…`C10-087` cell check: headers exact; **121 cells carry a free-text sentence**; **130 `not driven` cells where the closed set demands `n/a`** → **FAIL**, filed as `K-7`/`K-8` | **FAIL** |
| `AC-54` the live layer described as what it is | `README.md:109` + §5.12 (existence, 2026-09-28; layer `assembled renderer + live app/engine`, never the envelope; 24/5/14 over 43; the additive rule; the three standing statements) — all present on **both** artifacts | **PASS** |

**The twelve re-derivations §5.10 assigns to gate 5:** `AC-3` PASS · `AC-4` **FAIL** (`09`'s `A/B`; `K-5`) ·
`AC-5` PASS (pin matches its own recorded value; `K-15` records the tree's later move) · `AC-14` PASS ·
`AC-19` PASS · `AC-24` PASS · `AC-25` PASS · `AC-26` PASS · `AC-27` PASS · `AC-28` PASS ·
`AC-36` PASS · `AC-37` PASS · `AC-38` **FAIL** (`K-1`, `K-3`) · `AC-39` PASS · `AC-40` **FAIL**
(`K-4`, `K-6`) · `AC-42` PASS. (`AC-51` and `AC-54` are attested in the table above.)

---

## Re-derivations and their results

| # | Figure re-derived | Method | Result |
| --- | --- | --- | --- |
| 1 | each page's claim census total | count evidence-table rows by `claim id` pattern, right-anchored cell parsing | **27, 30, 48, 38, 28, 44, 47, 49, 39, 36, 87 — all eleven match the pages' own census lines** |
| 2 | each page's `live-unverified` count | count `status` cells equal to `live-unverified` | 2, 7, 7, **10**, 3, 3, 4, 4, 4, 1, 9 — **page 03 mismatches its own census (10 vs 6)**; set total **54** vs README's **50** → `K-1`, `K-3` |
| 3 | the README's inventory numbers | re-read the inventory table and compare with the chapters' censuses | **per-page totals: all 11 match.** Set-wide: rows **473 = 473** (match); `live-unverified` **50 vs 54** (mismatch) |
| 4 | the pane census and `orderPaneCatalog` order | re-derive the 9 registrations and sort by `app-menu.ts`'s comparator | **match, 9/9, order and spelling identical** |
| 5 | chapter 08's entry count and console sub-list | count `**n.**` entries and `**Cn.**` entries; read the census line | **32 entries (cap 40, census says 32) and 9 console entries (census says 9) — match** |
| 6 | the marker↔row correspondence on every page | count body-level `[live-unverified]` markers vs `live-unverified` rows | **01: 4/7 · 02: 11/7 · 03: 7/10 · 04: 4/3 · 05: 3/3 · 06: 5/4 · 07: 6/4 · 08: 5/4 · 09: 2/1 · 10: 11/9** — exact 1:1 on none; `K-4`, `K-6` |
| 7 | the count of `live evidence` cells per verdict against the ledger | classify all 473 last cells and all 43 ledger ids | **pages: `n/a` 311 / `not driven` 130 / `PASS` 23 / `FAIL` 9.** **ledger: 24 PASS / 5 FAIL / 14 NOT-DRIVABLE = 43 rows.** Differences, explained rather than smoothed: the ledger's 43 are row **verdicts**, the pages' 473 are claim **cells** — but three row-level placements differ (`C01-026`, `C02-047`, `C05-044`; `K-10`) and the ledger's own PASS list contains `C02-045`, which its coverage table and page 02 mark **FAIL** (`K-11`). The pages' 23 PASS < 24 because page 01's `C01-026` and page 02's `C02-047` were recorded `not driven`; page 08's PASS sits on `C08-006` where the ledger's is `C08-008` (`K-12`). The 9 FAIL **cells** mark 5 findings across dependent rows (§5.2(3a) permits the finding-id form), so the cell count and the row count are different measures — the discrepancy is explained, not laundered |
| 8 | PBT / register | n/a | **0 register rows, 0 attempts, no generator run, no test file written** |

---

## Verdict summary

| Verdict | Count |
| --- | --- |
| **PASS** | **82** |
| **FAIL** | **14** |
| **NOT-BLIND-DERIVABLE** | **1 row carrying 27 named claim ids** (`M-13`; the ids are listed in its cell and in the `AC-49` attestation) |
| **NOT-TESTABLE** | **0** |
| **total items** | **97** |

*(87 family items — 75 PASS, 11 FAIL, 1 NOT-BLIND-DERIVABLE roll-up row — plus the 10 gate-5
acceptance-check rows = 7 PASS and 3 FAIL. A gate-5 attestation row is counted PASS when its
attestation is a claim-id list that holds, which is the form §5.3(1)/`AC-43` demands.)*

**Acceptance-check verdicts (gate-5-owned):** `AC-43` PASS · `AC-44` PASS · **`AC-45` FAIL** ·
`AC-46` PASS · `AC-47` PASS · **`AC-48` FAIL** · `AC-49` PASS · `AC-50` PASS · **`AC-51` FAIL** ·
`AC-54` PASS. Re-derivation set: `AC-3` PASS, **`AC-4` FAIL**, `AC-5` PASS, `AC-14` PASS,
`AC-19` PASS, `AC-24` PASS, `AC-25` PASS, `AC-26` PASS, `AC-27` PASS, `AC-28` PASS, `AC-36` PASS,
`AC-37` PASS, **`AC-38` FAIL**, `AC-39` PASS, **`AC-40` FAIL**, `AC-42` PASS.

**Standing statements (unweakened):**
- **Nothing in this set is app-green.** Nothing in this pass is app-green either.
- **Nothing in this set is live-green.** The gate-6 battery's PASSes are additive; **five of its
  rows FAILED**, and this pass did not re-run it.
- The assembled UI was **not re-driven** by this pass; the live layer was read as a record.
- **No generator was run or simulated, and no test file was written or modified.**

---

## Cross-reference list

- **Contract:** `docs/specs/ag-ug-1-user-guide-set.md` — §5.1(1)/(1a)/(4)/(4a)/(5), §5.2(1)–(7),
  §5.3(1)–(8), §5.4(1)–(6), §5.5, §5.6, §5.7, §5.8, §5.9(`S-1`…`S-17`), §5.10(`AC-1`…`AC-54`),
  §5.11, §5.12, §7(`X-1`…`X-18`).
- **Pages:** `docs/user-guide/README.md` · `01-getting-started.md` ·
  `02-window-layout-panes-and-tabs.md` · `03-documents-and-editing.md` ·
  `04-import-and-store-registry.md` · `05-your-data-on-disk.md` · `06-search-and-retrieval.md` ·
  `07-gnosis-engine-and-its-panes.md` · `08-troubleshooting-reference.md` · `09-known-limits.md` ·
  `10-operator-guide-settings-security-and-mcp.md`.
- **Prior records used as leads, not repeated:** `docs/specs/ag-ug-1-live-report-2026-09-28.md`
  (including its appended row-level ledger) · `docs/specs/ag-ug-1-adversarial-gate-report.md`.
- **Pinned source read:** Astrographer `src/renderer/{index.html,pane-registry.ts,sidebar-panes.ts,gnosis-panes.ts,gnosis-crud-panes.ts,modal-state.ts,layout-state.ts,pane-graph.ts,pane-gutter.ts,pane-drag.ts,tab-strip.ts,tab-state.ts,secure-panels.ts,cross-document-shared.ts,renderer.ts,hover-preview.ts}` ·
  `src/main/{app-menu.ts,main.ts,security.ts,mcp-server.ts,module-store.ts,import-directory.ts,rag-store*.ts,operator-settings-store.ts,engine-*.ts,vector-cache.ts,security-store.ts}` ·
  `src/shared/types.ts` · `package.json` · `scripts/start-app.sh` · this repository's
  `docs/specs/engine-transport-auth-spec.md` · `docs/specs/engine-wire-contract.md` ·
  `docs/specs/gnosis.md` · `docs/defects.md`.
- **Exemptions on record (this artifact):** TDD — not owed (no code authorised). PBT/register —
  **NOT APPLICABLE, 0 rows, 0 attempts**. Trio — not owed, not re-measured.

---

# GATE-5 CLOSURE — re-verification (2026-09-28)

- **Role:** blind-test writer (gate 5), **closure pass**. **Date:** 2026-09-28. **Supervisor input:**
  the bookkeeping-fix pass over the pages and the spec (rulings `R-1`…`R-5`, written into
  `docs/specs/ag-ug-1-user-guide-set.md` at §5.2(3a-amendment), §5.3(8) and §5.12(3)).
- **What this pass re-verified, and what it did NOT re-open.** The **14 FAIL items**; the contradictions
  **`K-1`…`K-15`**; the three items the fixer declared it could not close; and the gate-5-owned checks
  **`AC-45`, `AC-48`, `AC-51`** plus the re-derivations that had FAILED (**`AC-4`, `AC-38`, `AC-40`**).
  The other 83 items of the 97-item set are **carried forward unchanged** and were not re-derived here.
- **Blindness unchanged.** I authored none of these pages; **I did not read `src/` in this pass** — every
  reading below is of documentation (the eleven pages, the contract, the gate-6 record and its ledger) or
  of the pinned tree's **metadata** (one `git rev-parse` / `git log -1` / `git diff --stat`, no file
  content). The fixer's report was **not** taken on trust; each closure below was re-measured.
- **Layer declaration (RCA-12).** Documentation layer only, plus the pinned tree's HEAD/diff metadata.
  **Nothing here is app-green, and nothing here is live-green** — not for a page, not for a set, not for
  the five live FAILs. **I did not re-drive the assembled UI**: no Electron boot, no engine contact, no
  import, no DOM read and no screenshot in this pass. The gate-6 battery's record is read **as a record**
  (`R-3`), not re-run.
- **PBT / register — NOT APPLICABLE:** DOC-LAYER, **0 register rows, 0 attempts, 0 property rows added**.
  **No generator was run or simulated, and no test file was written or modified by this pass.**
- **The Astrographer tree is READ-ONLY and was not modified** (read-only `git` queries only; no write of
  any kind). Trio not owed and not re-measured (no Rust source, test, config or script touched).

## Snapshot this closure is pinned to (mandatory, because the set MOVED during it)

| artifact | `md5` at the moment of reading |
| --- | --- |
| `docs/user-guide/README.md` | `833b7e6ee2793815b735832dbfd5527e` |
| `01-getting-started.md` | `b97e7ac1b5f92b991f626e7c0bb70ab3` |
| `02-window-layout-panes-and-tabs.md` | `66549f576e0b3a8ab42c012242b6a0c7` |
| `03-documents-and-editing.md` | `9938255a1172edc00ec9dda2761c9d92` |
| `04-import-and-store-registry.md` | `8fecf59e3e9b90e4d80f4f5812c212e4` |
| `05-your-data-on-disk.md` | `342ba28d30cfb5f17d271dd55df8ad67` |
| `06-search-and-retrieval.md` | `f2e8cb5805ee1a31b63bae6f225e4bd5` |
| `07-gnosis-engine-and-its-panes.md` | `25f032474311f8a723dc1a66eb585dee` |
| `08-troubleshooting-reference.md` | `eb968495b953ea7d687673fe0b912879` |
| `09-known-limits.md` | `2bce9ba8da350b96482fb4535a64fa8e` |
| `10-operator-guide-settings-security-and-mcp.md` | `706858a572e89f1c8d8ddf645d6486f8` |
| `docs/specs/ag-ug-1-user-guide-set.md` (contract) | `4fdf7ee4c56b1dacd44270e5a7788c5c` |
| `docs/specs/ag-ug-1-live-report-2026-09-28.md` (ledger) | `87fec7a2692fb9773ddb5fccfd9adfe9` |
| this artifact before the append | `207f8fc580b890b3d9afde6b9a3ccd4d` |

**CONCURRENT-EDIT HAZARD — recorded, not excused.** While this closure pass ran, a **gate-7 proofread
pass** rewrote pages `02`–`09` and `README.md` (22:58:18–22:59:06) **and** the contract
(22:59:02) **and** the live report's coverage table (22:59:06), twice in the case of page `05` and
`README.md`. The readings below are the hashed snapshot; earlier states (e.g. the README's
`24 / 9 / 14 / 404` row, or page `05` with no `not driven` cell at all) are **not** what is verified.
Every verdict here is therefore **provisional on a moving artifact**, and a re-run of this section is
owed once the tree quiesces. Two defects below were **introduced** by that concurrent pass (§K-17) and
did not exist in the state this pass first read.

## 1. The 14 FAIL items of the gate-5 run — re-verified

Measured at the snapshot: **473** evidence rows · `status` **419 `source-verified` / 54
`live-unverified`** · `live evidence` cells **26 `PASS` / 9 `FAIL` / 21 `not driven` / 417 `n/a`**
(= 473). Per page (rows · PASS/FAIL/not driven/`n/a`): `README` 27 · 0/0/2/25 · `01` 30 · 6/1/0/23 ·
`02` 48 · 4/1/2/41 · `03` 38 · 2/4/4/28 · `04` 28 · 1/0/2/25 · `05` 44 · 2/0/**1**/41 · `06` 47 ·
2/0/2/43 · `07` 49 · 1/0/4/44 · `08` 39 · 1/1/3/34 · `09` 36 · 1/0/0/35 · `10` 87 · 6/2/1/78.

| # | item (gate-5 FAIL) | The reading that justifies the verdict | Verdict |
| --- | --- | --- | --- |
| 1 | **D-3** — page 02's marker↔row correspondence | page `02` now carries **7** claim-site body markers for its **7** `live-unverified` rows (`C02-042`…`C02-048`, one each, each declared in the row's own note) | **CLOSED** |
| 2 | **G-5** — no prose count of an external enumeration (page `04`) | the filed sentence (`04:69`, "one of the **three** values") is gone, **but the same banned count survives at `04:79`**: "what the source pins is the line's exact shape, the two empty lines, **the three status values** and the refresh points" — the store-status enumeration is ruled **NO — cite only** at §5.1(1a) | **STILL OPEN** (`K-13`) |
| 3 | **J-3** — every chapter-08 key is a string the app renders (`AC-48`) | entries **11** (`State: ` + `<state>`), **13** (`<name>: ` + `up`), **20** (`Create document` / `Create wiki`) and **26** (`Delete`) are re-keyed to rendered forms with the descriptive phrase moved into the parenthetical; **32** entries (cap 40) and **9** console entries, all 32 keys are literals or explicitly-labelled `prefix + <substitution>` shapes | **CLOSED** |
| 4 | **K-3** (family item) — the permission groups cited, never counted (page `10`) | the doubled "the same **two** groups" is gone and the enumeration count is gone; **but `10:108` still prints a number about the group default** — "the same groups on the same **two names** are the fallback" — in a sentence asserting "neither does this page"; the number names no derivation site in its own sentence (§5.3(4)) | **STILL OPEN** (`K-14`; the counted object is now the quoted `['read','dispatch']` value rather than the group set — a ruling for the spec owner, not a closure I can grant) |
| 5 | **L-1** — `live evidence` cells are closed-set values only (`AC-51`) | **0** cells carry free text: all 56 non-`n/a` cells are `PASS (<row id>)` / `FAIL (<finding id>)` / `not driven (<row id>)`; the observations live in the pages' own note lines and footers | **CLOSED** |
| 6 | **L-2** — a plain source reading says `n/a`; an unreached row says `not driven` (`AC-51`) | the 130-cell over-marking is gone (21 `not driven` cells, all with row ids), **but**: page `05`'s table carries exactly **one** `not driven` cell (`C05-041`, itself a `source-verified` row) and **41** `n/a`, while four places on that page (`05:165`, `:171`, `:177`, `:180`) state `15 not driven / 27 n/a` and name **`C05-025`…`C05-038`** — rows whose cells read `n/a` — as the fourteen not-driven ones | **STILL OPEN** (`K-7` residual, now page-`05`-local; see `K-17`) |
| 7 | **L-6** — the census reconciles against the `status` column alone (`AC-38`) | every chapter's census line equals its table (`30/7`, `48/7`, `38/10`, `28/3`, `44/3`, `47/4`, `49/4`, `39/4`, `36/1`, `87/9`, README `27/2`), the set sums to **473 claims / 54 `live-unverified`** on both sides, and page `03`'s census now reads **10** (its own table's value) | **CLOSED** |
| 8 | **L-8** — the pages' `not driven`/`PASS` rows agree with the ledger (`R-3`) | the three filed rows now agree (`C01-026` PASS, `C02-047` `not driven`, `C05-044` `n/a` with the ledger silent) — **but 11 rows' verdicts are still missing from the ledger and 1 ledger verdict has no page**: `C07-024`/`C07-033`/`C07-037`/`C07-047` (`not driven`), `C03-004`/`C03-005`/`C03-006`/`C03-031` (`FAIL (F-7)`; the ledger's FAIL list does not carry `C03-004` even though the coverage table calls it "this list's row"), `C05-041` (`not driven` on a `source-verified` row), `C07-046` and `C08-006` (`PASS` on `source-verified` rows), against `C10-053` (ledger PASS; page `10` records it `source-verified` / `n/a`) | **STILL OPEN** (`K-16`) |
| 9 | **M-4** — every chapter's Track label is in the closed set (`AC-4`) | `01`–`09` are `A`, `10` is `B`, README `A+B`; page `09` now carries **`Track: `A``** with the both-readers fact in its parenthetical, and every chapter carries its Reader line | **CLOSED** |
| 10 | **M-10** — marker↔row 1:1 (`AC-40`) | 1:1 now holds on `02`, `04`–`10` (7/7, 3/3, 3/3, 4/4, 4/4, 4/4, 1/1, 9/9 claim-site body markers) — **but not on three pages**: `README` **0** claim-site markers for **2** rows (`C00-022`, `C00-023`); `01` **6** for **7** (`C01-025` has no body marker); `03` **6** marker sites for **10** rows (`C03-004` and `C03-031` unmarked, and one marker at `03:40` covers `C03-034`+`C03-005`+`C03-006`), each page still asserting exactness | **STILL OPEN** |
| 11 | **M-12** — the reviewer's counts reconcile with the chapters | the pane census and the claim censuses reconcile; **the README's live-evidence columns do not** — its page-`05` column (`2 / 0 / 15 / 27`) and its set row (`23 / 9 / 15 / 403`) disagree with the pages' own columns (measured `2/0/1/41` and `26/9/21/417`), and the README disagrees with **itself** three ways: its per-page columns sum to **26 / 9 / 35 / 403**, its printed addends sum to **26 / 9 / 33 / 380**, and its set row prints **23 / 9 / 15 / 403**. Page `05`'s tally likewise disagrees with page `05`'s own table | **STILL OPEN** (`K-2` residual + `K-17`) |
| 12 | **`AC-45`** — claim census re-derived; a mismatch is a FAIL | see §4 — every page's census and every set-wide total now match my re-derivation | **PASS** |
| 13 | **`AC-48`** — troubleshooting keys re-derived; each is a rendered string | see §4 — the four non-rendered keys are re-keyed | **PASS** |
| 14 | **`AC-51`** — fifth column + closed-set cells | see §4 — three cells fail the plain-source-reading clause ⟨DEFECTS-REVIEW FIX 2026-09-28, finding 3 — §4's dated marker reduces this to **two** cells (`C05-041`, `C07-046`); `C08-006` reads **`n/a`** and the ledger's `n/a` class carries it, so the superseded `three` is kept visible here.⟩ | **FAIL** |

## 2. Contradictions `K-1`…`K-15` — re-verified

| item | filed contradiction | Reading at the snapshot | Verdict |
| --- | --- | --- | --- |
| `K-1` | README set-wide `live-unverified` wrong by four; page `03` inflated | README's inventory states **54** (its per-page column sums to it); page `03`'s census reads **10** = its table | **CLOSED** |
| `K-2` | README per-page live-evidence columns do not match the pages | 9 of 11 columns now match; **page `05` (`2/0/15/27` vs measured `2/0/1/41`) and the set row (`23/9/15/403` vs measured `26/9/21/417`) still do not**, and the quoted addends do not sum to the printed totals | **STILL OPEN** |
| `K-3` | page `03`'s census contradicted its own table | census `10` = table `10` (`C03-004`, `C03-005`, `C03-006`, `C03-031`, `C03-032`…`C03-037`) | **CLOSED** |
| `K-4` | page `03` missing markers for `C03-032`/`033`/`034` | all three now have a marker site (`03:51`, `:73`, `:40`); the residual unmarked rows are filed under `M-10` | **CLOSED** |
| `K-5` | page `09`'s Track label outside the closed set | `09:5` reads **`Track: `A``** | **CLOSED** |
| `K-6` | page `02` over-marked (11 markers vs 7 rows) | **7** claim-site body markers vs 7 rows | **CLOSED** |
| `K-7` | 130 `not driven` cells where the closed set demands `n/a` | 21 `not driven` cells, all on rows with a live surface except **`C05-041`** (`source-verified`), **plus page `05`'s prose claiming 14 `n/a` rows as `not driven`** | **STILL OPEN** (residual) |
| `K-8` | cells carried free-text sentences | 0 cells carry prose; every non-`n/a` cell carries the closed value and its id | **CLOSED** |
| `K-9` | four chapter-08 keys are not user-visible strings | entries 11/13/20/26 re-keyed to rendered forms | **CLOSED** |
| `K-10` | the three filed row attributions (`C01-026`, `C02-047`, `C05-044`) | all three now match the ledger (`PASS` / `not driven` / `n/a`-with-silence) | **CLOSED** (new instances filed as `K-16`) |
| `K-11` | the ledger's own arithmetic and its coverage-table ⇄ ledger agreement | **still broken**: the PASS list literally holds **27** ids (`C02-045` and `C02-047`, which the same paragraph says were moved out, were annotated and not removed), the FAIL list holds **5** while the coverage table calls `C03-004` "this list's row" (absent), the NOT-DRIVABLE list holds **16** ids under a "14 rows" header; `25 + 5 + 16 = 46` ids against the stated `24 + 5 + 14 = 43`, and `C10-053` is carried as a PASS row no page records | **STILL OPEN** |
| `K-12` | page `08`'s live PASS recorded on the wrong row | the ledger now carries `C08-008` as NOT-DRIVABLE (matching page `08`'s `not driven`) and page `08` keeps a dated disagreement note — **but the page's `PASS` sits on `C08-006`, a row the ledger does not carry**, so under `R-3` (`the ledger wins`) it is a minted verdict | **STILL OPEN** |
| `K-13` | a prose count of an unsanctioned enumeration (page `04`) | `04:69` fixed; `04:79` still prints "the **three** status values" | **STILL OPEN** |
| `K-14` | a printed permission-group count (page `10`) | "the same two groups" twice → "the same groups on the same **two names**" once, in a sentence asserting no count is printed | **STILL OPEN** (residual; object of the count shifted from the group set to the quoted default value — spec-owner ruling) |
| `K-15` | the pinned tree has advanced since the pages were authored | **verified independently**: Astrographer HEAD is `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`); `git diff --stat 7df7571d…376bbcd2` touches **only** `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`, `scripts/electron-divergence.mjs`, `tests/unit-divergence-spawn-contract.test.ts` — **no `src/**`, no `package.json`, no `scripts/start-app.sh`** — so the documented surface is unchanged; and **all eleven pages + the README** carry the reading with its scope and the six-path list, plus the owed landing re-verification | **CLOSED** |

**New items filed by this closure pass (they are not re-numbered `K-` entries of the original fifteen):**

- **`K-16` — page verdicts the ledger does not carry, and one ledger verdict no page carries.** Under
  `R-3` a page may not mint a verdict for a row the ledger is silent about. Silent-ledger verdicts at the
  snapshot: `C07-024`, `C07-033`, `C07-037`, `C07-047` (`not driven`); `C05-041` (`not driven`, on a
  `source-verified` row); `C07-046`, `C08-006` (`PASS`, on `source-verified` rows); and, for the four
  page-`03` `FAIL (F-7)` cells, the ledger's FAIL list omits `C03-004` — the row the coverage table
  itself calls "this list's row" — leaving the four cells ledger-unanchored (the other three are the
  dependent-row annotations §5.3(8)/`R-3` permit). Reverse direction: `C10-053` (ledger PASS; page `10`
  `source-verified` / `n/a`). **Also**: at the snapshot, **8** `live-unverified` rows mint a verdict the
  ledger's lists do not carry (`C03-004`, `C03-005`, `C03-006`, `C03-031`, `C07-024`, `C07-033`,
  `C07-037`, `C07-047`) and **3** more sit on `source-verified` rows (`C05-041`, `C07-046`, `C08-006`) — ⟨DEFECTS-REVIEW FIX 2026-09-28, finding 3 — this snapshot count is superseded in fact and stays visible: in force, **two** of those rows are in the residual — `C05-041` and `C07-046` — because `C08-006` reads **`n/a`** on page `08` and the ledger's own `n/a` verdict class carries it, while `C05-044` reads **`n/a`** too, placed there by the ledger's extension under `K-10`. The extension also placed all eleven rows the ledger had been silent about, so only `C07-046` remains outside its lists.⟩
  a reconciliation only the ledger's owner can perform, because `R-3` makes the ledger the authority.
- **`K-17` — page `05`'s `live evidence` tally contradicts page `05`'s own column (introduced by the
  concurrent gate-7 pass).** The page states `15 not driven / 27 n/a` at `05:165`, `:171`, `:177` and
  `:180` and names `C05-025`…`C05-038` as the fourteen not-driven rows; those rows' cells read **`n/a`**
  (`C05-025`, `C05-030`, `C05-035`, `C05-038` re-read individually), and the table carries exactly **one**
  `not driven` cell, `C05-041`, with **41** `n/a`. That false tally has propagated into the README's
  page-`05` column and set row, and into the contract's own §5.3(8) gate-7 amendment, which lists **29**
  row ids (its `C05-025`…`C05-038` span is fourteen, not the "fifteen" it prints as the total, and its
  list omits the two README cells it also claims to count).
- **`K-18` — `AC-51`'s plain-source-reading clause vs the two `PASS` cells.** `C07-046`
  (`GnosisPanes.boot()` calls `this.refresh()`) and `C08-006` (`` content: `State: ${report.state}` ``)
  are `source-verified` rows whose cells carry `PASS`. ⟨DEFECTS-REVIEW FIX 2026-09-28, finding 3 — the second id is superseded in fact and stays visible: page `08`'s `C08-006` cell now reads **`n/a`** (page `08`'s `PASS` sits on `C08-008`, the ledger's own verdict row for that page, and the ledger's `n/a` verdict class carries `C08-006`), so this item's open set is **one** `PASS` cell, `C07-046`. The clause-3 residual as a whole is `C05-041` and `C07-046`.⟩ `AC-51`'s third clause fails any row whose
  observable is a plain source reading and whose cell is not `n/a` — so either those cells become `n/a`
  with the reading moved to prose (which `R-1`/`R-3` favour, since the ledger carries neither row), or
  the clause and the ledger are amended to admit a driven reading on a `source-verified` row (§5.2(3a)'s
  PASS row is generic; the closed set is not the issue — attribution is).

## 3. The three items the fixer declared unclosable — ruled

- **(a) `K-12`'s ledger-vs-page disagreement — `STILL OPEN`, and the dated note does not close it.**
  The fixer *did* align the ledger's `C08-008` to the page (it now reads NOT-DRIVABLE, matching page
  `08`'s `not driven`) and *did* leave a dated note on the page — the note is honest and names both rows.
  But `R-3` is dispositional, not diaristic: the page's `PASS` sits on `C08-006`, a row the ledger does
  not carry, so the page mints a verdict the ledger has not granted, and the note says as much. The only
  two compliant resolutions are (i) the ledger's owner amends the ledger to carry `C08-006` as a PASS row
  (the page's live note being the only record of that reading), or (ii) page `08`'s `C08-006` cell becomes
  `n/a` and the observation moves into the prose. **Owner: the ledger's owner (supervisor / gate-6 record)
  first, then the page.** No closure is available from the page side alone, and none is granted here.
- **(b) The FAIL measure — the two measures ARE honestly stated; the defect is the ledger's list, not the
  pages' wording.** `5` ledger FAIL **rows** (`C01-025`, `C02-045`, `C08-011`, `C10-042`, `C10-069`) vs
  `9` page FAIL **cells** (`C01-025`, `C02-045`, `C03-004`, `C03-005`, `C03-006`, `C03-031`, `C08-011`,
  `C10-042`, `C10-069`) is not a bookkeeping discrepancy: §5.2(3a), §5.3(8) (`R-3`), §5.12(3) ("a
  page's `FAIL` **cells** and the ledger's **`FAIL`** rows remain different measures: one finding may
  annotate several dependent rows"), the record's own FAIL row (`docs/specs/ag-ug-1-live-report-2026-09-28.md:30`,
  `:101-105`) and the README's "A `FAIL` cell is not a finding count" paragraph all say the same thing,
  and they agree with my measurement. **What the pages must say** — and do: the 9 cells are
  **finding-annotations across dependent rows** (`F-1`↦`C01-025`, `F-3`↦`C02-045`, `F-7`↦
  `C03-004`+3 dependent, `F-5`↦`C08-011`, `F-8`↦`C10-042`, `F-9`↦`C10-069`), the ledger's 5 are **row
  verdicts**. What the pages must **also** be able to say, and cannot yet, is that each of those cells
  is anchored to a ledger row: the ledger's FAIL list omits `C03-004` while its coverage table calls
  `C03-004` "this list's row". **So: no defect in the two-measure statement; a ledger-side omission
  (`K-11`) that leaves four page-`03` cells unanchored.** Owner: the ledger's owner.
- **(c) `C09-029` — `SUPERSEDED`.** The premise no longer holds: the ledger at the snapshot lists
  `C09-029` in its **PASS** list, page `09` records `PASS (`C09-029`)` (single id — the two-id form is
  itself gone), and the page's prose explains that chapter `10`'s `C10-085` records the *same* reading.
  Residual, not a contradiction: the one reading is counted as a `PASS` cell on **two** pages, which is
  why the pages' PASS cells total **26** against the ledger's stated **24** (and its listed **25**) —
  a per-page counting question for the ledger's owner, not a page defect.

## 4. The gate-5-owned checks re-run — attested as claim-id lists

**The attestation is a claim-id / artifact-id list, never a verdict word and never a summary judgement**
(§5.3(1), `AC-43`). Only the five named checks were re-run; the rest of the gate-5 block (`AC-43`,
`AC-44`, `AC-46`, `AC-47`, `AC-49`, `AC-50`, `AC-54`) is **carried forward** from the gate-5 run.

| re-run check | Attestation (claim-id / artifact-id list re-derived in this pass) | Verdict |
| --- | --- | --- |
| `AC-45` claim census re-derived, mismatch = FAIL | `C00-001`…`C00-027` (27) · `C01-001`…`C01-030` (30, `live-unverified` 7) · `C02-001`…`C02-048` (48, 7) · `C03-001`…`C03-038` (38, **10**) · `C04-001`…`C04-028` (28, 3) · `C05-001`…`C05-044` (44, 3) · `C06-001`…`C06-047` (47, 4) · `C07-001`…`C07-049` (49, 4) · `C08-001`…`C08-039` (39, 4) · `C09-001`…`C09-036` (36, 1) · `C10-001`…`C10-087` (87, 9); each page's census line re-read against its own table; set totals **473 / 54** = the README inventory (`README.md:60-70`, `:72`) — **no mismatch remains** | **PASS** |
| `AC-48` every troubleshooting key is a rendered string | `C08-001`…`C08-039` re-read entry by entry: 32 numbered keys (cap 40) all literals or labelled `prefix + <substitution>` forms; the four re-keyed — `C08-011` (entry 11, `State: ` + `<state>`), `C08-013` (entry 13, `<name>: ` + `up`), `C08-022`/`C08-023` (entry 20, `Create document` / `Create wiki`), `C08-029` (entry 26, `Delete`); `C1`…`C9` console sub-list separate (9) | **PASS** |
| `AC-51` fifth column + closed-set cells | headers: eleven files, `README.md` + `01`…`10`, all `\| claim id \| artifact path \| symbol/label (verbatim) \| status \| live evidence \|`; cells `C00-001`…`C10-087` (473) — closed set held, 0 free-text cells, 0 empty cells, every id form correct; **failing clause 3 (plain source reading must say `n/a`)**: `C05-041` (`not driven`), `C07-046` (`PASS`), `C08-006` (`PASS`) ⟨DEFECTS-REVIEW FIX 2026-09-28, finding 3 — the third id is superseded in fact and stays visible: page `08`'s `C08-006` cell reads **`n/a`**, and the ledger's own `n/a` verdict class carries it, so the clause-3 failures number **two** (`C05-041`, `C07-046`). `C05-044` reads `n/a` on page `05` as well and the ledger places it at `n/a` under `K-10`, so it is not part of the residual either.⟩; **plus the page-`05` tally** (`05:165`, `:171`, `:177`, `:180`) claiming `C05-025`…`C05-038` as `not driven` where their cells read `n/a` | **FAIL** |
| `AC-4` chapter Track labels | `01`…`09` front matter (`05:5`, `06:5` unquoted, `07:7`, `08:7`) `Track: `A``, `09:5` **`A`**, `10:5` **`B`** (last chapter and last in `README.md`'s inventory), `README.md:5` `A+B`; Reader line present on all eleven | **PASS** |
| `AC-38` census reconciles against `status` alone | the eleven census lines above + `README.md:60-70` inventory columns (`claims` 27/30/48/38/28/44/47/49/39/36/87 = **473**; `live-unverified` 2/7/7/10/3/3/4/4/4/1/9 = **54**); the `live evidence` column changes no number (`AC-52` re-checked: 419 + 54 = 473, closed set) | **PASS** |
| `AC-40` marker↔row 1:1 | 1:1 verified on `02` (`C02-042`…`C02-048`), `04` (`C04-026`…`C04-028`), `05` (`C05-042`…`C05-044`), `06` (`C06-008`, `C06-047`, `C06-026`, `C06-037`), `07` (`C07-024`, `C07-033`, `C07-037`, `C07-047`), `08` (`C08-008`, `C08-011`, `C08-015`, `C08-016`), `09` (`C09-029`), `10` (nine rows); **failing**: `README` (`C00-022`, `C00-023` — no claim-site marker), `01` (`C01-025` unmarked in the body; 6 markers / 7 rows), `03` (`C03-004`, `C03-031` unmarked in the body and one marker covering `C03-034`+`C03-005`+`C03-006`; 6 sites / 10 rows) | **FAIL** |

## 5. Revised verdict summary (97 items) — items that changed are marked ⟳

| Verdict | Was (gate-5 run) | **Now (closure)** |
| --- | --- | --- |
| **PASS** | 82 | **89** ⟳ (`D-3`, `J-3`, `L-1`, `L-6`, `M-4`, `AC-45`, `AC-48`) |
| **FAIL** | 14 | **7** (`G-5`, `K-3` family item, `L-2`, `L-8`, `M-10`, `M-12`, `AC-51`) |
| **NOT-BLIND-DERIVABLE** | 1 row, 27 named claim ids | **1** (unchanged; `M-13`) |
| **NOT-TESTABLE** | 0 | **0** |
| **total** | 97 | **97** |

*(87 family items = 80 PASS / 6 FAIL / 1 NOT-BLIND-DERIVABLE roll-up; plus the 10 gate-5
acceptance-check rows = 9 PASS / 1 FAIL. `AC-43`, `AC-44`, `AC-46`, `AC-47`, `AC-49`, `AC-50`, `AC-54`
keep their PASS verdicts, carried forward and **not** re-derived in this pass; `AC-45` and `AC-48`
moved FAIL → PASS; `AC-51` remains FAIL.)*

**Re-derivation set:** `AC-3` PASS (carried) · **`AC-4` PASS** (was FAIL) · `AC-5` PASS (pin intact; the
drift reading is now carried on every page) · `AC-14` PASS · `AC-19` PASS · `AC-24` PASS · `AC-25` PASS ·
`AC-26` PASS · `AC-27` PASS · `AC-28` PASS · `AC-36` PASS · `AC-37` PASS · **`AC-38` PASS** (was FAIL) ·
`AC-39` PASS · **`AC-40` FAIL** (unchanged) · `AC-42` PASS.

## 6. What remains OPEN, with its owner

| open item | what it is, at the snapshot | owner |
| --- | --- | --- |
| `K-11` | the ledger's three lists hold **46** ids (PASS 27 literal / 25 live, FAIL 5, NOT-DRIVABLE 16) against the stated `24 + 5 + 14 = 43`; the FAIL list omits `C03-004`; `C10-053` is carried as PASS with no page verdict; §5.12(3)'s "11 rows it does not carry" vs the lists' 9 | **the ledger's owner (supervisor / gate-6 record)** — `R-3` makes the ledger the authority, so it must be corrected first |
| `K-16` | 8 `live-unverified` rows and 3 `source-verified` rows mint page verdicts the ledger does not carry (`C03-004`-family, `C07-024`/`033`/`037`/`047`, `C05-041`, `C07-046`, `C08-006`); `C10-053` the reverse | **the ledger's owner, then the page authors** (pages move only after the ledger does) |
| `K-12` | page `08`'s `PASS` on `C08-006` vs the ledger's `C08-008`; dated note stands, `R-3` unsatisfied | **the ledger's owner (ruling), then page `08`** |
| `K-17` | page `05`'s four-place tally (`15 not driven / 27 n/a`) contradicts its own column (`1 / 41`); propagated into `README.md` and into the contract's §5.3(8) gate-7 amendment (29-id list labelled "fifteen") | **page `05`'s author + the README's author + the contract's owner** |
| `K-2` / `M-12` | `README.md`'s page-`05` column and its set-wide live-evidence row (`23/9/15/403`) vs the pages' measured `26/9/21/417`; the README's own columns sum to `26/9/35/403` and its printed addends to `26/9/33/380` — three mutually inconsistent figures on one page | **the README's author** |
| `K-7` / `L-2` / `AC-51` | `C05-041` (`not driven` on a `source-verified` row); `C07-046`/`C08-006` (`PASS` on `source-verified` rows) — `AC-51` clause 3 | **the page authors, after the ledger ruling** |
| `M-10` / `AC-40` | missing claim-site markers: `README` (`C00-022`, `C00-023`), `01` (`C01-025`), `03` (`C03-004`, `C03-031`, plus one marker covering three rows) — three pages still assert exactness | **the page authors** |
| `K-13` / `G-5` | `04:79` prints "the **three** status values" for an enumeration ruled *cite only* | **page `04`'s author** |
| `K-14` / `K-3` | `10:108` prints "the same two names" in a sentence asserting no count is printed | **page `10`'s author + the contract's owner (ruling)** |
| concurrency | the set was rewritten under this pass (`02`–`09`, `README`, the contract, the record, 22:58:18–22:59:06); every verdict here is pinned to the hashes above | **supervisor** — a re-run of this closure section is owed once the tree quiesces |
| landing debt | the set's pin no longer matches the tree's HEAD; the landing pass owes the re-verification (§5.8(2), §5.11(3), `R-5`) and the machine drift check (recorded as owed, not done) | **the Astrographer landing pass** |

**⟨DEFECTS-REVIEW FIX 2026-09-28, finding 5 — this §6 table reconciled against §7 and against the ledger's extension: per item, what is closed and what remains.⟩** This marker is a bookkeeping reconciliation, **not** a gate re-run: nothing was executed, no check was re-run, and no verdict inside the table above is changed — the table's own readings stay visible as the closure pass's record. It is read from three sources: the **extended row-level ledger** (the appendix of `docs/specs/ag-ug-1-live-report-2026-09-28.md`), this artifact's **§7 closure line**, and the eleven pages' own bytes as they now stand.

| §6 item | state now, and the record it is read from |
| --- | --- |
| `K-11` — the ledger's own lists against its stated arithmetic | **CLOSED** (§7): the ledger was **extended** so that its totals equal its rows — **25 PASS · 8 FAIL · 18 NOT-DRIVABLE · 3 `n/a` = 54** verdict rows; `C10-053` withdrawn from the PASS list for want of any page verdict (its cell `n/a`); `C08-008`'s duplicate instance in the NOT-DRIVABLE list removed. |
| `K-16` — page verdicts the ledger does not carry, and one ledger verdict no page carries | **CLOSED in the ledger's part; TWO page cells remain.** All eleven rows the ledger was silent about are placed in its lists (§7), and the reverse instance (`C10-053`) is withdrawn, so the only page verdict still outside the ledger is `C07-046` (`PASS` on a `source-verified` row — deliberately left, per the record's own note). With it, the residual is `C05-041` and `C07-046`, exactly as the gate-8 section's dated **finding 3** correction states. |
| `K-12` — page `08`'s `PASS` recorded on the wrong row | **CLOSED** (§7, with the ledger's `K-12` ruling): the ledger's `PASS` verdict for page `08` sits on `C08-008`, page `08`'s cell was moved to that row, and `C08-006` reads **`n/a`** — which the ledger's own `n/a` verdict class carries. |
| `K-17` — page `05`'s four-place `15 not driven / 27 n/a` tally | **CLOSED** (documentation review 2026-09-28, its §2 `S4`/`S6`): page `05`'s prose now reads **`2 PASS · 0 FAIL · 1 not driven · 41 n/a`** over 44 rows with the superseded figures marked, and its propagation — into `README.md` and into the contract's gate-7 amendment — is marked at each site (contract §5.3(8)'s gate-8 and defects-review amendments; the README's finding-2 pass). |
| `K-2` / `M-12` — the README's columns and its set row | **CLOSED for the per-page columns** (page `05`'s column is `2 / 0 / 1 / 41`); **CLOSED for the set row by the defects-review pass (finding 2)**: the pages' own fifth columns are the authority, and they sum to **26 PASS · 9 FAIL · 20 not driven · 418 `n/a` = 473** — 6+4+2+1+2+2+1+1+1+6 = 26 PASS · 1+1+4+0+0+0+0+1+0+2 = 9 FAIL · 2+0+2+4+2+1+2+4+2+0+1 = 20 not driven · 25+23+41+28+25+41+43+44+35+35+78 = 418 `n/a` — with the README's superseded readings (`30 / 9 / 16 / 418`, `26 / 9 / 17 / 421`, `23 / 9 / 15 / 403`) kept visible and marked `⟨DEFECTS-REVIEW FIX 2026-09-28, finding 2⟩`. The claims column is unchanged: **473 / 54**. |
| `K-7` / `L-2` / `AC-51` | **REDUCED to two cells** (finding 3, dated in the gate-8 section above): `C05-041` and `C07-046`. `C08-006` reads **`n/a`** (and the ledger's `n/a` class carries it) and `C05-044` reads **`n/a`** (placed there by the ledger under `K-10`), so neither is in the residual. `AC-51` stays **FAIL on 2 cells**. |
| `M-10` / `AC-40` | **CLOSED** (§7): the mapping is 1:1 on `README` (2 rows / 2 claim-site markers), `01` (7/7) and `03` (10/10), and the pages the closure pass already verified are unchanged. |
| `K-13` / `G-5` — the unsanctioned prose count on page `04` | **CLOSED** (§7; re-checked in the defects-review pass): the sentence now names `loaded`, `failed-corrupt` and `failed-missing`, and the string "the three status values" appears nowhere in the page. |
| `K-14` / `K-3` — the printed count on page `10` | **CLOSED** (§7; re-checked in the defects-review pass): the sentence now names `read` and `dispatch`, and the string "the same two names" appears nowhere in the page. |
| `concurrency` — this section's pin against the tree | **REMAINS OPEN, and wider after this pass**: the set's bytes moved again in the defects-review fix pass (`docs/user-guide/README.md`, `docs/user-guide/09-known-limits.md` and this unit's own records), so the hashes this closure section is pinned to no longer describe the tree, and a re-run of that section is still owed. |
| `landing debt` | **REMAINS OPEN, unchanged**: the recorded pin does not match the tree's HEAD; the landing pass owes the re-verification (§5.8(2), §5.11(3), `R-5`) and the machine drift check. |

**What this marker does not do:** it re-opens no item §7 closed, mints no verdict for a row the ledger does not carry, and changes no verdict of this artifact. **Nothing here is a gate result** — nothing was run, and nothing in this set is app-green, live-green, store-green or envelope-green. What remains open for `AG-UG-1` is exactly: **`AC-51`'s two cells**, the concurrency re-run, and the landing debt.

**Standing statements, unweakened (restated by this closure pass):**
- **Nothing in this set is app-green.** Nothing in this closure pass is app-green either.
- **Nothing in this set is live-green.** Five live rows FAILED; this pass **read** that record and did
  **not** re-run the battery.
- **The assembled UI was not re-driven by this pass** — no boot, no engine contact, no import, no DOM
  read, no screenshot; and **no live PASS was promoted, no `NOT-BLIND-DERIVABLE` item was softened, and
  no FAIL was softened into a pass**.
- **No generator was run or simulated** (PBT/register **NOT APPLICABLE**, 0 rows, 0 attempts), and **no
  test file was written or modified**.
- The Astrographer tree was **read-only**; the only writes of this pass are this appended section.

## 7. BOOKKEEPING CLOSURE LINE (2026-09-28, after the final reconciliation pass)

*Appended by the final reconciliation author. A bookkeeping closure line, not a gate re-run: **no check
was re-run**, nothing was executed, and no finding is re-argued. The readings below are read from the
reconciled text of the eleven pages and the live report's ledger.*

**What was reconciled (the inputs to the readings below).** The ledger appended to
`docs/specs/ag-ug-1-live-report-2026-09-28.md` is the single attribution authority, and it was
**extended** so that every row any page gives a verdict is listed and its totals equal its rows:
**25 PASS · 8 FAIL · 18 NOT-DRIVABLE · 3 `n/a` = 54 verdict rows** (the arithmetic: `24 + 5 + 14 = 43`
carried, `43 + 11 = 54`, and the two `source-verified` rows the pages also give a verdict to —
`C01-026`, a `PASS`, and `C05-041`, a `not driven` — are counted inside the PASS and NOT-DRIVABLE
totals). The eleven added rows:
`C03-005`/`C03-006`/`C03-031` **FAIL** · `C10-085` **PASS** ·
`C05-041`/`C00-022`/`C00-023`/`C07-024`/`C07-033`/`C07-037`/`C07-047` **NOT-DRIVABLE** · `C05-044`
**n/a** (its page note saying why: a page-created row the ledger carries no verdict for, so under `R-3`
the page mints none). `C10-053` is **withdrawn** from the ledger's PASS list (no page verdict supports
it, and page `10`'s cell reads `n/a`); `C08-008` is the ledger's PASS verdict for page `08` and its
second instance in the NOT-DRIVABLE list is the `K-11` duplicate, so `C08-006` reads `n/a`. Page cells
after the pass: `C01-025`, `C02-045`, `C03-004`/`C03-005`/`C03-006`/`C03-031`, `C08-011`, `C10-042`
and `C10-069` `FAIL`; `C08-008` `PASS`; `C03-032`/`C03-033` `PASS`; `C08-006` `n/a`. The set-wide
figures the pages' own columns now give: **473 claims · 54 `live-unverified` · 25 PASS · 9 FAIL ·
17 not driven · 422 `n/a`** (the extra PASS cell being `C07-046`'s `source-verified` cell, which the
ledger does not attribute, and the extra FAIL cells being page `03`'s four dependents of the one
finding `F-7`). The marker↔row mapping is now **1:1** on the three pages the closure pass left failing:
`README` (2/2, both at the inventory's own claim sites), `01` (7/7, the missing `C01-029` marker added)
and `03` (10/10, four markers added — `C03-004`, `C03-005`, `C03-006`, `C03-031` — and the ten
redundant cell markers removed). The two surviving prose counts are gone: `04`'s listing section (the
sentence the gate-7 pass cited at `04:79`) now names `loaded`, `failed-corrupt` and `failed-missing`
instead of "the **three** status values", and `10`'s enabled/disabled section (cited at `10:108`,
`10:107` after this pass's line shift) now names `read` and `dispatch` instead of "the same **two**
names"; the superseded wordings stay visible in each section's own note.

**`AC-4` — chapter Track labels (was FAIL at the gate-5 run, PASS at the closure pass): PASS on the
reconciled text.** Exact reading: `01`–`09` carry `Track: A` (`09:5` reads `A`, the both-readers fact
living in its parenthetical), `10` carries `Track: B`, and `README.md:5` carries `A+B`; every chapter
carries its Reader line. The label closed set `{A, B}` holds for every chapter and the README remains
the one exempt page (§5.4(1)). No page in this set changed a Track label in the reconciliation pass.

**`AC-38` — the census reconciles against the `status` column alone (was FAIL at the gate-5 run, PASS at
the closure pass): PASS on the reconciled text.** Exact reading: each chapter's census line equals its
own evidence table — `27/2`, `30/7`, `48/7`, `38/10`, `28/3`, `44/3`, `47/4`, `49/4`, `39/4`, `36/1`,
`87/9` — the set sums to **473 claims / 54 `live-unverified`** on both sides and equals
`README.md`'s inventory columns; the `live evidence` column changes no census number (419 + 54 = 473;
`AC-52` unaffected). The 54 is unchanged by this pass's edits: every edit here moved a `live evidence`
cell, a marker or a tally, never a `status` cell.

**`AC-40` — marker↔row 1:1 (FAIL at both the gate-5 run and the closure pass): PASS on the reconciled
text.** Exact reading: `README` **2 rows / 2 claim-site markers** (the inventory's own `live-unverified`
cells for `01` and `02`), `01` **7 rows / 7 body markers** (the missing `C01-029` marker added at the
drag-region/`Settings` sentence; all seven cell markers removed), `03` **10 rows / 10 body markers**
(the four missing markers added — `C03-004` at the surface sentence, `C03-005` at the blur sentence,
`C03-006` at the single-write sentence, `C03-031` at the no-save-control bullet — the one marker that
had covered `C03-034` + `C03-005` + `C03-006` now standing for `C03-034` alone, and the ten cell
markers removed). The pages the closure pass already verified (`02`, `04`–`09`) are untouched: `02`
7/7, `04` 3/3, `05` 3/3, `06` 4/4, `07` 4/4, `08` 4/4, `09` 1/1, `10` 9/9 — each one marker per row, no
duplicate and no row unmarked. **No page now asserts exactness that does not hold.**

**`AC-51` — fifth column and closed-set cells (FAIL at both the gate-5 run and the closure pass):
1 of 2 clauses now PASSES on the reconciled text; the check stays FAIL.** Exact reading: **clause 1/2
PASSES** — all eleven tables carry the exact five-column header, and **0** cells carry free text: every
non-`n/a` cell is `PASS (<row id>)` / `FAIL (<finding id>)` / `not driven (<row id>)`, with the
observations living in the pages' note lines and footers (the closure pass's `121`-cell finding is
closed); **clause 3 still FAILS on 2 cells, both on `source-verified` rows** — `C05-041` (`05:158`)
reads `not driven` although its observable is a plain source reading ("the listing's read-only-ness"),
so under `AC-51`/`R-2` it must read `n/a`, and `C07-046` (`07:455`) reads `PASS` although the battery's
ledger carries no verdict for it (it is outside the ledger's PASS list, which is why the set's PASS
*cells* number 26 while the ledger's PASS *rows* number 25) — so it too must read `n/a` under `R-3`.
`C08-006`'s `PASS` is **closed** by this pass (it now reads `n/a`, matching the ledger's `K-12`
ruling), and the page-`05` tally that contradicted its own column is **closed** (re-read from the
cells: `2 PASS · 0 FAIL · 15 not driven · 27 n/a` over 44 rows). The two remaining cells are page-side
work and are recorded as open; nothing else in `AC-51`'s scope is open.

**Nothing here is a gate result.** `AC-51` stays **FAIL** (2 cells), `AC-4`, `AC-38` and `AC-40` read
**PASS** on the reconciled text, and this line claims no green for the set, the app or the engine: no
live PASS was promoted, no `status` cell moved, no finding was re-argued, and nothing was run.

---

# GATE-8 DOCUMENTATION REVIEW — this artifact's closure lines re-checked (2026-09-28)

⟨**ADDED by the documentation reviewer (gate 8), 2026-09-28.** A reconciliation note, **not** a gate
re-run: no check was re-run, nothing was executed, the Astrographer tree was not touched, and **no
verdict of this artifact is changed**. What follows is read from the eleven pages' own bytes as they now
stand and from the live report's appended ledger.⟩

- **The gate-5 run's own headline is current and is what the trackers quote:** **97 items — 82 PASS /
  14 FAIL / 1 NOT-BLIND-DERIVABLE (27 named claim ids) / 0 NOT-TESTABLE**, then the closure addendum
  (**89 / 7** after the `K-1`…`K-15` bookkeeping fix) and the reconciliation pass' three further
  closures (`AC-4`, `AC-38`, `AC-40`). The pages' own figures the run measured — **473 claims / 54
  `live-unverified`** — are still exact.
- **`AC-51` remains OPEN/FAIL and is NOT closable from this artifact or from the pages alone.** The
  reconciliation pass left **two cells**: `C05-041` (`05:158`, `not driven` on a `source-verified` row)
  and `C07-046` (`07:455`, `PASS` on a `source-verified` row). **Both cells still carry exactly those
  values at these bytes** — verified this pass. Owner: the **ledger's owner** first (the ledger's own
  NOT-DRIVABLE list now names `C05-041`, so the page cell and the ledger agree on it and the residual is
  `AC-51` clause 3 rather than an attribution dispute), then the **page authors**, per the two compliant
  resolutions this artifact's §3(a) already states (the ledger amends the row, or the cell becomes `n/a`
  and the observation moves to prose). **⟨DEFECTS-REVIEW FIX 2026-09-28, finding 3 — the sentence that
  follows is superseded in fact and stays visible: the open set is TWO cells, not three.⟩** **The
  superseded sentence, kept visible:** *“The open set is three rows, not two, once page `08` is read:
  `C08-006` (`source-verified`, `PASS`) is a third cell in the same class, and the README's inventory
  and page `07`'s footer both record it. `AC-51` therefore stays FAIL with **3** cells outstanding, not
  1 or 2, and nothing in this pass softens it.”* **The reading in force:** page `08`'s `C08-006` cell
  reads **`n/a`** (`C08-008` carries page `08`'s `PASS`, the ledger's own verdict row for that page),
  and the ledger's `n/a` verdict class carries `C08-006`, so page and ledger agree and it is not a
  clause-3 failure; page `05`'s `C05-044` reads **`n/a`** too, placed there by the ledger's extension
  under `K-10`, and the ledger carries it at `n/a`. **The residual is therefore two cells:** `C05-041`
  (`not driven` on a `source-verified` row — `AC-51` clause 3, page-side) and `C07-046` (`PASS` on a
  `source-verified` row with no ledger verdict — clause 3 plus `R-3`), and `AC-51` stays **FAIL on 2
  cells**. The contract's §5.3(8) carries the matching dated amendment, and §6 above carries the
  reconciliation marker for every item this artifact's closure lines left open.
- **Two closure lines below are stale in fact and are kept visible, with the reading in force stated
  here.** (i) The reconciliation pass' `AC-51` line closes *“the page-`05` tally that contradicted its own
  column … (re-read from the cells: `2 PASS · 0 FAIL · 15 not driven · 27 n/a` over 44 rows)”*. **Page
  `05`'s table carries `2 PASS · 0 FAIL · 1 not driven · 41 n/a`** — exactly one `not driven` cell
  (`C05-041`) and 41 `n/a` — so the `15 / 27` pair was a tally figure, never a column sum; page `05`'s
  prose now states `1 / 41` and marks the superseded figures, and its `15` must not be restored.
  (ii) The same line's *“the set-wide figures the pages' own columns now give: 473 claims · 54
  `live-unverified` · 25 PASS · 9 FAIL · 17 not driven · 422 `n/a`”* is superseded by the pages' current
  cells: **26 PASS · 9 FAIL · 20 not driven · 418 `n/a`** over 473 rows ⟨DEFECTS-REVIEW FIX 2026-09-28, finding 2 — the superseded set reading **30 PASS · 9 FAIL · 16 not driven · 418 `n/a`** is kept visible here; re-derived cell by cell, the eleven pages' fifth columns give 26 PASS (6+4+2+1+2+2+1+1+1+6), 9 FAIL (1+1+4+0+0+0+0+1+0+2), 20 not driven (2+0+2+4+2+1+2+4+2+0+1) and 418 `n/a` (25+23+41+28+25+41+43+44+35+35+78), so 26 + 9 + 20 + 418 = 473.⟩ (`25` PASS on `live-unverified` rows, `1` on a `source-verified` row — `C07-046` — and `19` not driven on `live-unverified` rows, the twentieth on the `source-verified` row `C05-041` ⟨DEFECTS-REVIEW FIX 2026-09-28, findings 2 and 3 — the superseded split *“`26` PASS on `live-unverified` rows, `4` on `source-verified` rows — `C05-044`, `C07-046`, `C08-006`, `C09-029`”* is kept visible here: `C05-044` and `C08-006` read **`n/a`** on their pages at these bytes, and `C09-029`'s `PASS` is a `live-unverified` row the ledger's 25-id PASS list already names, so the `source-verified` PASS cells number **one**, not four; page `01`'s `C01-026` also reads `live-unverified`, not `source-verified`; and the same bullet's clause *“and `C10-085` counted on both page `09` and page `10`”* is superseded as well and stays visible here — `C10-085` is page `10`'s row, and page `09`'s modal reading is `C09-029`, so no row is counted on two pages.⟩). The ledger's own verdict counts are unchanged: **25 PASS ·
  8 FAIL · 18 NOT-DRIVABLE · 3 `n/a` = 54**.
- **The `43`-row denominator, `24 PASS / 5 FAIL / 14 not-drivable` and the additive rule are untouched**
  and are correctly quoted by the trackers. **Nothing in this set is app-green, live-green, store-green
  or envelope-green; five live rows FAILED and are recorded as findings; no live PASS retired a row or
  moved a `status` cell.**
- **What this note does not do:** it does not re-open `K-` items that the closure line marked CLOSED,
  and it does not mint a verdict for a row the ledger does not carry. It records where the artifact's
  final reconciliation pass and the pages now differ, so that the next pass reads a true state.
