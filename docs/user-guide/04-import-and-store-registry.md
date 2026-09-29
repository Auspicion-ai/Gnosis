# Importing files, and the stores you can see

- **Title:** Importing files, and the stores you can see.
- **Authority boundary:** End-user guide for the assembled **Astrographer** app (as launched on this machine). Not `docs/guide/` — the Provident-Electron foundation's own guide, which documents the vendored mechanisms' contracts, not this app's behaviour.
- **Track:** `A`.
- **Reader:** the person at the app.
- **Source HEAD pin:** repo Astrographer; branch `post-division-rebuild`; SHA `7df7571da78e8ae500b350c540a013a0e94e18dc`; commit date `2026-09-28T21:47:05-05:00`. **Drift check (this set's own reading, 2026-09-28):** the app tree's HEAD has moved on since this pin — it now reads `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`) — and `git diff --stat 7df7571da78e8ae500b350c540a013a0e94e18dc..376bbcd2d9388745593bad8a785b60a5836f8767` touches **only** `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`, `scripts/electron-divergence.mjs` and `tests/unit-divergence-spawn-contract.test.ts` — **no `src/**`, no `package.json`, no `scripts/start-app.sh`**. The documented surface is therefore unchanged, this page stays **valid at the pin**, and the landing pass owes a re-verification.
- **Verification preamble:** What was verified by source — every menu item, dialog filter, file-type rule, limit behaviour and listing string on this page, read from the pinned Astrographer source tree. Against what — the read-only Astrographer tree at the SHA and commit date above. At which HEAD and date — `7df7571da78e8ae500b350c540a013a0e94e18dc`, `2026-09-28T21:47:05-05:00`, read on 2026-09-28. What was verified live — a separate battery (gate 6) did launch the app at that same HEAD and drove it through its own surfaces; one reading on this page is confirmed by it (the store listing as it paints, see the `live evidence` column), and that reading is **additive**: it changes no row's status and retires no row. What was NOT verified — **nothing was run by this page**, and in particular no file dialog was shown on any operating system and no file was imported by this page: nothing here is app-green or live-green, and no import reaching the app's surface is claimed. What a dialog does when it opens, and what the store list looks like as it paints, cannot be settled from source alone; those claims are marked `[live-unverified]` inline and counted in the claim census below. The file and folder choosers are **operating-system dialogs**, which is why the live pass could not see or drive them — its reading is recorded `not driven` for those rows.
- **Layer:** DOC-LAYER; source-verified only.

## Two ways in, and one difference by operating system

Importing is done from the app's **`File`** menu, which offers:

| Menu item | Where it appears |
| --- | --- |
| `File → Import…` | **Every** operating system. |
| `File → Import folder…` | **Windows and Linux only.** macOS does not have this item at all. |

**This page was written against Linux, which is the machine this app runs on here**: the app's own launcher is a Linux shell script, and it passes the Chromium flags this host needs (`--no-sandbox`, `--disable-dev-shm-usage`). What differs on the other systems is **which pickers you get and how many of them**:

- **On Linux and Windows** the two items are two different dialogs: `Import…` picks **files only**, and `Import folder…` picks **a single folder**, whose markdown files become your selection.
- **On macOS** there is only the **one** `Import…` item, and its picker **also allows choosing a folder** — so a folder import on macOS happens through `Import…` rather than through a second menu item.

**The chooser is the operating system's own dialog, not a window the app draws.** When you pick `Import…` or `Import folder…`, what you choose from is your system's file chooser, so it looks and behaves the way the rest of your system's choosers do — and its own details are outside what this guide can pin. `⟨GATE-6 LIVE FIX 2026-09-28⟩`

`[live-unverified]` — the labels, the presence of the second item and the shape of the pickers are all read from source, but no dialog was opened on any system, so what each picker actually presents to you is unobserved. The gate-6 live pass could not close that gap either: it recorded the two dialog rows **`not driven`**, because an operating-system-owned dialog is not a surface the battery could see or drive. `⟨GATE-6 LIVE FIX 2026-09-28⟩`

## Which files count

The picker is restricted to markdown: the dialog's filter is named **`Markdown`** and offers the extensions **`md`** and **`markdown`**. Beyond the filter:

- a file counts if its name ends in **`.md`** or **`.markdown`**, in **any combination of upper and lower case** — the check is case-insensitive, so `Notes.MD` counts;
- any file whose name ends in anything else **does not count**;
- a name beginning with a dot is passed over, so a hidden file is not imported even when it ends in `.md`;
- a **symbolic link is passed over** — a link pointing at a markdown file is not followed and not imported;
- a **folder import reads only the top level** of the folder you pick: markdown files inside a **sub**folder are not picked up, and a link inside the folder is passed over.

## The file limit, and the two halves of what happens when you cross it

**There is a limit on how many files one import may bring in, and a selection that crosses it imports nothing at all.** The limit is the app's own constant `MAX_IMPORT_FILES` (the import's file cap), which both the folder read and the combined selection are checked against.

What happens when you cross it has two halves, and they are **not** the same half:

- **The check itself is loud, and it never trims your selection.** The app's own import step refuses the whole selection and reports the refusal explicitly, naming the cap; it never imports the first part of a long list and quietly drops the rest.
- **None of that reaches you.** The refusal is reported on a channel the app's window **does not render** — no subscriber exists for the import outcome anywhere in the window's own code. **You get no confirmation, no cap warning and no "unsupported file" message.** Nothing appears: no pop-up, no strip, no line of text.

**The rule to work by, since the app will not tell you:** if your selection crosses the cap, or if it contains nothing importable, **nothing is imported** — no error, no explanation, and no new documents. The app's check is loud on the inside and unrendered on the outside; do not read the absence of a message as success. There is also **no import confirmation when it works**: the only visible evidence that an import landed is **the documents appearing in the `Documents` pane**.

Two further consequences worth knowing:

- **A failed import is not the same as an empty store.** Importing nothing does not create a store, does not reset anything, and does not remove what is already there.
- **One bad entry poisons the whole selection.** If a folder you picked, or the combined selection you made, cannot be brought in as a whole, **none of it is imported** — not the good files and not the rest. A partial import is not something this app does. `[live-unverified]` — that the dialog opens, that the picker enforces the filter, and that no message ever appears in the window are behaviours of the assembled app; what the source pins is the filter, the file-name rules, the cap and its refusal, and the absence of any subscriber for the import outcome (searched: the import-result channel and its payload type occur in the window's own code nowhere — the channel is defined once and broadcast once, in the app's main process, and subscribed to by no window-side module). The live pass never ran an import at all, so no half of this behaviour gained a live reading.

## The stores you can see

The app can hold several **stores** — separate document collections, each with its own file and its own name. Where you can see them is the **`Settings`** pane, which the app shows inside its settings modal, in a section headed **`RAG stores`**. That section is a **read-only list**: it is there to tell you what the app is working with, and it holds **no controls** — nothing in it can be clicked to change anything. **The live pass reached this list and read it as this page describes it** — the section heading, a line per store, and the `status:` field on each line — and that reading is recorded on the listing row in the evidence table below. `⟨GATE-6 LIVE FIX 2026-09-28⟩`

Each store is one line, and the line is a **written form with substitutions** rather than a fixed string: the store's own name, default flag, file name, corpus root and status are filled into this shape when the line is built:

> `<name> — default: <yes|no> — persistence: <file name> — corpus: <root folder> — status: <status>`

Read the substituted parts as:

- the store's **name**;
- whether it is the **default** store — the one imports are addressed to;
- the **file** that holds it;
- its **corpus root** — the folder the store is configured to import from — or the literal `(project root)` when the store configures no root of its own;
- its **status** — the value the app substituted there, one of the values in the table below (the table's rows are a closed set read from the app's own status type, which names its derivation site).

| `status:` value | What it means |
| --- | --- |
| `loaded` | The store's file was read and the store is in use. |
| `failed-corrupt` | The store's file was there and could not be read as a store, so this store did not load. |
| `failed-missing` | The store's file was not there, so this store did not load. **This is what a store reads on a first boot, before any store file exists** — it is the fresh-install state, not an error and not a fault: there is simply no file yet. The data chapter (chapter 05) explains the file that will appear, and what to do when a store reads `failed-corrupt` instead. |

**What the list does when there is nothing to show:** if the list could not be read, the section shows the single line **`(stores unavailable)`**; if it was read and is empty, it shows **`(no stores)`**.

**When the list updates:** it is read once when the app starts, and read again after a store change lands, so a name, a default flag or a status value that changed shows up on the refreshed list. If a refresh fails, the app keeps the last list it had — it does not blank the section or stop working. `[live-unverified]` — the section as it paints inside the settings modal is an assembled-app observable; what the source pins is the line's exact shape, the two empty lines, the status values the app substitutes there — `loaded`, `failed-corrupt` and `failed-missing`, the closed set the table above lists and reads from the app's own status type — and the refresh points. The live pass read the painted list once, at a moment when the store had loaded; what it did **not** drive is the refresh points and the two empty lines, so those remain source-only. **⟨RECONCILED 2026-09-28⟩** the superseded figure stays visible: this sentence formerly printed "the **three** status values", a count of an external enumeration, which §5.3(4) bans — no enumeration but the sanctioned pane census prints a number here; the values are named instead, and the closed set is cited where it is derived (`RagStoreLoadStatus`) and listed in the table above.

One limit of this list, stated so you do not hunt for what is not there: **you cannot change anything from it.** The controls that add, rename, remove or re-default a store are a **separate** section of that same settings screen, and they belong to the operator's half of this guide rather than to this page.

## What this page does not tell you

- The store controls themselves — see the operator chapter, which owns them.
- Where the store files live on disk, what to copy to keep your work, and what to do about a store whose status reads `failed-corrupt` or `failed-missing` — see the data and recovery chapter.
- The failure strings of the app, in one ordered list — see the troubleshooting chapter.
- What the app deliberately does not do — see the known-limits chapter.

## Evidence table

| claim id | artifact path | symbol/label (verbatim) | status | live evidence |
| --- | --- | --- | --- | --- |
| C04-001 | `src/main/app-menu.ts` | `buildMenuTemplate` — `{ label: 'File', submenu: [ { label: 'Import…', click: … } ] }` | source-verified | n/a |
| C04-002 | `src/main/app-menu.ts` | `buildMenuTemplate` — `...(platform === 'darwin' ? [] : [ { label: 'Import folder…', click: … } ])`; the comment "(win/linux get a SEPARATE `Import folder…` item … darwin emits exactly ONE `Import…`)" | source-verified | n/a |
| C04-003 | `src/main/app-menu.ts` | `IMPORT_DIALOG_FILTERS = [{ name: 'Markdown', extensions: ['md', 'markdown'] }]` | source-verified | n/a |
| C04-004 | `src/main/import-directory.ts` | `buildImportDialogOptions` — darwin ⇒ `{ properties: ['openFile', 'multiSelections', 'openDirectory'], filters }`; all other platforms ⇒ `{ properties: ['openFile', 'multiSelections'], filters }` | source-verified | n/a |
| C04-005 | `src/main/main.ts` | `openImportFolderDialog` — `properties: ['openDirectory']` (the `Import folder…` item's own dialog) | source-verified | n/a |
| C04-006 | `src/main/import-directory.ts` | `isMarkdownFile` — `lower.endsWith('.md') \|\| lower.endsWith('.markdown')` (case-insensitive) | source-verified | n/a |
| C04-007 | `src/main/import-directory.ts` | `isDotEntry` — `name.startsWith('.')`; `expandImportDirectory` skips a dot-entry before the markdown test | source-verified | n/a |
| C04-008 | `src/main/import-directory.ts` | `expandImportDirectory` — "NO symlink follow (rule 4)": `if (est.isSymbolicLink()) continue`; only `est.isFile()` entries are pushed | source-verified | n/a |
| C04-009 | `src/main/import-directory.ts` | `expandImportDirectory` — "The Q17 directory → `.md` expansion (top-level, NON-RECURSIVE)"; `readdirSync(dir)` is not walked into subdirectories | source-verified | n/a |
| C04-010 | `src/main/import-directory.ts` | `MAX_IMPORT_FILES = 512` — "The pinned sane file-count cap … enforced per `expandImportDirectory` directory read AND re-enforced on the aggregate in `resolveImportSelection`. FAIL-LOUD, never a silent truncate" | source-verified | n/a |
| C04-011 | `src/main/import-directory.ts` | `resolveImportSelection` — `if (sorted.length > cap) return { ok: false, reason: 'cap-exceeded', cap }`; `if (sorted.length === 0) return { ok: false, reason: 'no-markdown-files' }` | source-verified | n/a |
| C04-012 | `src/main/import-directory.ts` | `resolveImportSelection` — "Rule 7 (whole-poison): a non-string/`''` element is NEVER dropped per-element — its presence poisons the entire selection"; the directory arm — "The directory's cap-exceeded POISONS the WHOLE resolution — FAIL-LOUD" | source-verified | n/a |
| C04-013 | `src/main/main.ts` | `runImportSelection` — `if (!resolution.ok) { … broadcastImportResult({ ok: false, reason: 'no-markdown-files' }) … 'cap-exceeded' … } return` ("FAIL-LOUD: no import at all — never a silently-truncated import") | source-verified | n/a |
| C04-014 | `src/main/main.ts` | `broadcastImportResult` — `backend.broadcast(IPC_IMPORT_RESULT, payload)`, the ONLY sender ("Broadcast the import result payload exactly once (§2.5)") | source-verified | n/a |
| C04-015 | `src/main/preload.ts` | the `ipcRenderer.on` subscription set — `IPC_INVOKE`, `IPC_PANE_VISIBILITY`, `IPC_RAG_STORE_CHANGED`, `IPC_TEMPLATE_CHANGED`, `IPC_OPERATOR_SETTINGS_CHANGED`; **`IPC_IMPORT_RESULT` is not among them** | source-verified | n/a |
| C04-016 | `src/shared/types.ts` | `IPC_IMPORT_RESULT = 'provident:import-result'` and `ImportResultPayload` (the four-outcome union) — **cited in no `src/renderer/**` file** (searched: the symbol and the payload type across `src/renderer/**`; the only occurrences are `src/main/main.ts:7`, `:184-186` and `src/shared/types.ts:862-874`) | source-verified | n/a |
| C04-017 | `src/renderer/pane-graph.ts` | `docNavContent` — the `Documents` pane's own empty state `content: '(no documents)'`, the surface on which a landed import becomes visible | source-verified | n/a |
| C04-018 | `package.json` | `"start": "bash scripts/start-app.sh --mode=gnosis"`; `scripts/start-app.sh` launched with `npx electron . "${SANDBOX}" "${SHM}" …`, defaults `SANDBOX="--no-sandbox"`, `SHM="--disable-dev-shm-usage"` — the Linux host this page was written against | source-verified | n/a |
| C04-019 | `src/renderer/sidebar-panes.ts` | `settingsContent` — the read-only listing `{ type: 'div', props: { id: 'operator-rag-stores' }, children: [{ type: 'h3', content: 'RAG stores' }, ...storeRows] }` | source-verified | n/a |
| C04-020 | `src/renderer/sidebar-panes.ts` | `settingsContent` — store row `content: '<name> — default: <yes\|no> — persistence: <persistenceFile> — corpus: <corpusRoot ?? '(project root)'> — status: <status>'` | source-verified | n/a |
| C04-021 | `src/renderer/sidebar-panes.ts` | `settingsContent` — `listing == null` ⇒ `{ type: 'p', content: '(stores unavailable)' }`; `listing.stores.length === 0` ⇒ `{ type: 'p', content: '(no stores)' }` | source-verified | n/a |
| C04-022 | `src/shared/types.ts` | `RagStoreLoadStatus = 'loaded' \| 'failed-corrupt' \| 'failed-missing'`; `RagStoreListingEntry { name, default, persistenceFile, corpusRoot, status }` | source-verified | n/a |
| C04-023 | `src/main/mcp-server.ts` | `handleRagStoreListingIpc` — `VALID = {'loaded','failed-corrupt','failed-missing'}`; an out-of-union `statusOf` answer throws `'rag-store-listing: unknown store status "<v>" for store "<name>"'` (fail-loud) | source-verified | n/a |
| C04-024 | `src/renderer/sidebar-panes.ts` | `lastStoreListing = await this.bridge.rag.stores()` at boot — "A bridge error does NOT abort the boot … (keep null → the '(stores unavailable)' placeholder)"; `refreshRegistryManage()` re-fetches after a manage op and "keep[s] the last-known listing (never a crash)" on a failed re-fetch | source-verified | n/a |
| C04-025 | `src/renderer/sidebar-panes.ts` | `buildOperatorManageSection` — the registry-mutation controls (`'Add store'`, `'Rename'`, `'Remove'`, `'Set default'`, `'Rename default'`, the `Confirm`/`Cancel` strip; the default row's own content form `<name> (default)`) are **authored only there**, in the operator `Settings` pane; the listing section carries `NO handlers on any node — read-only, no switcher` | source-verified | n/a |
| C04-026 | `src/main/main.ts` | `openImportDialog` / `openImportFolderDialog` — `dialog.showOpenDialog(mainWindow, options)` and `handleDialogResult(result)`; a cancel/empty selection is a no-op (`importSelectionFromDialog` → `null`, zero broadcast) | live-unverified | not driven (`C04-026`) |
| C04-027 | `src/main/main.ts` | `handleDialogResult` → `runImportSelection` → the import running against the default store and the store change that follows a successful import (`IPC_RAG_STORE_CHANGED`, the documents appearing) | live-unverified | not driven (`C04-027`) |
| C04-028 | `src/renderer/sidebar-panes.ts` | `settingsContent` — the `RAG stores` section as it paints inside the settings modal, with the `status:` values rendered on the store lines | live-unverified | PASS (`C04-028`) |

**Claim census:** total claims **28**; `live-unverified` **3** (`C04-026`, `C04-027`, `C04-028`).

**Live evidence, by column value:** `PASS` **1** (`C04-028` — the one live row the battery's ledger records for this page: the `RAG stores` section as it painted, with the `default:` flag, the persistence file, the corpus root and the `status:` value) · `FAIL` **0** · `not driven` **2** (`C04-026`/`C04-027` — the two rows the ledger records as not driven, because the file and folder choosers are operating-system-owned dialogs the battery could neither see nor drive) · `n/a` **25** (the remaining rows: source readings of the import path and of the listing's own state — a filter literal, a file-name rule, a cap constant, a searched absence, a type declaration — with **no live surface of their own**, plus the rows whose reading is recorded once, on `C04-028`). The four counts reconcile with the table's 28 rows: 1 + 0 + 2 + 25 = 28. **⟨AMENDED 2026-09-28 — gate-5 bookkeeping rulings⟩** the cells carry the closed value only (`R-1`): the observation that the section heading, the `default:` flag, the persistence file, the corpus root and the `status:` value were seen painted lives here, not inside `C04-028`'s cell, and every row the ledger carries no verdict for reads `n/a` (`R-2`/`R-3`). The live reading is **additive**: the rows it touches keep their own `status`, and the reading retires no row.

**The convention, stated once for this page.** A `FAIL` cell would name a finding id that exists in the gate-6 report; a single finding may annotate several dependent rows. **This page carries no `FAIL` cell**, because the battery recorded no divergence against any of its rows: its two attempted readings here are the two `not driven` cells (`C04-026`, `C04-027`), each naming its live row id, and its one driven reading is the single `PASS` cell (`C04-028`). No cell carries prose.

**Declared certifying gate:** **Gate 5** — the blind-greens gate. This chapter carries `live-unverified` rows, so the contract's "only if zero" proviso means it may not declare gate 4. The `live evidence` column does not alter this: a live reading is per-row evidence added alongside a row's status, and there is **no app-green or live-green claim for this page**.

## Evidence footer

Sources cited, by source-map id and path: `S-1` (`src/main/app-menu.ts`, `src/main/main.ts`, `src/renderer/sidebar-panes.ts`, `src/shared/types.ts`) · `S-2` (`package.json`, `scripts/start-app.sh` — the launch path and the Linux host this page was written against) · `S-9` (`src/main/rag-store-registry.ts`, `src/main/rag-store-directory.ts` and the boot outcome chain behind the listing's `status:` field) · `S-14` (**the unrendered-success seam** — `IPC_IMPORT_RESULT`, `src/shared/types.ts:862` with the payload union at `:864`, broadcast once from `src/main/main.ts:183-186` (`broadcastImportResult`) and subscribed to by nothing under `src/renderer/**`: this page cites `S-14` for the *absence* of a renderer subscriber, per the absence discipline, and renders no success outcome) · `S-13` (the registry-mutation seams, named only as the pointer target — the controls themselves are the operator chapter's) — plus this repository's `docs/specs/ag-ug-1-user-guide-set.md` (the contract this page is authored against).

**The `live evidence` column, and its closed value set.** Every row carries one of exactly four values, in the closed form of §5.2(3a): `PASS (<row id>)` · `FAIL (<finding id>)` · `not driven (<row id>)` · `n/a`. `n/a` means the row's subject has **no live surface at all** (a launch script's own bytes, a type declaration's closed union, a label literal, a searched absence). `not driven (<row id>)` is reserved for a row whose live surface exists but which the battery's run did not reach — here the two operating-system dialogs (`C04-026`, `C04-027`). A `PASS` is **additive**: it never changes a row's `status` and never retires another row. A `FAIL` would be a live **finding** recorded against the rows whose reading depends on the thing that failed; this page carries none. The live readings here come from the gate-6 battery's record for the pinned HEAD (`7df7571da78e8ae500b350c540a013a0e94e18dc`), not from a run made while authoring this page.

**Absence claims, and the seam that was searched for each (per the contract's sourcing rule).** (1) *No import confirmation, cap warning or unsupported-file message reaches the window* — searched seam `S-14`: the channel `IPC_IMPORT_RESULT` and its payload type, across `src/renderer/**`; the channel is subscribed to nowhere (the window-side subscription set in `src/main/preload.ts` names five other main→window channels and not this one). (2) *No renderer surface lists the import outcome* — the same search; the payload union's four outcomes (`ok: true`, `import-failed`, `cap-exceeded`, `no-markdown-files`) are rendered by nothing under `src/renderer/**`.

**Applied in this pass, and what each changed.** (i) `F-12` — the two Track-B pointer lines in "What this page does not tell you" are collapsed into **one**; this chapter now carries at most one pointer to the operator chapter's controls. (ii) live `not driven` — `C04-026` and `C04-027` are marked `not driven`, with the reader told in one sentence that the file/folder chooser is the operating system's own dialog. (iii) live `C04-028` — the listing row `C04-028` carries the live reading of the painted `RAG stores` line (heading, `default:` flag, persistence file, corpus root, `status:` value) and the single `PASS` cell in the column. (iv) The fresh-store reading is corrected: `failed-missing` is what a store reads on a first boot before any file exists — the fresh-install state, **not an error and not a non-event** — and the row now cross-references chapter 05 instead of leaving the condition unexplained. (v) The store line is labelled a **written form with substitutions** rather than presented as a byte-exact rendered string `⟨F-11 discipline⟩`. **⟨RECONCILED 2026-09-28⟩** two bookkeeping items on this page are closed and the superseded figures stay visible: (vi) the live-evidence tally above is re-read from this page's own cells after this pass and is unchanged — **1 PASS · 0 FAIL · 2 not driven · 25 `n/a` over 28 rows**, the page's `live-unverified` census is unchanged at **3**, and its marker set is 1:1 (three rows, three claim-site markers, no marker inside a table cell); (vii) the prose count this pass removed — "the **three** status values" in the listing section — is replaced by the values named (`loaded`, `failed-corrupt`, `failed-missing`) with their derivation site `RagStoreLoadStatus` cited, per §5.3(4)/`AC-35`, and the superseded wording stays visible in that section's own note.

Internal identifiers that may not appear in the user-facing prose above and appear only here: `AG-UG-1` · `DOC-LAYER` · `AC-1`…`AC-54` · `S-1`…`S-17` (`S-8` struck, cited nowhere) · `W-1`…`W-8` (`W-5` owned by this page; `W-4` by `03`, `W-6`/`W-7` by `05`/`10`) · `X-1`…`X-10` (`X-1` the store-control scope, `X-4` the two-phase destructive ops, `X-10` the import outcome's missing half) · `F-03` (platform-conditional labels) · `F-12` (the single-pointer rule) · `P-8` · the §-numbering of `docs/specs/ag-ug-1-user-guide-set.md`.
