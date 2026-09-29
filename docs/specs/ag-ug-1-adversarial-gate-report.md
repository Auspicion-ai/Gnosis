# `AG-UG-1` — GATE 4: adversarial audit of the guide set (read-only)

- **Role:** adversarial reviewer (gate 4), read-only. **Tool wall:** read/search — the record was
  returned by the role and is filed by the supervisor. **Date:** 2026-09-28.
- **Inputs:** `docs/specs/ag-ug-1-user-guide-set.md` (full, §5.1–§5.11, §7) · the gate-1 records
  (`…-set-review.md`, `…-architecture-review.md`, `ag-ug-1-adoption-dossier.md` rows `A-1`…`A-8`,
  `…-validity.md`, `…-critique.md`) · all eleven pages under `docs/user-guide/` · the pinned
  Astrographer tree @ `7df7571da78e8ae500b350c540a013a0e94e18dc` · this repo's
  `docs/specs/engine-wire-contract.md`, `docs/decisions.md`, `docs/defects.md`.
- **Layer:** **nothing was run** — no app boot, no engine contact, no generator, no script.
  **`PBT audit: NOT APPLICABLE`** — DOC-LAYER, 0 register rows, 0 attempts (recorded exemption); no
  generator was run or simulated. Nothing here is app-green / envelope-green / store-green /
  engine-green / live-green.

## Verdict: **`FAIL`**

Blocking: **`F-1`** (the day-one pane-visibility premise is false) and **`F-2`** (chapter 03 inverts
the representation button's label semantics). Checked-but-failing acceptance checks: `AC-10`, `AC-11`,
`AC-31`, `AC-35`, `AC-36`, `AC-38`, `AC-40`; `AC-12` UNVERIFIED.

## Findings

| # | Severity | Page & location | The defect | The demanded fix | Routing |
| --- | --- | --- | --- | --- | --- |
| `F-1` | **BLOCKING** | `07` lede; `01`; `08` entry 1 | "engine panes … switched on … sitting in the window" is false on a first boot: `applyPersistedPaneVisibility` (`src/renderer/sidebar-panes.ts`) forces every app-graph pane to the first-run default `{search, doc-nav}`, overriding each pane's `enable()` | Say the panes are **registered**; a first-run reader must switch one on first; `08` entry 1 reworded to "registered, visible once switched on" | PAGE-FIX |
| `F-2` | **BLOCKING** | `03` §HTML ⇄ Markdown toggle | "the label on the button is always the form you would switch **to**" — inverted; `editorToolbarContent` sets the content to `representationModeLabel(current)` while `data-target-mode` carries the flip | Delete the clause; the button reads the mode you are **in**; pressing flips to the other | PAGE-FIX |
| `F-3` | must-fix | `06` (`C06-045`) body + footer | Quotes "absent `mode` ⇒ `Flat`" as `docs/specs/gnosis.md` §4.5.1 — that sentence is not in `gnosis.md` (it is pinned by `engine-wire-contract.md`); the footer's source-row claim is also false | Re-cite `engine-wire-contract.md` (`S-7`); correct the footer | PAGE-FIX |
| `F-4` | must-fix | `07` census vs table | Census says 3 `live-unverified` (`C07-024/033/037`) but **every** status cell reads `source-verified` | Set those three rows to `live-unverified` and add their markers | PAGE-FIX |
| `F-5` | must-fix | `01` `C01-028`; `03` `C03-033/036`; `06` `C06-008`; `07` ×3; `08` `C08-015`; `09` `C09-029`; over-marking in `02` (15/7) and `10` (9/8) | `live-unverified` rows with no inline marker (and the reverse: markers without rows) | Add the missing markers; state the marker↔row mapping for multi-marked rows; make both sets agree exactly | PAGE-FIX |
| `F-6` | must-fix | `README` inventory | Page inventory omits per-page totals and the set-wide totals (§5.2(7)/§5.8(1)); "13 of 77" is partial; the re-pin duty is not in the contract | Author the inventory from the ten censuses before gate 5 | PAGE-FIX |
| `F-7` | a-big | `03` kind table; `08` entries 12–13 | Second copies: `03`'s failure-kind table duplicates `08` entries; `08` entries restate `07`'s engine flag semantics | Reduce to a warning + a one-line pointer | PAGE-FIX |
| `F-8` | a-big | `10` §5 | `W-7`'s mandated control-consequence half is absent — the page never says management **refuses** a registry it cannot read | Add the warning + a pointer to `05` | PAGE-FIX |
| `F-9` | a-big | `07`; `02`; `03` | Prose counts of unsanctioned enumerations ("exactly four values", zone counts, mode counts) | Name them; keep numbers only where the spec sanctions them (the pane census) | PAGE-FIX |
| `F-10` | a-big | README, `03`, `06`, `07`, `09`, `10` + footers | Artifacts cited outside the source map (the contract file, `docs/specs/gnosis.md`, `docs/decisions.md`, the dossier) and `S-` rows cited by pages their row forbids | Widen the map (add the artifacts, widen the per-row page lists); where a citation was genuinely wrong, record it in §7 | **SPEC-REMAND** |
| `F-11` | minor | `08` entries 10, 12, 13, 21–25, 32 | 9 of 32 keys are placeholder templates, not the byte-exact rendered string §5.7(2) demands | Key the literal string or label it explicitly `prefix + <substitution>` | PAGE-FIX |
| `F-12` | minor | `04`, `05` | Two Track-B pointer lines where one is allowed; `05`'s `Limits` pointer runs to two sentences | Consolidate | PAGE-FIX |
| `F-13` | minor | `10` §2.1 | The token input "shows the current token value" rests on an unpinned renderer mapping | Mark `[live-unverified]` or cite the mapping | PAGE-FIX |
| `F-14` | minor | spec `AC-10` vs §5.1(1) row 4 | `AC-10` assigns the raw `status:` line to `10` only; the spine gives it to `04` — the pages follow the spine and `AC-10` FAILs literally | Re-scope `AC-10` | **SPEC-REMAND** |
| `F-15` | minor | spec `AC-12` | The admission-test check names no artifact, so its target is ambiguous | Name the artifact (README) or scope it to the spec | **SPEC-REMAND** |
| `F-16` | minor | spec §7 `X-3`, §5.9 | The spec's `54` `ALL_TOOLS` reading is stale — the source carries more names; `10` correctly prints no count and its table is 1:1 with the source | Correct `X-3`/the map's narrative | **SPEC-REMAND** |

## Acceptance-check verdicts (gate 4's share: `AC-1`…`AC-42`)

`AC-1`–`AC-9` PASS · **`AC-10` FAIL** (`F-14`) · **`AC-11` FAIL** (`F-7`) · `AC-12` UNVERIFIED
(`F-15`) · `AC-13` PASS · **`AC-14` FAIL** (`F-1`) · `AC-15`–`AC-30` PASS · **`AC-31` FAIL** (`F-8`) ·
`AC-32` PASS · `AC-33` PASS (`F-11` noted) · `AC-34` PASS (`F-12` noted) · **`AC-35` FAIL** (`F-9`) ·
**`AC-36` FAIL** (`F-10`) · `AC-37` PASS · **`AC-38` FAIL** (`07`'s 3-vs-0 census; README inventory) ·
`AC-39` PASS · **`AC-40` FAIL** (`F-5`) · `AC-41`, `AC-42` PASS.

## The three author-flagged contradictions — adjudicated

**(a) The shared-node strip is unreachable — TRUE.** `interceptSharedCommit` is the only caller of
`detectSharedCommit` and has **no call site**; `commitPageEdit` never calls it. `03`'s wording is
honest and keeps the `Mutate all` warning on its own semantics; the residual (a present-tense control
table) was fixed in the same pass.
**(b) The plain-query submit control is UNVERIFIED — TRUE.** The query box is authored with no handler
and no `Enter` binding, while `pane-search-submit` is registered. `06` marks it UNVERIFIED and invents
nothing.
**(c) The failure kind `not-authorized` is produced by no call site — TRUE.** Exactly one occurrence
in `src/**` (the union declaration). `03`'s note is honest.

## Cleared (the audit's breadth)

Pane titles/scopes and `orderPaneCatalog` order · every store/menu/modal/secure-panel label ·
`Import…` / `Import folder…` and the absence of accelerators · all nine `GROUP_LABELS` · landing,
nameplate/title, empty states, history, commit-failure strings · the search field set and choices ·
`Outgoing crosslinks` / `Backlinks / outlinks` / `(none)` · engine strings (`Gnosis query
unavailable…`, `No edit access…`, `Engine unavailable…`, `No wikis`, `(no engine results)`,
`State:`/`Version:`/`lastError:`, `Document conflict (409)` + the re-read line) · the MCP endpoint
(`3787`, `127.0.0.1`, `/mcp`, `404`/`405`/`401` bodies, transport default, no-token bypass) · registry
confirmations and `module.disable`/`module.enable` carve-out · the `gnosis.document.update` parked row ·
`MAX_IMPORT_FILES` with no printed number, the filter list, dot/symlink/non-recursive rules,
whole-selection poisoning and the unrendered `IPC_IMPORT_RESULT` · commit-on-blur with **no** close
guard (zero matches for `beforeunload`/`setDocumentEdited`) · the theme applied with no write control ·
no `findInPage` · `P-8` and the reranker statement · parked rows · dossier row `A-6` (no page claims
the shell manages the engine token) · the parity table 1:1 in `ALL_TOOLS` order with no printed tool
count · exactly one certifying gate per page, all gate 5 · **no page claims a run, app-green or
live-green** · every page carries the boundary line, the HEAD pin, the four-question preamble and the
layer line.
