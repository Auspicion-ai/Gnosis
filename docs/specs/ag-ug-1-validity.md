# `AG-UG-1` — gate-1 record, step 1: **VALIDITY**

- **Input:** `docs/specs/ag-ug-1-user-guide-proposal.md` (v1, as written).
- **Reviewer role:** validity (step 1 of the gate-1 proposal review). **Tool wall:** read/search only —
  this record was returned by the role and filed verbatim by the supervisor (the reviewer cannot write
  files in this session). **Nothing was run; nothing is app-green, envelope-green, store-green or
  live-green.**
- **Date:** 2026-09-28.

## Verdict: `SOUND-WITH-CORRECTIONS`

## Verified TRUE (re-checked against source, not re-litigated)

Launch paths (`package.json` + `scripts/start-app.sh`) · File/View menu labels (`src/main/app-menu.ts`)
· the advanced-search field set (`src/renderer/pane-graph.ts` → `advancedSearchFields`) · the settings
panels (`src/renderer/secure-panels.ts` → `'Security & agent permissions'` / `'Debug / agent
visibility'` / `'Modules / extensions'`) · the store-registry controls (`src/renderer/sidebar-panes.ts`
→ `buildOperatorManageSection`) · MCP `401` + the nine permission groups (`src/main/mcp-server.ts`,
`src/main/security.ts`) · all five R-5 engine clauses (four states, six flags, the state-vs-capability
adjudication, the `P-8` boot-time-snapshot caveat, the absent reranker — checked against
`docs/specs/engine-transport-auth-spec.md`, `docs/specs/engine-wire-contract.md`, `docs/defects.md`) ·
"no end-user documentation exists" · the placement honesty of §7 · the live-layer park.

## Findings

| # | Severity | The defect | Demanded correction |
| --- | --- | --- | --- |
| `F-01` | must-fix | §4 row 6 says "three Gnosis panes + two CRUD panes" (5); the source registers **four** engine panes — `Gnosis Status` (operator scope), `Gnosis Query`, `Gnosis Documents`, `Gnosis Wikis` (9 `registry.register` calls in total) | Correct the count and **state `Gnosis Status`'s operator/modal-only scope** |
| `F-02` | must-fix | §2/R-3 call the import cap "silent"; `src/main/import-directory.ts` pins FAIL-LOUD ("never a silent truncate") and `src/main/main.ts` broadcasts `IPC_IMPORT_RESULT` — the user-visible silence is because **no renderer consumes the channel** | Say exactly that: fail-loud in main, **unrendered** in the UI; drop "silent" as a property of the handler |
| `F-03` | a-big | darwin emits **one** `Import…`; win/linux emit `Import…` + `Import folder…` | R-1 must admit platform-conditional labels |
| `F-04` | must-fix | R-2's "only the OS preference applies" is false as stated: `theme:'system'` is persisted (`src/main/operator-settings-store.ts`) and `resolveTheme` (`src/renderer/theme.ts`) honours an explicit `light`/`dark`; contract row **C1** pins the override | Re-word R-2 to ban a **control**, not the capability: no in-app appearance **control** exists |
| `F-05` | must-fix | No accelerators in `app-menu.ts` is true; the only hits are the vendored `src/shared/menu-template.ts` carry-keys | Scope the accelerator ban to the app's own menu tree |
| `F-06` | a-big | The pane update control is parked (W1-Q12 / `PRUNE-360`) but `gnosis.document.update` is a live MCP tool | The parity table must carry that asymmetry explicitly |
| `F-07` | a-big | The promised parity table source (`ui-overhaul.md` §4.11) is self-annotated stale | Re-derive the parity table from `ALL_TOOLS` + `TOOL_GROUPS`, not from a stale spec section |
| `F-08` | must-fix | R-8 ("every user-visible failure string") is **uncapped** — five `CommitFailure` kinds, pane states, placeholders, the `401` body, console-only diagnostics | Add a census rule + a cap for the troubleshooting set |
| `F-09` | must-fix | "the token" conflates two different secrets: the MCP loopback token (`secure-panels.ts`) and the engine's per-boot spawn-channel token (`engine-transport-auth-spec.md`) | Separate them in the source map and in the guide |
| `F-10`–`F-12` | a-big | The userData file set, the window-title/nameplate mismatch (`<title>Provident-Electron` vs the `Astrographer` nameplate) and which mount hosts the modal have no pinned source row | Add them to the source map |
| `F-13` | a-big | The nine-pane inventory is never enumerated (`Template` is unspined); `View → Panes` ordering comes from `orderPaneCatalog` | Enumerate it in the source map, ordering included |
| `F-14`–`F-15` | a-big | Chapter 6's engine addressing (`resolveEngineBaseUrl`'s three-step chain) and chapter 4's boot outcomes lack a pinned source | Add both |
| `F-16` | must-fix | R-3's "unsupported import selection" collides with the whole-selection fail-loud semantics | State the real behaviour: one bad entry poisons the batch |
| `F-17` | a-big | `ui-overhaul.md` §4.11 says 55 tools; `ALL_TOOLS` lists 54 | Adopt the re-derived count, and cite the discrepancy |
| `F-18` | must-fix | Source row S-8 (the engine's `src/bin/gnosis_server.rs` route table) is not readable in this session | Either strike S-8 or re-point it at the Gnosis **specs** that carry the route table |
| `F-19` | a-big | "no requirement id covers one" is true but understated — 112 `UF-` rows exist and the capability partition (`IMPORT-FS`, `PRUNE-351/360/806/819`) has no documentation id | State it precisely |
| `F-20` | must-fix | Gate numbers 7–12 exist in neither AGENTS.md; gate 9's trio is vacuous for a doc unit here; gate 11's zero-row exemption has no Gnosis home | Map each gate to a **Gnosis** process item, and record the exemptions where Gnosis's own conventions put them |
| `F-21` | must-fix | The §6 verdict vocabulary omits the repo's own landed `PROCEED-WITH-AMENDMENTS` | Record the equivalence; keep the closed five as the verdict words |
| `F-22`–`F-25` | a-big | Blind-greens cannot cover live-only rows · the chapter cap has no guard · R-6's inline honesty clause has no required form · the §7 handoff is under-specified (destination, `FORKER.md` home, stale HEAD) | Add the missing rules; see the critique record for the sharper demands |
