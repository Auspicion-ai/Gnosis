# `AG-UG-1` — STEP-0 ADOPTION DOSSIER (DOC-LAYER)

- **Status:** **STEP-0 input. No code landed. Nothing was run.** No app-green / envelope-green /
  store-green / live-green claim appears here.
- **Serves:** the unit spec `docs/specs/ag-ug-1-user-guide-set.md`, under the gate-1 record
  `docs/specs/ag-ug-1-user-guide-set-review.md` §8.
- **Trigger:** **ENGAGED** (architect ruling, gate-1 step 3 §5): the unit's vocabulary — pane titles,
  control labels, engine state/flag names, env-var and file names, message strings — **originates
  outside this project** and is published to users as reference vocabulary.
- **Citation discipline:** each row cites a readable source (`path` + symbol/row id + `§`/line). The
  "what a wrong reading would mislead" column carries the *ownership/evaluator* information; it never
  stands as a definition.

## §1 The identifier table (8 rows — the cap, and it is FULL; every row `defined`)

| # | Identifier (exact user-visible spelling) | Source citation | What a wrong reading would mislead the user into | `STATUS` |
| --- | --- | --- | --- | --- |
| `A-1` | the nine pane titles — `Documents` · `Links` · `Search` · `Template` · `Settings` · `Gnosis Status` · `Gnosis Query` · `Gnosis Documents` · `Gnosis Wikis`; scopes `app-graph` / `operator` | Astrographer `src/renderer/sidebar-panes.ts` → `registerPanes()` (`:1571`, `:1578`, `:1588`, `:1599`, `:1605`, with `settings` `scope:'operator'` `:1606`); `src/renderer/gnosis-panes.ts:101/107` (`'Gnosis Status'` operator, `'Gnosis Query'` app-graph); `src/renderer/gnosis-crud-panes.ts:220/226`; the scope type `src/renderer/pane-registry.ts:12`; `View → Panes` order via `orderPaneCatalog` (`src/main/app-menu.ts`); the shell-side evaluator is the registry | A rename ("Status", "Wikis") breaks the match-what-you-see path; calling `Settings`/`Gnosis Status` app-graph panes misstates MCP visibility | `defined` |
| `A-2` | `'Loopback token'`, `'Regenerate'`, `'Clear'`, `'Max journal entries'`, `'Apply'`, `'Security & agent permissions'` — the **MCP loopback token** | `src/renderer/secure-panels.ts:197/204/210/211/222/228`, writer `:132` `s.set({ token: … })`; gate `src/main/security.ts` → `authorized` / `applyPatch` / `SecurityGate`; secret store `src/main/security-store.ts` | Conflating it with the engine transport secret (row `A-6`) implies one remedy for two different failures; this token is GUI-only, supplied and evaluated by the shell | `defined` |
| `A-3` | the four engine states — `Ready` · `Starting` · `Degraded` · `Unavailable`, rendered as `State: <state>` | `src/main/engine-rag-store.ts:177` (`HealthReport.state`); derivation `src/main/engine-rag-store.ts:652` (closed set); render `src/renderer/pane-graph.ts:1664`; **a boot-time snapshot** — this repo `docs/defects.md` `P-8` | Reading `Ready` as "all capabilities up"; it is a snapshot taken at boot and is not re-evaluated | `defined` |
| `A-4` | the six subsystem flags — `store` · `graph` · `lexical` · `vector` · `embedding` · `reranker`, rendered `<name>: up` / `<name>: down` | `src/main/engine-rag-store.ts:179-186`; render `src/renderer/pane-graph.ts:1654-1657`; capability semantics = this repo `docs/decisions.md` `SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS` | Assuming the flags track liveness (they track wired capability); assuming `reranker` can read `up` (it cannot — none exists); reading state and flags as one axis | `defined` |
| `A-5` | `Add store` · `Rename default` · `Remove` · `Rename` · `Set default`, and the raw store line `status: loaded` / `status: failed-corrupt` / `status: failed-missing` | controls `src/renderer/sidebar-panes.ts:2807/2762/2775/2783/2790` (default-row rule `:2737-2740`); statuses `src/shared/types.ts:647` (`RagStoreLoadStatus`); producer `src/main/rag-store-directory.ts:278`; the rendered line `sidebar-panes.ts:2675` | `Set default` re-binds the whole UI in one click; `Remove` is one click; `failed-corrupt` means the store boots **empty** over a corrupt file | `defined` |
| `A-6` | the engine **transport token** — `gnosis-server: transport token: <64 lower-case hex>`, one framed stdout line, regenerated every boot | this repo `docs/specs/engine-transport-auth-spec.md` §7.2/§7.3/§7.4; `docs/HANDOFF.md` (the §14.5 consumer appendix); `docs/decisions.md` `GNOSIS-ENGINE-TRANSPORT-AUTH` | **The shell does not read, send or display it:** `src/main/engine-rag-store.ts:277-283` makes `auth` optional and `src/main/main.ts:443/452` constructs the stores with `{ baseUrl: resolveEngineBaseUrl() }` only. A guide that shows the app managing this secret invents a control; the adoption is **owed upstream** | `defined` |
| `A-7` | the import outcome contract: the `512` cap (`MAX_IMPORT_FILES`) with **fail-loud, never a silent truncate**, and a result channel the UI never renders | cap + fail-loud `src/main/import-directory.ts:13-14` (whole-selection poisoning `:177`), `src/main/main.ts:191-199`; channel declared `src/shared/types.ts:862` (`IPC_IMPORT_RESULT`), broadcast `src/main/main.ts:185`; **no renderer subscriber** under `src/renderer/` | Calling the cap "silent" (the *handler* is fail-loud; the *UI* is unrendered), or promising a confirmation the user will never see; one unsupported entry poisons the whole selection | `defined` |
| `A-8` | the title/nameplate mismatch — `<title>Provident-Electron</title>` vs the nameplate `Astrographer` | `src/renderer/index.html:6`; `:278` `<h1 class="app-nameplate">Astrographer</h1>`; landing `src/renderer/pane-graph.ts:1267` | Picking a winner, or telling a user to look for one string when two are visible; it is a recorded known limit, not a guide error | `defined` |

**Row tally:** **8 rows — the cap, and it is FULL.** `defined`: **8**. `undefined-until-answered`:
**0**. **No overflow.** A ninth identifier opens its own dossier.

## §2 The collision block — every hit reconciled BY ROW ID (never by relaxing a prohibition)

**What was checked:** each adopted identifier above was scanned against this repository's
prohibition/vocabulary rows — `AGENTS.md` (the four design constraints, the headless-backend
relationship), `docs/decisions.md` (including `D4-CARVEOUT-SCOPE`, `MCP-SURFACE-DEFERRED`,
`SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS`), `docs/pending.md` (UPSTREAM rows), `docs/defects.md` (`P-8`),
`docs/HANDOFF.md`.

| Hit | Reconciliation |
| --- | --- |
| **`<HEADLESS>`** (`AGENTS.md` §Relationship: *"Gnosis is a pure backend: it has no MCP surface and no GUI surface"*; *"Astrographer is Gnosis's front-end"*) — hit by rows `A-1`, `A-2` (and by every GUI chapter) | **banned by row `<HEADLESS>` for reason `<the engine has no surface>`; legitimate in this layer because `<the guide documents the SHELL's surface — the authorized carrier — and never claims Gnosis has one>`** |
| **`<D4>`** (`AGENTS.md` constraint 4: D4 parity applies at the Astrographer shell; Gnosis itself has no MCP/GUI surface) — hit by row `A-2` and the parity table | **reconciled** — the MCP endpoint, the parity table and every GUI control in the set are **shell-side**; the prohibition stands **unrelaxed** |
| **`<D4-CARVEOUT-SCOPE>`** (`docs/decisions.md`, the GUI-only minimum set) — hit by the parity table | **reconciled** — the carve-outs are **stated, not widened** |
| **`<MCP-SURFACE-DEFERRED>`** (`docs/decisions.md`, PROVISIONAL until each tool's own pass) — hit by row `A-2` and the tool inventory | **reconciled by row `A-6` and the source map** — the inventory is cited as a **derivation site**, never asserted as frozen |
| **`P-8`** (`docs/defects.md`, OPEN — the status surface is a boot-time snapshot) — hit by rows `A-3`/`A-4` | **not a prohibition but a binding limits row** — reconciled as rows `A-3`/`A-4` and mandated in the known-limits chapter |
| **The transport-token adoption** (`docs/HANDOFF.md` §14.5 consumer appendix) — hit by row `A-6` | **reconciled** — no guide text may treat the shell-side adoption as landed; the row records it as **owed upstream** |

**No prohibition is relaxed and no re-name is requested** for any adopted identifier.

## §3 Escalations

**None.** Eight rows, all `defined`, all sourced from files readable in this session; the open-semantics
list is empty and no row was deferred to the spec filing.

## §4 Cross-references

`docs/specs/ag-ug-1-user-guide-proposal.md` (`AMENDMENT A` §5 source map) ·
`docs/specs/ag-ug-1-validity.md` (`F-04`, `F-09`, `F-13`, `F-16`) ·
`docs/specs/ag-ug-1-critique.md` (`C-7`, `C-8`, `C-13`–`C-16`) ·
`docs/specs/ag-ug-1-user-guide-set-review.md` §8 · `AGENTS.md` · `docs/decisions.md` ·
`docs/defects.md` · `docs/HANDOFF.md`.
