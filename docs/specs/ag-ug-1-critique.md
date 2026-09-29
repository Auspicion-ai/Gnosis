# `AG-UG-1` — gate-1 record, step 2: **CRITIQUE**

- **Input:** `docs/specs/ag-ug-1-user-guide-proposal.md` (v1, as written).
- **Reviewer role:** critique (step 2 of the gate-1 proposal review). **Tool wall:** read/search only —
  this record was returned by the role and filed verbatim by the supervisor. **Nothing was run; no
  app-green / live-green claim appears here or anywhere in this pass.**
- **Date:** 2026-09-28.

## Stance: `NEEDS-REWORK`

## Findings

| # | Severity | The defect | Demanded change |
| --- | --- | --- | --- |
| `C-1` | must-fix | §2's "competent non-developer" **cannot launch the app**: `package.json` carries no packager (only `build`, `start*`, `test`, `battery`, `mcp`), and `scripts/start-app.sh` carries host repairs (SUID-sandbox workaround, `--disable-dev-shm-usage`) | State which sentence that reader can actually execute, and with which command — or rename the reader |
| `C-2` | must-fix | Two audiences in one set: ch.7 (security groups, MCP token, modules) + ch.4's registry + ch.6 are **operator** material | The operator/agent material must leave the end-user guide as its **own track**, or the set needs two documents |
| `C-3` | must-fix | Ch.6 is **not** advanced material: all four engine panes are registered and enabled by default, so a first-run user sees `'Gnosis query unavailable — the gnosis group is not enabled'` | Say which chapter explains that **on day one** |
| `C-4` | a-big | Leaky partition: commit-failure text lives in ch.3 *and* ch.8; engine material is spread over ch.1/4/6; ch.8 is two chapters; limits are duplicated five times | State **which copy is authoritative** on divergence |
| `C-5` | a-big | No admission test for a chapter | State the criterion a ninth chapter must pass |
| `C-6` | must-fix | §3's evidence is authoring source only, §9 concedes the live layer is parked — yet gate 6 pre-authorises the park and gates 4/5 re-read the same source | Demand the **phrasing rule**: a per-chapter source-only preamble + a per-claim marker + the named certifying gate |
| `C-7` | a-big | R-1 freezes the title mismatch (`<title>Provident-Electron` vs the `Astrographer` nameplate) with no discrepancy rule | Add the rule (report what the user sees; flag the mismatch as a known limit) |
| `C-8` | must-fix | R-3 misses the non-silences: the store list prints a raw `status: failed-corrupt`; import **success** is dropped too (`IPC_IMPORT_RESULT` has no renderer subscriber); some writes fail silently (`rag-store.ts`) | Extend R-3 to "what the user is and is not told", success and failure alike |
| `C-9` | must-fix | No rule requires **data location / backup**, yet a corrupt store boots empty, a corrupt registry falls back silently and stops all store management, and an invalid registry exits before the window opens | Add data-location + backup + recovery requirements |
| `C-13`–`C-16` | must-fix / a-big | Missing warnings proportionate to risk: blur-only commit with no close/`beforeunload` guard; engine `Delete` unconfirmed; registry `Remove` / `Set default` one-click and re-binding the whole UI; shared-node `Mutate all` rewriting every owner | Add a risk-warning rule with these as its minimum set |
| `C-17` | must-fix | `<astrographer>/docs/guide/` **does not exist** and collides with the foundation's 16-file guide; no HEAD pin and no drift rule | Fix the destination and add the drift rule |
| `C-18` | a-big | `FORKER.md`'s ships/does-not-ship list is a **table**, not a row | Correct the handoff wording |
| `C-19` | a-big | Silent exclusions a reader will look for and not find: first-run landing, data location, offline behaviour, any keyboard-only path (no accelerators, no `tabindex`/ARIA), OS differences, multi-window, print/export, bug filing, performance/corpus expectations | Add them or record them as out of scope explicitly |

## Answer to the scope question (§4's chapter partition)

The operator/agent material **must leave the end-user guide** as its own clearly-separated track — it
splits the register, the success criteria and the first page. **8 is the wrong cap in both directions**:
too many (the cut is faulty and duplicates the failure text) and too few (**data location and backup**
are end-user subjects with no home). A ninth chapter earns its place only if it *is* that split — not
another subject.
