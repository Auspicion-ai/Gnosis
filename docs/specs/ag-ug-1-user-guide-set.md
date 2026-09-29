# `AG-UG-1` — unit spec: the Astrographer shell **END-USER GUIDE SET** (DOC-LAYER)

- **Status:** **SPEC (GATE-2) — the spec-gate reviewer loop HAS RUN (2026-09-28) and returned
  `DELEGABLE-WITH-FIXES` (12 findings: 3 must-fix, 9 a-big).** **All twelve findings are applied in
  this file**, each recorded inline at its own clause with an `⟨AMENDED 2026-09-28 by the gate-2
  reviewer loop, finding N⟩` annotation wherever a superseded figure or citation stays visible
  (findings 1, 2, 6, 7, 8, 10, 11, 12 keep their before-text). **⟨AMENDED 2026-09-28 — gate-4/gate-6
  fixes, finding 6 (the status-line half)⟩ the paragraph above is the *pre-gate-4* record and stays
  visible as such. In force: **the gate-4 adversarial audit RAN (2026-09-28) and returned `FAIL`**
  (blocking `F-1`/`F-2`; checked-but-failing `AC-10`, `AC-11`, `AC-31`, `AC-35`, `AC-36`, `AC-38`,
  `AC-40`; `AC-12` UNVERIFIED) with 13 page fixes and **four `SPEC-REMAND`s — `F-10`, `F-14`, `F-15`,
  `F-16` — all four applied in this file** (§5.2 amendments, §5.9's widened source map, §5.10's
  re-scoped and new checks, §7 `X-3`/`X-11`); record `docs/specs/ag-ug-1-adversarial-gate-report.md`.
  **The gate-6 LIVE battery RAN (2026-09-28) and was not parked**: 24 PASS / 5 FAIL / 14 not-drivable
  over the 43 `live-unverified` rows, recorded at `docs/specs/ag-ug-1-live-report-2026-09-28.md` and
  specified at §5.12; its PASSes are **ADDITIVE** and five rows **FAILED**. **This spec now stands
  amended** (gate 4's four remands, the fifth evidence-table column, the live layer at §5.12, and the
  eight new §7 `X-11`…`X-18` rows). **This file is the contract the eleven pages are authored to and
  were audited against; it authorises no further page.** The acceptance-check namespace was
  **extended by two checks and renumbered** to absorb them: `AC-41` (finding 4, the chapter-08
  `Ready`/`P-8` citation) and `AC-42` (finding 8, the `View → Panes` vs settings-modal pane
  visibility) are gate-4 checks, and the former gate-5 checks `AC-41`…`AC-48` are **renumbered
  `AC-43`…`AC-50`** with every citation of them repointed (§5.10's range statement, §5.3(1), §5.7(5));
  no other `AC-` id moved. **This spec is now in force for the chapter authors under the AGENTS.md
  gate-2 rule; it is not yet consumed — no chapter exists, and gate 4 has not run.** ⟨AMENDED
  2026-09-28 — gate-4/gate-6 fixes, finding 6 (the status-line half): the superseded clause stays
  visible and is corrected. Each of its four readings is now wrong in fact: (i) the spec **was
  consumed** — the eleven pages (`README.md` + the ten chapters) are staged at `docs/user-guide/`;
  (ii) **gate 4 has run** (`FAIL`, above); (iii) **gate 6 has run live** (24 PASS / 5 FAIL / 14
  not-drivable, §5.12); (iv) the namespace **did** move again — four gate-6 checks, `AC-51`…`AC-54`,
  are appended by this amendment (§5.10). In force: **this spec stands amended, the gate-4 remands
  and the gate-6 live layer are discharged in it, and the remaining page fixes are the pages'
  (not this file's) work.**⟩ **No code, no
  test, no script, no config, and no guide page below this file is authorised by it.** The deliverable
  this spec specifies is a **set of ten Markdown guide pages plus an index**, staged at
  `docs/user-guide/` in this workspace.
- **Unit:** `AG-UG-1` — the Astrographer shell end-user guide set.
- **Inputs (all read in full this pass):**
  `docs/specs/ag-ug-1-user-guide-proposal.md` (v1 + `AMENDMENT A` + the **binding**
  `AMENDMENT B`) · `docs/specs/ag-ug-1-user-guide-set-review.md` (gate-1 verdict
  `APPROVE-WITH-CONDITIONS`, §§3/8/9/10 binding) · `docs/specs/ag-ug-1-architecture-review.md`
  (gate-1 step 3, binding) · `docs/specs/ag-ug-1-adoption-dossier.md` (8 rows, all `defined`) ·
  `docs/specs/ag-ug-1-validity.md` (`F-01`…`F-25`) · `docs/specs/ag-ug-1-critique.md`
  (`C-1`…`C-19`) · `AGENTS.md` (this repo).
- **Source of truth for content:** the **read-only** Astrographer tree
  (`/media/ryanr/Shared Files/Projects/Astrographer`), pinned at branch
  `post-division-rebuild` @ `7df7571da78e8ae500b350c540a013a0e94e18dc`, commit date
  `2026-09-28T21:47:05-05:00`; plus this repo's `docs/specs/engine-transport-auth-spec.md`,
  `docs/specs/engine-wire-contract.md` and `docs/defects.md` (`P-8`).
- **Date:** 2026-09-28. **Author-role:** spec_writer (gate 2).
- **Gate map (`AGENTS.md`):** item 1 proposal gate (gate 1, passed) → **item 2 spec gate (this
  file)** → **no red/green** (item 3 EXEMPT) → item 4 adversarial (gate 4) → item 5
  blind-greens + live-scenario + doc-review (gates 5/6/7/8) → item 6 trio **as an exemption**
  (gate 9, as a **regression reading only**; no Rust source is touched) → tracker/DONE row →
  item 11 PBT **exempt**. Gate 10 = the ledger/DONE-row discipline
  (`docs/specs/ag-ug-1-user-guide-set-review.md` §10). **⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes,
  finding 6⟩ gate status in force: gate 4 RAN (2026-09-28) → `FAIL` → its four `SPEC-REMAND`s and the
  page-fix list are discharged here and by the page pass; gate 6 RAN LIVE (2026-09-28) → 24 PASS /
  5 FAIL / 14 not-drivable over the 43 `live-unverified` rows (§5.12), its PASSes additive; gates
  5/7/8 and the trio-as-exemption remain as mapped. The map itself does not move. This clause's full statement is **§5.3(8)'s own dated amendment**, which is its home; it is left here, marked, rather than deleted.⟩
- **LAYER DECLARATION (this file, and every artifact this spec governs):** **DOC-LAYER,
  `source-verified` only.** This spec verifies **documented behaviour against source** and asserts
  **nothing** about the assembled, rendered app beyond what a source reading establishes, and
  **nothing** about the engine beyond its own specs. **Nothing was run.** No `npm`/`vitest`/Electron
  boot, no `cargo test`/`clippy`/`build`, no script, no battery. **Nothing here is app-green,
  envelope-green, store-green, engine-green or live-green.** The app's live layer is recorded
  `PRECONDITION-FAILED` (`/dev/shm` denial → `SIGTRAP`); the guide set's claims are therefore
  `source-verified`, and where a claim rests on an unexercised live surface it is marked
  `[live-unverified]` inline and counted in its chapter's claim census. **⟨AMENDED 2026-09-28 —
  gate-4/gate-6 fixes, finding 6: the superseded live-layer clause stays visible above and is
  PARTLY superseded in fact.** In force, in three parts. **(i) The live layer is no longer
  hypothetical and no longer `PRECONDITION-FAILED` for the whole set:** the gate-6 battery **launched
  and drove the app live** in this session (2026-09-28) — the launch command is recorded, the engine
  under test was this repository's prebuilt `target/debug/gnosis-server`, and the drivers were the
  app's own MCP JSON-RPC endpoint plus the Chromium DevTools Protocol. Its layer is
  **`assembled renderer + live app/engine`, never the envelope** (§5.12). **(ii) Its reading is
  24 PASS / 5 FAIL / 14 not-drivable over the 43 `live-unverified` rows**, and §5.12 is the
  specification of that layer. **(iii) The standing statements do not weaken:** nothing in this set
  is a **whole-set app-green** claim, **five live rows FAILED** (§7 `X-12`…`X-18` name each), the
  `source-verified` rows are **not retired** by any live PASS, and **this file still asserts nothing
  app-green, envelope-green, store-green, engine-green or live-green.** The `PRECONDITION-FAILED`
  reading stays visible as the *pre-gate-6* record.**

---

## 1. What the proposal asks

Author a **capped, honest set of end-user guide documents** for the **shell side of the rebuilt
Astrographer app**: what a person at the app actually sees, clicks, types and gets back **today,
from the shipped source** — plus an explicit record of what the app does **not** yet do. The
gate-1 verdict approved this **as reshaped**; `AMENDMENT B` and the step-3 reshape list are
**binding on this spec and on every chapter**.

**Scope (shell side only, as implemented):** launching the app on this machine; window chrome, the
nine registered panes, the native menu, tabs/main-focus and the settings modal; documents and
whole-page editing with commit-on-blur; markdown import (including its cap and its silence) and the
store registry; where the data lives on disk and what recovery looks like; search/retrieval and the
Links pane; the Gnosis engine panes, the four states and six flags; a keyed troubleshooting
reference and a known-limits list; and a **separate operator track** (settings, security groups,
the MCP loopback token, modules, the MCP endpoint and its parity table).

**Out of scope:** engine internals and the Gnosis wire contract (only what a shell user sees); the
vendored foundation's own `docs/guide/` (upstream, `../Provident-Electron`); the PD-UI rebuild
program's mechanism adoption (it changes no user-visible behaviour); the Astrographer repo's
internal process docs; packaging/distribution (none exists).

## 2. Feasibility verdict

**FEASIBLE AS RESHAPED — with four recorded corrections the reshape did not carry.**

The unit is a documentation deliverable with no runtime surface, no test obligation and no code
delta, so it is delegable and finite. Its evidence base is inspectable in this session, and the
pivotal gate-1 claims were re-verified in source during this pass (§5.9 records each with its file
and symbol). The residual risk is entirely **honesty risk**: every page describes a build that is
not packaged and whose live layer is parked, so the page-level evidence discipline (§5.2, §5.3) is
the whole safety mechanism.

**Four divergences between the reviews and the source were found this pass, and this spec follows
the source (§7 records each).** Two change a chapter's ownership, one changes a count, and one
changes a verb:

1. **The store-registry controls are *operator*-scoped, not Track-A** — they render inside the
   `Settings` pane's modal-only section (§7 `X-1`).
2. **The engine panes need the `gnosis` security group**, so "the Track-A chapters never depend on
   Track B" holds only in the reference form §5.4(4) pins (§7 `X-2`).
3. **`ALL_TOOLS` carries `54` static tools, and `module.disable` / `module.enable` exist only in
   `TOOL_GROUPS`** — the 54 is right, the tool-group set is larger than the tool census (§7 `X-3`).
   ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, finding 5 (`F-16`): the superseded figure stays
   visible and **is wrong**: `54` is not the `ALL_TOOLS` reading. In force, the static list is
   **longer than `54`**, and the derivation site is the chapter-10 parity table (its row count
   **is** the reading) — see §7 `X-3` for the corrected figure, its derivation sites and the rule
   that no page prints a tool count in prose. The second half of the sentence is unchanged and
   still holds: `module.disable` / `module.enable` exist only in `TOOL_GROUPS`.⟩
4. **"One-click `Remove` / `Set default`" is wrong as a control description** — every destructive
   registry op is two-phase (`confirmationRequired`), and only `Add store` is one-click (§7 `X-4`).

## 3. Gaps + costs-benefits

- **Gap — no page may be run-verified.** The live layer is parked, so all chapter claims are
  `source-verified`. **Cost:** per-chapter evidence tables + claim censuses + inline markers, and a
  blind gate that can only attest claim ids. **Benefit:** the set is auditable without an app.
- **Gap — the app is unpackaged.** Chapter 01 can offer no installer path. **Cost:** the reader
  must be told "someone launched this for you" plus a shell-command box. **Benefit:** no invented
  packaging flow (a `R-2` violation).
- **Gap — the census has no second authority.** Counts (`54` tools, `9` panes, `512` cap) can go
  stale silently. **Cost:** prose counts of external enumerations are banned (§5.3(4)); every count
  cites its derivation site. **Benefit:** a stale count becomes a review finding, not a reader surprise.
  ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, finding 5 (`F-16`): the superseded `54` tool figure
  stays visible in this cost sentence and is superseded — the parity table's row count is the
  reading (§7 `X-3`), the two other counts (`9` panes, `512` cap) are untouched, and the ban this
  sentence states is **strengthened**: no page prints a tool count in prose at all.⟩
- **Gap — the destination tree is unwritable from this session.** The set lands as a **staging**
  deliverable. **Cost:** the handoff row of §5.11. **Benefit:** the README pin makes a stale copy
  detectable in the app's own tree.
- **Gap — the foundation's 16-file `docs/guide/` will sit beside this set** with near-identical
  vocabulary and no stated boundary. **Cost:** a one-line authority boundary on every page.
  **Benefit:** no reader-misaddressing, no second authoritative copy.

## 4. Design decisions this spec pins (these become this repo's `docs/decisions.md` rows)

Each is stated as a decision, with its source of record. The DONE row must cite them by id.

- **`DECIDED: AG-UG-1-DOC-LAYER-SCOPE`** — the set is a **DOC-LAYER**, `source-verified`-only,
  staged deliverable; it documents the **assembled Astrographer shell as launched on this machine**
  and **never** the foundation's `docs/guide/`; it asserts nothing app-green or live-green.
- **`DECIDED: AG-UG-1-TWO-TRACK-PARTITION`** — one set, two tracks: Track A `01`…`08` (reader: the
  person at the app) and Track B `09` (reader: the operator), operator chapter **last**; the
  partition is drawn at the app's own `PaneScope = 'app-graph' | 'operator'`
  (`src/renderer/pane-registry.ts:12`), and a Track-A chapter **may name** a Track-B control while
  the operator chapter keeps the authoritative description (§5.4(4)).
- **`DECIDED: AG-UG-1-SINGLE-AUTHORITATIVE-COPY`** — failure strings live in the troubleshooting
  chapter **only**; the known-limits list lives in the known-limits chapter **only**; every other
  chapter carries at most a one-line `Limits` pointer (§5.1(4)).
- **`DECIDED: AG-UG-1-EVIDENCE-TABLE-AND-CLAIM-CENSUS`** — every chapter carries an evidence table
  with the closed status set `{source-verified, live-unverified}`, one declared certifying gate, a
  claim census, and **no prose counts of external enumerations** (§5.2, §5.3, `R-9` replaced per
  `AMENDMENT B` item 2).
- **`DECIDED: AG-UG-1-STAGING-PIN-AND-DRIFT`** — the README is the pin: repo/branch/exact
  SHA/commit date/covered path set/page inventory/destination; the drift check is a recorded
  **manual** procedure and a HEAD mismatch makes the set **stale and untrusted** (§5.8).
- **`DECIDED: AG-UG-1-DATA-AND-RECOVERY-CLAUSE`** — a chapter of the set owes the data-location,
  backup, "in-memory" and recovery material (`C-9`, `F-16`); it is its **own** chapter, not a
  section folded into another (§5.6).
- **`DECIDED: AG-UG-1-CHAPTER-02-CENSUS-ONLY`** — chapter 02 owns the pane **census only** (nine
  titles, exact spelling, scope-annotated, `orderPaneCatalog` order); pane **semantics** live with
  each subject's chapter; there is exactly one pane census in the set.
- **`DECIDED: AG-UG-1-EXEMPTIONS-RECORDED`** — the three exemptions (TDD, PBT/register, trio) are
  recorded **verbatim** in §5.11 and in the DONE row; an exemption is **never silent**.
- **`DECIDED: AG-UG-1-DESTINATION-AND-HANDOFF`** — the destination is
  `<astrographer>/docs/user-guide/`; the landing owes the copy, the `docs/FORKER.md`
  **ships-table** entry, the blind+live re-runs in the app's own repository, and the machine drift
  check (§5.11).
- **`DECIDED: AG-UG-1-SOURCE-OVERRIDES-REVIEW`** — where a review's clause contradicts the
  Astrographer source, **the source wins**, the contradiction is recorded (§7), and no clause is
  silently adopted from either side.

---

## 5. The exhaustive contract

Section numbers are stable references for the chapter authors, the gate-4 adversarial reviewer and
the gate-5 blind reviewer. **Every clause is checkable.** A clause is addressed by `§5.x(y)`.

**Status vocabulary used in this contract:** `MUST` = a gate-4/gate-5 finding if absent. `MAY` =
permitted, never required. **Closed sets are closed**: the only two claim statuses are
`source-verified` and `live-unverified` (§5.2(4)); the only two Track labels are `A` and `B`
(§5.4(1)); the only two evidence-table artifact kinds are the pinned source tree and the Gnosis
specs/defects (§5.2(3)).

### 5.1 The deliverable set

**(1) The set is the index plus exactly ten chapter files.** No eleventh page is authored in this unit. **⟨SUPERVISOR RULING, 2026-09-28:⟩** the step-3 figure “cap = 9” was the reshaped arithmetic *before* both splits were applied — splitting the corpus chapter into `04`/`05` **and** the troubleshooting/limits chapter into `08`/`09` takes the reviewed eight to **ten** (the arithmetic is recorded at §7 `X-5`). **The cap is index + 10**; the admission test below is unchanged in substance and now guards an **eleventh** page.

| # | Filename (`docs/user-guide/…`) | Track | Reader | Content spine |
| --- | --- | --- | --- | --- |
| 0 | `README.md` | **`A+B` (exempt)** | both | What the set is; **the two tracks and their readers**; the authority boundary; **the pin** (repo/branch/SHA/date/covered paths/page inventory/destination); the layer declaration; how to read the limits; the drift rule |
| 1 | `01-getting-started.md` | A | the person at the app | What the app is; **how it is launched on this machine — the unpackaged reality**; the "someone already launched it" path + the "if you are the one launching it" box; first run and the empty-store landing; window chrome, the nameplate and the title the OS shows; the five-minute tour |
| 2 | `02-window-layout-panes-and-tabs.md` | A | the person at the app | Zones; resize gutters; collapse/minimise; drag-to-zone; **the pane census only** (nine titles, exact, scope-annotated, `orderPaneCatalog` order); `View → Panes`; the tab strip and main-focus; the settings modal (open/close, `Esc`, scrim) |
| 3 | `03-documents-and-editing.md` | A | the person at the app | The `Documents` pane and its tree; the stage; whole-page editing; **commit-on-blur (no close guard)**; the HTML ⇄ Markdown representation toggle; Undo/Redo/History; shared-node `Fork` / `Mutate all`; what a failed commit shows |
| 4 | `04-import-and-store-registry.md` | A | the person at the app | `File → Import…` / `File → Import folder…` and their per-OS difference; the accepted file types; the **512-file cap** and the fail-loud-in-main / unrendered-in-UI split; the batch-poisoning rule; the store listing a user can see (names, default flag, the raw `status:` field); **one-line pointer** to the operator chapter for the store-management controls ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 12 — the superseded figure stays visible: this spine named the import outcome without a derivation site for its *missing success* half. The half is now sourced from `S-14` (`IPC_IMPORT_RESULT` broadcast with **no renderer subscriber**, §5.9), recorded as the contradiction §7 `X-10`, and the page cites that row rather than asserting the absence (§5.9(3)) **and resolves its other spine elements to `S-9` (the store listing / registry chain) and `S-13` (the registry-mutation seams)**.⟩ |
| 5 | `05-your-data-on-disk.md` | A | the person at the app | Where the data lives (the Electron `userData` directory and the `provident-*.json` file set); what to back up and when; what "in-memory" means here; recovery after each failure mode (misspelled/corrupt store file, corrupt registry, invalid registry) |
| 6 | `06-search-and-retrieval.md` | A | the person at the app | The `Search` pane; each advanced-search field one by one; result rows; `Open in a tab`; the `Links` pane and hover preview; graph-mode retrieval |
| 7 | `07-gnosis-engine-and-its-panes.md` | A | the person at the app | **Day one:** why the engine panes look unusable and the exact string that explains it; how the shell reaches the engine (the three-step base-URL chain); the four states and the six flags read as **independent axes**; the stale-snapshot caveat; the four engine panes; `Create document` / `Create wiki` / `Publish` / `Unpublish` / `Archive` / `Delete`; the 409 conflict surface |
| 8 | `08-troubleshooting-reference.md` | A | the person at the app | **The single authoritative copy of failure strings** — ≤ 40 entries, each keyed by an exact quoted user-visible string, each with cause + remedy; a separate console-only diagnostics sub-list; the entry census |
| 9 | `09-known-limits.md` | A/B | both | **The single authoritative limits list** — what the app deliberately does not do, what is parked, what is not packaged, the title/nameplate mismatch, the missing import outcome (**sourced from `S-14` and recorded at §7 `X-10`, per finding 12**), the MCP-tool/GUI-control asymmetry |
| 10 | `10-operator-guide-settings-security-and-mcp.md` | **B** | the operator / agent-supervising human | The settings modal's panels (`Security & agent permissions`, `Debug / agent visibility`, `Modules / extensions`); **the MCP loopback token**; the permission groups (**citing the derivation site** `ToolGroup`, `src/main/security.ts` — never printed as a bare count; see the per-enumeration rule below) and the journal cap; the module list + runner + quarantine (**derivation sites named in the spine**: `src/main/module-store.ts` `createModuleStore`/`status()` → `src/main/main.ts` `IPC_MODULE_GET`/`IPC_MODULE_SET_DISABLED` → `src/renderer/secure-panels.ts` `#module-pane`/`#module-runner`, router `src/renderer/extensions.ts` `CapabilityRouter`); **the store-management controls** (`Add store` / `Rename` / `Remove` / `Set default` / `Rename default` + the confirm strip); the MCP endpoint (**the endpoint seam named in the spine**: `ProvidentMcpServer` http transport, `src/main/mcp-server.ts` port `3787` + `127.0.0.1` listen + the `401` gate, transports resolved by `transportFromArgs`, `src/main/main.ts`) and the GUI↔MCP parity table and its carve-outs ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, findings 6 and 7 — the superseded figure stays visible: this cell formerly printed “the **nine** permission groups” (against §5.3(4)/`AC-35`) and named the module list/runner/quarantine and the MCP endpoint with no derivation site. It now cites `ToolGroup` and names both spines; the per-enumeration rule §5.1(1a) states the law.⟩ |
| 10a | `10-operator-guide-settings-security-and-mcp.md` (spine element, per `10`) | **B** | the operator / agent-supervising human | **The settings-modal mount** ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 11⟩: the modal frame and its two re-parented mounts — `#settings-modal` / `#settings-modal-scrim` / `#settings-modal-body` (`src/renderer/index.html:297-299`) and `installSettingsModal`'s re-parenting of the existing `#panes` + `#operator-panes` mounts into `#settings-modal-body` (`src/renderer/modal-state.ts:218-224`, which is the pinned answer to the `F-10`–`F-12` question *which mount hosts the modal*) |
| 10b | `02-window-layout-panes-and-tabs.md` (spine element, per `2`) | A | the person at the app | **Pane toggling vs operator-scoped visibility** ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 8⟩: the `View → Panes` submenu lists **all nine** registered panes (`orderPaneCatalog`, `src/main/app-menu.ts:67`/`:132`) and its items toggle pane visibility, but the **two `operator`-scoped panes are visible only inside the settings modal** — their mount `#operator-panes` is re-parented into `#settings-modal-body` at install (`src/renderer/modal-state.ts:221-224`), so toggling them on shows nothing until the modal is opened |

**(1a) The per-enumeration rule — which numbers may be printed, and where.** ⟨ADDED 2026-09-28 by the gate-2 reviewer loop, finding 6 — this clause resolves the contradiction between row 10's superseded “the nine permission groups” and the §5.3(4) count ban by ruling **per enumeration**, which is what the count ban left unstated.⟩ **Rule:** an enumeration may print a number **only** if the printed number is *this set's own sanctioned census*, and every other enumeration **cites its derivation site by file + symbol with no number in prose**. This is the exhaustive list; anything not on it is not numbered in prose:

| Enumeration | Numbered in prose? | The derivation site the page cites (and the owning page) |
| --- | --- | --- |
| the **panes** | **YES — the one sanctioned enumeration** (`nine`) | the registration sites of §5.9 `S-10` + `orderPaneCatalog` (`src/main/app-menu.ts:67`); census owned by `02` only (`AC-7`) |
| the **permission groups** | **NO** — cite only | `ToolGroup` (`src/main/security.ts:3`, the nine-member union; the renderer's `GROUPS` list in `src/renderer/secure-panels.ts` is the rendering site). Owned by `10` |
| the **journal cap** | **NO** — cite only | the `Max journal entries` control + its persisted value in `provident-security.json` (`src/renderer/secure-panels.ts:222`). Owned by `10` |
| the **MCP tools** | **NO** — cite only | `ProvidentMcpServer.ALL_TOOLS` joined to `TOOL_GROUPS` (`src/main/mcp-server.ts`, `src/main/security.ts`). Parity table owned by `10` (`AC-27`, `AC-45`) |
| the **engine states and flags** | **NO** — name them, do not count them | the Gnosis specs of §5.9 `S-7`. Owned by `07` (`AC-21`) |
| the **import file cap** | **NO** — cite only | `MAX_IMPORT_FILES` (`src/main/import-directory.ts:14`). Owned by `04` (`AC-17`) |
| the **modules / quarantine set** | **NO** — cite only | `createModuleStore`'s `status()` (`src/main/module-store.ts`) over `IPC_MODULE_GET` (`src/main/main.ts:480-494`). Owned by `10` |

A printed number for any row that says **NO** is an `AC-35` finding. ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 6 — the superseded figure stays visible: `§5.1(1)` row 10 formerly read “the **nine** permission groups and the journal cap”, i.e. it printed the permission-group count while §5.3(4)/`AC-35` ban it and §5.3(4) names the nine-pane census as the sole sanctioned enumeration. The re-worded cell above cites `ToolGroup` instead, and this clause states the per-enumeration law so no further enumeration is left to guesswork.⟩

**(2) Row-numbering caveat, binding on the authors.** The filenames above are the ones the reviewed
proposal's file list and the reshape demand. The **ordinal prefixes** in `AMENDMENT B` item 1
(`04`/`05` split, the troubleshooting/limits split) are applied above as `04`…`10`; the proposal's
own numbered content spine (`docs/specs/ag-ug-1-user-guide-proposal.md` §4 / `AMENDMENT A` `A-2`)
enumerates nine rows while calling the set "8 guides" and orders rows 4/5 (search before stores)
against its own filenames. **This spec's table is the single naming authority; the discrepancy is
recorded at §7 `X-5`.**

**(3) The two-track rule.** Track A pages (`01`…`09`) assume **no** command line and **no** repo
jargon. The operator chapter (`10`) is **last** in the set and in the README's listing. The README names
each track's reader on its **first screen**.

**(4) The authoritative-copy rule.** **One authoritative copy per subject:**
- failure strings → the troubleshooting reference chapter (`08`) **only**;
- the limits list → the known-limits chapter (`09`) **only**;
- the pane census → `02` **only**;
- the store-management controls → `10` **only**;
- engine state/flag semantics → `07` **only**.
- **the raw `status:` store-listing line → `04` only** (the spine's assignment, §5.1(1) row 4): the
  *controls* and the consequences a reader meets when the app cannot read a registry are `10`'s
  (`W-3`, `W-7`); the *listing line a user sees* is `04`'s. ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes,
  `F-14`: this split was the spine's from the start and `AC-10` contradicted it; the check now
  matches this clause.⟩

Every other page carries **at most a one-line pointer** (a sentence naming the owning page). A
second full copy of any of the above is a gate-4 finding.

**(4a) The split criterion the adversarial pass must apply, chapter by chapter — the architect's
binding criterion.** ⟨ADDED 2026-09-28 by the gate-2 reviewer loop, finding 3 — this criterion previously sat inside §5.1(4)'s own prose and the citation “(the architect's binding criterion)” in that clause pointed at the clause itself. It is now its own labelled clause, and every citation of it resolves here.⟩ *If a Track-A chapter acquires a dependency on any Track-B **control** to complete a Track-A task, or if a Track-A chapter must **define** a term that appears in no Track-A chapter (security groups, transports, the parity table) — then the operator material leaves the unit as its own deliverable.* **Naming** a Track-B control and pointing at it is permitted (§5.4(4)); **re-authoring** its description is not. The criterion is applied by `AC-13`; §5.4(4) is the reference form in which it is satisfied. ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 3 — the superseded figure stays visible: §5.1(4) formerly ended with the split criterion and the back-reference “(the architect's binding criterion)”, which resolved to §5.1(4) itself. The criterion text is unchanged; only its home and its citation target moved.⟩

**(5) The chapter cap and the admission test for an eleventh page — recorded VERBATIM.**
> **An eleventh page must pass ALL THREE or open its own unit:** (i) a distinct reader; (ii) a
> distinct source-of-truth set; (iii) no duplication of another chapter's authoritative copy.

**(6) The set carries no page the reader cannot reach.** A page that documents a control the app
does not render is a `R-2` violation; a page that *omits* a control the app renders is a label-truth
finding (`R-1`).

### 5.2 The required per-chapter skeleton

Every chapter file (and the README, in the index form of (7)) MUST carry these blocks **in this
order**.

**(1) Front matter (a bullet list, before any prose).** Exactly these fields:
- **Title** — the page's human title.
- **Authority boundary** — the one-line boundary, verbatim:
  *"End-user guide for the assembled **Astrographer** app (as launched on this machine). Not
  `docs/guide/` — the Provident-Electron foundation's own guide, which documents the vendored
  mechanisms' contracts, not this app's behaviour."*
- **Track** — `A` or `B` (closed set) for a chapter; the **README** carries `A+B` expressly and is
  **outside `AC-4`'s scope** ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 10 — the superseded figure stays visible: `§5.1(1)` row 0's Track cell was `—`, i.e. no value at all, while `AC-4` said “every page" carries the label and §5.2(1) makes Track a required field. The README is an index serving both readers, so its value is stated positively as `A+B` and `AC-4` is scoped to the chapters.⟩
- **Reader** — one sentence naming the reader (the README's two reader names for `A`/`B`).
- **Source HEAD pin** — repo, branch, exact SHA `7df7571da78e8ae500b350c540a013a0e94e18dc`, commit
  date `2026-09-28T21:47:05-05:00`.
- **Verification preamble** — one line answering all four questions: **what was verified, against
  what source, at which HEAD and date, and what was NOT verified.** No chapter may imply it was run.
- **Layer** — `DOC-LAYER; source-verified only`.

**(2) The body** — the page's content, obeying §5.3 and §5.4.

**(3) The evidence table** — a table whose header row is exactly
`| claim id | artifact path | symbol/label (verbatim) | status | live evidence |`. Every claim the page makes appears
as one row. `artifact path` is a path in the pinned Astrographer tree, or the Gnosis specs/defects
this repo owns. `symbol/label (verbatim)` carries the **byte-exact** symbol name, control label,
menu item or rendered string — **quoted from source, not paraphrased**. ⟨AMENDED 2026-09-28 —
gate-4/gate-6 fixes, finding 1 — the superseded figure stays visible: this clause formerly demanded
the **four**-column header `| claim id | artifact path | symbol/label (verbatim) | status |`, so a
chapter could not carry the live battery's reading without failing the header. The header is now
**five** columns and §5.2(3a) is the fifth column's clause; `AC-36` is the check. The README's own
evidence table may carry the fourth column only (it is an index; see §5.2(7)).⟩

**(3a) The fifth column — `live evidence`, and the ADDITIVE rule.** ⟨ADDED 2026-09-28 by the
gate-4/gate-6 fix pass, finding 1 — the gate-6 live battery's reading had no home in the evidence
table, so no chapter could record a live PASS or a live FAIL without minting a new status.⟩
**Mandate:** every **chapter's** evidence table carries the column, and every row's cell carries a
value from the **closed set**:

| `live evidence` value | Meaning |
| --- | --- |
| `PASS (live row id)` | the gate-6 battery **drove this row's observable** and it held; the id is the battery's own row id (`C<page>-<nnn>`) as recorded in `docs/specs/ag-ug-1-live-report-2026-09-28.md` |
| `FAIL (live finding id)` | the battery drove the observable and it **diverged**; the id is the battery's finding id (`F-n`) or, where the report files no finding, its row id |
| `not driven` | the observable rests on a live surface the battery could not reach (a native OS dialog, a missing fixture, an unreachable engine state) |
| `n/a` | the row's observable is a source-reading that no run could add to (a label literal, a constant, a file name) |

**The ADDITIVE rule (binding, and it is the whole point of the column):** a live **PASS** is
**ADDITIVE** — it **never** changes a row's `status` cell, **never** retires another row, **never**
promotes a `live-unverified` row to `source-verified`, and **never** makes the set app-green. The
`status` column's closed set is untouched (§5.2(4), §5.3, `AC-37`), the claim census counts the
`status` column only (§5.2(4)), and `AC-52` is the check. A live **FAIL** means the page text is
**corrected** (or, where the divergence is app-side, a finding is filed app-side and the page states
the divergence honestly) and the row is annotated **inline** at the corrected claim with the literal
marker `⟨GATE-6 LIVE FIX 2026-09-28⟩`; `AC-53` is the check, and the app-side divergences are
registered as §7 `X-12`…`X-18`.

**(3a-amendment) ⟨AMENDED 2026-09-28 — gate-5 bookkeeping rulings⟩ (`R-1`…`R-5`).** ⟨ADDED by the
final bookkeeping-fix pass, after the gate-5 blind-greens run returned **82 PASS / 14 FAIL** with
contradictions `K-1`…`K-15` (`docs/specs/ag-ug-1-greens.md`). The five rulings below are the
supervisor's, adopted verbatim in substance; the pages are made to conform to them, and they are the
binding reading of §5.2(3a) from this date forward. **They add no claim and re-argue no finding.**

- **`R-1` — the cell form.** The `live evidence` cell contains the closed value **only**:
  `PASS (<row id>)` · `FAIL (<finding id>)` · `not driven (<row id>)` · `n/a`. **No sentence, no
  observation and no reason lives inside the cell**; a reason, an observation or a citation that
  explains a cell belongs in the page's own note line or in its evidence footer, where it may be read
  as prose. This is the strict reading of §5.3(8)'s first bullet ("no cell carries a fifth value, a
  bare `PASS`/`FAIL`, a status word, or an empty cell") and of `AC-51`'s "a free-text sentence …
  FAILS": the value is closed, the explanation is free.
- **`R-2` — the value semantics.** `n/a` = the row has **no live surface at all** (a pure source or
  census-arithmetic reading — a label literal, a constant, a declaration, a searched absence, a
  contract clause, a page-census line). `not driven (<row id>)` = **a live surface exists but the
  battery did not exercise it**; its reason is recorded once in the page (note line or footer), never
  in the cell. A row the battery drove to a **divergence** is `FAIL`, never `not driven`; a row it
  drove and that held is `PASS`. `not driven` is never promoted to `PASS` by omission (§5.3(8)).
- **`R-3` — the authoritative attribution.** The **row-level ledger appended to
  `docs/specs/ag-ug-1-live-report-2026-09-28.md` is the single authority** for which row got which
  verdict. Where a page, the report's coverage table or this contract disagrees with that ledger,
  **the ledger wins**; where the ledger is silent about a row, the cell is `n/a`. A page may not mint
  a verdict for a row the ledger does not carry, and may not keep a verdict the ledger places
  elsewhere. `FAIL` cells remain per **finding**: one finding may annotate several dependent rows
  (§5.3(8)), so a page's `FAIL` cells and the ledger's `FAIL` rows are different measures and both
  are stated where they are printed.
- **`R-4` — markers.** Inline `[live-unverified]` markers and `live-unverified` rows correspond
  **1:1** on every page: exactly one marker per row, at the **first claim site** of that row's
  subject, and a row covering several sentences is marked **once** at that site and its evidence row
  says so. A redundant second marker for an already-marked row is removed; a missing marker is added
  at the first claim site. §5.3(3)'s mandatory-marker list is unchanged, and `AC-40` is the check.
- **`R-5` — the drift record.** The pinned tree has advanced: its HEAD is now
  **`376bbcd2d9388745593bad8a785b60a5836f8767`** (`2026-09-28T22:27:44-05:00`) against this set's pin
  `7df7571da78e8ae500b350c540a013a0e94e18dc` (`2026-09-28T21:47:05-05:00`). The supervisor ran the
  drift check: `git diff --stat <pin>..HEAD` touches **only** `docs/decisions.md`,
  `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`, `scripts/electron-divergence.mjs` and
  `tests/unit-divergence-spawn-contract.test.ts` — **no `src/**`, no `package.json`, no
  `scripts/start-app.sh`** — so the documented surface is **unchanged** and the set stays **valid at
  the pin**, with the landing pass owing a re-verification (§5.8(2), §5.11(3)). Every page's pin
  block and the README's drift rule MUST carry this reading as **the set's own drift check**, with
  its exact scope and that exact path list. A page that states the pin without the drift reading is
  an `AC-5` finding.

**(4) The claim census** — one line: **total claims** and the **`live-unverified` count**. The two
numbers MUST equal the evidence table's row count and its `live-unverified` row count. The **`live
evidence` column is not part of the census arithmetic**: its cells count nothing, a `PASS` changes
no number, and `AC-38` reconciles the `status` column alone.

**(5) The declared certifying gate** — exactly **one** gate, named in a single row. Gate 5 is the
certifying gate for this unit; a chapter MAY instead declare gate 4 (source reading) **only** if it
carries zero `live-unverified` rows, and the declaration must say why. "All chapters verified" is
**forbidden**; an unnamed gate is a finding. **The “only if zero” proviso is checkable, not a
discretion** ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 5 — the superseded figure stays visible: `AC-39` formerly checked only that *exactly one* gate was declared, so a chapter carrying `live-unverified` rows could declare gate 4 and pass. `AC-39` now checks the proviso itself.⟩: a **gate-4 declaration FAILS** whenever that chapter's own claim census (§5.2(4)) shows `live-unverified` > 0 — the declaration, the census line and the evidence table's `status` column must agree row for row, and a gate-4 declaration whose chapter carries even one `live-unverified` row is a finding under `AC-39`, not a judgement call.

**(6) The evidence footer** — the sources cited (by `S-` id and path), cross-references to the
owning pages of any pointer, and the internal ids that may not appear in prose.

**(6a) The `live evidence` column certifies nothing.** ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix
pass, finding 1.⟩ No `live evidence` value makes a chapter verifiable by a gate other than the one it
declared: a chapter whose census shows `live-unverified` > 0 still declares **gate 5**, even where the
live column carries `PASS` cells, because a live PASS is **additive** (§5.2(3a)) and the gate-6 live
battery is a **layer statement** (§5.12), not an attestation. The declared-gate proviso of §5.2(5)
is read against the `status` column alone; `AC-39` is unchanged by this clause.

**(7) The README's index form.** The README carries the same front matter, then the two tracks with
their readers, then the page inventory (page count; per-page claim totals; the set's total
`live-unverified` count), then the drift rule of §5.8. **Its evidence table is the index form**: the
four columns of §5.2(3), plus — **where the README records a live reading — the fifth column of
§5.2(3a)**; either form is compliant, and the mandatory `live evidence` column binds the
**chapters** (`AC-36`). **The README additionally carries the gate-6 live layer statement of §5.12 in
one line**, with its verdict counts and the additive rule, because the README is the set's index and
§5.12(1) gives the set one home for that statement. ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass,
finding 1.⟩

### 5.3 The claim discipline

**(1) Claim ids.** `C<page>-<nnn>`, where `<page>` is the page's two-digit ordinal (`00` for the
README) and `<nnn>` is a three-digit sequence starting at `001`. Ids are **stable**: a claim that
leaves a page leaves its id retired, never reused, and the retirement is visible in the census
arithmetic. A claim id is what gate 5 attests (§5.10 `AC-44`). ⟨AMENDED 2026-09-28 by the gate-2
reviewer loop, finding 2 — the superseded citation stays visible: this clause formerly cited `AC-41`,
which is the *old* attestation check; two gate-4 checks were inserted ahead of the gate-5 block
(finding 4 → `AC-41`, finding 8 → `AC-42`), so the gate-5 attestation-form check is now `AC-44`.⟩

**(2) A claim's observable determines its status.** If the observable is established by reading the
pinned source — a label literal, a menu item, a constant, a persisted file name, a state name, a
control's presence — the status is `source-verified`. If the observable can only be established by
the **assembled, rendered** app (a layout, a hover popup painting, a modal's visual stacking, a
disabled-looking pane, an OS dialog's behaviour) **or** by the **live engine** (a real `Ready` read,
a real SSE stream, a real 409), the status is `live-unverified`. **A claim resting on both is
`live-unverified`.**

**(3) The inline marker rule.** A claim whose status is `live-unverified` MUST carry the literal
marker `[live-unverified]` **inline at the claim's site** in the body. The marker is **mandatory**
in: chapter 01 (launch, first-run rendering), chapter 02 (zone layout, gutters, collapse, drag,
**the settings modal's open/close/`Esc`-key/scrim behaviour**, the modal's visual behaviour),
chapter 03 (the blur commit's end-to-end effect, the representation
toggle's rendering), chapter 06 (hover preview, result-row interaction), chapter 07 (any real
engine read — `Ready`, a stream, a 409 round trip), and the README's page inventory (the totals
themselves). Inline markers **never** replace the evidence table: every `live-unverified` inline
marker has exactly one `live-unverified` row. ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop,
finding 9 — the superseded figure stays visible: this mandatory list formerly named chapter 02's
“the modal's visual behaviour” only, which omitted the settings modal's **open/close/`Esc`/scrim**
behaviour. That behaviour is an assembled-renderer observable (`installSettingsModal` re-parents the
mounts, mirrors `is-open`/`is-closed`, binds `Escape` and the scrim click —
`src/renderer/modal-state.ts:196-224`) and so cannot be established from source alone: every such
claim must carry the marker, and `AC-40` (unchanged id) remains the check. The chapter-02 marker list, chapter 02's spine row
(`§5.1(1)` row `2`, which already carries “the settings modal (open/close, `Esc`, scrim)”), and the
modal-mount spine element (`§5.1(1)` row `10a`) are consistent by this amendment.⟩

**(4) The count ban and the derivation-site citation rule.** **No absolute count of an external
enumeration appears in prose** — not the number of MCP tools, not the number of panes, not the
number of permission groups, not the number of engine flags. Where a count is needed, the page
cites the **derivation site** instead: *"the tool set the server can register is
`ProvidentMcpServer.ALL_TOOLS` (`src/main/mcp-server.ts`)"*, and if a number is ever printed it is
printed **as the derivation site's own reading with the site named in the same sentence**. The
`512` import cap and the `9`-pane census are **not** exceptions to the ban's purpose: their chapters
cite `MAX_IMPORT_FILES` (`src/main/import-directory.ts:14`) and the registration sites (§5.1(1)
table) as the derivation sites, and chapter 02's census is the sanctioned enumeration. **Which
enumeration may print a number at all is ruled per enumeration, exhaustively, at §5.1(1a)** — that
clause is the law this rule enforces, and today only the **pane** enumeration may print a number
(`nine`, chapter 02's census); every other enumeration named above cites its derivation site and
prints nothing. ⟨ADDED 2026-09-28 by the gate-2 reviewer loop, finding 6 — the superseded figure
stays visible: this clause previously left it unstated *which* enumerations may print a number, which
is how `§5.1(1)` row 10 came to print “the nine permission groups” against this ban. §5.1(1a) now
rules it per enumeration; `AC-35` is the check.⟩

**(5) The label-quoting rule.** Every control label, pane title, menu item, empty-state string,
placeholder, button label and failure string is **byte-exact from source**, attributed to the file
that renders it, and set in code span. A page that renames, simplifies, capitalises differently or
translates a label is a gate-4 finding. Where the same concept has two spellings in the app (the
nameplate vs the window title, §7 `X-6`), **both** are quoted and neither is normalised.

**(6) The per-OS statement rule.** Where behaviour differs by OS, the page states **which OS the
page was written against** and **what differs**. **Label truth admits platform-conditional labels**
(`F-03`): where the app renders a different label or a different menu item on a different OS, the
page quotes **both** and says which OS each belongs to — a page that quotes only one and presents it
as universal is a finding. Minimum coverage: the `File → Import…` item (all platforms) vs
`File → Import folder…` (**win/linux only**), and the import dialog's selectable kinds (darwin's
combined file+directory picker vs the others' multi-file picker).

**(7) The internal-id rule (`R-7`).** Repo jargon — `unit`, `gate`, `RCA`, `PD-UI`, `§`, ticket ids,
file paths as prose — does **not** appear in user-facing prose. Internal ids, paths and section
numbers appear only in the front matter, the evidence table and the evidence footer. Cited source
paths in a body sentence are permitted **only** in the `if you are the one launching it` box and in
the data-location chapter, and only where the reader genuinely needs the path.

**(8) The live-evidence discipline — how the battery's reading is recorded, and what it may not do.**
⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 1.⟩ The gate-6 live battery
(`docs/specs/ag-ug-1-live-report-2026-09-28.md`) is **evidence**, not a status:

- **every** `live evidence` cell carries a value from the closed set of §5.2(3a) — `PASS (live row
  id)` · `FAIL (live finding id)` · `not driven` · `n/a` — and no cell carries a fifth value, a
  bare `PASS`/`FAIL`, a status word, or an empty cell;
- a live **PASS** is recorded in that column **and nowhere else**: it does not touch the `status`
  cell, does not retire a row, does not change any census number, and does not license the words
  *verified live*, *app-green* or *confirmed working* anywhere in a page's prose;
- a live **FAIL** is recorded **and acted on**: the page text is corrected (or the divergence is
  filed **app-side** where the defect is the app's) and the affected row carries the inline marker
  `⟨GATE-6 LIVE FIX 2026-09-28⟩` at the corrected claim;
- `not driven` is **never** silently passed, and it **never** becomes `PASS` by omission: a row the
  battery could not reach keeps `not driven` and its `[live-unverified]` marker (§5.3(3));
- **no page prints a live verdict as a set-wide claim.** A page says *this row* held or diverged; it
  never says the set, the app or the guide is live-green. `AC-51`…`AC-53` are the checks and §5.12
  is the layer.

**⟨AMENDED 2026-09-28 — gate-5 bookkeeping rulings⟩** (`R-1`…`R-5`, stated in full at §5.2(3a-amendment);
this paragraph is their §5.3(8) home and is the clause a page cites). Adopted after the gate-5
blind-greens run (`docs/specs/ag-ug-1-greens.md`, 82 PASS / 14 FAIL, `K-1`…`K-15`):

1. **The cell carries the closed value only** (`R-1`) — `PASS (<row id>)` · `FAIL (<finding id>)` ·
   `not driven (<row id>)` · `n/a`. Reasons, observations and citations go in the page's note line or
   its evidence footer, never inside the cell.
2. **The value means what `R-2` says** — `n/a` for a row with **no live surface at all** (pure source
   or census arithmetic); `not driven (<row id>)` for a row whose live surface exists but which the
   battery did not exercise, with the reason recorded once on the page.
3. **The row-level ledger appended to `docs/specs/ag-ug-1-live-report-2026-09-28.md` is the single
   authority** for which row got which verdict (`R-3`). Where a page, the report's coverage table or
   this contract disagrees with the ledger, **the ledger wins**; where the ledger is silent, the cell
   is `n/a`.
4. **Inline `[live-unverified]` markers and `live-unverified` rows correspond 1:1** on every page
   (`R-4`): one marker per row, at the row's **first claim site**; a row covering several sentences is
   marked once and its evidence row says so.
5. **The drift record is carried on every page** (`R-5`): the tree's HEAD is now
   `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`) against the pin
   `7df7571da78e8ae500b350c540a013a0e94e18dc`; the drift check
   `git diff --stat <pin>..HEAD` touches **only** `docs/decisions.md`, `docs/defects.md`,
   `docs/next-steps.md`, `docs/pending.md`, `scripts/electron-divergence.mjs` and
   `tests/unit-divergence-spawn-contract.test.ts` — **no `src/**`, no `package.json`, no
   `scripts/start-app.sh`** — so the documented surface is unchanged, the set stays **valid at the
   pin**, and the landing pass owes a re-verification.

**⟨AMENDED 2026-09-28 — gate-7 proofread pass: the ledger's arithmetic and the pages' cells, stated once, here.⟩** The bookkeeping rulings above bind the pages' cells to the ledger (`R-3`), and one count they left unreconciled is recorded here rather than smoothed: the pages carry **fifteen** `not driven (<row id>)` cells (`C02-048`, `C03-034`…`C03-037`, `C04-026` and `C04-027`, `C05-025`…`C05-038` and `C05-041`, `C06-026`, `C06-037`, `C07-024`, `C07-033`, `C07-037`, `C07-047`, `C10-086`), of which the appended ledger's NOT-DRIVABLE list **names fourteen** (`C02-047` and `C05-041` are the two the coverage table's `24 + 5 + 14 = 43` arithmetic does not count, and `C04-027` is the one cell the list's prose does not name) — so the README's set-wide not-driven figure is the **cells'** sum, **15**, and its per-page column for `05` is **15 not driven / 27 n/a**; the ledger's own 43/14/11 arithmetic stays as the record states it, because a page may not re-mint a verdict the ledger does not carry. **The one row where the page cell and the ledger's arithmetic disagree is `C05-041`** (the listing's own read-only-ness): page `05` reads it `not driven` — a rendered listing the battery did not exercise — while the ledger's coverage arithmetic counts **fourteen** not-drivable rows for that page (the fourteen it names) and the ledger's own eleven-row no-verdict note would class it among the rows it does not carry. It is left as the page states it, and the ruling is the supervisor's; no later pass may settle it by re-minting.

**⟨AMENDED 2026-09-28 — gate-8 documentation review: the gate-7 amendment's `15` / `29` arithmetic is superseded in fact and stays visible, and the residual gate-5 item is restated.⟩** The paragraph immediately above is the **pre-gate-8** record and its central figures are **wrong at these bytes**. In force, re-read from page `05`'s own evidence table: **page `05` carries exactly `1` `not driven` cell — `C05-041` — and `41` `n/a`**, so the span the paragraph prints as not-driven (`C05-025`…`C05-038`) reads **`n/a`** in the table (registry-write internals, settings-store fallbacks and file-name derivations: plain source readings with no live surface, `R-2`). The README's set-wide not-driven figure is therefore **not** `15`; it is the sum of the pages' own cells, **16** (`README` 2 · `02` 2 · `03` 4 · `04` 2 · `05` 1 · `06` 2 · `07` 4 · `10` 1), and the set's live column reads **30 PASS · 9 FAIL · 16 not driven · 418 `n/a`** over **473** rows — the claim census is untouched at **473 / 54**, no `status` cell moved, and no page's cell was re-minted by this pass. **The pages' columns are the authority for this tally** (`AC-38` reads the `status` column for the census and the `live evidence` column for the live tally, and the tally must equal the cells); the ledger's own arithmetic (**25 PASS · 8 FAIL · 18 NOT-DRIVABLE · 3 `n/a` = 54** verdict rows) is unchanged and is a different measure, as §5.3(8) states. **The residual gate-5 item, with its owner:** `AC-51` stays **FAIL** on **three** cells, not one — `C05-041` (`not driven` on a `source-verified` row, page `05`), and `C07-046` and `C08-006` (`PASS` on `source-verified` rows, pages `07` and `08`) — whose owner is the **ledger's owner** first (the ledger carries no verdict for `C07-046` or `C08-006`, so under `R-3` the pages may not keep those verdicts) and the **page authors** second. The two compliant resolutions are those §5.10 `AC-51` and `docs/specs/ag-ug-1-greens.md` §3 already name; nothing here softens the check into a pass.

**⟨DEFECTS-REVIEW FIX 2026-09-28, findings 2 and 3 — the set-wide tally re-derived from the pages' own cells, and the `AC-51` residual restated as two cells.⟩** The gate-8 amendment above stays visible with its figures; two of its readings are superseded in fact and are corrected here, cell by cell, from the eleven pages' own fifth columns as they now stand.

- **The set-wide tally (finding 2).** The reading in force is **26 PASS · 9 FAIL · 20 not driven · 418 `n/a` = 473** claim cells, with the per-page addends `README` 0/0/2/25 · `01` 6/1/0/23 · `02` 4/1/2/41 · `03` 2/4/4/28 · `04` 1/0/2/25 · `05` 2/0/1/41 · `06` 2/0/2/43 · `07` 1/0/4/44 · `08` 1/1/2/35 · `09` 1/0/0/35 · `10` 6/2/1/78. The PASS addends sum to 6+4+2+1+2+2+1+1+1+6 = **26**, the FAIL addends to 1+1+4+0+0+0+0+1+0+2 = **9**, the not-driven addends to 2+0+2+4+2+1+2+4+2+0+1 = **20**, and the `n/a` addends to 25+23+41+28+25+41+43+44+35+35+78 = **418**, so **26 + 9 + 20 + 418 = 473** = the claims column, and the three sums agree with the cells. **The superseded set figures stay visible:** **30 PASS · 9 FAIL · 16 not driven · 418 `n/a`** (the gate-8 reading — its addend lists omitted the index's own `0`, `2` and `25` terms and its printed addends summed to **26 / 9 / 18 / 395**, which did not equal its stated totals), `26 / 9 / 17 / 421` (the gate-7 pass) and `23 / 9 / 15 / 403` (before it). Re-read per row class, the **54 `live-unverified`** rows carry **25 PASS · 9 FAIL · 19 not driven · 1 `n/a`** (= 54), and the **419 `source-verified`** rows carry **1 PASS** (`C07-046`) · **0 FAIL** · **1 not driven** (`C05-041`) · **417 `n/a`** (419 + 54 = 473); page `01`'s `C01-026` reads **`live-unverified`**, so the appendix's "`source-verified`" attribution of that row is superseded in fact as well (it changes no ledger total). The claim census is untouched at **473 / 54**, no `status` cell moved, and the ledger's own arithmetic (**25 PASS · 8 FAIL · 18 NOT-DRIVABLE · 3 `n/a` = 54** verdict rows) is unchanged and remains a different measure.
- **The `AC-51` residual (finding 3) — two cells, not three.** `C08-006` is **not** in the residual: page `08`'s cell reads **`n/a`** and the ledger's own `n/a` verdict class carries `C08-006`, so page and ledger agree on it. `C05-044` is not in it either: page `05`'s cell reads **`n/a`** and the ledger places it at `n/a` under `K-10`. The residual is therefore **two** cells, each with the reading that justifies it: **`C05-041`** (page `05`) — its cell reads `not driven (<row id>)` on a `source-verified` row whose observable is a plain source reading (the store listing's own read-only-ness), so `AC-51` clause 3 / `R-2` require `n/a`; the ledger's NOT-DRIVABLE list now names it, so the residual is the clause-3 class rather than an attribution dispute; and **`C07-046`** (page `07`) — its cell reads `PASS (<row id>)` on a `source-verified` row and the ledger's verdict rows carry **no** verdict for it, so under `R-3` the page may not keep it and it too must read `n/a`. `AC-51` therefore stays **FAIL on 2 cells**, not 3; owner: the ledger's owner first, then the page authors, exactly as the gate-8 amendment states. **The superseded three-cell membership (`C05-041`, `C07-046`, `C08-006`) stays visible in the gate-8 amendment above and in the gate-6/gate-8 records, marked rather than rewritten.**

**The two counts this section keeps distinct, so neither is read as the other.** A page's `live
evidence` column counts **rows**; the ledger counts the battery's verdict **per row**; and a `FAIL`
cell counts a **finding annotating a dependent row**. §5.12(3)'s aggregate (`24 PASS / 5 FAIL / 14
not-drivable`) is the coverage table's reading of the battery's run for the pinned HEAD, and it is
**not** a licence to move a page's cells: `R-3` binds the cells to the ledger's lists, and where the
two differ the page states both and prefers the ledger.

### 5.4 The reader-and-register rules

**(1) The two tracks, and the label.** `Track A` = `01`…`09`; `Track B` = the operator chapter (`10`),
**last**. The label is `A` or `B` (closed set) for every **chapter**; the README is the one page
outside that closed set and carries `A+B` — a single index page with two readers, not a third track
(§5.2(1), §5.1(1) row 0; the README is exempt from `AC-4`). ⟨AMENDED 2026-09-28 by the gate-2
reviewer loop, finding 10 — the superseded figure stays visible: this clause formerly read “No page is
untracked except the README”, i.e. it left the README's own Track value unstated while `AC-4` demanded
a label on every page. The README's value is now stated expressly as `A+B` and `AC-4`'s scope is
limited to the chapters.⟩

**(2) The no-jargon rule.** Second person, task-oriented, imperative. No command line outside
chapter 01's launch box and the data-location chapter's file paths. No repo internals (§5.3(7)).

**(3) The launch-reality rule for chapter 01.** Chapter 01 MUST state plainly that **the app is not
packaged**: there is no installer, no distributed binary and no package. It MUST give the reader
(a) the **"someone already launched it"** path — the app is already open on this machine, here is
what you are looking at — and (b) a short **"if you are the one launching it"** box stating that the
app is started from a source checkout by whoever set this machine up, naming the build step followed
by the Electron launch, and naming `scripts/start-app.sh` as the wrapper that also carries this
host's sandbox and shared-memory workarounds. It MUST NOT present any of these as a user-facing
feature, and MUST NOT promise a packaging flow.

**(4) The reference rule between tracks.** The two tracks are separated by **reader and by
authority**, not by an absolute prohibition on mentioning a control that happens to live in an
operator-scoped pane. A Track-A page MUST NOT **author** a Track-B control's description (its
labels table, its semantics, its risk list, its remedies) — it names the control and points at the
operator chapter. Where a Track-A task genuinely needs an operator action to complete (the engine
panes' day-one remedy, the store-management controls, the journal cap), the Track-A page states the
**remedy in one sentence and points at the operator chapter** for the control's own description.
This clause resolves §7 `X-2` and is the form in which the architect's split criterion is satisfied.

**(5) The day-one rule.** The engine chapter MUST explain, **on day one**, why the engine panes are
registered and enabled yet read as unusable on a fresh boot: the `gnosis` permission group is
**off by default**, so engine-backed panes render their closed/unavailable states. The chapter MUST
quote the exact day-one string the user sees (§5.3(5)) and MUST say that enabling the group is an
operator action performed in the settings modal, pointing at the operator chapter.

**(6) The first-run landing rule.** The launch chapter and the data chapter MUST describe the
first-run landing state honestly: a fresh boot has no imported documents, the primary
empty-state string is quoted, and the store status a fresh install shows is the **first-run** status
— not an error.

### 5.5 The risk-warning minimum set

Every warning below is **mandatory** in the page that owns the subject, phrased as a warning a
reader can act on, and each states **what the user loses**. A missing warning is a gate-4 finding.

| # | Warning (the fact that must be stated) | Owning page |
| --- | --- | --- |
| `W-1` | Edits commit **on blur** and there is **no close guard**, no save control and no unsaved-changes prompt: **closing the window or the tab can lose an uncommitted edit.** | `03` |
| `W-2` | The engine `Delete` control is **unconfirmed**: one click deletes the selected engine document. | `07` |
| `W-3` | The store-management controls **re-bind the whole UI** (`Set default`, `Rename default`) or **strand data** (`Remove`, `Rename`); each destructive op is two-phase (a confirmation strip) and `Add store` is **not**. The confirmation says what is stranded; the reader must be told the file is **not deleted**. | `10` |
| `W-4` | `Mutate all` on a shared node **rewrites the node for every document that owns it**, not only the one being edited; `Fork` is the per-document alternative. | `03` |
| `W-5` | The import path is **fail-loud in the main process but unrendered in the UI**: no confirmation, no cap warning and no unsupported-file message reaches the user, and **one bad entry poisons the whole selection** (the import does not happen at all). | `04` |
| `W-6` | A **corrupt store file boots empty** — the app looks like a fresh install while the file on disk is left alone; the corrupt load is not rewritten until a write occurs, so **back up before editing**. | `05` |
| `W-7` | A **corrupt registry** boots a fallback single store and **silences store management**: the store-management controls will refuse to act, because they refuse to mutate a registry they cannot read. | `05` (fact) / `10` (control consequence) |
| `W-8` | A registry that is **valid JSON but invalid** aborts the app **before the window opens**: the user sees the app fail to start, not an error screen. | `05` |

**(1)** `W-5` MUST state both halves separately: the **handler** fails loud and never truncates; the
**UI** renders nothing. Calling the cap "silent" as a property of the handler is **wrong** and is a
finding.

**(2)** `W-6`–`W-8` MUST each name the file involved and its directory, so the reader can act
(§5.6).

### 5.6 The data-and-recovery clause (`05-your-data-on-disk.md`)

**(1) Where the data lives.** The page MUST state that all persistent shell state lives in the
**Electron `userData` directory** and MUST enumerate the file set it governs, naming each file and
what it holds. The derivation site is the boot wiring in `src/main/main.ts` plus the per-store file
naming rule; the set is:

| File (under `userData/`) | What it holds |
| --- | --- |
| `provident-rag.json` | the **default** store's nodes/edges/journal, atomically rewritten on each write |
| `provident-rag-<name>.json` | a **non-default** store's persistence file (`<name>` = the registry name; the default keeps the legacy basename) |
| `provident-rag-stores.json` | the **store registry** (the store list, which is default, the persistence file names, the corpus roots) |
| `provident-vector-cache.json` | the vector index cache |
| `provident-operator-settings.json` | operator settings (enabled panes, default document, top-K, representation mode, appearance token, layout, tabs) |
| `provident-security.json` | the manual-UI security settings (the loopback token, the enabled permission groups, the journal cap) |
| `provident-template.json` | the content-window template |
| `provident-modules.json` | the installed-module registry |
| `provident-engine-config.json` | the engine base-URL config seam (a config value, **not** a credential) |

**(2) What to back up.** The page MUST tell the reader **which files to copy to keep their work**
(the store files and the registry) and **which are settings they can lose and re-create** (the
operator-settings, template, module, engine-config files). It MUST say that copying a store file
while the app is running can capture a torn read, and give the practical rule (copy while the app is
closed).

**(3) What "in-memory" means.** The page MUST state what the reader would lose if a file were
unwritable and what the app does **not** keep: the store is **file-backed and rewritten on write**,
so the durable copy is the file; per-boot state that is **not** persisted includes the engine
address resolved from the environment, the query-audit log, and any in-flight session state; the
caller-authority mapping is read once at boot and a change needs a restart.

**(4) What recovery looks like.** For each of the failure modes named in `W-6`/`W-7`/`W-8`, the page
MUST give a remedy in the reader's terms: what to inspect, what to copy aside, what restarting does
and does not repair, and what the app will look like while the condition persists. Where a corrupt
file is left in place and the app boots empty, the page MUST say so explicitly, and MUST say that a
write can replace the file.

**(5) The forbidden promise.** The page MUST NOT promise an in-app repair, restore, undo-trash or
backup control: none exists.

### 5.7 The troubleshooting reference contract (`08-troubleshooting-reference.md`)

**(1) Cap.** The chapter carries **at most 40 entries**. Exactly at the cap is compliant; 41 is a
finding.

**(2) Entry shape.** Each entry is a three-part block:
- **Key** — the **exact user-visible string**, byte-exact and quoted, as the reader sees it.
- **Cause** — what produces it, in the reader's terms.
- **Remedy** — what the reader does next.

**(3) Key provenance.** A key MUST be a string the app renders to the user (a pane state, a warning,
a strip message, a dialog body, a status line, a placeholder, an error). A key drawn only from a
console line, a raw exception, or a source comment is **not** admissible as an entry key.

**(4) The console-only sub-list.** Diagnostics that reach the **terminal / console** and never the
UI live in a **separate sub-list** in the same chapter, clearly labelled as not visible in the app.
An entry whose key is a console line is a finding if it appears in the main list.

**(5) The census rule.** The chapter states, in one line: the **entry count**, the **console-only
count**, and the **cap**. The numbers MUST equal the actual entries. The census is re-checked at the
blind gate (`AC-43`). ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 2 — the superseded
figure stays visible: this clause formerly cited `AC-37`, which checks that every `status` cell is in
the closed set `{source-verified, live-unverified}` and therefore **cannot discharge a census duty**.
The census duty is discharged by `AC-33` at gate 4 (the entry census line matches the entries) and by
`AC-43` at the blind gate (the independent re-derivation, where any mismatch is a FAIL).⟩

**(6) The `Ready` cross-reference.** The entry covering an engine that reads `Ready` while queries
fail MUST cite this repo's `docs/defects.md` `P-8` (the status surface is a boot-time snapshot) as
its cause source, and MUST NOT promise a re-probe. **This duty is spined**: the entry's cause is
sourced from `S-7` (`docs/defects.md` `P-8`), so the chapter's evidence table carries a row whose
`artifact path` resolves to `S-7` and whose `symbol/label (verbatim)` names `P-8`, and the check is
`AC-41`. ⟨ADDED 2026-09-28 by the gate-2 reviewer loop, finding 4 — the superseded figure stays
visible: this duty had no acceptance check at all, so a chapter 08 whose `Ready` entry omitted `P-8`
could pass every `AC` in §5.10. `AC-41` was created for it.⟩

**(7) The single-copy rule.** No other page quotes a failure string as an **entry**. Another page
MAY quote the one string that is its own subject (e.g. chapter 07 quoting the day-one string) with a
pointer to the reference; a second **list** of failures anywhere is a finding.

### 5.8 The README pin + the drift clause

**(1) The pinned fields.** The README MUST pin, in the front matter or the first screen:
- **source repo** — Astrographer;
- **branch** — `post-division-rebuild`;
- **exact SHA** — `7df7571da78e8ae500b350c540a013a0e94e18dc`;
- **commit date** — `2026-09-28T21:47:05-05:00`;
- **covered path set** — the source paths the set's claims were read from (the `S-` map of §5.9,
  named as a path list);
- **page inventory** — the page count, the per-page claim totals, and the set's total
  `live-unverified` count;
- **destination** — `<astrographer>/docs/user-guide/`.

**(2) The drift rule.** The README MUST state: *a copy of this set whose recorded HEAD no longer
matches the app's tree is **stale and untrusted**; it must be re-verified against the source before
it is relied on.* The rule is stated as a rule, not as a warning about a hypothetical.

**(3) The recorded manual drift procedure.** The README MUST record the procedure in these terms:
1. read the app tree's current HEAD and commit date (`git -C <astrographer> rev-parse HEAD`;
   `git -C <astrographer> log -1 --format=%cI`);
2. compare them with the pin above;
3. on a mismatch, re-read the cited symbols in the changed paths and re-derive every affected
   evidence row;
4. on a match, no re-verification is required.

**(4) The machine check is owed to the landing pass.** **No script, manifest or tooling artifact is
in this unit's scope.** The machine drift check belongs to the landing pass in the app's own
repository and is recorded as **owed** (§5.11), never as done.

**(5) The staging statement.** The README MUST state that the set is authored in this repository as
a **staging** deliverable and that its destination is the app's tree (§5.11).

**(6) The layer statement.** The README MUST state the layer declaration verbatim in the sense of
this file's header: DOC-LAYER, `source-verified` only, nothing app-green or live-green.

### 5.9 The source map (`S-1`…`S-17`, as amended)

Each row names the files it governs and the pages that may cite it. **`S-8` is STRUCK** and takes no
citation. Every chapter claim's `artifact path` cell must resolve to a row here (or to a Gnosis
spec/defect named in `S-7`); a claim citing a path outside the map is a finding. **The map is also
what the spine elements of §5.1(1) must resolve to**: ⟨ADDED 2026-09-28 by the gate-2 reviewer loop,
findings 7/8/11/12 — the superseded figure stays visible: four spine elements (the module
list/runner/quarantine, the MCP endpoint + parity table, the panes-vs-modal visibility, and the
settings-modal mount) had no resolvable source row, and the import outcome's *missing success* half
had no derivation site. The rows above and `S-14` below are the answer; `AC-36` is the check.⟩

| # | Source (files it governs) | Pages that may cite it |
| --- | --- | --- |
| `S-1` | Astrographer `src/renderer/**`, `src/renderer/index.html`, `src/main/**` — every label, pane title, button, field, message string, menu item and persisted file name; **also the window title and the nameplate** (`src/renderer/index.html:6`, `:278`), **the settings-modal frame and its re-parented mounts** (`src/renderer/index.html:281-282`, `:296-299`; `src/renderer/modal-state.ts` `installSettingsModal`) ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 11: `src/renderer/modal-state.ts` was absent from the map while `F-10`–`F-12` left “which **mount** hosts the modal” unpinned. It is now governed by `S-1` and pinned by the spine element §5.1(1) row `10a`.⟩ | all |
| `S-2` | `package.json`, `scripts/start-app.sh`, `opencode.json` — launch paths, env vars, the engine binary default, the app's script set (no packager) | `01`, `05`, `10` |
| `S-3` | `docs/specs/ui-overhaul.md` (constraint table C1–C20) — the per-capability contract the UI was built to. **Used for C1–C20 only, NEVER as a count source** | `02`, `03`, `06`, `07`, `09` |
| `S-4` | `docs/specs/user-flow-audit-checklist.md`, `docs/specs/live-user-flow-scenarios.md` — the user-reachable action inventory and its observable outcomes | `01`…`09` (and every page's action inventory; an evidence footer citing `S-4` for that inventory is compliant) |
| `S-5` | `docs/pending.md`, `docs/defects.md`, `docs/decisions.md` — what is PARKED, what is open, what is DECIDED (the limits chapter's basis) | `09`, `10` |
| `S-6` | `tests/**` (filenames + targeted greps) — a **coverage note only**, never a substitute for the source | `08`, evidence footers (an evidence footer on any page may cite `S-6` for that note; no test file is authority for a claim) |
| `S-7` | Gnosis `docs/specs/engine-transport-auth-spec.md`, `docs/specs/engine-wire-contract.md`, `docs/defects.md` — engine state semantics, the readiness probe, the boot-time-snapshot caveat (`P-8`), open engine defects. **`engine-wire-contract.md` is the authority wherever it pins a reading the canonical contract (`S-16`) states differently or not at all** | `07`, `08`, `10`, and `06` (the retrieval-mode reading, §7 `X-11`) |
| ~~`S-8`~~ | **STRUCK.** The engine's own `src/bin/gnosis_server.rs` route table is **not readable in this session**; route existence is settled by the Gnosis **specs** (`S-7`) instead. **No page may cite `S-8`, and no page may cite the engine's source directly.** | none |
| `S-9` | the `userData` file set + the boot outcome chain — `src/main/main.ts`, `src/main/rag-store.ts`, `src/main/rag-store-registry.ts`, `src/main/rag-store-directory.ts`, `src/main/rag-store-runtime.ts`, `src/main/operator-settings-store.ts`; **plus the module registry/handler chain and the MCP endpoint seam** — `src/main/module-store.ts` (`createModuleStore`, `status()` → `{ status: { corrupt, quarantined, loaded, modules } }`; `setDisabled`), `src/main/main.ts` (`IPC_MODULE_GET`, `IPC_MODULE_SET_DISABLED`, `IPC_MODULE_TOOL_LIST`, `IPC_MODULE_TOOL_INVOKE`; `transportFromArgs`, `portFromArgs`), `src/renderer/secure-panels.ts` (`#module-pane`, `#module-status`, `#module-list`, `#module-runner`, `#module-tool-list`, `#module-run`, `#module-run-result`, `Run tool`), `src/renderer/extensions.ts` (`CapabilityRouter`) ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 7: the chapter-10 spine's “module list + runner + quarantine” element had no resolvable source row, and neither did the MCP endpoint — both are now named here.⟩ ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, `F-10`: this row's page list **did not admit two of the pages that cite it**, so `01`'s boot-outcome citation (`src/main/rag-store-directory.ts`) and `03`'s journal-handler citation (`src/main/mcp-server.ts` `handleRagJournalIpc`, `src/main/rag-store.ts` `RagStoreOptions.maxJournalLength`) were violations of the map, and `09` cites the same chain for the limits that rest on it. The list above is widened to the pages whose citations this row actually governs; `04` keeps the raw `status:` listing line under this row (§5.10 `AC-10`).⟩ | `01`, `03`, `04`, `05`, `09`, `10` |
| `S-10` | the pane inventory and the `View → Panes` ordering — `src/renderer/pane-registry.ts`, `src/renderer/sidebar-panes.ts`, `src/renderer/gnosis-panes.ts`, `src/renderer/gnosis-crud-panes.ts`, `src/main/app-menu.ts` (`orderPaneCatalog`, the `Panes` submenu); **plus the operator-scoped mounts and their modal re-parenting** — `src/renderer/modal-state.ts` (re-parents `#panes` + `#operator-panes` into `#settings-modal-body`); `PaneScope = 'app-graph' \| 'operator'` (`src/renderer/pane-registry.ts:12`) ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 8: the `View → Panes` submenu lists all nine registered panes while the two operator-scoped ones are visible only inside the settings modal — that two-sided fact is now spined (§5.1(1) row `10b`) and checked (`AC-42`).⟩ ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, `F-10`: this row's page list read “`02`, and each pane's subject page”, a phrase that named no set; the in-force list is explicit so every pane-subject citation resolves. `09` and `10` cite it for pane-scope and parked-pane facts.⟩ | `02`, `03`, `05`, `06`, `07`, `09`, `10` (each pane's subject page) |
| `S-11` | engine addressing — `resolveEngineBaseUrl`'s three-step chain (`src/main/main.ts`), `src/main/engine-config.ts`, `src/main/engine-transport.ts`, `src/main/engine-rag-store.ts` | `07`, `10` |
| `S-12` | the parity table re-derived from `ProvidentMcpServer.ALL_TOOLS` + `src/main/security.ts` `TOOL_GROUPS`/`ToolGroup` — **not** from the self-annotated-stale `ui-overhaul.md` §4.11, whose tool count disagrees with `ALL_TOOLS`; **plus the MCP endpoint's transport/port/auth seam** — `src/main/mcp-server.ts` (`ProvidentMcpServer` `transport`/`port` default `3787`, the `127.0.0.1` listen, the `401` gate), `src/main/main.ts` (`transportFromArgs`, `portFromArgs`) ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 7: the endpoint seam the chapter-10 spine names is pinned here so the spine element resolves to a source row.⟩ | `10` |
| `S-13` | the risky-action seams — `src/renderer/cross-document-shared.ts`, `src/main/rag-store-registry-write.ts`, `src/main/page-diff.ts`, `src/main/edit-ops.ts` | `03`, `04`, `10` |
| `S-14` | **the unrendered-success seam (the import outcome's *missing* half)** — `IPC_IMPORT_RESULT` (`src/shared/types.ts:862`, the payload union at `:864`) broadcast exactly once from main (`src/main/main.ts:183-186`, `broadcastImportResult`), with **no renderer subscriber anywhere**: the symbol appears in no `src/renderer/**` file and in no other module. `04` (and `09`'s “missing import outcome” limit) cite this row to evidence the *absence* of a renderer subscriber — the `C-8` gap — and **must not** render a success outcome. ⟨ADDED 2026-09-28 by the gate-2 reviewer loop, finding 12: the absence half of the import outcome had no derivation site, so no evidence row could cite it. An absence claim's `artifact path` is `S-14` and its `symbol/label (verbatim)` names the channel and the searched path set.⟩ | `04`, `09` |
| `S-15` | **this unit's own contract file, as an index-admissible artifact** — `docs/specs/ag-ug-1-user-guide-set.md` (this file: the page inventory, the set's pin, the claim census, the layer statement), **and the unit's own adoption dossier `docs/specs/ag-ug-1-adoption-dossier.md`** (the adopted identifiers `A-1`…`A-8` as **defined** — the `A-6` engine-token distinction, `A-2`'s loopback token, `A-7`'s tool-set context — cited for the **census/identifier** claim, never for app behaviour) ⟨ADDED 2026-09-28 — the gate-4/gate-6 fix pass, `F-10`: the README's index rows, the chapters' front matter and chapter 07's `A-6` row legitimately cite the contract they are authored against and the dossier that defines the identifiers they use, and `S-1`…`S-14` governed **no** artifact in this repository, so those citations were violations of the map. `S-15` is the row they resolve to; it is admissible **for index, census and adopted-identifier claims only** — a page may not source an **app-behaviour** claim from either file (the app's behaviour is settled by `S-1`…`S-14`, and engine behaviour by `S-7`), and a page citing the dossier must also cite the row that governs any behaviour it attributes to the adopted identifier.⟩ | the README, `07` (for `A-6`), and evidence footers |
| `S-16` | **the Gnosis canonical behaviour contract** — this repository's `docs/specs/gnosis.md` (the copied canonical contract: the graph/vector engine's documented semantics, its §4.5 retrieval mode list, its throw list and its failure ids as that document states them) ⟨ADDED 2026-09-28 — the gate-4/gate-6 fix pass, `F-10`. **This is the repository's own readable copy, and it is `gnosis.md`'s home as a citable artifact.** Where `engine-wire-contract.md` (`S-7`) pins the same subject, **`S-7` is the authority on the wire reading** (§7 `X-11`, where a page cited `gnosis.md` for a sentence `gnosis.md` does not carry).⟩ | `06`, `07`, `08`, `09`, `10` (this repository's own copy; a page that needs it in a footer may cite it, and no page may cite the Astrographer tree's copy of the same filename as `gnosis.md`) |
| `S-17` | **this repository's decision ledger** — `docs/decisions.md` (the DECIDED rows a page records as decided facts: `SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS`, `DURABLE-STORE-LANDED`, `GNOSIS-ENGINE-TRANSPORT-AUTH`) ⟨ADDED 2026-09-28 — the gate-4/gate-6 fix pass, `F-10`: the dossier's `A-6` row names this file, and two chapters cite its rows as their artifact path while `S-5` governed only the **Astrographer** tree's `docs/decisions.md`. The two are **different files in different repositories** and the map now says so. | `09`, `10`, and any page whose cited decision row is a dossier-anchored one |

**(1)** `S-3`'s §4.11 is **not** a count source and may not be quoted for any number; if a page needs
to record the disagreement it cites `S-12` and names `ALL_TOOLS` as the authority (§7 `X-3`).

**(2)** A claim about engine **route existence** must be sourced from `S-7`. A page that promises an
engine capability not in `S-7` is a gate-4 finding.

**(3)** **An absence claim is sourced, not asserted** ⟨ADDED 2026-09-28 by the gate-2 reviewer loop,
finding 12⟩: where a page states that the app does **not** do something that a seam appears to
promise (the import outcome reaching the UI, a renderer subscriber for a main-process broadcast), the
evidence row's `artifact path` is the **seam that was searched** (`S-14` for the import outcome) and
its `symbol/label (verbatim)` cell names the searched symbol and the path set searched — an absence
with no cited search site is an `AC-36` finding.

**(4) The map's widening (the `F-10` resolution), stated so no citation is left to guesswork.**
⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, `F-10` — the gate-4 audit found pages citing
artifacts the map did not admit and `S-` rows cited by pages their own row forbade. The rule below is
the resolution, and it is exhaustive: a citation either resolves here or it is a violation.⟩

- **The newly-admitted artifacts are `S-15`, `S-16` and `S-17`:**
  - `S-15` = **this file** (`docs/specs/ag-ug-1-user-guide-set.md`) **and the unit's own adoption
    dossier** (`docs/specs/ag-ug-1-adoption-dossier.md`) — index-admissible for the README's
    inventory rows, the chapters' front matter/census citations and the dossier's adopted-identifier
    claims. The README cites the contract file for the pin, the inventory, `§5.1(4)`'s single-copy
    rule and `§5.8`'s drift rule; chapters cite it as the contract they were authored against; and
    chapter `07` cites the dossier for `A-6`'s engine-token distinction (never for app behaviour);
  - `S-16` = **this repository's `docs/specs/gnosis.md`** — the canonical behaviour contract, cited
    for its own §4.5 retrieval-mode material and its throw/failure-id list, and **never** used to
    displace `S-7` where `engine-wire-contract.md` pins the same reading (§7 `X-11`);
  - `S-17` = **this repository's `docs/decisions.md`** — the DECIDED rows (`SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS`,
    `DURABLE-STORE-LANDED`, `GNOSIS-ENGINE-TRANSPORT-AUTH`), distinct from `S-5`'s **Astrographer** copy.
- **The widened per-row page lists are:** `S-9` → `01`, `03`, `04`, `05`, `09`, `10`; `S-10` →
  `02`, `03`, `05`, `06`, `07`, `09`, `10`; `S-7` → `06`, `07`, `08`, `10`; `S-4` and `S-6` → the
  inventory/coverage-note citations any page's footer owes.
- **`S-15`/`S-16`/`S-17` are the artifacts §5.1(1) row 0's README spine implies and the dossier's
  `A-6` row anchors** — the unit's own contract, the canonical contract, and the decision ledger are
  legitimate citations for a **census, index or decided-fact** claim. They are **not** admissible as
  the source of an **app-behaviour** claim: a row whose subject is what the app renders still resolves
  to `S-1`…`S-14`.
- **What stays a violation:** a citation to an artifact that is **not** a row here (an engine source
  file, `S-8`, the Astrographer tree's copy of a document this repository owns, the dossier as a
  source of app behaviour); a `live evidence` cell (§5.2(3a)) used as a citation; and any citation
  whose subject the cited row **does not govern**. `AC-36` is the check, and it now names the three
  new rows explicitly.
- **The one citation that was genuinely wrong is corrected, not widened** (§7 `X-11`): chapter 06's
  `C06-045` cited `docs/specs/gnosis.md` for the “absent `mode` ⇒ `Flat`” default, which is pinned by
  `engine-wire-contract.md` (`S-7`). That row re-cites `S-7`; `S-16` is widened **beside** the
  correction, never around it.

**(5) What the map now resolves, listed so the next reviewer can check it in one read.** ⟨ADDED
2026-09-28 by the gate-4/gate-6 fix pass, `F-10`.⟩ Every citation the staged set makes resolves after
this pass, and the previously-violating ones are named here with the row they now resolve to: the
**README's** inventory rows (this file → `S-15`), the **README's** footer's `S-1`/`S-2`/`S-9`/`S-10`/
`S-14` citations (all admitted by those rows); **`01`**'s boot-outcome citation (`src/main/rag-store-directory.ts` → `S-9`,
now admitted); **`03`**'s journal-handler citation (`src/main/mcp-server.ts` `handleRagJournalIpc` →
`S-9`, now admitted) and its `S-13`/`S-4` citations (already admitted); **`04`**'s `S-9`/`S-13`/`S-14`
citations (all admitted, and the raw `status:` line stays `04`'s under §5.10 `AC-10`); **`05`**'s
`S-1`/`S-9` citations (admitted) and its `docs/specs/ag-ug-1-user-guide-set.md` front-matter citation
(→ `S-15`); **`06`**'s `gnosis.md` citation for §4.5.1's mode list (→ `S-16`, admitted) **with
`C06-045` re-cited to `S-7`** (§7 `X-11`); **`07`**'s dossier citation
(`docs/specs/ag-ug-1-adoption-dossier.md`, for the adopted identifier `A-6` → `S-15`, admitted —
**and a page citing the dossier for app behaviour must also cite the row that governs that
behaviour**); **`09`**'s `S-5`/`S-7`/`S-14` citations plus its `docs/decisions.md`
rows (→ `S-17`, admitted, distinct from `S-5`'s Astrographer copy); **`10`**'s `S-1`/`S-5`/`S-7`/`S-9`/
`S-12`/`S-13`/`S-14` and `docs/decisions.md` citations (all admitted). **No page cites `S-8`, no page
cites the engine's own source, and no page cites the Astrographer tree's copy of a document this
repository owns** — those three remain violations, and `AC-36` is the check.

### 5.10 The acceptance checks

Numbered, checkable, PASS/FAIL per item. **Gate 4 (adversarial, read-only)** answers `AC-1`…`AC-42`;
**gate 5 (blind greens)** answers `AC-43`…`AC-50` **and** re-derives `AC-3`…`AC-5`, `AC-14`,
`AC-19`, `AC-24`…`AC-28`, `AC-36`…`AC-40`, `AC-42` from source alone. ⟨AMENDED 2026-09-28 by the
gate-2 reviewer loop, findings 4 and 8 — the superseded ranges stay visible: this line formerly read
“gate 4 … answers `AC-1`…`AC-40`; gate 5 … answers `AC-41`…`AC-48`”, with the re-derivation list
ending at `AC-36`…`AC-40`. **Two gate-4 checks were inserted** (`AC-41` = finding 4, chapter 08's
`Ready`/`P-8` citation; `AC-42` = finding 8, the `View → Panes` vs settings-modal pane visibility),
and the former gate-5 checks `AC-41`…`AC-48` are **renumbered `AC-43`…`AC-50`** by the same one-off
shift. Every citation of a moved id was repointed in this pass (§5.3(1) `AC-44`; §5.7(5) `AC-43`;
§5.7(6) `AC-41`); no other `AC-` id changed, and the two new checks are gate-4 because both are
settled by reading the pinned source.⟩ **⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, finding 6 (the
gate-assignment half) and finding 7: the line above is the pre-gate-4 assignment record and stays
visible. In force, with both later passes having RUN:**

- **gate 4 (adversarial, read-only) RAN (2026-09-28) → `FAIL`**; it answers `AC-1`…`AC-42` (plus the
  re-scoped `AC-10`/`AC-12` and the amended `AC-27`/`AC-36` of this pass), and its failing set was
  `AC-10`, `AC-11`, `AC-31`, `AC-35`, `AC-36`, `AC-38`, `AC-40` with `AC-12` UNVERIFIED (record:
  `docs/specs/ag-ug-1-adversarial-gate-report.md`);
- **gate 5 (blind greens)** answers `AC-43`…`AC-50` **and** `AC-51`, `AC-54` (both settleable from the
  staged pages alone), **and** re-derives `AC-3`…`AC-5`, `AC-14`, `AC-19`, `AC-24`…`AC-28`,
  `AC-36`…`AC-40`, `AC-42` from source alone — **the gate-5 blind pass now OWNS those twelve plus its
  own nine, i.e. the whole of `AC-43`…`AC-51` and `AC-54`**. The twelve-item re-derivation list above
  this block is the in-force list, kept; this block only adds the two new ids to gate 5's answer set;
- **gate 6 (live battery) RAN LIVE (2026-09-28) → 24 PASS / 5 FAIL / 14 not-drivable**; it **owns**
  `AC-52` and `AC-53` (both require the battery's own record) and its layer statement is §5.12.
  A live PASS is **additive** (§5.2(3a)) and retires nothing.

**The four checks the gate-1 verdict demanded are NOT weakened by this pass** — and the amendment
names them so a later pass cannot narrow them by drift: the **evidence-table form** check (`AC-36`,
now five columns and the three new admissible rows), the **claim-census** check (`AC-38`, now
explicitly reconciled against the `status` column only), the **authority-boundary** check (`AC-3`,
unchanged), and the **no-prose-counts** check (`AC-35`, unchanged and now read with §5.1(1a) and
§7 `X-3`).**⟩ A reviewer with source access returns
PASS or FAIL with the evidence row it read. **`AC-` is the acceptance-check namespace and nothing
else**: it is deliberately disjoint from the adoption dossier's rows `A-1`…`A-8`, so a citation of
`AC-n` is never a citation of `A-n`.

**Structural**

1. `AC-1` The staged set is exactly `README.md` + ten chapter files with the §5.1(1) names; no
   eleventh page exists; the cap is index + 10. ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop,
   finding 1 — the superseded tail stays visible: this check formerly ended “…no tenth page exists;
   the cap is 9”, a pre-ruling figure that failed against §5.1(1)/(5), `AC-12` and the supervisor
   ruling of 2026-09-28. The in-force tail is “the cap is index + 10; no eleventh page exists”.⟩
2. `AC-2` The README names both tracks and both readers on its first screen.
3. `AC-3` **Every** page header (and the README) carries the authority-boundary line verbatim.
4. `AC-4` Every **chapter** carries the Track label (`A`/`B`) and the reader sentence; the operator
   chapter is `B` and is last in the set and in the README listing. **The README is out of this
   check's scope** — it carries the Track value `A+B` as the index (§5.1(1) row 0, §5.2(1), §5.4(1)),
   which `AC-2` settles instead. ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 10 — the
   superseded figure stays visible: this check formerly read “**Every** page carries the Track label
   (`A`/`B`)”, which the README could not satisfy because its §5.1(1) Track cell was `—`. The README's
   value is now stated as `A+B` and this check is scoped to the chapters; a chapter with a missing or
   out-of-set Track label still FAILS.⟩
5. `AC-5` Every page carries the source HEAD pin (repo/branch/SHA/commit date) and the
   verification preamble answering all four questions.
6. `AC-6` Every page carries the layer line (`DOC-LAYER; source-verified only`).

**Census and partition**

7. `AC-7` Chapter 02's pane census is exactly nine titles, byte-exact, in `orderPaneCatalog` order
   (scope group, then title, then id), each title annotated with its scope.
8. `AC-8` Chapter 02 records that exactly two registrations are `operator`-scoped, and names them
   (`Settings`, `Gnosis Status`).
9. `AC-9` Chapter 02 carries **no** pane semantics: it does not describe what any pane does beyond
   its title and scope, and no other page carries a second pane table.
10. `AC-10` The store-management controls (`Add store`, `Rename`, `Remove`, `Set default`,
    `Rename default`, the confirm strip) **and their consequences** are described **only** in the
    operator chapter, and chapter 04 points at them in **one line** (§7 `X-1`); **the raw `status:`
    listing line belongs to chapter 04** (§5.1(1) row 4 — the store listing a user can see — with
    chapter 10 describing what the management controls do to a status the app cannot read, `W-7`).
    ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, `F-14` — the superseded figure stays visible: this
    check formerly assigned “the raw `status:` line” to the **operator chapter only** while §5.1(1)
    row 4 gives that line to chapter **04**; the pages follow the spine, so the literal reading of the
    old check FAILed the compliant set. The in-force scope is the spine's: **04 owns the raw listing
    line; 10 owns the controls and their consequences.** `AC-10` remains a **gate-4** check
    (settled by reading §5.1(1) row 4 and the two pages against it).⟩
11. `AC-11` Every other page's authoritative-copy obligations hold: no second failure list, no second
    limits list, one pane census, one engine-semantics copy (§5.1(4)).
12. `AC-12` The three-part admission test for an eleventh page is recorded **verbatim** in **this
    spec at §5.1(5)** — the verbatim three-part text is the artifact this check reads, and it is
    **not** a guide-page artifact: a page is **not** required to carry it, and no page's omission of
    it is a finding. **If the README carries it, the README's copy must match §5.1(5) word for
    word.** ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, `F-15` — the superseded figure stays visible:
    this check formerly said only “recorded **verbatim** (§5.1(5))”, naming no artifact, so gate 4
    recorded it **UNVERIFIED** (nothing said where a reviewer should look). The in-force scope above
    is the demanded fix: the spec's §5.1(5) is the target, and the README is named conditionally so a
    README copy is checkable rather than ignored.⟩
13. `AC-13` Applying the §5.1(4) split criterion chapter by chapter returns: **no** Track-A chapter
    authors a Track-B control, and every Track-B reference is a naming-pointer under §5.4(4).
14. `AC-14` Chapter 07 explains, on day one, why the engine panes read as unusable, quotes the exact
    day-one string, and points at the operator chapter for the enabling action.

**Content truth (label + fact)**

15. `AC-15` Chapter 01 states the app is **not packaged** and gives both the "already launched" path
    and the launch box; it promises no installer.
16. `AC-16` Chapter 04 documents `File → Import…` (all platforms) and `File → Import folder…`
    (**win/linux only**), states which OS the page was written against, and quotes the accepted
    file types from the dialog filter.
17. `AC-17` Chapter 04 states the file cap **by citing the derivation site** and states the two
    halves separately: fail-loud in the main process, **unrendered** in the UI. The word "silent" is
    not used as a property of the handler.
18. `AC-18` Chapter 04 states the batch-poisoning rule: one bad entry poisons the whole selection,
    and nothing is imported.
19. `AC-19` Chapter 05 enumerates the `userData` file set, says what to back up, says what
    "in-memory" means here, and gives recovery for each of `W-6`/`W-7`/`W-8`.
20. `AC-20` Chapter 06 documents each advanced-search field by its rendered label, and the result-row
    action `Open in a tab`.
21. `AC-21` Chapter 07 states the four states and the six flags as **independent axes**, states the
    status surface is a **boot-time snapshot** (citing `P-8`), states there is no reranker, and
    states that a stale vector index can coexist with `Ready`.
22. `AC-22` Chapter 07 quotes the 409 conflict surface and says what the operator should do
    (re-read and re-apply against the current revision).
23. `AC-23` Chapter 10 quotes the MCP loopback-token labels (`Loopback token`, `Clear`, `Regenerate`)
    and the journal-field labels (`Max journal entries`, `Apply`), and states the endpoint
    (transports available, the port, the auth gate, the `401` body).
24. `AC-24` **No page claims the app displays, manages, sends or stores the engine's spawn-channel
    transport token** (`AMENDMENT B` item 5; dossier `A-6`). A page that distinguishes the two
    tokens does so by stating that the second one is **not** managed, displayed or sent by the shell.
25. `AC-25` No page promises: packaging, an in-app appearance **control**, an in-page Find, a Gnosis
    "update document" GUI control, a parked console, accelerators, or an engine route not in `S-7`.
26. `AC-26` The `gnosis.document.update` asymmetry appears as a **row** in the parity table: the MCP
    tool exists, the GUI control is parked, and the page says which is which.
27. `AC-27` The parity table is re-derived from `ALL_TOOLS` + `TOOL_GROUPS`/`ToolGroup`; it does not
    quote `ui-overhaul.md` §4.11 for any tool entry or count; and **no page prints a tool count in
    prose** — where a page needs the tool set it cites the derivation sites
    (`ProvidentMcpServer.ALL_TOOLS` joined to `TOOL_GROUPS`/`ToolGroup`) and prints **no
    number**, because the parity table's **row count is the source-verified reading** and that table
    is the enumeration's own home (§5.1(1a), §7 `X-3`). ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes,
    finding 5 (`F-16`) — the superseded figure stays visible: the tail of this check formerly read
    “any recorded count cites `ALL_TOOLS`”, which permitted a printed number whose source reading the
    spec itself then got wrong (`54`, §7 `X-3`). The in-force tail is the ban above: **no page prints
    a tool count in prose**, and the table's own row count is the reading. The first two clauses are
    unchanged and remain the check's substance.⟩
28. `AC-28` The title/nameplate mismatch is reported as the user sees it: the window/document title
    string and the nameplate string are both quoted, the mismatch is recorded as a known limit, and
    **neither is picked as the winner**.
29. `AC-29` No page states that the OS preference is the only thing that applies to appearance; where
    appearance is discussed, the page says the persisted appearance token is **applied** and that
    **no control writes it**.
30. `AC-30` Every label, pane title, menu item and failure key is byte-exact from source and
    attributed to the rendering file.

**Warnings, evidence and counts**

31. `AC-31` All eight `W-1`…`W-8` warnings are present in their owning pages (§5.5) and each states
    what the user loses.
32. `AC-32` Chapter 03 warns that the blur commit has **no close guard**; chapter 07 warns that
    `Delete` is unconfirmed; chapter 03 warns that `Mutate all` rewrites every owner (and names
    `Fork` as the alternative).
33. `AC-33` Chapter 08 has ≤ 40 entries; each entry is keyed by an exact quoted **user-visible**
    string with cause and remedy; console-only diagnostics are in a separate labelled sub-list; the
    entry census line matches the entries.
34. `AC-34` Chapter 09 is the single authoritative limits list: no other page carries a limits **list**,
    and each page's `Limits` pointer is at most one line.
35. `AC-35` **No prose count of an external enumeration** appears anywhere; every number that does
    appear names its derivation site in the same sentence (§5.3(4)).
36. `AC-36` **Every chapter carries an evidence table whose header row is exactly the five columns
    `| claim id | artifact path | symbol/label (verbatim) | status | live evidence |`** (§5.2(3),
    §5.2(3a)); every row's `artifact path` resolves to a `S-` row of §5.9 — including the three
    newly-admitted artifacts `S-15` (this unit's own contract file, index-admissible), `S-16`
    (`docs/specs/gnosis.md`) and `S-17` (`docs/decisions.md`); every `live evidence` cell carries a
    value from the closed set of §5.2(3a); **every spine element of §5.1(1) (including the
    letters-suffixed rows `10a`/`10b`) resolves to a `S-` row**; **an absence claim's row cites the
    seam that was searched (§5.9(3))**; and `S-8` is cited nowhere. The README's evidence table is
    the index form (**four columns, or four plus the live column**) and is out of the header clause's
    scope. ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, findings 1 and 2 (`F-10`) — the superseded
    figures stay visible: (i) this check formerly demanded the **four-column** header, so no chapter
    could record the gate-6 live reading at all (finding 1); (ii) its `artifact path` clause formerly
    admitted no artifact in this repository, which made the README's and the chapters' legitimate
    citations of the contract file, `gnosis.md`, `docs/decisions.md` and the dossier violations
    (finding 2, `F-10`, resolved at §5.9(4)). The two clauses that were already in force — the spine
    and absence clauses of the gate-2 amendment — are kept verbatim above. This check remains
    **gate 4** and is one of the four the gate-1 verdict demanded; it is **not** weakened.**
37. `AC-37` Every `status` cell is in the closed set `{source-verified, live-unverified}`.
38. `AC-38` Every chapter's claim census (total, `live-unverified`) equals its evidence table's row
    counts, and the README's page inventory equals the chapters' censuses summed. **The census is
    reconciled against the `status` column alone** (§5.2(4)): the `live evidence` column changes no
    number, so a `PASS` cell never moves a census. ⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, finding
    1: the added clause is the demanded clarification for the new fifth column; the original two
    clauses are unchanged and this check was **already** gate 4's (`F`-`AC-38` FAILed on `07`'s 3-vs-0
    census and the README inventory, both page-side work).⟩
39. `AC-39` Every chapter declares exactly **one** certifying gate, and the declaration is a single
    named row; no page says "all chapters verified". **A gate-4 declaration FAILS whenever that
    chapter's claim census (§5.2(4)) shows `live-unverified` > 0** — the declared gate, the census
    line and the evidence table's `status` column must agree, so §5.2(5)'s “only if zero” proviso is
    checked rather than assumed. ⟨AMENDED 2026-09-28 by the gate-2 reviewer loop, finding 5 — the
    superseded figure stays visible: this check formerly stopped at “exactly **one** certifying gate …
    a single named row”, which a chapter carrying `live-unverified` rows could satisfy by declaring
    gate 4. The proviso clause above is the demanded fix.⟩
40. `AC-40` Every inline `[live-unverified]` marker has exactly one corresponding `live-unverified`
    row, and no `live-unverified` claim lacks its inline marker.
41. `AC-41` Chapter 08's `Ready`-staleness entry cites this repo's `docs/defects.md` **`P-8`** as its
    cause source (§5.7(6), gate-1 §3.7), carries an evidence row whose `artifact path` resolves to
    `S-7` and whose `symbol/label (verbatim)` cell names `P-8`, and promises **no re-probe**. An entry
    that states the staleness without the `P-8` citation, or with a promised re-probe, FAILS.
    ⟨ADDED 2026-09-28 by the gate-2 reviewer loop, finding 4 — before this check the duty had no
    acceptance check at all and an omitting chapter passed every `AC`.⟩
42. `AC-42` **The panes are toggled from `View → Panes`, but the operator-scoped panes are visible
    only inside the settings modal.** Chapter 02 (spine element §5.1(1) row `10b`) states both halves:
    (i) the `View → Panes` submenu lists **all nine** registered panes in `orderPaneCatalog` order and
    each item toggles pane visibility; and (ii) the two `operator`-scoped panes (`Settings`,
    `Gnosis Status`) render into the `#operator-panes` mount, which `installSettingsModal` re-parents
    into `#settings-modal-body` at install — so a toggled-on operator pane is **not** visible in the
    app body and appears only when the settings modal is open. A chapter 02 that presents every
    `View → Panes` item as body-visible FAILS. ⟨ADDED 2026-09-28 by the gate-2 reviewer loop,
    finding 8 — before this check the two-sided behaviour was unchecked and `AC-7`/`AC-8` covered the
    census and the scope count only.⟩

**Gate 5 (blind greens — attestation form)**

43. `AC-43` The blind reviewer's attestation is a **claim-id list**, never a verdict word and never a
    summary judgement.
44. `AC-44` The blind reviewer derived its checklist from the **source** (not from the guides) and
    filed every contradiction it found as an explicit item.
45. `AC-45` The blind reviewer re-derived the claim census independently and its numbers reconcile
    with the chapters'; **any** mismatch is a FAIL, not a note.
46. `AC-46` The blind reviewer re-derived the pane census (nine titles, exact spelling, ordering) from
    source and it matches chapter 02.
47. `AC-47` The blind reviewer re-derived the parity table from `ALL_TOOLS` + `TOOL_GROUPS`/`ToolGroup`
    and it matches chapter 10's rows.
48. `AC-48` The blind reviewer re-derived the troubleshooting entry list's keys from source and each
    key is a string the app renders to the user.
49. `AC-49` Rows the blind reviewer could **not** reach from source alone (assembled-renderer and
    live-engine observables) are reported as **not-blind-checkable**, with the claim ids named —
    never silently passed.
50. `AC-50` The blind reviewer's report contains no app-green or live-green claim.

**Gate 6 (the live layer — the checks the battery's own record owns)**

51. `AC-51` **Every chapter's evidence table carries the fifth column** — header row exactly
    `| claim id | artifact path | symbol/label (verbatim) | status | live evidence |` — and **every**
    `live evidence` cell carries a value from the closed set `PASS (live row id)` · `FAIL (live
    finding id)` · `not driven` · `n/a` (§5.2(3a)). A four-column chapter table FAILS; a cell that
    is empty, or carries a bare `PASS`/`FAIL`, a status word, or a free-text sentence, FAILS; a row
    whose observable is a plain source reading and whose cell does **not** say `n/a` FAILS; and a
    row the battery could not reach whose cell says anything other than `not driven` FAILS.
    ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 1.⟩
52. `AC-52` **The ADDITIVE rule holds.** A live `PASS` in any chapter's `live evidence` column
    changes **no** `status` cell, **retires no** row, **promotes no** `live-unverified` row to
    `source-verified`, and **changes no** census number; no page claims the set, the app or the guide
    to be live-green or app-green on the strength of a live PASS; and the `status` column's closed
    set is still exactly `{source-verified, live-unverified}` (§5.2(3a), §5.3(8), `AC-37`). A chapter
    that upgrades a `live-unverified` row's status after a live PASS, or that drops a row as
    "now live-verified", FAILS. ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 1.⟩
53. `AC-53` **A live FAIL is discharged, not merely recorded.** For each of the five FAILed live rows
    (`C01-025`, `C02-045`, `C08-011`, `C10-042`, `C10-069` — `docs/specs/ag-ug-1-live-report-2026-09-28.md`
    §Coverage) the page text is **corrected** or the divergence is **filed app-side**, and the affected
    evidence row is annotated inline with the literal marker `⟨GATE-6 LIVE FIX 2026-09-28⟩`; each
    app-side divergence appears as a §7 register row (`X-12`…`X-18`) naming the finding id and the
    page(s) it corrects; and no corrected page still asserts the superseded behaviour. A page that
    leaves a FAILed observation standing, or that annotates without correcting, FAILS. ⟨ADDED
    2026-09-28 by the gate-4/gate-6 fix pass, finding 6.⟩
54. `AC-54` **The live layer is described as what it is.** §5.12 exists and states: the battery's
    **existence and date**; its **layer** (`assembled renderer + live app/engine`, **never** the
    envelope); its **verdict counts** (24 PASS / 5 FAIL / 14 not-drivable over the 43
    `live-unverified` rows); the **additive rule** for its PASSes; and the standing statements — that
    **nothing in the set is a whole-set app-green claim**, that **five live rows FAILED**, and that
    the `source-verified` rows are **not retired** by it. The README carries the one-line form
    (§5.2(7)). A page or section that presents the battery as a whole-set green, or that drops one of
    the three standing statements, FAILS. ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 6.⟩

**⟨AMENDED 2026-09-28 by the gate-2 reviewer loop — the gate-5 renumber, stated once, here.⟩** The
checks above were numbered `AC-41`…`AC-48` before this pass. Findings 4 and 8 each demanded an
acceptance check, both settled by reading the pinned source, so both were added to the gate-4 block
as `AC-41` and `AC-42`; to keep both blocks contiguous (gate 4 = `AC-1`…`AC-42`, gate 5 =
`AC-43`…`AC-50`) the gate-5 checks shifted by two and **every citation was repointed**: the old
`AC-41` (attestation form, cited by §5.3(1)) is now `AC-44`; the old `AC-43` (census re-derivation,
cited by §5.7(5)) is now `AC-45`; §5.7(5)'s gate-4 half is `AC-33`. No content of any renumbered
check changed, no other `AC-` id moved, and `AC-1`…`AC-40` are untouched except where a finding
amended them (`AC-1`, `AC-4`, `AC-39`).

**⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes: the gate-6 block, stated once, here.⟩** The
gate-4/gate-6 fix pass **appends four checks and renumbers nothing**: `AC-51`…`AC-54` are new, they
follow `AC-50` as the **gate-6 block**, and every prior id (`AC-1`…`AC-50`) keeps its number and its
content except where this pass amended it explicitly (`AC-10` re-scoped per `F-14`; `AC-12` scoped
per `F-15`; `AC-27` and `AC-36` amended per findings 5 and 1–2; `AC-38` clarified per finding 1).
**Ownership in force:** gate 4 owns `AC-1`…`AC-42`; **gate 5 (blind) owns `AC-43`…`AC-51` and
`AC-54`** plus the twelve re-derivations named in the gate-assignment block above; **gate 6 (live)
owns `AC-52` and `AC-53`**, both of which require the battery's own record. `AC-51` is gate-5 because
a blind reviewer can check a column's presence and a cell's membership in a closed set without
running anything; `AC-54` is gate-5 because §5.12's statements are read, not measured.

### 5.11 The exemptions and the landing obligation

**(1) The exemptions, recorded VERBATIM.** These are **recorded, never silent**; the DONE row
carries all three with this wording:

- **TDD** — *"EXEMPT, DOC-LAYER: this unit authorises no code; there is no red set and no green, and
  none is owed."*
- **PBT / property register** — *"EXEMPT: 0 register rows, 0 attempts, 0 property rows added; no Rust
  source is touched."*
- **Trio** — *"NOT OWED (not green): this unit changes no Rust source, no test, no config and no
  script, so the trio measures no delta; `cargo test` / `cargo clippy` / `cargo build` were NOT run;
  the last recorded reading is CARRIED, not re-measured."*

**(2) The gate-10 ledger duty.** The landing DONE row must cite **§-numbers and row ids** for every
claim it asserts — this spec's §, the dossier rows `A-1`…`A-8`, and the tracker row it lands against
— and **must not re-quote signatures**: no re-pasted function/type/const signatures, no re-typed tool
or pane lists, no re-stated counts. It cites the derivation site (file + symbol) and
`docs/specs/ag-ug-1-user-guide-set-review.md` §10, carries the three exemptions verbatim, states the
set is **DOC-LAYER**, and states that the app-side landing is **owed**, not done.

**(3) The owed landing handoff.** Recorded as **owed** (never as done), because this session cannot
write outside its workspace and therefore cannot file the app's tracker rows:
1. **copy** the ten chapters plus the README into `<astrographer>/docs/user-guide/` — **not**
   `docs/guide/`, which is the foundation's;
2. add the **`docs/FORKER.md` ships-table entry** (the file's ships/does-not-ship list is a
   **two-column table**, not a row — the new guide set is an addition to that table);
3. **re-run the blind and live layers in the app's own repository**, where the app tree is the
   subject rather than a read-only neighbour. **⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes, finding 6:
   the in-session live battery (§5.12) does not discharge this clause.** The gate-6 run happened
   against a **read-only neighbour** with a scratch user-data directory; the landing pass still owes
   the app-side re-run, and this spec's live statements stay **readings of that record**, never a
   substitute for the app-repo pass.⟩;
4. run the **machine drift check** (§5.8(4)) and record its reading.

**(4) The destination-collision duty.** The landing pass must verify that
`<astrographer>/docs/user-guide/` does not exist and does not collide with the foundation's
`docs/guide/`, and must keep the authority boundary in place (§5.2(1)).

### 5.12 The live layer (gate 6) — the battery that RAN, and what its result may and may not mean

⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 6 — this section is the demanded dated
record that the live layer is no longer hypothetical. Its record is
`docs/specs/ag-ug-1-live-report-2026-09-28.md`; `AC-54` is the check.⟩

**(1) The battery exists, it ran, and its record is this set's live home.** The **gate-6 live battery
RAN on 2026-09-28**, in this session, over the staged set's `live-unverified` rows. The app **did**
launch in this session, so the parked-by-default failure mode did **not** apply. Record:
`docs/specs/ag-ug-1-live-report-2026-09-28.md`. **The README carries this statement in one line**
(§5.2(7)) — the set gets one live-layer statement, and this section is it.

**(2) Its layer, named exactly (RCA-12).** **`assembled renderer + live app/engine`** — the app was
launched and driven through its **own MCP surface** and the **Chromium DevTools Protocol**, with the
prebuilt Gnosis engine running beside it. **Never the envelope layer.** What was run, recorded so the
layer cannot be inflated later:

- **launch** (`battery-run`): `cd <astrographer> && ./node_modules/.bin/electron . --no-sandbox
  --disable-dev-shm-usage --remote-debugging-port=9222 --user-data-dir=…/Gnosis/archive/live-probe/ud-fresh`
  — a **scratch** user-data directory under this workspace; the read-only Astrographer tree was
  **never modified**;
- **engine under test**: this repository's prebuilt `target/debug/gnosis-server` on `:8080`, printing
  its own per-boot `gnosis-server: transport token: …` line;
- **drivers**: the app's MCP JSON-RPC endpoint (`POST http://127.0.0.1:3787/mcp`, the `provident.*`
  tools incl. `get_rendered_html` / `list_targets` / `get_node_state` / `focus` / `dispatch`) and CDP
  on the same renderer (DOM reads, `elementFromPoint` hit-tests, sampled pixels of compositor
  screenshots).

**(3) Its verdict counts over the 43 `live-unverified` rows the record's ledger enumerates — 24 PASS / 5 FAIL / 14 not-drivable, plus 11 rows it carries no verdict for.** A
count is a reading of the record, not a licence: it is printed here once, as §5.3(4) permits **of
this spec** (with its derivation site named in the same sentence — the record's own §Coverage table),
and **no page prints it in prose**. The **`43` is the record's own enumerated set**, at the moment the
battery ran; the pages' own `status` columns carry **54** `live-unverified` rows, the remainder being
the rows the ledger is silent about, which read `n/a` (`R-3`) with their markers intact. If a page pass
changes any chapter's census, the gate-6 record's denominator is re-derived rather than assumed.

| Verdict | Count | What it means for this set |
| --- | --- | --- |
| **PASS** | **24** | **ADDITIVE** — recorded in each row's `live evidence` cell (§5.2(3a)); retires nothing, changes no `status` cell and no census |
| **FAIL** | **5** | the page text is corrected (or the app-side divergence is filed) and the row carries `⟨GATE-6 LIVE FIX 2026-09-28⟩`; the five rows are `C01-025`, `C02-045`, `C08-011`, `C10-042`, `C10-069` (§5.10 `AC-53`) |
| **NOT-DRIVABLE** | **14** | recorded as `not driven`, never as a pass; the OS-owned import dialogs, missing result/link fixtures, the engine `Ready`/409 states and census-arithmetic rows live here |
| **the remaining rows** | **43 − 24 − 5 − 14 = 0** | every one of the 43 `live-unverified` rows carries exactly one of the three verdicts above, so the arithmetic closes; a row **missing** from the record is a record defect, and a row the battery did not drive keeps its `[live-unverified]` marker and its `status` (`not driven` is never silently dropped) |

**⟨AMENDED 2026-09-28 — gate-5 bookkeeping rulings⟩** the `43` above is the **record's own**
denominator — the rows its appended ledger enumerates — and it is **not** the set-wide count of
`live-unverified` claim rows. The eleven pages' `status` columns carry **54** such rows, and the
difference is the **11** rows the ledger holds no verdict for: under `R-3` their `live evidence` cell
is **`n/a`**, their `[live-unverified]` marker and `status` are untouched, and any live observation
they have is carried in the page's prose. `R-3` also settles the reverse direction: where a page, this
section or the report's coverage table disagrees with the ledger about a row the ledger **does** carry,
**the ledger wins** — which is why the bookkeeping pass moved `C01-026` to `PASS` and `C05-044` to
`n/a`, and why `C02-045` is a `FAIL` (`F-3`). A page's `FAIL` **cells** and the ledger's **`FAIL`**
rows remain different measures: one finding may annotate several dependent rows (§5.3(8)).

**One-verdict-per-row discipline (how a set-wide count maps onto per-row cells).** A chapter records
**one** cell per row from §5.2(3a)'s closed set. Where the record's `not-drivable` class and a FAIL
could each describe the same row, the cell records the **stronger, more informative** value — a row
the battery drove and that diverged is `FAIL (live finding id)`, never `not driven` — and a row the
battery neither drove nor filed against is `not driven`. A row whose observable the record does not
classify at all is `not driven`, and a row's `PASS (live row id)` citation names the battery's own
row id. This discipline is what `AC-51` checks row by row; it is stated here because the three-count
summary is a **reading of the record**, not a substitute for the per-row cells.

**(4) The rule that governs every use of this section.** A live PASS is **ADDITIVE**: it never
changes a row's `source-verified`/`live-unverified` status, never retires another row, and never makes
the set app-green (§5.2(3a), §5.3(8), `AC-52`). **Nothing in this set is a whole-set app-green
claim**, **five live rows FAILED**, and the `source-verified` rows are **not retired** by the
battery. The live layer does **not** promote gate 6 into this set's certifying gate (§5.2(6a)):
gate 5 attests claim ids, and this section is a **layer statement**, not an attestation.

**(5) The app-side divergences the battery found are registered, per row, with the page each
corrects.** §7 carries them as `X-12`…`X-18`; each row names its **finding id** (the battery's `F-n`,
or the battery's own row id where the report files no finding), its **page(s)**, and whether the
correction is a **page** fix, an **app-side** filing, or **both**. A divergence that a page still
asserts is an `AC-53` FAIL, not a note.

**(6) What the battery does NOT prove — recorded so no later pass reads a PASS as broader than it
is.** Native chrome (the title-bar overlay half; `import -window root` fails on this host — only the
drag region was verified); the native `View → Panes` submenu order and `File → Import…` (the same
toggles were exercised through the Settings pane instead); a real corpus import; multi-store
rename/confirm outcomes; the engine's `Ready` and 409 paths. **Visual PASSes rest on rendered-box
measurements, `elementFromPoint` hit-tests and sampled screenshot pixels — not on human vision.**
Shutdown was verified (the battery's Electron process and `gnosis-server` were terminated and ports
`3787`, `8080`, `9222`–`9225` answered no connection afterwards).

---

## 6. What this spec does NOT do

- **No code, no test, no Rust, no script, no config, no tracker file beyond the rows the landing
  owes.** This spec authorises no `src/`, `tests/`, `scripts/` or `package.json` byte in either tree.
- **It writes no guide page.** The ten chapters and the README are the chapter authors' artifacts;
  this spec is the contract they are authored against.
- **It is not a second source of truth for the app's behaviour.** The app's behaviour is the
  Astrographer source (and, for engine semantics, the Gnosis specs). Where this spec and the source
  disagree, **the source wins** and the disagreement is a finding (§7).
- **It promises no feature recorded PARKED** and no engine route that does not exist (`S-7`,
  `S-8` struck).
- **It claims no app-green, live-green, store-green, engine-green or envelope-green reading.** The
  live layer's `PRECONDITION-FAILED` reading is carried, not re-measured. ⟨AMENDED 2026-09-28 —
  gate-4/gate-6 fixes, finding 6 — the superseded clause stays visible and is **partly** superseded in
  fact: the gate-6 battery **ran live** in this session (§5.12), so the `PRECONDITION-FAILED` reading
  is the **pre-gate-6** record and is no longer the set's live statement. The **claim** this bullet
  makes is unchanged and unweakened: nothing here is app-green, live-green, store-green, engine-green
  or envelope-green; a live PASS is additive (§5.2(3a)); **five live rows FAILED**; and the envelope
  layer was never driven.⟩
- **It relaxes no prohibition.** The `<HEADLESS>` / `<D4>` reconciliations of the adoption dossier
  stand as filed: the guide documents the **shell's** surface, and never claims the engine has one.
- **It amends no other unit's spec, tracker row or decision row**; the design decisions of §4 are
  recorded here and become this repo's rows in the landing pass.

---

## 7. Contradiction register (source vs the proposal/reviews — the source wins)

Each entry: what was claimed, what the source shows, and the clause that follows the source. Nothing
here was silently adopted from either side.

- **`X-1` — the store-registry controls are operator-scoped, not Track-A.** The proposal's chapter 04
  spine and the architect's split name the store registry as a Track-A subject; the source renders
  the registry-mutation controls and the raw status line inside the `Settings` pane's
  `buildOperatorManageSection` (`src/renderer/sidebar-panes.ts:2743-2861`, called from
  `settingsContent`, `:2732`), and `Settings` is one of the two `operator`-scoped registrations
  (`:1603-1608`). **Following the source:** the controls' authoritative description lives in the
  **operator chapter** (§5.1(1) row 10), chapter 04 keeps the **listing** a user sees plus a
  one-line pointer, and §5.4(4) is the reference form that keeps the split criterion satisfiable.
  The registry-management IPC seam is **not** group-gated and is manual-UI only; that fact is
  stated in the operator chapter, never used to re-scope the control into Track A.
- **`X-2` — the Track-A engine pages need one operator action to be useful.** `A-1` (`C-3`) says
  "the Track-A chapters never depend on Track B"; the source gates the engine panes' live state on
  the `gnosis` permission group (`src/renderer/gnosis-panes.ts:126`/`:158`, `:220-226`;
  `src/renderer/gnosis-crud-panes.ts:438-448`, `:523-528`), which is **off by default**
  (`src/main/security.ts:145` returns `{ token: null, enabled: ['read','dispatch'] }`).
  **Following the source:** §5.4(4) permits naming a Track-B control and the remedy in one sentence
  with a pointer, and forbids a Track-A page from authoring its description; §5.10 `AC-13`/`AC-14`
  are the checks. The architect's split criterion is applied in its reference form rather than as an
  absolute prohibition, and the reason is recorded here rather than resolved silently.
- **`X-3` — the tool census and the tool-group set disagree.** The dossier (`A-7` context) and the
  validity record (`F-17`) treat `ALL_TOOLS` as `54` against `ui-overhaul.md` §4.11's `55`. The
  source: `ProvidentMcpServer.ALL_TOOLS` (`src/main/mcp-server.ts:1787-1869`) carries **54** static
  names, and the tool-group map `TOOL_GROUPS` (`src/main/security.ts:5-100`) also names
  **`module.disable`** and **`module.enable`**, which are **not** in `ALL_TOOLS` and have no
  registered tool definition in `mcp-server.ts`. **Following the source:** `54` is the `ALL_TOOLS`
  reading, the parity table is derived from `ALL_TOOLS` joined to `TOOL_GROUPS`, and the table
  records the two group-map-only names as a row of their own with that status — never folded into
  the tool count. Any number printed cites `ALL_TOOLS`. **⟨AMENDED 2026-09-28 — gate-4/gate-6 fixes,
  finding 5 (`F-16`): the superseded figure stays visible in both sentences above and `54` is NOT the
  `ALL_TOOLS` reading. In force:** (i) the pinned source's `ALL_TOOLS` array **is longer than `54`**,
  and the **derivation site of the source-verified reading is chapter 10's parity table** — the table
  enumerates the tool set **1:1** with `ALL_TOOLS` in `ALL_TOOLS` order, so **its row count IS the
  reading**, and the table's own cells are the authority a reviewer re-derives from
  (`src/main/mcp-server.ts:1787-1869`, read against the chapter-10 table); (ii) this spec **prints no
  replacement figure, deliberately** — the pinned tree's own test-side readings of the array's length
  are **not uniform across files**: `tests/unit-h8-operator-editor.test.ts:1264-1273` and
  `tests/blind-unit-ud6-query-document-filters-greens.test.ts:536-537` assert an **equality**, while
  `tests/blind-unit-ujr1-get-journal-greens.test.ts:502` asserts only a **lower bound** — so a spelled
  number would re-introduce exactly the drift `F-16` found. **The derivation site is pinned and the
  figure is read from it**: the parity table's row count, over `ALL_TOOLS`' membership; (iii) **`55`, the `54`
  and every other spelled tool figure are superseded**: `ui-overhaul.md` §4.11 is self-annotated-stale
  and is not a count source (§5.9(1)); (iv) **the restated rule: no page prints a tool count in
  prose** — a page cites `ALL_TOOLS` joined to `TOOL_GROUPS`/`ToolGroup` and prints nothing (§5.1(1a),
  `AC-27`). The second half of the superseded entry is unchanged and still holds: the two
  group-map-only names are **not** in `ALL_TOOLS` and are recorded as their own table row with that
  status.⟩
- **`X-4` — "one-click `Remove` / `Set default`" is not the control.** `AMENDMENT A` `R-10` and the
  critique (`C-13`…`C-16`) describe registry `Remove` / `Set default` as one-click. The source:
  every destructive registry op goes through a **two-phase** confirmation — `remove`, `rename`,
  `setDefault` and `renameDefault` each return `{ confirmationRequired: true, summary }`
  (`src/main/mcp-server.ts:1193-1245`) and the strip's `Confirm` re-sends the op with
  `confirmed: true` (`src/renderer/sidebar-panes.ts:3658-3688`); only `add` applies directly.
  **Following the source:** the warning states the two-phase behaviour, names `Add store` as the
  one-click exception, and quotes the strip's own summary text for what each destructive op strands.
  "One-click and re-binding" is **not** copied into the guide.
- **`X-5` — the proposal's own chapter arithmetic is inconsistent.** Its §4 head caps the set at
  "one index + 8 guides" while the table enumerates nine rows, and its row numbering orders search
  before import/stores, against its own filenames; `AMENDMENT B` item 1 raises the cap to 9 and
  splits two chapters without renaming the rest. **Following the source (the reshape's own file
  list) and the review's §3:** §5.1(1) is the single naming authority, the split is applied as
  `04`…`10`, and the discrepancy is recorded here so no chapter author guesses. **⟨AMENDED
  2026-09-28: the supervisor ruling supersedes the `AMENDMENT B` figure quoted above, which stays
  visible as the pre-ruling record — `AMENDMENT B` item 1's “cap = 9” is *not* the in-force cap. The
  in-force arithmetic is §5.1(1)'s: index + **10** chapters, because both splits land (`04`/`05` and
  `08`/`09`), and the admission test guards an **eleventh** page. `AC-1` and `AC-12` carry the
  in-force reading.⟩**
- **`X-10` — the import outcome's *success* half is unreachable, and only half of the gap was
  spined.** ⟨ADDED 2026-09-28 by the gate-2 reviewer loop, finding 12 — this entry is the recorded
  contradiction behind the new `S-14` source row.⟩ The source shows the fail-loud half plainly:
  `runImportSelection` broadcasts `IPC_IMPORT_RESULT` with `{ ok: false, reason:
  'no-markdown-files' }` or `{ ok: false, reason: 'cap-exceeded', cap }` and never a truncated
  import (`src/main/main.ts:183-199`). The **success** half is a different matter: the same
  `broadcastImportResult` call is the *only* sender (`:184-186`) and `IPC_IMPORT_RESULT`
  (`src/shared/types.ts:862`) is referenced by **no renderer file**, so the `ok: true` payload has no
  subscriber and no user-visible success outcome exists. **Following the source:** chapter 04 and
  chapter 09's “missing import outcome” limit state the absence and cite `S-14`, whose
  `symbol/label (verbatim)` cell names the channel and the searched path set (§5.9(3)); no page may
  document a success confirmation, and the two halves are never collapsed into “the import is silent”
  (`W-5`(1)).
- **`X-11` — a page cited the canonical contract for a sentence it does not carry (gate 4, `F-3`; and
  `F-10`'s second half).** ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 2 (`F-10`) — this
  is the register row `F-10` demanded **instead of** widening the map over a mistake.⟩
  **Claimed:** chapter 06's evidence row `C06-045` cited `docs/specs/gnosis.md` for the *“**Absent
  `mode` ⇒ `Flat`**”* default (and its footer listed `gnosis.md` as a source of the retrieval-mode
  reading). **The source shows:** that sentence is **not** in `gnosis.md` — the absent-`mode` default is
  pinned by this repository's **`docs/specs/engine-wire-contract.md`**, which is `S-7`'s file. Gate 4's
  `F-3` records the same finding for the same row. **Following the source:** the row **re-cites `S-7`**
  (`engine-wire-contract.md`) and the chapter's footer is corrected; `S-16` (`gnosis.md`) is admitted
  to the map **beside** this correction, never around it, and is used only for the material `gnosis.md`
  actually carries. **Page(s) corrected:** `06` (`C06-045`, and the footer's source list).
  **A page that keeps the `gnosis.md` citation for the absent-`mode` default is an `AC-36` finding.**
- **`X-12` — the layout resize gutters are not reachable in the assembled app (gate 6, `C02-045`,
  `F-3`).** ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 6⟩ **Claimed (page side):** the
  window chapter's spine carries resize gutters as a live user affordance. **The battery shows:** all
  **four** `.gutter[data-zone]` elements measured **`display:none` / `0×0` and unhittable**, with no
  resize cursor anywhere in the window — so **resizing is unreachable**, and the gesture selector
  (`GESTURE_SELECTOR = '.gutter[data-zone], .pane-collapse-toggle'`, `src/renderer/renderer.ts:326`)
  matches only those hidden elements. **Following the live observation (and the page text it
  corrects):** the chapter stops presenting the gutters as an available affordance and states what is
  true instead; the app-side divergence is filed for the Astrographer repo. **Page(s) corrected:** `02`
  (the zone-layout / gutter material and its `live-unverified` row). **Finding id:** `F-3`; the live
  row is `C02-045`. **Corrected by:** page fix **and** app-side filing.
- **`X-13` — a rendered document row does not open the document on a real click (gate 6, `F-7`).**
  ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 6⟩ **Claimed:** the `Documents` pane's tree
  rows open the document they name (the per-document behaviour the editing chapter rests on). **The
  battery shows:** a rendered `data-document-id` row **did not open on a real click** (the row and its
  id prop are authored — `src/renderer/pane-graph.ts:707`, `:766` — but the real click produced no
  open). The row was consequently in the battery's **not-drivable** class for the open-document path.
  **Following the live observation:** the page states the divergence honestly (the rows are authored
  and the open path is not observed to work; no page may assert that clicking a row opens a document);
  the app-side divergence is filed. **Page(s) corrected:** `03`. **Finding id:** `F-7`.
  **Corrected by:** page fix **and** app-side filing.
- **`X-14` — the `+` control is a no-op while a store is focused (gate 6, `F-2`).** ⟨ADDED 2026-09-28
  by the gate-4/gate-6 fix pass, finding 6⟩ **Claimed:** pressing `+` adds a tab. **The battery
  shows:** a hit-tested **real click** on `+` with a store focused **does not open a tab** — the
  new-tab path is a no-op branch. **Following the live observation:** the pages stop asserting that
  `+` adds a tab while a store is focused (and say what is observed instead). **Page(s) corrected:**
  `01` and `02` (both pages carry the tab-chrome prose). **Finding id:** `F-2`. **Corrected by:** page
  fix **and** app-side filing ⟨DEFECTS-REVIEW FIX 2026-09-28, finding 4 — this divergence is filed
  app-side as well as fixed page-side (`docs/HANDOFF.md` and `docs/pending.md` carry it), so this
  clause now reads as `X-12`/`X-13`/`X-15`/`X-16`/`X-17`/`X-18` do; the superseded wording —
  *“Corrected by: page fix.”* — is kept visible here.⟩.
- **`X-15` — the Debug panel paints raw source text instead of its census line (gate 6, `C10-042`,
  `F-8`).** ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 6⟩ **Claimed:** the
  `Debug / agent visibility` panel renders a status/census line. **The battery shows:** the panel
  **paints raw source text** — `src/renderer/secure-panels.ts` pushes the **function** `this.debugText`
  as `content`, so the reader sees a function body, not a census. **Following the live observation:**
  the operator chapter states what the panel actually paints; the app-side defect is filed. **Page(s)
  corrected:** `10`. **Finding id:** `F-8`; the live row is `C10-042`. **Corrected by:** page fix
  **and** app-side filing.
- **`X-16` — the MCP loopback-token gate did not reject a request with no token or a wrong token
  (gate 6, `C10-069`, `F-9`).** ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix pass, finding 6⟩
  **Claimed:** with a loopback token set, a `POST` must carry it or is rejected **before any tool
  runs**, answering `401` (`src/main/mcp-server.ts`; `src/main/security.ts` `authorized()`). The
  source reading is as pinned — and gate 4 cleared the source shape — but **the live gate is what
  settles enforcement**. **The battery shows:** `tools/call` returned **HTTP 200 with no token and
  with a wrong token**, so the gate did **not** enforce. **Following the live observation:** the
  chapter stops presenting the `401` as an enforced user-facing behaviour and states the divergence;
  the app-side defect is filed. **Page(s) corrected:** `10` (the endpoint's auth-gate material and its
  `live-unverified` row). **Finding id:** `F-9`; the live row is `C10-069`. **Corrected by:** page fix
  **and** app-side filing.
- **`X-17` — the shell builds its engine proxies with NO bearer token, so a token-protected engine
  is unreachable from the shell (gate 6, cross-repository finding `F-10`).** ⟨ADDED 2026-09-28 by the
  gate-4/gate-6 fix pass, finding 6⟩ **Claimed:** the shell reaches the engine over the three-step
  base-URL chain (`S-11`), and (dossier `A-6`) the shell does **not** read, send or display the
  engine's per-boot transport token. **The source and the live observation agree and the second half
  has a consequence the pages did not carry:** this repository's engine **requires** its per-boot
  transport token on every request except `GET /engine/status` (`docs/specs/engine-transport-auth-spec.md`,
  consumed in `docs/specs/engine-wire-contract.md` §14.5), while the shell constructs both engine
  proxies with **no** bearer token (`src/main/main.ts:443/452`, `{ baseUrl: resolveEngineBaseUrl() }`
  only; `src/main/engine-rag-store.ts:277-283` makes `auth` optional) — so a **token-protected engine
  cannot be reached from the shell at all**, and the engine panes' unusability has this second cause
  beside the `gnosis` group (`X-2`). **This is a CROSS-REPOSITORY finding:** `docs/HANDOFF.md` already
  records the shell-side adoption as **owed upstream** (dossier row `A-6`), and this register row is
  its guide-side consequence. **Following the source and the live observation:** the engine chapter
  states that reaching a **token-protected** engine is not something the shell does today (the day-one
  explanation does not rest on the group alone), and the operator chapter's two-secrets passage keeps
  its existing rule — no page may claim the shell manages, sends or displays the engine token
  (`AC-24` unchanged). **Page(s) corrected:** `07` (the day-one explanation and the base-URL chain's
  consequence); `10` (`A-6`'s neighbour passage, restated as a consequence, never as a control).
  **Finding id:** `F-10` (the battery's cross-repository finding). **Corrected by:** page fix
  **and** cross-repository filing (owed upstream, per `A-6`).
- **`X-18` — enabling the `gnosis` group opens the app's MCP gate while the engine panes still read
  "the gnosis group is not enabled" (gate 6, `F-6`).** ⟨ADDED 2026-09-28 by the gate-4/gate-6 fix
  pass, finding 6⟩ **Claimed:** enabling the `gnosis` permission group is the remedy that makes the
  engine panes usable (the day-one rule, §5.4(5); `X-2`). **The battery shows:** with the group
  enabled, a `gnosis.*` tool went **`not found` → callable** at the app's MCP gate — so the group
  **is** read at the gate — while the engine **panes still painted** *“…the gnosis group is not
  enabled”*: the two surfaces **disagree**, and the pane's own refusal string survives the remedy.
  **Following the live observation:** the engine chapter states both halves — the group is the
  app-side gate, and the panes' refusal text is what the reader may still see after enabling it — and
  the app-side divergence is filed. **Page(s) corrected:** `07` (the day-one remedy and the quoted
  refusal string); `10` (the group's effect, stated as the observed app-side gate rather than as a
  guarantee about the panes). **Finding id:** `F-6`. **Corrected by:** page fix **and** app-side
  filing.
- **`X-6` — the window title and the nameplate disagree, and the guide reports both.** Not a
  proposal error but a source fact the label-quoting rule must not smooth over: the document title is
  `Provident-Electron` (`src/renderer/index.html:6`) while the visible nameplate is `Astrographer`
  (`:278`) and the landing heading repeats `Astrographer`
  (`src/renderer/pane-graph.ts:1267`). The set quotes **both**, records the mismatch as a known
  limit, and picks no winner.
- **`X-7` — the review's closed verdict vocabulary vs this repo's records.** `F-21` demands the
  equivalence be recorded: where this repository's records use `PROCEED-WITH-AMENDMENTS`, that is
  the equivalent of `APPROVE-WITH-CONDITIONS` in the verdict block, **not** a sixth verdict word.
  The closed five stand. Recorded here so the landing row does not mint a sixth.
- **`X-8` — the critique's id run is not contiguous.** `docs/specs/ag-ug-1-critique.md` prints
  `C-13`…`C-16` and `C-17`…`C-19` but contains no `C-10`/`C-11`/`C-12` rows; the reviews that cite
  "`C-1`…`C-19`" therefore cite three ids that do not exist. **Recorded, not fabricated:** this spec
  discharges every finding the file actually contains (`C-1`…`C-9`, `C-13`…`C-19`) and invents no
  content for the missing ids. If those rows exist elsewhere, a later pass may add them by
  amendment; no chapter may cite them in the meantime.
- **`X-9` — the foundation guide's file count is a recorded reading, not a verified one.** The
  authority-boundary line and the destination clause refer to the foundation's own guide
  (`../Provident-Electron/docs/guide/`). **That path is outside this session's readable set** — a
  directory probe returned "No such file or directory" — so the `16`-file reading is carried from
  `docs/specs/post-division-local-elimination-inventory.md` §"User-facing guide" (a **recorded
  reading**, its own words: pages NOT read). **Following the honesty rule:** no page prints a count
  for the foundation's guide; the boundary clause names the guide and its purpose without a number,
  and the landing pass re-verifies the collision at §5.11(4).

---

## 8. Cross-references

- `docs/specs/ag-ug-1-user-guide-proposal.md` — the reviewed proposal (v1 + `AMENDMENT A` +
  binding `AMENDMENT B`).
- `docs/specs/ag-ug-1-user-guide-set-review.md` — the gate-1 verdict (`APPROVE-WITH-CONDITIONS`);
  §3 the reshape list, §8 the STEP-0 semantics block, §9 the exemptions, §10 the ledger duty.
- **The gate-2 reviewer loop (2026-09-28)** — verdict `DELEGABLE-WITH-FIXES`, 12 findings (3 must-fix,
  9 a-big), **all twelve applied in this file**; the loop's findings are cited inline by number in the
  `⟨AMENDED …⟩` / `⟨ADDED …⟩` annotations of §5.1(1), §5.1(1a), §5.1(4a), §5.2(1), §5.2(5), §5.3(1),
  §5.3(3), §5.3(4), §5.4(1), §5.7(5), §5.7(6), §5.9, §5.10 and §7 (`X-5`, `X-10`). The loop confirmed
  the §7 `X-8` concession (`C-10`/`C-11`/`C-12`) as acceptable, and confirmed that the three §5.11
  exemptions match the gate-1 record verbatim — both are **left as they were**.
- **The gate-4 adversarial audit (2026-09-28, gate 4)** — `docs/specs/ag-ug-1-adversarial-gate-report.md`,
  verdict **`FAIL`**; its 13 page fixes are the page pass's, and its **four `SPEC-REMAND`s are
  discharged in this file** (finding 2 → §5.9(4)/(5) and §7 `X-11`; finding `F-14` → §5.10 `AC-10`;
  `F-15` → §5.10 `AC-12`; `F-16` → §7 `X-3`, §2 item 3, §3 and §5.10 `AC-27`).
- **The gate-6 LIVE battery (2026-09-28, gate 6)** — `docs/specs/ag-ug-1-live-report-2026-09-28.md`,
  **24 PASS / 5 FAIL / 14 not-drivable over the 43 `live-unverified` rows**, layer `assembled
  renderer + live app/engine` (never the envelope). **Its layer and its additive rule are specified at
  §5.12**; its seven registered app-side divergences feed the §7 rows `X-12`…`X-18` and its five FAILed rows are `AC-53`'s
  subject. This is a **record of a run that happened**, not a claim that the set is live-green.
- `docs/specs/ag-ug-1-architecture-review.md` — the architect's ruling; the chapter partition, the
  verification architecture, the staging/drift floor, the adoption ruling, the gate path, and the
  authority-boundary requirement.
- `docs/specs/ag-ug-1-adoption-dossier.md` — the 8 adopted identifiers (`A-1`…`A-8`), all `defined`,
  with the `<HEADLESS>` / `<D4>` / `<D4-CARVEOUT-SCOPE>` / `<MCP-SURFACE-DEFERRED>` / `P-8` and
  transport-token reconciliations.
- `docs/specs/ag-ug-1-validity.md` (`F-01`…`F-25`) · `docs/specs/ag-ug-1-critique.md`
  (`C-1`…`C-9`, `C-13`…`C-19`; see §7 `X-8`).
- `AGENTS.md` — the process gates (items 1/2/4/5/6), the four design constraints, the headless-backend
  relationship.
- This repo: `docs/specs/engine-transport-auth-spec.md` (§7.2/§7.3/§7.4 the spawn-channel token) ·
  `docs/specs/engine-wire-contract.md` (the engine's state/health semantics) · `docs/defects.md`
  (`P-8`, the boot-time-snapshot caveat) · `docs/decisions.md`.
- Astrographer (read-only): the pinned `S-1`…`S-14` paths of §5.9; `docs/specs/ui-overhaul.md`
  (constraints C1–C20 only); `docs/FORKER.md` (the ships-table the landing amends). **The Astrographer
  tree was NOT modified by the gate-6 battery** (its launch used a scratch `--user-data-dir` under
  this workspace), and it remains read-only to this unit (§5.12(2)).
