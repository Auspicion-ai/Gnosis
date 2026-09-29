# Window layout, panes and tabs

- **Title:** Window layout, panes and tabs — the zones, the nine panes, `View → Panes`, the tab strip and the settings modal.
- **Authority boundary:** End-user guide for the assembled **Astrographer** app (as launched on this machine). Not `docs/guide/` — the Provident-Electron foundation's own guide, which documents the vendored mechanisms' contracts, not this app's behaviour.
- **Track:** `A`.
- **Reader:** the person at the app.
- **Source HEAD pin:** repo Astrographer; branch `post-division-rebuild`; SHA `7df7571da78e8ae500b350c540a013a0e94e18dc`; commit date `2026-09-28T21:47:05-05:00`. **Drift check (this set's own reading, 2026-09-28):** the app tree's HEAD has moved on since this pin — it now reads `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`) — and `git diff --stat 7df7571da78e8ae500b350c540a013a0e94e18dc..376bbcd2d9388745593bad8a785b60a5836f8767` touches **only** `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`, `scripts/electron-divergence.mjs` and `tests/unit-divergence-spawn-contract.test.ts` — **no `src/**`, no `package.json`, no `scripts/start-app.sh`**. The documented surface is therefore unchanged, this page stays **valid at the pin**, and the landing pass owes a re-verification.
- **Verification preamble:** What was verified by source — the nine registered pane titles and their scopes, the order the `View → Panes` submenu lists them in, the zone names and their default sizes, the collapse/minimise/drag/resize seams, the tab-strip and tab-state symbols, and the settings modal's frame/toggle/mount symbols, all read from the pinned Astrographer source. What was verified live — the resize path, which the live battery measured directly: the gutter elements in the running app and the absence of any resize cursor. A live reading is **additive** — it never retires a source row and never changes a row's status — and where it contradicted this page the page was corrected and the contradiction recorded inline under `⟨GATE-6 LIVE FIX 2026-09-28⟩`. What was NOT verified — **this page ran nothing itself**: neither the author of this page nor this fix pass launched the app, built it, opened a window or performed any pointer gesture; the live readings quoted here are the gate-6 battery's, carried as they were recorded. At which HEAD and date — `7df7571da78e8ae500b350c540a013a0e94e18dc`, `2026-09-28T21:47:05-05:00`, read on 2026-09-28. Everything this page says about how the layout, the gutters, the collapse, the drag and the settings modal **look or behave when rendered** is marked inline as unverified and counted in the census below — one marker per marked row. Nothing on this page is app-green or live-green.
- **Layer:** DOC-LAYER; source-verified only.

## The window's zones

The app's window is a grid of zones with a stage in the middle. The **pane zones** a pane can live in are `left`, `right`, `header` and `footer`; the grid also has the `main` middle area (the stage) and a top strip that is **not** a pane zone — the tab strip, described below.

| Zone | What it is | Default size |
| --- | --- | --- |
| `left` | the left sidebar | `220` |
| `right` | the right sidebar | `220` |
| `header` | a full-width band above the stage | `48` |
| `footer` | a full-width band below the stage | `48` |

The stage carries a serialized weight (default `640`) and the top strip a size (default `36`). `[live-unverified]` — that the window actually paints this grid, with these defaults, is a rendered observable, and the zone grid's `grid-template-areas` is the row `C02-044`.

A zone with **no enabled pane** placed in it collapses to zero width/height and the stage reclaims the space — the same rendered grid the marker above covers (the row `C02-044`) carries the collapse, with the row `C02-020` reading the track it produces.

## Resize gutters — the mechanism is in the code, and it is not reachable in this build

**Read this before you go looking for a draggable edge: you will not find one.** *Resizing the zones is not reachable in the app as it runs today.*

What the app's source contains, quoted from it:

- the window's markup authors one gutter element per zone, each carrying the zone it resizes and the axis it resizes along — `.gutter[data-zone="left"]`, `right`, `header`, `footer`, with `data-axis` `columns` for `left`/`right` and `rows` for `header`/`footer` (`src/renderer/index.html`);
- the stylesheet gives those elements their resize cursors — `.layout .gutter[data-axis='columns'] { cursor: col-resize; }` and `.layout .gutter[data-axis='rows'] { cursor: row-resize; }`;
- a resize controller exists and is wired to the pointer: `createGutterController` (`src/renderer/pane-gutter.ts`) with the resizability gate `isGutterResizable(empty, minimized)`, the clamped bounds `clampGutterSize`, and the pointer listeners that resolve a gutter by `.gutter[data-zone]` (`src/renderer/renderer.ts`);
- the size is clamped between the pinned bounds: a zone between `160` and `640`, a region between `120` and `1200`. A gutter would only resize a zone that is **not empty and not minimised**.

What the app actually does, as measured: the window's own stylesheet hides that same gutter set — `.layout > .gutter { display: none; }` — and the authored gutter elements are direct children of the layout element, so the hidden elements *are* the `.gutter[data-zone]` elements the pointer wiring resolves. **`⟨GATE-6 LIVE FIX 2026-09-28⟩`** the live battery measured all four `.gutter[data-zone]` elements in the running app: each was `display: none`, `0×0`, and unhittable, and **no element in the app showed a resize cursor anywhere**. So there is no edge to grab, no cursor to watch for, and no drag to perform — the mechanism exists in the code and the assembled app does not expose it. **See chapter 09 for this limit.** *(The `four` above is the battery's own count of the elements it measured, which is the measurement this note exists to carry — the count is not this page's census of anything, and this page numbers only the pane census.)* `⟨GATE-6 LIVE FIX 2026-09-28⟩` the battery also could not reach the native `View → Panes` submenu, so its pane toggles were exercised from the `Panes visibility` toggles in the settings pane instead; that is a reach limitation of the battery, not a claim about the menu.

Because of this, the rest of this page does **not** tell you to drag a gutter. If a future build reveals the gutters, the sizes and bounds quoted above are what the mechanism would apply. `[live-unverified]` — **one marker for this section:** the visible-gutter rendering, the resize cursor and the drag gesture are all rendered/pointer observables, and in this build the battery's reading is that none of them is reachable; this one marker covers both the cursor rules (the row `C02-022`) and the cursors-as-they-appear claim (the row `C02-045`), each of which is a separate evidence row and each of which says so in its own row.

## Collapsing a pane, minimising a zone

These are two different things and both are worth knowing:

- **Collapse is per pane.** Every pane frame carries a header button whose label is the collapse character plus the pane's title — `▾ Documents` while expanded, `▸ Documents` while collapsed. Clicking it collapses the pane to its header only, and clicking again restores it. **A collapsed pane's body is not merely hidden — the body is not authored at all** while collapsed, which is why a collapsed pane costs no vertical space.
- **Minimise is per zone.** A non-empty zone carries its own minimise button, labelled `▾` while expanded and `▸` while minimised. Minimising a zone replaces its stack of panes with a row of **tabs, one per pane in that zone**, each tab labelled with that pane's title; clicking a tab expands the zone again. Sidebar zones stack their tabs vertically and the header/footer bands lay them out horizontally. `[live-unverified]` — **one marker for this block:** it covers both bullets above, because the collapse control as the pane frame paints it is the row `C02-046` and the minimised zone's tab row is that same row's other half.

Both are remembered between sessions: a pane's collapsed state and a zone's minimised state are part of the layout the app persists.

## Moving a pane to another zone

You drag a pane by its **header — the grab surface with the pane's title on it**, not its body. The app's own rule is that a press on a control inside a pane's body (an input, a button, a list row, an editable region) never turns into a pane drag, so a click on a control keeps doing what the control does.

While you drag:

- an empty zone that you come near is revealed as a provisional drop target, so you can drop into a zone that is currently collapsed to zero;
- the drop lands at the position in that zone's order that your pointer is nearest — horizontal zones (the header and footer bands) use the horizontal position, vertical zones use the vertical position;
- the move is claimed once your pointer has travelled a few pixels, so a simple click on a header does not start a drag.

**One restriction you should know before you try it:** only the panes the app calls app-scoped panes can be moved into a zone. The operator-scoped panes — `Settings` and `Gnosis Status` — have **no legal target zone** at all, because they do not render in the app body; see the next section for where they do render. `[live-unverified]` — **one marker for this section:** the whole gesture, including the drop-target reveal a drag produces, is a pointer observable, and it is the row `C02-048`.

## The pane census

This is the set's one authoritative pane census: every pane the app registers, in the exact order the `View → Panes` submenu lists them (scope group first, then title), with the exact spelling of each title and the scope each pane is registered with. There are **nine** registered panes.

| # | Title (exact) | Registered scope | What this page tells you about it |
| --- | --- | --- | --- |
| 1 | `Documents` | app-scoped | chapter 03 |
| 2 | `Gnosis Documents` | app-scoped | chapter 07 |
| 3 | `Gnosis Query` | app-scoped | chapter 07 |
| 4 | `Gnosis Wikis` | app-scoped | chapter 07 |
| 5 | `Links` | app-scoped | chapter 06 |
| 6 | `Search` | app-scoped | chapter 06 |
| 7 | `Template` | app-scoped | chapter 03 |
| 8 | `Gnosis Status` | **operator-scoped** | chapter 07 |
| 9 | `Settings` | **operator-scoped** | chapter 10 |

Exactly **two** of the nine registrations are operator-scoped: `Settings` and `Gnosis Status`. Those two do **not** render in the app body — their container is moved into the settings modal when the app boots, so they are visible only inside the modal (below).

Every other pane is app-scoped and renders in the app body — in a zone, subject to the enable/placement rules of this chapter. Chapter 07 explains what the engine panes read like on day one; nothing else about what any pane *does* belongs on this page, because each subject owns its own chapter.

**Where this census comes from:** the app's own pane registrations (`src/renderer/sidebar-panes.ts`, `src/renderer/gnosis-panes.ts`, `src/renderer/gnosis-crud-panes.ts`) plus the ordering rule the pane menu applies (`orderPaneCatalog`, `src/main/app-menu.ts` — scope group first, then title, ties broken by id). If a future version registers a different set, this table is the thing to re-derive.

## Turning panes on and off, and the catch with operator panes

The window's menu bar has a **`View`** menu whose only submenu is **`Panes`**. Each item in it is a checkbox labelled with a **pane title from the census above**, and each item toggles that pane's visibility: the list is built from the live pane registry, and it lists **all nine** registered panes — app-scoped and operator-scoped alike. `Panes` is present but holds no items until the app has a pane catalog to offer, in which case the submenu itself is unavailable rather than filled with invented entries.

**The catch — the two halves you have to hold together:**

1. the `View → Panes` submenu **lists all nine** registered panes, in the census order above, and every item toggles pane visibility; but
2. the two operator-scoped panes (`Settings`, `Gnosis Status`) render into the container the app moves inside the **settings modal** at boot, so turning one of them on in `View → Panes` shows you **nothing** in the app body.

`⟨GATE-6 LIVE FIX 2026-09-28⟩` **A reach caveat for the reader who follows a live record:** the live battery **could not reach the native `View → Panes` submenu at all** — a native application menu is outside what its driving surfaces address — so it exercised the **same toggles** from the `Panes visibility` buttons inside the settings pane instead, and that is the route its pane-visibility readings come from. That is a limitation of the battery's reach, **not** a statement that the menu is missing or broken, and this page keeps describing the `View → Panes` route as the source shows it.

An operator-scoped pane you have toggled on therefore appears only when the settings modal is open. **One marker already covers this block:** the row `C02-043`'s marker at the end of "The settings modal" below is the block's own marker — the menu paint, the checkbox flip and the modal's visibility are the modal's rendered behaviour, and the two-sided rule itself is read from source.

## The tab strip and the main focus

Across the top of the window is the **tab strip**. It is window chrome, not a pane zone: it is the window's drag region, and it holds the app nameplate (`Astrographer`, chapter 01) plus one tab per open tab.

- each tab shows that tab's title, and the **active tab** — the one whose content is the main focus — is highlighted;
- each tab carries a close control, and the strip ends with a **`+`** control;
- **the `+` does not give you a new tab while a wiki has the focus** — see the note below;
- the strip scrolls horizontally when you have more tabs than width; there is no overflow dropdown;
- tabs can be reordered by dragging them **within the strip** — this is not a pane move and relocates no pane;
- only the active tab's content is materialized: the other tabs are remembered, not rendered.

**The `+` is a live-confirmed dead end here.** **`⟨GATE-6 LIVE FIX 2026-09-28⟩`** the live battery hit-tested the `+` with a real click while a wiki had the focus and no new tab appeared. That matches what the app's own code does: a new tab with no target is a **no-op** once a wiki has the focus, because the only thing it could open — a new empty document draft in that wiki — is not built yet. The `+` only opens something when there is no wiki to work in at all. See chapter 09 for the limit. *(This page previously said the strip ends with a `+` button that opens a new tab, with no qualification; that was wrong for the normal case.)*

On a fresh start there is one tab, titled `landing`, showing the landing page from chapter 01. `[live-unverified]` — **one marker for this paragraph:** that the tab strip paints the one tab's title `landing`, its active highlight, its close control and the `+` control is the row `C02-047`, and the `+` was hit-tested live (no tab appeared — the row's own finding `F-2`; the strip's painting itself is recorded `not driven` in the battery's ledger, and the row says so). When a tab is closed the app re-defaults the first tab once the last one closes, and the tab you are left on is the closed tab's left neighbour, else its right.

## The settings modal

The settings modal is opened from the **`Settings`** button that sits at the bottom-left of the window. `[live-unverified]` — the row `C02-042`: the modal's own overlay and its dimmed scrim as the window paints them.

- **Open/close:** clicking `Settings` toggles the modal. It opens as an overlay above the window with a dimmed scrim behind it.
- **Closing:** pressing **`Esc`** closes it, and clicking the scrim — the dimmed area around the panel, not the panel's own content — closes it too. A click on the panel's content does not close it. Pressing `Esc` while it is already closed does nothing.
- **What is inside:** the app **moves** its two operator-only containers into the modal panel when it boots — it does not copy or rebuild them, and the app body never enters the modal. That is why the operator-scoped panes (`Settings`, `Gnosis Status`) and the operator settings are only reachable here.
- **Visibility rule:** the modal is hidden by default and the app shows exactly one of two states at a time (open or closed) by toggling a state class on the modal frame. `[live-unverified]` — **one marker for this block, and it is the row `C02-043`:** it covers the open/close/`Esc`/scrim behaviour and the content re-parenting as you see it, all of which is the modal's *rendered* behaviour; the modal's overlay and its dimmed scrim are the separate row `C02-042`, marked at the top of this section, and every one of those behaviours is recorded per row in the evidence table below.

Chapter 10 is the operator chapter: it describes the settings inside the modal, including the security and permission surface, the modules and the agent endpoint.

**Limits:** the authoritative list of limits lives in chapter 09 only; this page points at it and does not repeat it. **Two limits this page now depends on are owed to chapter 09's list:** the unreachable zone resize (the mechanism exists, the gutters are not exposed) and the dead `+` control while a wiki has the focus. Both pointers above assume chapter 09 carries those entries.

## Evidence table

| claim id | artifact path | symbol/label (verbatim) | status | live evidence |
| --- | --- | --- | --- | --- |
| C02-001 | `src/renderer/sidebar-panes.ts` | `registerPanes()` — `id: 'doc-nav'`, `title: 'Documents'`, `scope: 'app-graph'` | source-verified | n/a |
| C02-002 | `src/renderer/sidebar-panes.ts` | `registerPanes()` — `id: 'crosslinks'`, `title: 'Links'`, `scope: 'app-graph'` | source-verified | n/a |
| C02-003 | `src/renderer/sidebar-panes.ts` | `registerPanes()` — `id: 'search'`, `title: 'Search'`, `scope: 'app-graph'` | source-verified | n/a |
| C02-004 | `src/renderer/sidebar-panes.ts` | `registerPanes()` — `id: 'template-editor'`, `title: 'Template'`, `scope: 'app-graph'` | source-verified | n/a |
| C02-005 | `src/renderer/sidebar-panes.ts` | `registerPanes()` — `id: 'settings'`, `title: 'Settings'`, `scope: 'operator'` | source-verified | n/a |
| C02-006 | `src/renderer/gnosis-panes.ts` | `registerPanes()` — `id: 'gnosis-status'`, `title: 'Gnosis Status'`, `scope: 'operator'` | source-verified | n/a |
| C02-007 | `src/renderer/gnosis-panes.ts` | `registerPanes()` — `id: 'gnosis-query'`, `title: 'Gnosis Query'`, `scope: 'app-graph'` | source-verified | n/a |
| C02-008 | `src/renderer/gnosis-crud-panes.ts` | `registerPanes()` — `id: 'gnosis-documents'`, `title: 'Gnosis Documents'`, `scope: 'app-graph'` | source-verified | n/a |
| C02-009 | `src/renderer/gnosis-crud-panes.ts` | `registerPanes()` — `id: 'gnosis-wikis'`, `title: 'Gnosis Wikis'`, `scope: 'app-graph'` | source-verified | n/a |
| C02-010 | `src/main/app-menu.ts` | `SCOPE_ORDER: ReadonlyArray<PaneCatalogEntry['scope']> = ['app-graph', 'operator']` (the submenu's scope grouping) | source-verified | n/a |
| C02-011 | `src/main/app-menu.ts` | `orderPaneCatalog` — `a.title.localeCompare(b.title)`, ties broken by `a.id.localeCompare(b.id)` | source-verified | n/a |
| C02-012 | `src/renderer/pane-registry.ts` | `export type PaneScope = 'app-graph' \| 'operator'` | source-verified | n/a |
| C02-013 | `src/renderer/pane-registry.ts` | `register()` — `enabled.set(def.id, false) // newly registered panes are DISABLED`, with the concrete panes enabled afterwards (`this.registry.enable(id)`) | source-verified | n/a |
| C02-014 | `src/main/app-menu.ts` | `{ label: 'Panes', enabled: paneItems.length > 0, submenu: paneItems }` inside `label: 'View'` | source-verified | n/a |
| C02-015 | `src/main/app-menu.ts` | `const paneItems = panes.map((pane) => ({ label: pane.title, type: 'checkbox', checked: pane.enabled, … }))` | source-verified | n/a |
| C02-016 | `src/main/main.ts` | `rebuildApplicationMenu` + `ipcMain.on(IPC_PANE_CATALOG, …)` → `buildMenuTemplate(latestPaneCatalog, { actions })` | source-verified | n/a |
| C02-017 | `src/renderer/layout-state.ts` | `export type LayoutZoneName = 'left' \| 'right' \| 'header' \| 'footer'`; `LAYOUT_PANE_ZONES = ['left', 'right', 'header', 'footer']` (the zone names, from their derivation site — the zone enumeration is not counted in this page's prose) | source-verified | n/a |
| C02-018 | `src/renderer/layout-state.ts` | `DEFAULT_ZONE_SIZE = { left: 220, right: 220, header: 48, footer: 48 }`, `DEFAULT_STAGE_SIZE = 640`, `DEFAULT_TOPBAR_SIZE = 36` | source-verified | n/a |
| C02-019 | `src/renderer/layout-state.ts` | `LAYOUT_ZONE_MIN = 160`, `LAYOUT_ZONE_MAX = 640`, `LAYOUT_REGION_MIN = 120`, `LAYOUT_REGION_MAX = 1200` | source-verified | n/a |
| C02-020 | `src/renderer/layout-state.ts` | `zoneTrackCssVars` — `collapsed ? '0px' : \`${l.zones[zone].size}px\`` (an empty, unrevealed zone collapses and the stage reclaims the space) | source-verified | n/a |
| C02-021 | `src/renderer/index.html` | `<div class="gutter" data-zone="left" data-axis="columns"></div>`, `data-zone="right" data-axis="columns"`, `data-zone="header" data-axis="rows"`, `data-zone="footer" data-axis="rows"` | source-verified | n/a |
| C02-022 | `src/renderer/index.html` | `.layout .gutter[data-axis='columns'] { cursor: col-resize; }` and `.layout .gutter[data-axis='rows'] { cursor: row-resize; }` — **the rules exist; the elements they target are hidden and no resize cursor is reachable in the assembled app** `⟨GATE-6 LIVE FIX 2026-09-28⟩` | source-verified | n/a |
| C02-023 | `src/renderer/index.html` | `.layout > .gutter { display: none; }` — applied to the authored `.gutter[data-zone]` elements (they are direct children of the layout element), so **the elements the app's own pointer wiring resolves are the hidden ones**; the resize is not reachable `⟨GATE-6 LIVE FIX 2026-09-28⟩` | source-verified | n/a |
| C02-024 | `src/renderer/pane-gutter.ts` | `isGutterResizable(empty, minimized)`; `clampGutterSize(zone, size)`; `gutterAxis` — `zone === 'header' \|\| zone === 'footer' ? 'rows' : 'columns'` | source-verified | n/a |
| C02-025 | `src/renderer/pane-graph.ts` | `paneSubtreeRoot` — the collapse control `content: \`${collapsed === true ? '▸' : '▾'} ${def.title}\`` | source-verified | n/a |
| C02-026 | `src/renderer/pane-graph.ts` | `paneSubtreeRoot` — `PANE_COLLAPSED_CLASS = 'is-collapsed'`; `children: collapsed === true ? [control] : [control, body]` (a collapsed pane's body is not authored) | source-verified | n/a |
| C02-027 | `src/renderer/pane-graph.ts` | `zoneContainerChildren` — the zone minimise toggle `content: minimized ? '▸' : '▾'` with `id: \`zone-minimize-${zone}\`` | source-verified | n/a |
| C02-028 | `src/renderer/pane-graph.ts` | `zoneContainerChildren` — a minimised zone's tabs `content: p.def.title` with `id: \`zone-tab-${zone}-${p.def.id}\`` | source-verified | n/a |
| C02-029 | `src/renderer/pane-drag.ts` | `legalZonesForScope(scope)` — `scope === 'app-graph' ? [...PANE_ZONE_NAMES] : []` (operator-scoped panes have no legal zone) | source-verified | n/a |
| C02-030 | `src/renderer/pane-drag.ts` | `PANE_ZONE_NAMES = ['left', 'right', 'header', 'footer']`; `insertionIndexForPoint` — `const horizontal = zone.zone === 'header' \|\| zone.zone === 'footer'` | source-verified | n/a |
| C02-031 | `src/renderer/renderer.ts` | `PANE_DRAG_CAPTURE_THRESHOLD = 4` (the pointer travel at which a pane drag claims the pointer) | source-verified | n/a |
| C02-032 | `src/renderer/renderer.ts` | the pane-drag surface rule — "the matched element must be the pane HEADER surface"; `isInteractiveControl` keeps a press on a body control from becoming a drag | source-verified | n/a |
| C02-033 | `src/renderer/modal-state.ts` | `installSettingsModal` — `toggle.addEventListener('click', () => { settle(() => controller.toggle()) })`, `document.addEventListener('keydown', (e) => { if (e.key === 'Escape') … })`, `scrim.addEventListener('click', () => { settle(() => controller.close()) })` | source-verified | n/a |
| C02-034 | `src/renderer/modal-state.ts` | `installSettingsModal` — `body.appendChild(panes)`, `body.appendChild(opPanes)` (the two existing operator mounts are re-parented into `#settings-modal-body`) | source-verified | n/a |
| C02-035 | `src/renderer/index.html` | `<div id="settings-modal" class="settings-modal is-closed">`, `<div id="settings-modal-scrim"></div>`, `<div id="settings-modal-body"></div>`, `<button id="settings-toggle" class="settings-toggle" type="button">Settings</button>` | source-verified | n/a |
| C02-036 | `src/renderer/modal-state.ts` | the class mirror — `keep.push(controller.isOpen() ? 'is-open' : 'is-closed')`; `index.html` rule `.settings-modal.is-closed { display: none; }` | source-verified | n/a |
| C02-037 | `src/renderer/tab-strip.ts` | `render()` — `tab.className = entry.id === this.state.activeId ? 'tab is-active' : 'tab'`; `add.textContent = '+'`; `close.textContent = '\u00d7'` | source-verified | n/a |
| C02-038 | `src/renderer/tab-strip.ts` | `render()` — drag-reorder within the strip (`dragstart`/`drop` → `this.reorder(this.dragId, toIndex)`); "Drag-reorder within the strip (never a pane relocation)" | source-verified | n/a |
| C02-039 | `src/renderer/tab-strip.ts` | `close(id)` — "the active tab's closure activates its LEFT neighbour, else the RIGHT, else `null`"; an empty set re-defaults the first tab | source-verified | n/a |
| C02-040 | `src/renderer/tab-state.ts` | `titleFor` — `case 'other': return target.id`; `TAB_LANDING: TabTarget = { kind: 'other', id: 'landing' }` (the fresh-start tab title `landing`) | source-verified | n/a |
| C02-041 | `src/renderer/index.html` | `.tab-strip { … overflow-x: auto; … -webkit-app-region: drag; … }` ("It scrolls horizontally on overflow (no overflow dropdown) and highlights the single active tab") | source-verified | n/a |
| C02-042 | `src/renderer/index.html` | `class="settings-modal"` — `position: fixed; inset: 0; z-index: 100;` and `#settings-modal-scrim { … background: rgba(0, 0, 0, 0.45); … }` (the overlay and its dimmed scrim) `[live-unverified]` | live-unverified | PASS (`C02-042`) |
| C02-043 | `src/renderer/modal-state.ts` | `installSettingsModal` — the toggle click → open, `Escape` → close and the scrim click → close, **as the window actually behaves** — the one marker for this row sits at the end of the settings-modal block it describes (`⟨GATE-6 LIVE FIX 2026-09-28⟩`: one marker, one row) `[live-unverified]` | live-unverified | PASS (`C02-043`) |
| C02-044 | `src/renderer/index.html` | the zone grid rules on `#app > #wiki-root` — `grid-template-areas: "header header header" "left   main   right" "footer footer footer"` `[live-unverified]` | live-unverified | PASS (`C02-044`) |
| C02-045 | `src/renderer/index.html` | `.layout .gutter[data-axis='columns'] { cursor: col-resize; }` and `[data-axis='rows'] { cursor: row-resize; }` — **as the cursors appear during a resize**: the `.gutter[data-zone]` elements measured as `display: none`, `0×0`, unhittable, and **no element in the app showed a resize cursor** (the battery's reading, which is the finding `F-3` recorded below) `⟨GATE-6 LIVE FIX 2026-09-28⟩` `[live-unverified]` | live-unverified | FAIL (`F-3`, `C02-045`) |
| C02-046 | `src/renderer/pane-graph.ts` | `paneSubtreeRoot` — the collapsed/expanded header (`▸ Documents` / `▾ Documents`) **as the pane frame paints it** `[live-unverified]` | live-unverified | PASS (`C02-046`) |
| C02-047 | `src/renderer/tab-strip.ts` | `render()` — the visible tab strip: active highlight, the `+` control and the `×` close control **as painted**; plus `newTab()` — the `+` click is a **no-op** while a store has the focus, as the battery hit-tested it live: no new tab appeared `⟨GATE-6 LIVE FIX 2026-09-28⟩` `[live-unverified]` | live-unverified | not driven (`C02-047`) |
| C02-048 | `src/renderer/pane-drag.ts` | `createDragController` + the C11 zone reveal (`is-revealed`) — the drop-target reveal **as a pointer gesture produces it** `[live-unverified]` | live-unverified | not driven (`C02-048`) |

**Claim census:** total claims **48**; `live-unverified` **7** (`C02-042`…`C02-048`, each of which carries exactly one inline `[live-unverified]` marker at its first claim site — `C02-042`'s at the top of "The settings modal", `C02-043`'s as the block marker at the end of that section, `C02-044`'s in "The window's zones", `C02-045`'s as the marker for the resize-gutter section, `C02-046`'s as the marker for the collapse/minimise block, `C02-047`'s in "The tab strip and the main focus" and `C02-048`'s in "Moving a pane to another zone").

**Live evidence, by column value:** this page's **48** rows carry **41** `n/a` cells (source-only readings with no live surface at all — a label literal, a constant, a declaration or a searched absence), **4** `PASS` cells (`C02-042` the modal's overlay and scrim, `C02-043` the modal's open/`Esc`/scrim-close semantics, `C02-044` the zone grid's `grid-template-areas`, and `C02-046` the `▾/▸ Documents` collapse control as the pane frame paints it), **1** `FAIL` cell (`C02-045`, the resize story, finding `F-3`) and **2** `not driven` cells (`C02-047` the tab strip as painted — the row whose cell carries the battery's live row id — and `C02-048` the drag-to-zone gesture — no document/pointer gesture was driven; each naming its own live row id, while `C02-022`'s and `C02-023`'s readings are `n/a`, because their observables are the two stylesheet rules themselves, which no run can add to). 41 + 4 + 1 + 2 = 48. **⟨AMENDED 2026-09-28 — gate-5 bookkeeping rulings⟩** the cells carry the closed value only (`R-1`), and `R-3` — the row-level ledger is the single authority — is why `C02-047` reads `not driven`: the ledger carries it in its NOT-DRIVABLE list, so the page's earlier prose calling it a `PASS` is corrected here and the superseded figure stays visible in this note. A live reading is **additive** or it is a **finding**: it never retires a row and it never changes a row's `source-verified`/`live-unverified` status. Nothing on this table is an app-green or live-green claim for this page or for the set. **Carried with the `C02-045` FAIL:** the live battery measured all four `.gutter[data-zone]` elements as `display:none`/`0×0` and **could not perform the drag-to-zone gesture** (recorded `not driven` on `C02-048`), and the native **`View → Panes` submenu itself was not reachable to the battery** — the same toggles were exercised from the `Panes visibility` toggles in the settings pane instead, which is a reach limitation of the battery rather than a claim about the menu.

**The convention, stated once for this page.** A `FAIL` cell names a finding id that exists in the gate-6 battery's record — `F-3` is the resize story, recorded once, on `C02-045` — and **one finding may annotate several dependent rows**; `not driven (<row id>)` belongs to a row whose live surface exists but which the battery did not exercise; `n/a` belongs to a row with no live surface at all (`R-2`). No cell carries prose: every reason quoted above lives in this note. A `FAIL` is never minted for a row the battery did not attempt.

**Declared certifying gate:** **Gate 5** — the blind-greens gate. This page carries `live-unverified` rows, so per the contract's "only if zero" proviso it may not declare gate 4.

## Evidence footer

Sources cited, by source-map id and path: `S-1` (`src/renderer/index.html`, `src/renderer/pane-registry.ts`, `src/renderer/sidebar-panes.ts`, `src/renderer/gnosis-panes.ts`, `src/renderer/gnosis-crud-panes.ts`, `src/renderer/pane-graph.ts`, `src/renderer/pane-gutter.ts`, `src/renderer/pane-drag.ts`, `src/renderer/tab-strip.ts`, `src/renderer/tab-state.ts`, `src/renderer/modal-state.ts`, `src/renderer/renderer.ts`, `src/main/main.ts`) · `S-10` (the pane inventory, the `View → Panes` ordering, and the operator-scoped mounts' modal re-parenting: `src/renderer/pane-registry.ts`, `src/renderer/sidebar-panes.ts`, `src/renderer/gnosis-panes.ts`, `src/renderer/gnosis-crud-panes.ts`, `src/main/app-menu.ts` `orderPaneCatalog` + the `Panes` submenu, `src/renderer/modal-state.ts`) · `S-3` (`docs/specs/ui-overhaul.md` constraints C1–C20, used for the capability contract only and never as a count source).

Cross-references: `01-getting-started.md` (the nameplate, the landing page, the first-run default panes) · `03-documents-and-editing.md` (`Documents`, `Template`) · `06-search-and-retrieval.md` (`Search`, `Links`) · `07-gnosis-engine-and-its-panes.md` (`Gnosis Status`, `Gnosis Query`, `Gnosis Documents`, `Gnosis Wikis`, and their day-one state) · `09-known-limits.md` (the limits list) · `10-operator-guide-settings-security-and-mcp.md` (the `Settings` pane and the settings modal's contents — the authoritative description of the operator surface).

Risky actions touched by this page: none. Toggling a pane's visibility is reversible from the same menu; this page performs no destructive action.

Internal identifiers that may not appear in the user-facing prose above and appear only here: `AG-UG-1` · `DOC-LAYER` · `S-1`/`S-3`/`S-10` · `C02-001`…`C02-048` · `AC-7`/`AC-8`/`AC-9`/`AC-42` (the pane census, the two operator-scoped registrations, the no-semantics rule and the panes-vs-modal visibility) · `X-1` (the store-management controls are operator-scoped) · `X-2` (the engine panes need the `gnosis` group) · the gate-6 findings `F-3` (the unreachable zone resize) and `F-2` (the `+` no-op) · the §-numbering of `docs/specs/ag-ug-1-user-guide-set.md`.
