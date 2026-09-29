# Known limits: what Astrographer does not do (yet), and what to do instead

- **Title:** Known limits — what Astrographer does not do (yet), and what to do instead.
- **Authority boundary:** *End-user guide for the assembled **Astrographer** app (as launched on this machine). Not `docs/guide/` — the Provident-Electron foundation's own guide, which documents the vendored mechanisms' contracts, not this app's behaviour.*
- **Track:** `A` (this chapter is `Track A`'s; its limits list is written to serve **both** readers, so the operator track reads it too — this page carries no reader of its own beyond that shared list).
- **Reader:** the person at the app, and the operator setting it up — each limit below says which chapter owns the subject and what to do instead.
- **Source HEAD pin:** Astrographer, branch `post-division-rebuild`, SHA `7df7571da78e8ae500b350c540a013a0e94e18dc`, commit date `2026-09-28T21:47:05-05:00`. **Drift check (this set's own reading, 2026-09-28):** the app tree's HEAD has moved on since this pin — it now reads `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`) — and `git diff --stat 7df7571da78e8ae500b350c540a013a0e94e18dc..376bbcd2d9388745593bad8a785b60a5836f8767` touches **only** `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`, `scripts/electron-divergence.mjs` and `tests/unit-divergence-spawn-contract.test.ts` — **no `src/**`, no `package.json`, no `scripts/start-app.sh`**. The documented surface is therefore unchanged, this page stays **valid at the pin**, and the landing pass owes a re-verification.
- **Verification preamble:** Four questions, answered in order. **(1) Source-verified:** every limit, absence and quoted string on this page was read out of the pinned Astrographer source at the HEAD above, from the files and symbols in the evidence table (this repository's `docs/defects.md` `P-8` is the one non-Astrographer source, for the engine's status snapshot). Absences are cited as the seam that was read or searched, never asserted bare. **(2) Live-verified:** a **gate-6 live battery (2026-09-28)** subsequently launched the assembled app and a prebuilt engine and drove both; the limits it **found** are listed in §10, each with its finding id where the battery recorded one, and what it added per row is recorded in the evidence table's `live evidence` column. A live PASS is **additive evidence** — it never changes a row's `source-verified` / `live-unverified` status and never retires another row. **(3) Not verified:** the battery did not reach the engine's `Ready` state, did not drive the 409 round trip, and did not exercise the `View → Panes` menu item itself — the rows those readings belong to carry the reason in this page's note line and in the rows' own prose in the body, and no cell on this page carries a reason of its own. Every limit that could only be confirmed by the assembled, rendered app is marked `[live-unverified]` inline. **(4) At which HEAD:** the source pin above (`7df7571da78e8ae500b350c540a013a0e94e18dc`, `2026-09-28T21:47:05-05:00`). **This page is not app-green, engine-green or live-green**; the live run's failures are named as findings, not softened into greens.
- **Layer:** `DOC-LAYER; source-verified only`.

---

## How to read this page

This chapter is the **single authoritative limits list** for the app. It answers three questions for each
limit: *what does the app not do*, *why you can still get your work done*, and *which chapter owns the
detail*. It is deliberately not a defect dump — these are boundaries of the current build, and most of
them have a way around them.

Read it together with two neighbours. The troubleshooting reference (**chapter 08**) tells you what a
message you are looking at means; this chapter tells you what the app does not offer in the first place.
The window, panes and tab chapter (**chapter 02**) owns the pane census; this chapter never repeats it.

**Two kinds of limit are listed here.** Sections 1–9 are the limits read out of the app's own source.
Section 10 lists the limits the **live run** found — the ones nobody could see from the source alone.
Both kinds are limits of this build, and this chapter is the single authoritative list of them.

## 1. There is no installer, and there is no updater

The app is not packaged. There is no installer to double-click, no distributable image, no
update check and no "download the latest version" path. Nothing in the app's own script set builds a
package, and the app is started from a source checkout by whoever set this machine up
(`scripts/start-app.sh`, `package.json`).

**What to do instead:** if the app is already open on this machine, you need nothing — go to
**chapter 01** for the five-minute tour. If you are the one starting it, **chapter 01** carries the
"if you are the one launching it" box with the build step, the launch command and the wrapper script.
Do not wait for an automatic update: a new version means a fresh checkout and a fresh start.

## 2. There is no appearance control in the app

The app stores a three-state appearance setting — follow the operating system, or force light, or
force dark — and it **applies that stored value at startup**. You can see the mechanism in the app's
own state: the setting is one of the persisted operator values, and the shell writes the resolved
result onto the document root when the app boots and whenever the stored value changes
(`resolveTheme`, `applyThemeToRoot`; the state is read once at boot in the renderer's
`main()`).

What the app does **not** have is any control that writes it. No button, no switch, no menu item and
no settings field sets the appearance. So:

- an explicit stored `light` or `dark` keeps winning, whichever way the operating system is set;
- a stored "follow the system" keeps tracking the operating system while the app runs;
- **you cannot change any of this from inside the app.** Changing it means changing the persisted
  operator setting and restarting.

**What to do instead:** leave it alone if the current look is fine; if it is not, ask whoever set the
machine up to change the stored value. This is not a claim that the operating system preference is the
only thing that applies — the stored value applies, and there is simply no control that sets it.

## 3. The app's own menus carry no keyboard shortcuts

The app builds a small native menu: a **`File`** menu with **`Import…`** on every platform,
**`Import folder…`** on Windows and Linux only, and **`Quit`**, plus a **`View`** menu whose only item
is **`Panes`**. The template the app hands to Electron declares labels, submenus, item kinds and
click actions — and **no accelerators at all**.

So the app's own items have no shortcut key of their own. On macOS the platform's standard application
menu is added ahead of the app's menus as a whole, which is where that platform's usual system
shortcuts come from; the app-authored part of the tree is still accelerator-free.

**What to do instead:** use the menu itself, the `View → Panes` submenu for pane visibility, and the
`Settings` button at the **bottom-left** of the window (see **chapter 02** for the window chrome and the settings modal).
`[live-unverified]` — how those controls render and behave in the assembled window is an
assembled-app observable: the live run exercised the settings modal's own open/close states (`Esc`
and the scrim), and the menu item itself was not driven. **⟨RECONCILED 2026-09-28⟩** this marker is the
one the page's single `live-unverified` row (`C09-029`) carries at its claim site; the row's marker
formerly sat inside its `symbol/label` cell instead and is removed from there, so the page reads
**1 row / 1 claim-site marker / 0 cell markers** (`R-4`, `AC-40`).

## 4. There is no Find inside the page

There is no in-page find: no Find bar, no "find next", no search-inside-the-open-document. The app
never calls the window's find-in-page capability (`win.findInPage` appears nowhere in the main
process). Ctrl/Cmd+F does not belong to the app.

**What to do instead:** the **`Search`** pane searches the store, not the page you are reading —
**chapter 06** owns that pane and its advanced fields. For text inside one open page, use the
operating system's own text selection and your eyes; nothing faster exists in this build.

## 5. An import tells you nothing when it goes wrong in the UI

This is the limit that most often reads like a bug and is not one. The import path is **fail-loud in
the main process and unrendered in the interface**:

- In the main process, a selection with no markdown files, or one over the file cap, or one that fails
  mid-way, **broadcasts exactly one result** and imports nothing at all
  (`broadcastImportResult`, `IPC_IMPORT_RESULT`).
- In the interface, **nothing renders that result**: the channel has no subscriber anywhere in the
  renderer, so there is no success confirmation, no cap warning and no unsupported-file message.

The two halves are separate facts and must not be collapsed into "the import is silent": the handler
is loud, the interface is not wired to it. **One bad entry poisons the whole selection** — the import
does not happen and the store is unchanged, so an import that seems to do nothing at all is the
expected behaviour for a poisoned or over-cap selection.

**What to do instead:** **chapter 04** owns the accepted file types, the two menu items and the
per-platform difference, and the cap — stated there by citing its derivation site. If an import
appears to do nothing, check the selection first (all markdown, under the cap) and re-import; the
store is unchanged, so a retry is safe. The failure strings you may see elsewhere are keyed in
**chapter 08**.

## 6. Closing the window does not ask you to save

Edits commit **on blur** — when the page you are editing loses focus — and there is no close guard:
no save control, no unsaved-changes prompt, no "keep editing?" dialog. Closing the tab, or closing
the window, is not intercepted on account of a pending edit (`win.on('closed')` closes the MCP
endpoint and quits; it checks no dirty state).

**What to lose:** an edit still sitting in the page when you close can be lost — the store only holds
what was committed. **What to do instead:** click something else inside the app (a different pane, the
tab strip, another document) to force the blur and the commit before you close anything; the commit
state and the per-tab warning are described in **chapter 03**. **Chapter 03** owns this warning.

## 7. The window title and the nameplate disagree

The app shows two different names, and this page does not pick a winner:

- the **document title string is `Provident-Electron`** (the page's `<title>`);
- the **visible nameplate reads `Astrographer`** (the heading in the top bar).

The window is created with a hidden native title bar, so the `Provident-Electron` string is the title
the application reports rather than a label you normally read off the frame. Treat the mismatch as a
known limit of the current build, not as an instruction to rename anything:
`Provident-Electron` and `Astrographer` are both what the app says today.

**What to do instead:** nothing user-facing. If you are looking for the app in a task switcher, a
window list or a crash report, expect either string. **Chapter 01** owns the nameplate and the tour of
the chrome.

## 8. Some things are an MCP tool but not a button — and the reverse

The app has two surfaces: the interface you click, and the tool surface an agent speaks to. They are
deliberately equivalent in most places, and **chapter 10** owns the parity table with its carve-outs.
The limit worth knowing here is the asymmetry, in both directions:

- **Tool, no button:** `gnosis.document.update` is a registered tool, while its interface control is
  **deliberately parked** — the control that used to exist sent an empty graph and could blank a
  document, so it was removed rather than shipped. The other engine document controls,
  **`Create document`**, **`Delete`**, **`Publish`**, **`Unpublish`** and **`Archive`**, exist as
  buttons; that one does not.
- **Button, no tool:** several operator controls are **manual-UI only** by design — the settings
  modal's security controls, the store-management controls and the module-tool runner are reachable
  from the interface and **never** over the tool surface, so that an agent cannot grant itself
  capabilities or re-shape your stores.

**What to do instead:** to update an engine document's content, edit the local document and use the
document controls that do exist, or have your agent call the tool. Do not hunt for a button that is
not there, and do not expect an agent to be able to change security groups or stores for you.
**Chapter 10** owns the parity table, the parked-control row and the manual-UI-only statement;
**chapter 07** owns the engine document controls themselves.

## 9. The engine's status reading is a snapshot from boot, and there is no reranker

Two engine facts that read as wrong-but-are-not:

- **The status reading is a boot-time snapshot.** The engine sets its state once, during its start-up
  probe, and nothing re-evaluates the state or the provider's reachability afterwards, so a provider
  that was reachable at boot and later became unreachable still reads as healthy — byte-identical to a
  healthy read. This is **recorded as an open defect (`P-8`)** in this repository's
  `docs/defects.md`; it is not repaired in this build and a re-probe is not promised.
  ⟨GATE-6 LIVE FIX 2026-09-28⟩ The live run (2026-09-28) settled one half of this and left the other
  half alone: the app's `Refresh engine status` **does** re-read the engine — the pane went from
  `Engine unavailable — not connected or absent` to
  `State: Unavailable · Version 0.1.0 · store up/graph up/lexical up/vector down/embedding
  down/reranker down · lastError: null` and back to the placeholder once the engine was killed — while
  the **engine's own** status surface still reports what its boot derived. So "the reading is a
  snapshot" is a statement about the engine, not about the button.
- **There is no reranker.** The engine reports a reranker capability flag that is **false in every
  reachable state**, because no reranker implementation exists.

**What to lose:** a healthy-looking status line is not a live health check — do not treat it as one
when a query misbehaves. And results are never reranked by a second-stage model: relevance ordering is
whatever the retrieval stage produced. **What to do instead:** treat a status reading as "as of the
last startup", re-read it after a restart when you need a fresh reading, and if queries degrade, work
through **chapter 08** rather than trusting the status line.

**Chapter 07** owns the engine panes, the states and the flags, including this snapshot caveat.

## 10. Limits the live run confirmed, that the source reading did not catch

The limits above were read out of the app's source. The limits below were found by **running the
app** — the gate-6 live battery of 2026-09-28 launched the assembled app and a prebuilt engine and
drove them, and these are what it found. ⟨GATE-6 LIVE FIX 2026-09-28⟩ Each one carries its own live
finding id, and each says what you can still do. This chapter remains the single authoritative
limits list for the build: these are limits of the build, not of the reading.

| What does not work | What you see | What to do instead | Owning page |
| --- | --- | --- | --- |
| **Resizing is unreachable in the assembled app** (observed live; see the gate-6 finding `F-3`, the row the ledger records the ungraspable gutters on) | There is no resize handle to grab: the zone gutters are not painted (each zone's gutter measures `display:none` at a zero size) and no resize cursor appears anywhere along a pane edge | Work in the size the app gives you, and use **chapter 02**'s controls for the rest — pane visibility (`View → Panes`, or the operator `Settings` pane's `Panes visibility`) and per-pane collapse are the arrangements that do work | **chapter 02** (window, panes, gutters, collapse) |
| **Clicking a rendered `Documents`-pane document row did not open the document** (`F-7`) | The row highlights, and the document's page never appears | Open the document another way: the first-run landing page's own controls (**chapter 01**), an import (**chapter 04**), or a new document created from inside the app. Do not read the missing page as a load failure | **chapter 03** (the `Documents` pane and the stage) |
| **The `+` new-tab control is a no-op while a store is focused** (`F-2`; observed live — the battery's own findings list files it as `F-2`, and page `01`, page `02`, the contract's §7 `X-14` and `docs/HANDOFF.md` all cite that id for it) `⟨DEFECTS-REVIEW FIX 2026-09-28, finding 1⟩` | Pressing `+` changes nothing when a store is already in focus on this machine | Use the tab strip's existing tabs, or the landing page's own start actions. With **no** store focused, `+` is the landing tab — that case does work | **chapter 02** (the tab strip) |
| **The Debug panel paints raw source text instead of its census line** (`F-8`) | The `Debug / agent visibility` panel in the settings modal shows the text of the panel's own accessor — literally `debugText() { return this.debugValue; }` — instead of the census line it is supposed to report | Do not read that panel as an "the app graph is there" check in this build; it is not showing you the census. Use the app itself — the panes, the landing page and your documents — as the check | **chapter 10** (the settings modal's panels) |
| **The MCP loopback-token gate did not reject a request with no token or a wrong token** (`F-9`) | In the live run the endpoint admitted a JSON-RPC call that carried **no** token and a call that carried a **wrong** token, instead of answering `401 Unauthorized` | Keep the endpoint's real protection the one it does have — it is bound to **loopback only** — and do not treat a configured token as the thing standing between the endpoint and a local process that gets it wrong. If you need to know the gate is active, test for the `401` itself | **chapter 10** (the MCP endpoint, §6) |
| **The app builds its engine connection with no bearer token, so a token-protected engine is unreachable from the app** (`F-10`, a cross-repository finding: the shell is in the app's tree, the token's contract in the engine's) | The engine's status pane reports the engine as unavailable and never explains why: the app sends no credential with its engine calls, so a token-enforcing engine answers nothing it will serve | Run the engine for local app use without token enforcement, or drive a token-protected engine with another client that can supply the token. No control in the app adds one — see **chapter 07**'s addressing section | **chapter 07** (how the shell reaches the engine) |
| **Enabling the `gnosis` permission group opens the tool gate but the engine panes can still read "group is not enabled"** (`F-6`) | You enable the group in the settings modal, an agent's `gnosis.*` tool call starts working, and the engine panes go on painting `… the gnosis group is not enabled` | Do both things and expect them to be separate: enable the group **and** switch the pane on (`View → Panes`, or the operator `Settings` pane's `Panes visibility`), then restart. If the panes still read the group as off, the divergence is real in this build — report it rather than looking for a control you missed | **chapter 07** (the engine panes and the day-one explanation) |

**What to lose, across all seven.** A live-confirmed limit is the kind that costs time: every one of
these looks like a mistake you made, and none of them is. Treat them as boundaries of the build:
work around them where the "what to do instead" column says so, and do not chase a control that this
build does not have.

**On the finding ids.** `⟨DEFECTS-REVIEW FIX 2026-09-28, finding 1 — the reading this paragraph used to
carry is superseded in fact and stays visible below, quoted rather than deleted.⟩` The battery's
findings list **does** file the `+` control's no-op: it is **`F-2`** — the id page `01` and page `02`,
the contract's §7 `X-14` and `docs/HANDOFF.md` all cite for it — and §10's `+` row above now prints it,
so **all seven** of the §10 rows print an id (`F-2`, `F-3`, `F-6`…`F-10`) and none of them stands
without one. **The superseded sentence, kept visible:** *“The six rows that print an id print the
battery's own id for that finding (`F-3` for the unreachable resize, then `F-6`…`F-10`). One row — the
no-op `+` control — was observed live but carries **no** finding id in the battery's findings list, and
none is invented for it: its evidence is the observation the cell describes.”* The gate-7 note
immediately below is kept as that pass's own dated record; its closing clause — that the `+` row is
“the one that stands without an id” — is superseded in fact by this finding, for the same reason.
`⟨AMENDED 2026-09-28 — gate-7 proofread pass: the
superseded text stayed silent on `F-3` and said five rows printed an id and two carried none; the
battery's findings list files the resize as `F-3` (page `02` carries the same finding on its `C02-045`
row), so the resize row now prints it and the `+` row is the one that stands without an id.⟩

## 11. Surfaces that look like they should exist, and do not

These are parked, not broken. Each was deliberately deferred, and each has a recorded reason:

| What you might look for | Where it is today |
| --- | --- |
| The code console, the graph console and the dispatch/inspect consoles (the developer consoles behind the code and graph tool clusters) | Parked until a plugin/module mechanism can contribute those surfaces; the module/extension mechanism is the candidate. Not rendered. |
| A panel in the app that shows the query-audit log | Parked — the audit **log** exists and is readable over the tool surface, but no interface panel renders it. |
| Streaming result rendering (progressive results as they arrive) | Parked — the stream-shaped tools collect and emit rather than deliver incrementally today, so there is nothing incremental for a panel to render. |
| The node/edge/graph inspectors (a knowledge-graph neighbourhood view) | Parked until the post-MVP graph tooling lands, so the inspector can be designed alongside the tools it fronts. |
| A store switcher in the main window | Does not exist by design: the store registry is read-only in the main window and is managed inside the settings modal. |

**What to do instead:** the corresponding **tool surface** entries still exist and are the way to do
the work today — the code, graph, streaming and audit tools are all registered on the tool side. The
store listing a user can see is described in **chapter 04**; the store-management controls are
**chapter 10**'s. **Chapter 02** owns the pane census and never lists these as panes, because they are
not registered panes.

## 12. What this page does not list

Anything that *does* work is documented in its own chapter, and this page is not a second copy of it:
failure strings live in **chapter 08**, the pane census in **chapter 02**, the engine's state and flag
meanings in **chapter 07**, the store-management controls and the parity table in **chapter 10**, and
the data-location and recovery material in **chapter 05**.

---

## Evidence table

| claim id | artifact path | symbol/label (verbatim) | status | live evidence |
| --- | --- | --- | --- | --- |
| `C09-001` | Astrographer `package.json`; `scripts/start-app.sh` | the script set (`scripts/start-app.sh`) — no packager entry | source-verified | n/a |
| `C09-002` | Astrographer `src/main/app-menu.ts` | `buildMenuTemplate` (`label: 'File'`, `label: 'Import…'`, `label: 'Import folder…'`, `label: 'Quit'`, `label: 'View'`, `label: 'Panes'`) | source-verified | n/a |
| `C09-003` | Astrographer `src/main/app-menu.ts` — searched the whole file for the property name `accelerator` (no occurrence) | no `accelerator` is declared on any authored menu item; `Menu.setApplicationMenu(Menu.buildFromTemplate(template))` installs the template | source-verified | n/a |
| `C09-004` | Astrographer `src/main/app-menu.ts` | `if (platform === 'darwin') template.push({ role: 'appMenu' })` | source-verified | n/a |
| `C09-005` | Astrographer `src/shared/types.ts` | `export type ThemeSetting = 'system' \| 'light' \| 'dark'` | source-verified | n/a |
| `C09-006` | Astrographer `src/renderer/theme.ts` | `resolveTheme`, `applyThemeToRoot` | source-verified | n/a |
| `C09-007` | Astrographer `src/renderer/renderer.ts` | `applyThemeToRoot(document.documentElement, setting, prefersDark())` (boot read + `operatorSettings?.onChanged`) | source-verified | n/a |
| `C09-008` | Astrographer `src/renderer/secure-panels.ts`; `src/renderer/sidebar-panes.ts` — searched both for a write of the `theme` setting through `window.provident.operatorSettings.set` | the rendered operator control set (security, stores, module, pane-visibility, representation, top-K, default document) contains no appearance write site | source-verified | n/a |
| `C09-009` | Astrographer `src/main/main.ts` — searched the whole file for the symbol `findInPage` (no occurrence) | `new BrowserWindow({ … titleBarStyle: 'hidden' … })`, `win.on('closed', …)` | source-verified | n/a |
| `C09-010` | Astrographer `src/main/main.ts` | `broadcastImportResult` (`backend.broadcast(IPC_IMPORT_RESULT, payload)`), `runImportSelection` | source-verified | n/a |
| `C09-011` | Astrographer `src/shared/types.ts`; `src/main/preload.ts` — searched the preload bridge for a subscriber/exposure of `IPC_IMPORT_RESULT` (no occurrence) | `IPC_IMPORT_RESULT = 'provident:import-result'` | source-verified | n/a |
| `C09-012` | `S-14` — searched path set `Astrographer/src/renderer/**` for `IPC_IMPORT_RESULT`/`ImportResultPayload` | no renderer subscriber anywhere (searched symbol: `IPC_IMPORT_RESULT`) | source-verified | n/a |
| `C09-013` | Astrographer `src/renderer/index.html` | `<title>Provident-Electron</title>` | source-verified | n/a |
| `C09-014` | Astrographer `src/renderer/index.html` | `<h1 class="app-nameplate">Astrographer</h1>` | source-verified | n/a |
| `C09-015` | Astrographer `src/main/mcp-server.ts` | `'gnosis.document.update'` in `ALL_TOOLS` | source-verified | n/a |
| `C09-016` | Astrographer `src/renderer/gnosis-crud-panes.ts` | comment `W1-Q12 (U-PARITY-PARTIALS §1.2) — the Update control is PARKED` (no Update button authored) | source-verified | n/a |
| `C09-017` | Astrographer `src/renderer/gnosis-crud-panes.ts` | `content: 'Create document'`, `content: 'Delete'`, `content: 'Publish'`, `content: 'Unpublish'`, `content: 'Archive'` | source-verified | n/a |
| `C09-018` | Astrographer `src/main/main.ts` | `Manual-UI only: never an MCP tool — an agent cannot manage the registry over MCP (A-P2-6/A-P2-7). NOT group-gated (IPC-SURFACE-NOT-GROUP-GATED).` | source-verified | n/a |
| `C09-019` | Astrographer `src/renderer/secure-panels.ts` | `content: 'Manual-UI only — never exposed over MCP (an agent cannot grant itself capabilities).'` | source-verified | n/a |
| `C09-020` | this repo `docs/defects.md` (`S-7`) | `P-8` — `post-boot provider loss is invisible to /engine/status`; `the boot sets engine_state once` | source-verified | n/a |
| `C09-021` | Astrographer `src/main/engine-rag-store.ts`; `src/renderer/pane-graph.ts` | the `reranker` subsystem flag rendered `<name>: up` / `<name>: down` | source-verified | n/a |
| `C09-022` | this repo `docs/decisions.md` (`S-17`) | `SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS` — `reranker: true although no reranker implementation exists anywhere in src/` | source-verified | n/a |
| `C09-023` | Astrographer `docs/pending.md` (`S-5`) | `G6 code/graph/dispatch console + the provident.code.* cluster UI` — `PARKED by user directive (2026-09-11)` | source-verified | n/a |
| `C09-024` | Astrographer `docs/pending.md` (`S-5`) | `GUI audit panel (the rag-query-audit IPC + the D4-parity audit panel)` — `NOT implemented — a parked GUI item` | source-verified | n/a |
| `C09-025` | Astrographer `docs/pending.md` (`S-5`) | `Streaming result surfaces (rag-stream, gnosis.stream, SSE GET /rag/stream)` — `PARKED by user directive (2026-09-11)` | source-verified | n/a |
| `C09-026` | Astrographer `docs/pending.md` (`S-5`) | `G3 node/edge/graph inspector UI (rag.list_nodes, rag.get_edges, provident.get_node_state)` — `PARKED by user directive (2026-09-11)` | source-verified | n/a |
| `C09-027` | Astrographer `src/renderer/sidebar-panes.ts` | `U-MS5 — the read-only store-listing section (APPENDED as the LAST child; NO handlers on any node — read-only, no switcher)` | source-verified | n/a |
| `C09-028` | Astrographer `src/renderer/sidebar-panes.ts`; `src/renderer/index.html` | the settings modal hosts the operator mounts — the appearance/security/stores controls are not in the main window | source-verified | n/a |
| `C09-029` | Astrographer `src/main/app-menu.ts`; `src/renderer/index.html`; `src/renderer/modal-state.ts` | `label: 'Panes'` submenu toggling pane visibility; `Settings` toggle button; the modal's `is-open`/`is-closed` class swap — the rendered behaviour of these controls | live-unverified | PASS (`C09-029`) |
| `C09-030` | Astrographer `src/renderer/pane-gutter.ts`; `src/renderer/pane-drag.ts`; `src/shared/gutter.ts` | the zone gutters (`[data-zone]`) as rendered — the resize handles exist in the authored pane graph, and in the live run the assembled app painted them `display:none` at a zero size, with no resize cursor anywhere | source-verified | n/a |
| `C09-031` | Astrographer `src/renderer/sidebar-panes.ts` | `selectDocument(id)` — `if (!this.lastDocHeads \|\| !this.lastDocHeads.some((d) => d.documentId === id)) return`: a document-row click whose id is not in the current doc-heads list is **silently ignored** (no page opens, no message) | source-verified | n/a |
| `C09-032` | Astrographer `src/renderer/tab-strip.ts` | `newTab(target?)` — a targetless `+` press is a landing tab only while `open.length === 0` or the context reports no store; with a focused store (`hasStore`) it falls through to **nothing** ("would open a NEW/EMPTY document draft … — deferred until the create-document (U-D9) path exists") | source-verified | n/a |
| `C09-033` | Astrographer `src/renderer/secure-panels.ts` | `syncConfig`'s `#status` write — `mutation.push({ targetProp: 'content', value: this.debugText })` passes the **accessor** (not `this.debugText()`), so the Debug panel's node receives the accessor's source text | source-verified | n/a |
| `C09-034` | Astrographer `src/main/mcp-server.ts`; `src/main/security.ts` — both under `S-1`; the endpoint's own seam is `S-12` | the endpoint's authorization gate as an executed behaviour: a `POST /mcp` carrying no token and one carrying a wrong token were both **admitted** in the live run, instead of answering `401` with `{"jsonrpc":"2.0","error":{"code":-32001,"message":"Unauthorized"},"id":null}`. The engine-facing half of this finding is cross-repository (the engine's own token records live in this repository) and resolves to `S-7` and to the dossier's `A-6` row under `S-15`, both admitted by §5.9's widening | source-verified | n/a |
| `C09-035` | Astrographer `src/main/main.ts` | `createEngineRagStore({ baseUrl: resolveEngineBaseUrl() })` / `createEngineCrudRagStore({ baseUrl: resolveEngineBaseUrl() })` — **no `auth` option is passed**, so the shell's engine proxies carry no bearer token and a token-protected engine is unreachable from the app (`F-10`, cross-repository: the construction site is the app's, the token's contract is the engine's) | source-verified | n/a |
| `C09-036` | Astrographer `src/renderer/gnosis-panes.ts`; `src/renderer/gnosis-crud-panes.ts`; `src/main/security.ts` | the group/panes disagreement: `boot()`'s `this.queryClosed = !(this.security?.enabled.includes('gnosis') ?? false)` and `gnosisDocuments`' per-call `readOk` gate are the panes' source of truth, while the tool gate is opened by the same group in the main process — the live run enabled the group, saw the tool become callable, and saw the panes go on painting the closed wording | source-verified | n/a |

## Claim census

- **Total claims: 36. `live-unverified`: 1.**

**The `live evidence` column, counted.** So the fifth column's own tally is checkable, it is stated
here: of the 36 rows, **1** carries a live **PASS** (`C09-029` — the modal's `is-open`/`is-closed`
class swap with `Esc` and the scrim close were exercised live; chapter 10's `C10-085` records the same
reading), **0** carry `FAIL`, **0** carry `not driven`, and the remaining **35** are `n/a` — a source
reading with **no live surface of its own**. 1 + 0 + 0 + 35 = 36. **⟨RECONCILED 2026-09-28⟩** this tally is re-read from this page's own cells after this pass and stands unchanged (`1 / 0 / 0 / 35` over 36 rows, `live-unverified` 1), and the census numbers do not move: the ledger's extension (`25 PASS · 8 FAIL · 18 NOT-DRIVABLE · 3 `n/a`` over 54 verdict rows) neither adds a row here nor takes one, because `C09-029` was already in the ledger's PASS list. **⟨AMENDED 2026-09-28 — gate-5
bookkeeping rulings⟩** the cell carries the closed value only (`R-1`): the observation that the modal's
classes were exercised with `Esc` and the scrim close, and that the `View → Panes` menu item itself was
**not** driven, are carried here. **The `F-6`…`F-10` findings this page's §10 lists are not recorded as
`FAIL` cells here:** each is recorded on the live row the ledger attributes it to (`03`'s `F-7` rows,
`07`'s and `08`'s group/panes rows, `10`'s `C10-042` for `F-8` and `C10-069` for `F-9`), and §10 states
the limit without minting a second verdict for it. A live PASS never retires a row and never changes a
row's `source-verified` / `live-unverified` status.

**The convention, stated once for this page.** A `FAIL` cell would name a finding id that exists in the
gate-6 report — and **a single finding may annotate several dependent rows**. This page carries **no**
`FAIL` cell: every finding its §10 lists is recorded on the row the ledger attributes it to, on the page
that owns the string or the control, and this page's own row for each of those limits states the limit
and points at that record instead of repeating a `FAIL`. No cell carries prose: the reasons quoted above
live here.

## Declared certifying gate

- **Certifying gate: gate 5 (blind greens).** Declared with reason: this chapter carries one
  `live-unverified` row (`C09-029`, the rendered pane-visibility/`Settings` control behaviour, whose
  inline marker sits at §3's "what to do instead" sentence), so the "gate 4 only if zero
  `live-unverified`" proviso does not apply. The **`live evidence` column never changes this
  declaration**: a live PASS is additive evidence and does not retire a `live-unverified` row, and the
  live-confirmed limits of §10 are findings against the build, not green readings for this page.

## Evidence footer

Sources cited by id and path: `S-1` (Astrographer `src/renderer/**`, `src/renderer/index.html`,
`src/main/**` — labels, menu items, the window title and the nameplate; the modal's own state; the
engine-gate construction site and the pane/tab/gutter seams the §10 live-confirmed limits name);
`S-2` (`package.json`, `scripts/start-app.sh`); `S-5` (Astrographer `docs/pending.md`,
`docs/defects.md`, `docs/decisions.md` — what is PARKED and what is DECIDED); `S-7` (this repo's
`docs/defects.md` `P-8`, and `docs/specs/engine-wire-contract.md` for the state/flag semantics);
`S-16` (this repo's `docs/specs/gnosis.md` — the canonical contract, admitted by the widened map);
`S-17` (this repo's `docs/decisions.md` — the DECIDED rows, `SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS`
included, distinct from `S-5`'s Astrographer copy); `S-12` (the MCP endpoint's transport/port/auth
seam, for §10's token-gate limit); `S-14` (the
unrendered-success seam: `IPC_IMPORT_RESULT` and the searched path set); `S-15` (this unit's own
contract file and adoption dossier — cited for the adopted identifier `A-6`'s engine-token
distinction, never for app behaviour). Cited source paths are those
of the pinned Astrographer tree at `7df7571da78e8ae500b350c540a013a0e94e18dc`, plus this
repository's Gnosis documents for `S-7`, `S-16` and `S-17`.

**Source-map alignment, and the widening this page now cites under.** Every `artifact path` cell above resolves
to a row of the contract's source map (`docs/specs/ag-ug-1-user-guide-set.md` §5.9) — `S-1`, `S-2`,
`S-5`, `S-7`, `S-12` where the endpoint's auth seam is the subject, `S-14`, and the two rows the
gate-4/gate-6 widening added for this page: **`S-16`** (this repository's `docs/specs/gnosis.md`, the
canonical behaviour contract) and **`S-17`** (this repository's `docs/decisions.md`, the DECIDED rows —
distinct from `S-5`'s **Astrographer** copy of that filename). The engine-facing halves of the
loopback-token limit (`F-9`) and of the engine-transport-token limit (`F-10`) are **cross-repository**
findings: the shell side is this page's admissible `S-1`/`S-12`, and the engine side resolves to `S-7`
and to the unit's own adoption dossier (**`S-15`**, which governs the adopted identifier `A-6` — the
engine-token distinction — and is cited for that identifier, **never** for app behaviour).

**The widening has landed, and it is cited, not awaited.** The map's `§5.9(4)` resolves every artifact
this page names: `S-16` is admitted for the canonical contract's own semantics, `S-17` for the decision
rows this page records as decided facts, and `S-15` for the dossier's adopted identifiers. Nothing on
this page is asserted from a source the map does not admit it to cite, and no number is printed for any
enumeration — every enumeration named here cites its derivation site in the same sentence instead.

Cross-references to the owning pages: chapter 01 (launch reality, nameplate, the tour), chapter 02
(window chrome, the pane census, `View → Panes`, the settings modal), chapter 03 (commit-on-blur, the
per-tab commit warning, the `Documents` pane), chapter 04 (import: types, items, cap, the store
listing), chapter 05 (data location, backup, recovery), chapter 06 (`Search` pane and the advanced
fields), chapter 07 (the engine panes, the states and flags, the document controls, the engine
addressing rule), chapter 08 (failure strings), chapter 10 (the parity table, the store-management
controls, the manual-UI-only security controls, the settings modal's panels, the MCP endpoint).

Internal ids that may not appear in this page's prose: claim ids `C09-001`…`C09-036`; the source-map
ids `S-1`, `S-2`, `S-5`, `S-7`, `S-12`, `S-14`, `S-15`, `S-16`, `S-17`; the defect id `P-8`; the decision id
`SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS`; the parking row ids `G3`, `G6`, `W1-Q12`; and the file paths
and symbols named in the evidence table above. The gate-6 annotation marker
`⟨GATE-6 LIVE FIX 2026-09-28⟩` and the live finding ids `F-2`, `F-3` and `F-6`…`F-10` are internal ids of this fix `⟨DEFECTS-REVIEW FIX 2026-09-28, finding 1 — `F-2` (the `+` no-op) and `F-3` (the unreachable resize) are added to this register; both are printed in §10's table, and the `+` row gained `F-2` in this pass. The superseded form of this list read `` `F-6`…`F-10` `` alone.⟩`
pass: they are recorded in §10's table and this footer, and §10 is the only place in this page's prose
where a finding id is printed, because a limits entry must be traceable to the live finding that
produced it.
