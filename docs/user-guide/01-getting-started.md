# Getting started

- **Title:** Getting started — what the app is, how it starts here, and your first five minutes.
- **Authority boundary:** End-user guide for the assembled **Astrographer** app (as launched on this machine). Not `docs/guide/` — the Provident-Electron foundation's own guide, which documents the vendored mechanisms' contracts, not this app's behaviour.
- **Track:** `A`.
- **Reader:** the person at the app.
- **Source HEAD pin:** repo Astrographer; branch `post-division-rebuild`; SHA `7df7571da78e8ae500b350c540a013a0e94e18dc`; commit date `2026-09-28T21:47:05-05:00`. **Drift check (this set's own reading, 2026-09-28):** the app tree's HEAD has moved on since this pin — it now reads `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`) — and `git diff --stat 7df7571da78e8ae500b350c540a013a0e94e18dc..376bbcd2d9388745593bad8a785b60a5836f8767` touches **only** `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`, `scripts/electron-divergence.mjs` and `tests/unit-divergence-spawn-contract.test.ts` — **no `src/**`, no `package.json`, no `scripts/start-app.sh`**. The documented surface is therefore unchanged, this page stays **valid at the pin**, and the landing pass owes a re-verification.
- **Verification preamble:** What was verified by source — the nameplate, the landing strings, the empty states, the document title, the tab-strip controls, the first-run pane default, the store-status derivation, the launch commands and the launch-related environment variables, all read from the pinned Astrographer source. What was verified live — the first-run landing the app actually paints (the live battery drove a first boot and read the rendered page), the two pane frames that render on that boot, the tab strip's `+` path and the window's own title-bar configuration; each of those readings sits on its own evidence row, named by the battery's live row id. A live reading is **additive** and never retires a source row, and where it contradicted this page the page was corrected and the contradiction recorded inline under `⟨GATE-6 LIVE FIX 2026-09-28⟩`. What was NOT verified — **this page ran nothing itself**: neither the author of this page nor this fix pass launched the app, built it, opened a window or contacted an engine; the live readings quoted here are the gate-6 battery's, carried as they were recorded. At which HEAD and date — `7df7571da78e8ae500b350c540a013a0e94e18dc`, `2026-09-28T21:47:05-05:00`, read on 2026-09-28. Sentences that only a rendered window or a live engine can settle are marked inline as unverified and counted in the census below, and this page's evidence table carries a `live evidence` column that says, row by row, whether the battery drove that row. Nothing on this page is app-green or live-green.
- **Layer:** DOC-LAYER; source-verified only.

## What the app is

Astrographer is your local graph-backed wiki. You keep documents in it, link them to each other, and search them; the app stores and retrieves your knowledge base on this machine rather than in someone else's cloud. When the app first comes up, the landing page says exactly this:

> **Astrographer**
>
> Local graph-RAG wiki — document, link, and retrieve your knowledge base.

Below that heading the landing page shows one of two sections, and the one you get depends on whether the app has a wiki to list:

- **`Available wikis`** — when a wiki exists, with one entry per wiki name;
- **`Getting started`** — when no wiki exists at all, followed by the line **`No documents yet.`**

**You will see `Available wikis` on a fresh start.** There is always a wiki: a store named `main` is always in the list the app reads its wikis from, so the landing's "no store" branch is not the branch a fresh start takes. **`⟨GATE-6 LIVE FIX 2026-09-28⟩`** the live battery drove a first boot and read the rendered page: it painted `Available wikis` with the store name `main`, and neither `Getting started` nor `No documents yet.` appeared. This page previously said the opposite; the branch the app takes is the one at `src/renderer/pane-graph.ts` that renders `Available wikis` whenever the store list is non-empty, and nothing in the app clears that list on a fresh start.

The heading logic itself, quoted from the app's own source: the landing page paints `{ type: 'h3', content: stores.length > 0 ? 'Available wikis' : 'Getting started' }`, and it falls back to `No documents yet.` only when there is no store **and** no document to list.

When a document list has nothing to show, the app says **`(no documents)`**. `[live-unverified]` Where on the rendered page it paints that string, and what the rendered list looks like around it, is a rendered-window observable: the battery read the landing and the pane frames, not this string. The claim row for it is `C01-026`, and its inline marker sits with this sentence.

## How it is launched on this machine

**The app is not packaged.** There is no installer, no distributed binary, no package and no download — the app's own script list carries no packaging or installer step, and the app runs from a source checkout. That means there is nothing for you to install.

### If someone already launched it

This is the normal case on this machine. The app is already open in front of you; you do not need a terminal, a command or a configuration file for anything in chapters 01 to 09. Go straight to the five-minute tour below.

### If you are the one launching it

You launch a source checkout. The app is built and then started by whoever set this machine up, in two steps named by the app's own `package.json`:

1. **the build step** — `npm run build` (its `build` script cleans `dist`, then bundles the main process, the preload, the standalone entry, the battery host and the renderer, and copies `src/renderer/index.html` to `dist/renderer/index.html`);
2. **the Electron launch** — `electron .` (the app's `main` entry is `dist/main/main.cjs`).

**`scripts/start-app.sh` is the wrapper for this host.** Use it when the plain launch does not come up: it builds first (it re-runs the same build as the `build` script), then launches Electron with this host's two workarounds already applied — the Chromium sandbox off and the shared-memory path redirected. Quote from the script's own usage text: it exists because this host aborts Electron on the SUID sandbox helper (`node_modules/electron/dist/chrome-sandbox` not owned-by-root/4755), so the common development launch dies before the window. Its defaults are `--no-sandbox` and `--disable-dev-shm-usage`, both overridable when the host is fixed.

Two launcher entry points wrap it directly, so you can use either:

- `npm run start:app` — `bash scripts/start-app.sh`;
- `npm run start:gnosis` — `bash scripts/start-app.sh --mode=gnosis`, which also starts the Gnosis engine server alongside the app and points the app at it.

The wrapper passes the app three launch arguments whose values come from the environment when you set them: the agent-endpoint transport (`--mcp-transport=http`, the default when `PROVIDENT_MCP_TRANSPORT` is unset), the agent-endpoint port (`--mcp-port=<n>`, from `--port=<n>` or `PROVIDENT_MCP_PORT`, default `3787`), and the retrieval mode (`--retrieval-embedder=<lexical|vector>`, from `--mode=<…>` or the `PROVIDENT_RETRIEVAL_EMBEDDER` environment override). For engine addressing in the Gnosis mode the wrapper exports `PROVIDENT_ENGINE_BASE_URL` (built from `GNOSIS_SERVER_PORT`, default `8080`) and can point the engine server at a local model through `GNOSIS_SERVER_OLLAMA_URL` and `GNOSIS_SERVER_OLLAMA_MODEL`; the engine server binary itself is `GNOSIS_SERVER_BIN`, defaulting to the Gnosis tree's debug `gnosis-server`.

> **Careful:** the app boots the real, persisted store. For an isolated, disposable run the script's own note is to launch with `HOME=$(mktemp -d) scripts/start-app.sh --mode=…` — never against your real store.

None of this is a feature of the app: it is how a source checkout is started on this host today. There is no promise of an installer, and this page offers none.

## First run and the empty-store landing

On a fresh start there are no imported documents. The landing page is the one above — **`Available wikis`** with the store name `main` under it (the reading the landing claim below records) — and the document list area reads **`(no documents)`** (the row `C01-026`).

A fresh install's store status is the **first-run** status, not an error the reader caused — but the word the app prints for it is `failed-missing`. **`⟨GATE-6 LIVE FIX 2026-09-28⟩`** what you actually see is a line in the store listing shaped like the app's own template — `${s.name} — default: ${s.default ? 'yes' : 'no'} — persistence: ${s.persistenceFile} — corpus: ${s.corpusRoot ?? '(project root)'} — status: ${s.status}` (`src/renderer/sidebar-panes.ts`) — which on a fresh store ends in **`status: failed-missing`**. `[live-unverified]` (the row `C01-030`: the battery read this listing line live, and the rendered form is what its reading carries). It looks alarming and it is not an error, but the page does not get to call it "not an error" and stop there: it means **the store's file is not on disk yet**. The file is created on the first write — your first edit, or your first import — so `failed-missing` becomes `loaded` once you have actually put something in it. Do not go looking for a missing file as a fault. **The listing itself is inside the settings modal, not in the main window.** Chapter 05 covers where that file lives, what to back up, how recovery works and what a *corrupt* file looks like (a different status); chapter 09 lists the limits.

On the very first start the app shows **fewer pane frames than the number of panes it registers, and the ones it shows are not all the panes it knows about**. This is the correction that matters most on this page. **`⟨GATE-6 LIVE FIX 2026-09-28⟩`** the live battery drove a first boot and counted exactly **two** pane frames in the window, and the panes it found enabled were `doc-nav` and `search` — the app's own first-run default set, `['search', 'doc-nav']` — and not the rest of the registered panes. So the accurate statement is:

- panes are **registered** — the app knows all of them, and every one of them is listed in the pane menu;
- at first run **only the default panes are shown**, and that default is the app's own `{search, doc-nav}` — nothing else is switched on for you;
- **any other pane you want has to be switched on**, from the `View` menu's `Panes` submenu or from the `Panes visibility` toggles inside the settings modal;
- the app writes the first-run default through, so your next start agrees with it.

The page previously said the panes were "switched on and sitting in the window" on first run, and that only `Search` and `Documents` were enabled "by default" as if the rest were merely closed — that is **not** what a first boot does. `[live-unverified]` — the enabled-pane default is read from source (`FIRST_RUN_DEFAULT_APP_PANES`); that the *rest* of the registered panes render no frame at all is the part the battery settled, and it is recorded above. The row behind this marker is `C01-027`.

## The window chrome, the nameplate, and the title the OS shows

The window you get is the app's own chrome: there is **no native title bar** — the app hides it and lets its own top strip be the window's title bar, with the standard minimise, maximise and close controls overlaid at the top right. `⟨GATE-6 LIVE FIX 2026-09-28⟩` the live battery read this configuration off the running window and recorded it as a live pass; the appearance of the overlaid controls themselves is still a rendered-window observable. `[live-unverified]`

Two different names are in play, and this guide reports **both** without picking a winner:

| Where you see it | The exact string |
| --- | --- |
| The nameplate, in the app's top strip | `Astrographer` |
| The landing page heading | `Astrographer` |
| The document title — what the window/OS shows as the title | `Provident-Electron` |

That last row is a mismatch and it is recorded as a **known limit**: the title metadata still carries the foundation's name while everything you read in the app says Astrographer. Neither string is wrong on its own and this page normalises neither. See chapter 09 for the limit itself.

The top strip carries the app name and your open tabs (chapter 02 describes the strip and the tabs), and it is the drag region for moving the window. `[live-unverified]` — the drag region is read from source; the rendered strip and the window-move behaviour are rendered-window observables, and the row behind this marker is `C01-029` (the strip's drag region and the settings toggle's placement). At the bottom-left of the window sits the settings button — labelled **`Settings`**. Its label is read from source, and its position and appearance are rendered-window observables. Chapter 02 describes what the settings button opens; chapter 10 describes the operator settings inside it.

## Your first five minutes

1. **Look at the top strip.** The nameplate reads `Astrographer`, and the strip holds your tabs. There is one tab open on a fresh start, titled `landing`, and a `+` control at the end of the strip. `[live-unverified]` — the strip as painted, the active tab's highlight and the `+` control are rendered observables (the row `C01-028`). **Do not count on the `+` to give you a second tab.** `⟨GATE-6 LIVE FIX 2026-09-28⟩` the live battery clicked it with a wiki focused and the click did nothing — the app's new-tab path is a no-op once a wiki has the focus, which is the normal state of a fresh start, because the only other thing it could open (a new empty draft in that wiki) is not built yet. See chapter 09 for that limit and chapter 02 for the strip itself.
2. **Find your documents.** The `Documents` pane lists them in a tree, and it is one of the two panes a first run switches on for you. On a fresh install it reads `(no documents)`.
3. **Import something to work on.** The `File` menu carries `Import…` on every platform, and on this platform a second item, `Import folder…`. Chapter 04 covers both, the file types they accept, and what happens when a selection is rejected.
4. **Search.** The `Search` pane is the other pane a first run switches on: type a query and the results are rows you can open in a tab. Chapter 06 covers the search fields one by one and the `Open in a tab` result action.
5. **Write.** Open a document and edit the page; edits are committed when the field loses focus, and chapter 03 explains what that means in practice — including the one warning you should read before you type anything you care about.
6. **Switch a pane on before you expect to see it.** Apart from `Documents` and `Search`, nothing is shown in the app body on a first run: the panes are registered, not displayed. Turn one on from the `View` menu's `Panes` submenu, or from the `Panes visibility` toggles in the settings modal. The engine-backed panes need a second thing as well — they read as unavailable until an operator turns on the permission group that unlocks them — and chapter 07 explains that on day one and gives you the exact string that tells you why.

If something on screen does not match these pages, two chapters exist for that: **chapter 08** is the single ordered reference of the exact strings the app shows when something goes wrong (find your string there and read its cause and remedy), and **chapter 09** is the list of limits — what the app deliberately does not do, what is parked, and what is not packaged.

**Limits:** the authoritative list of limits lives in chapter 09 only; this page points at it and does not repeat it. **Two limits this page now depends on are owed to chapter 09's list:** the `+` control doing nothing while a wiki has the focus, and the fact that only the two default panes are switched on at first run. Both pointers above assume chapter 09 carries those entries.

## Evidence table

| claim id | artifact path | symbol/label (verbatim) | status | live evidence |
| --- | --- | --- | --- |
| C01-001 | `src/renderer/index.html` | `<h1 class="app-nameplate">Astrographer</h1>` | source-verified | n/a |
| C01-002 | `src/renderer/pane-graph.ts` | `landingContent` — `{ type: 'h2', content: 'Astrographer' }` | source-verified | n/a |
| C01-003 | `src/renderer/pane-graph.ts` | `landingContent` — `Local graph-RAG wiki — document, link, and retrieve your knowledge base.` | source-verified | n/a |
| C01-004 | `src/renderer/pane-graph.ts` | `landingContent` — `{ type: 'h3', content: stores.length > 0 ? 'Available wikis' : 'Getting started' }` (the branch the rendered landing takes is `C01-025`) | source-verified | n/a |
| C01-005 | `src/renderer/pane-graph.ts` | `landingContent` — `No documents yet.` (the no-store-and-no-document fallback) | source-verified | n/a |
| C01-006 | `src/renderer/pane-graph.ts` | `docNavContent` — `(no documents)` | source-verified | n/a |
| C01-007 | `src/renderer/index.html` | `<title>Provident-Electron</title>` | source-verified | n/a |
| C01-008 | `src/renderer/index.html` | `<h1 class="app-nameplate">Astrographer</h1>` — the nameplate string, quoted alongside the document title of `C01-007` with no winner picked | source-verified | n/a |
| C01-009 | `src/renderer/pane-graph.ts` | `landingContent` — the heading `'Astrographer'` | source-verified | n/a |
| C01-010 | `package.json` | `"build": "npm run clean && esbuild … && cp src/renderer/index.html dist/renderer/index.html"` | source-verified | n/a |
| C01-011 | `package.json` | `"main": "dist/main/main.cjs"` | source-verified | n/a |
| C01-012 | `package.json` | `"start:app": "bash scripts/start-app.sh"` | source-verified | n/a |
| C01-013 | `package.json` | `"start:gnosis": "bash scripts/start-app.sh --mode=gnosis"` | source-verified | n/a |
| C01-014 | `package.json` | the `scripts` block — `clean`, `build`, `build:watch`, `start`, `start:http`, `start:app`, `start:lexical`, `start:vector`, `start:gnosis`, `typecheck`, `test`, `test:watch`, `battery`, `divergence`, `conformance`, `drift`, `mcp`: no packaging or installer script exists (searched across `package.json`) | source-verified | n/a |
| C01-015 | `scripts/start-app.sh` | usage text — "the current host aborts Electron on the SUID sandbox helper (`node_modules/electron/dist/chrome-sandbox` not owned-by-root/4755), so the common dev launch (`npm run start:http`) dies before the window"; `SANDBOX="--no-sandbox"`, `SHM="--disable-dev-shm-usage"` | source-verified | n/a |
| C01-016 | `scripts/start-app.sh` | `echo "[start-app] building dist/ ..."` then `npm run build >/dev/null`, then `exec npx electron . "${SANDBOX}" "${SHM}" "${TRANSPORT_ARGS[@]}" "${EMBEDDER_ARGS[@]}"` | source-verified | n/a |
| C01-017 | `scripts/start-app.sh` | `--mcp-transport=http`, `--mcp-port="$PORT"`, `--retrieval-embedder="$MODE"`, `export PROVIDENT_ENGINE_BASE_URL="http://127.0.0.1:${GS_PORT}"`, `PROVIDENT_MCP_TRANSPORT`, `PROVIDENT_MCP_PORT`, `GNOSIS_SERVER_PORT`, `GNOSIS_SERVER_BIN`, `GNOSIS_SERVER_OLLAMA_URL`, `GNOSIS_SERVER_OLLAMA_MODEL` | source-verified | n/a |
| C01-018 | `scripts/start-app.sh` | "NOTE: the app boots the operator's real userData (the persisted RAG store). For an isolated, disposable environment the live batteries use `HOME=$(mktemp -d) scripts/start-app.sh --mode=...` (never the real store)." | source-verified | n/a |
| C01-019 | `src/main/rag-store-directory.ts` | `storeLoadStatus` — `if (entry.missing) return 'failed-missing'` (an absent persistence file = the first-run empty store **status**; the word the app prints is still `failed-missing`, and the file is created on the first write or import — see `C01-030`) | source-verified | n/a |
| C01-020 | `src/renderer/sidebar-panes.ts` | `FIRST_RUN_DEFAULT_APP_PANES: ReadonlySet<string> = new Set(['search', 'doc-nav'])` (first-run default enabled app-graph panes), applied by `applyPersistedPaneVisibility`, which sets every app-graph pane's enabled state from that set on a first boot | source-verified | n/a |
| C01-021 | `src/renderer/tab-strip.ts` | `tab.textContent = entry.title` with `add.textContent = '+'` and `close.textContent = '\u00d7'` | source-verified | n/a |
| C01-022 | `src/renderer/tab-state.ts` | `titleFor` — `case 'other': return target.id`, with `TAB_LANDING: TabTarget = { kind: 'other', id: 'landing' }` (the first tab's title) | source-verified | n/a |
| C01-023 | `src/renderer/index.html` | `<button id="settings-toggle" class="settings-toggle" type="button">Settings</button>` | source-verified | n/a |
| C01-024 | `src/main/main.ts` | `new BrowserWindow({ …, titleBarStyle: 'hidden', titleBarOverlay: { color: '#1b1f24', symbolColor: '#e8eaed', height: 36 }, … })` | live-unverified | PASS (`C01-024`) |
| C01-025 | `src/renderer/pane-graph.ts` | `landingContent` — the first-run rendered landing **as the battery read it**: `Available wikis` + the store name `main` (corrected under `⟨GATE-6 LIVE FIX 2026-09-28⟩`; `Getting started` and `No documents yet.` did **not** appear) | live-unverified | FAIL (`F-1`, `C01-025`) |
| C01-026 | `src/renderer/pane-graph.ts` | `docNavContent` — the rendered `(no documents)` state | live-unverified | PASS (`C01-026`) |
| C01-027 | `src/renderer/sidebar-panes.ts` | `applyPersistedPaneVisibility` + `FIRST_RUN_DEFAULT_APP_PANES` — which pane frames the first-run window shows **as the battery counted them**: exactly two frames, with `enabledPanes: ["doc-nav","search"]` (corrected under `⟨GATE-6 LIVE FIX 2026-09-28⟩`) | live-unverified | PASS (`C01-027`) |
| C01-028 | `src/renderer/tab-strip.ts` | `render()` — the strip as painted (active highlight, the `+` control, one `landing` tab), and `newTab()` — a targetless new tab is a **no-op** once a store has the focus (corrected under `⟨GATE-6 LIVE FIX 2026-09-28⟩`) | live-unverified | PASS (`C01-028`) |
| C01-029 | `src/renderer/index.html` | `.tab-strip { … -webkit-app-region: drag; … }` and `.settings-toggle { position: fixed; left: 1rem; bottom: 0.75rem; … }` | live-unverified | PASS (`C01-029`) |
| C01-030 | `src/renderer/sidebar-panes.ts` | the store-listing line — `content: \`${s.name} — default: ${s.default ? 'yes' : 'no'} — persistence: ${s.persistenceFile} — corpus: ${s.corpusRoot ?? '(project root)'} — status: ${s.status}\`` (a fresh store's line ends `status: failed-missing`; the file is created on the first write or on import) | live-unverified | PASS (`C01-030`) |

**Claim census:** total claims **30**; `live-unverified` **7** (`C01-024`…`C01-030`, each of which carries exactly one inline `[live-unverified]` marker at its first claim site — `C01-026`'s marker sits with the `(no documents)` sentence in "First run and the empty-store landing", `C01-028`'s with the top-strip bullet in the tour, and `C01-030`'s with the store-listing paragraph). **⟨RECONCILED 2026-09-28⟩** the marker↔row mapping is now exact for all **seven** rows, one **body** marker each and **no** marker left inside a table cell (`R-4`, `AC-40`; the closure pass's `M-10` remainder on this page): the superseded state stays visible — `C01-029` was unmarked in the body (6 body markers for 7 rows) while every one of the seven rows also carried a second marker inside its own `symbol/label` cell. The missing body marker is added for `C01-029` at its first claim site (the drag region and the `Settings` toggle's placement), the seven redundant cell markers are removed, and the rows keep their `status` and their cells: **7 rows / 7 body markers / 0 cell markers** on this page.

**Live evidence, by column value:** this page's **30** rows carry **23** `n/a` cells (source-only readings with no live surface at all — a label literal, a constant, a declaration or a searched absence: the battery could not have driven them and this page does not pretend it did), **6** `PASS` cells (`C01-024` the window's title-bar configuration, `C01-026` the rendered `(no documents)` state, `C01-027` the first-run pane frames, `C01-028` the strip as painted, `C01-029` the strip's drag region and the `Settings` toggle's placement, and `C01-030` the store-listing line the battery read) and **1** `FAIL` cell (`C01-025`, the first-run landing strings, finding `F-1`). 23 + 6 + 1 = 30. There is **no** `not driven` cell on this page: every one of the seven `live-unverified` rows carries a verdict from the battery's own row-level ledger. A live PASS is **additive**: it adds evidence to this page and retires nothing, and it changes no row's `source-verified`/`live-unverified` status. The single FAIL is recorded here as a **finding**, not as a pass, and nothing on this table is an app-green or live-green claim for this page or for the set. **⟨AMENDED 2026-09-28 — gate-5 bookkeeping rulings⟩** the cells carry the closed value only (`R-1`); the reasons and the cross-references that used to sit inside them are carried here instead, and `R-3` (the row-level ledger is the single authority) is what moved `C01-026` and `C01-030` from `not driven` to `PASS`.

**The convention, stated once for this page.** A `FAIL` cell names a finding id that exists in the gate-6 battery's record; the `not driven (<row id>)` form belongs to a row whose live surface exists but which the battery did not exercise — this page has none — and the `n/a` form belongs to a row with no live surface at all (`R-2`). A `FAIL` may never be minted for a row the battery did not attempt, and no cell carries prose: any explanation lives in this note or in the evidence footer.

**Declared certifying gate:** **Gate 5** — the blind-greens gate. This page carries `live-unverified` rows, so per the contract's "only if zero" proviso it may not declare gate 4.

## Evidence footer

Sources cited, by source-map id and path: `S-1` (`src/renderer/index.html`, `src/renderer/pane-graph.ts`, `src/renderer/sidebar-panes.ts`, `src/renderer/tab-strip.ts`, `src/renderer/tab-state.ts`, `src/main/main.ts`) · `S-2` (`package.json`, `scripts/start-app.sh`) · `S-9` (`src/main/rag-store-directory.ts`) · `S-10` (`src/renderer/sidebar-panes.ts` first-run pane default). Plus the gate-6 live battery's record, carried into this page's `live evidence` column and quoted only where it is the source of a correction under `⟨GATE-6 LIVE FIX 2026-09-28⟩`; no live reading is re-derived here and this page ran nothing.

Cross-references: `02-window-layout-panes-and-tabs.md` (the window, panes, tabs, settings modal) · `04-import-and-store-registry.md` (`File → Import…` and `File → Import folder…`) · `03-documents-and-editing.md` (editing and the blur commit) · `06-search-and-retrieval.md` (search) · `07-gnosis-engine-and-its-panes.md` (the engine panes' day-one state) · `08-troubleshooting-reference.md` (failure strings) · `09-known-limits.md` (the limits list, including the title/nameplate mismatch) · `10-operator-guide-settings-security-and-mcp.md` (operator settings).

Risky actions touched by this page: none. This page performs no destructive action; the warnings that belong to editing, engine deletion, store management and import live in their own chapters.

Internal identifiers that may not appear in the user-facing prose above and appear only here: `AG-UG-1` · `DOC-LAYER` · `S-1`/`S-2`/`S-9`/`S-10` · `C01-001`…`C01-030` · `X-6` (the title/nameplate mismatch) · `X-9` (the foundation guide's boundary) · `W-5` (import, chapter 04) · the gate-6 findings `F-1` (first-run panes) and `F-2` (the new-tab no-op), plus the gate-6 landing-string reading · the §-numbering of `docs/specs/ag-ug-1-user-guide-set.md`.
