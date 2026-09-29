# Proposal — `AG-UG-1`: Astrographer shell END-USER GUIDE SET (the rebuilt app's shell side)

- **Status:** **GATE-1 INPUT (DOC-LAYER).** No code, no test, no spec, and no guide below this
  file is authorised by it. Nothing here is app-green, envelope-green, store-green or live-green.
- **Date:** 2026-09-28. **Requested by:** the user (verbatim intent: *"Draft user guide documents
  for Astrographer project implementing the shell-side of the rebuilt app"*), with the placement
  ruling *"Write guide locally"*.
- **Authoring repository:** the **Gnosis** workspace (`docs/user-guide/`). **Target product:**
  **Astrographer** (`/media/ryanr/Shared Files/Projects/Astrographer`), the Electron shell that is
  Gnosis's front end. **Recorded constraint:** the Astrographer checkout lies **outside this
  session's writable workspace**; a write there was **denied by the file sandbox** and the one-shot
  escalation was **rejected by the user**, who then ruled *write locally*. The guide set is therefore
  authored here as a **staging deliverable** whose destination is `<astrographer>/docs/guide/`
  (see §7 placement + the handoff row this unit owes).
- **Roles this document is an input to:** gate 1 — validity ∥ critique → architecture review →
  change analysis (the verdict record is `docs/specs/ag-ug-1-user-guide-set-review.md`).

---

## AMENDMENT A — gate-1 review corrections (**v2**, 2026-09-28)

**Everything in §1–§10 stands except as amended below; §1–§10 are kept verbatim as the reviewed v1
record (`RCA`-style annotate-beside, never a silent rewrite).** The corrections fold in
`docs/specs/ag-ug-1-validity.md` (`F-01`…`F-25`) and `docs/specs/ag-ug-1-critique.md`
(`C-1`…`C-19`). Amended clauses:

**`A-1` — the readers are named, and there are TWO of them (answers `C-1`, `C-2`, `C-3`).** The set
carries two clearly-separated tracks, and the README names each track's reader on its first screen:

- **Track A — USING THE APP** (`01`…`07`). Reader: the person at the app. The register is
  task-oriented and assumes **no** command line. **Launch reality is stated, not assumed** (`C-1`):
  the app is not packaged; it is started from a source checkout by whoever set the machine up
  (`npm run build` + `electron .`, or `scripts/start-app.sh`, which also carries the host's
  sandbox/`/dev/shm` workarounds). Chapter 1 states that plainly and gives the reader a
  "someone already launched it" path plus a short "if you are the one launching it" box.
- **Track B — OPERATING IT** (`08`). Reader: the operator or the agent-supervising human — security
  groups, the loopback token, the module runner, the MCP endpoint and its parity table. It is a
  **separate chapter with its own reader, its own source set and its own success criteria**; the
  Track-A chapters never depend on it. `C-3` is answered inside Track A: chapter 6 explains, **on day
  one**, why four engine panes are enabled by default and can read
  `Gnosis query unavailable — the gnosis group is not enabled`.

**`A-2` — the chapter set, revised (answers `C-4`, `C-5`, `C-8`, `C-9`, `C-19`).** Index + **8**
chapters (cap unchanged: **8**), with the authoritative-copy rule below:

| # | Artifact (`docs/user-guide/…`) | Content spine |
| --- | --- | --- |
| 0 | `README.md` | What this set is; **the two tracks and their readers**; the HEAD/date it was written against and the drift rule; the layer declaration; how to read the limits |
| 1 | `01-getting-started.md` | What the app is; how it is launched on this machine (reality, incl. the unpackaged state); first run and the empty-store landing; window chrome, nameplate and the title the OS shows; the five-minute tour |
| 2 | `02-window-layout-panes-and-tabs.md` | Zones; resize; collapse/minimise; drag-to-zone; **the nine registered panes enumerated with their exact titles and scopes**; `View → Panes`; the tab strip and main-focus; the settings modal (open/close, `Esc`) |
| 3 | `03-documents-and-editing.md` | The Documents tree; the stage; whole-page editing; **commit-on-blur**; the HTML ⇄ Markdown representation toggle; Undo/Redo/History; shared-node fork/mutate; what a failed commit shows |
| 4 | `04-corpus-stores-and-your-data.md` | `File → Import…` / `Import folder…` (per-OS differences); accepted files; the 512-file cap; the store registry (add/rename/remove/set-default/rename-default); **where the data lives on disk, what to back up, and what happens after a corruption or an invalid registry** |
| 5 | `05-search-and-retrieval.md` | The Search pane; each advanced-search field; result rows; "Open in a tab"; the Links pane and hover preview; graph-mode retrieval |
| 6 | `06-gnosis-engine-and-its-panes.md` | Day one: why the engine panes can be disabled-looking; how the shell reaches the engine; the four states and six flags read **independently**; the four engine panes; publish/unpublish/archive/delete; the 409 flow; engine-absent and group-disabled strings |
| 7 | `07-troubleshooting-and-known-limits.md` | **The single authoritative copy** of failure strings; causes and remedies; then the known-limits list (what the app deliberately does not do, what is parked, what is not yet packaged) |
| 8 | `08-operator-guide-settings-security-and-mcp.md` | **Track B.** The settings modal's panels; the security gate (token, nine permission groups, journal cap); modules and the quarantine list; the MCP endpoint (transports, port, auth, `401`); the GUI↔MCP parity table and its carve-outs |

**The admission test (`C-5`) — a ninth chapter must pass ALL THREE or open its own unit:** (i) a
distinct reader; (ii) a distinct source-of-truth set; (iii) no duplication of another chapter's
authoritative copy. **`A-3` — authoritative copy (`C-4`):** failure strings live in chapter 7 **only**;
every other chapter cross-references it. Limits live in chapter 7's list **only**, except the one-line
`Limits` pointer each chapter may carry.

**`A-3` — R-2 and R-3 corrected (answers `F-02`, `F-04`, `F-05`, `F-16`, `C-8`).**

- **R-2 (corrected).** The guide must NOT document: menu **accelerators** in the app's own menu tree
  (none are set — the only hits are the vendored `src/shared/menu-template.ts` carry-keys); an
  in-app appearance/appearance **control** (none exists — the persisted tri-state is *applied*, and an
  explicit `light`/`dark` would override the OS preference, but nothing in the UI writes it; do **not**
  claim the OS preference is the only thing that applies); an in-page Find; a packaging/installer flow;
  an import-status toast or confirmation; a Gnosis "update document" **control** (parked) — while
  noting that `gnosis.document.update` **does** exist as an MCP tool (the asymmetry is a table row, not
  a silence); or any parked console.
- **R-3 (corrected).** State what the user **is and is not told**, for success and failure alike: the
  import path is **fail-loud in the main process** (an uncapped truncation never happens) but its
  result channel is **unrendered in the UI**, so no confirmation, no cap warning and no unsupported-file
  message reaches the user — and one bad entry poisons the whole selection. The store list prints a raw
  `status: failed-corrupt`. Some store writes fail silently. The guide says so.

**`A-4` — new rules (answers `C-6`, `C-7`, `C-13`…`C-16`, `F-08`, `F-09`, `C-17`).**

- **R-9 — the verification-phrasing rule (new).** Every chapter opens with a one-line preamble:
  *what was verified, against what source, at which HEAD and date, and what was NOT verified* — with
  the assembled, rendered behaviour marked `[live-unverified]` inline wherever a claim depends on it.
  The named certifying gate is recorded per chapter. No chapter may imply it was run.
- **R-10 — risk warnings are mandatory (new), minimum set:** blur-only commit with no close guard;
  the unconfirmed engine `Delete`; registry `Remove` / `Set default` being one-click and re-binding
  the whole UI; shared-node `Mutate all` rewriting every owner; the batch-poisoning import rule; and
  the corruption outcomes (a corrupt store boots **empty**; a corrupt registry silences all store
  management; an invalid registry exits before the window opens).
- **R-11 — platform-conditional behaviour is stated (new).** Where behaviour differs by OS (the menu's
  import items, the modal's file/folder selection), the guide says which OS it was written against and
  what differs.
- **R-12 — the two tokens are never conflated (new).** The MCP loopback token (a GUI-managed secret in
  the security store) and the engine's per-boot spawn-channel token (read from the engine's stdout line
  and regenerated every boot) are different secrets with different lifetimes and different remedies.
- **R-13 — the title/nameplate discrepancy is reported (new).** The window/document title reads
  `Provident-Electron` while the app's own nameplate and landing read `Astrographer`; the guide reports
  what the user sees and records the mismatch as a known limit — it does not pick a winner.
- **R-14 — the troubleshooting set is capped and censused (new).** Chapter 7 carries **≤ 40** entries,
  each quoting an exact user-visible string; console-only diagnostics are a separate sub-list; the
  census is stated in the chapter and re-checked at the blind gate.
- **R-15 — the guide set is pinned and drift-guarded (new).** The README pins the source HEAD + date
  and states the drift rule: **a copy whose HEAD no longer matches the app's tree is stale and must be
  re-verified before it is trusted.**

**`A-5` — the source map is extended and corrected (answers `F-01`…`F-18`).** Added/re-pointed rows:
`S-9` the userData file set + the boot outcome chain (`src/main/main.ts`, `src/main/rag-store*.ts`,
`src/main/rag-store-registry.ts`, `src/main/operator-settings-store.ts`) · `S-10` the pane inventory
and `View → Panes` ordering (`src/renderer/pane-registry.ts`, `sidebar-panes.ts`, `gnosis-panes.ts`,
`gnosis-crud-panes.ts`, `src/main/app-menu.ts` → `orderPaneCatalog`) · `S-11` engine addressing
(`resolveEngineBaseUrl`'s three-step chain, `src/main/engine-transport.ts`) · `S-12` the parity table
re-derived from `ALL_TOOLS` + `TOOL_GROUPS` (`src/main/mcp-server.ts`, `src/main/security.ts`) — **not**
from the self-annotated-stale `ui-overhaul.md` §4.11, whose tool count (55) disagrees with `ALL_TOOLS`
(54) · `S-13` the risky-action seams (`src/renderer/cross-document-shared.ts`,
`src/main/rag-store-registry-write.ts`, `src/main/page-diff.ts`) · **`S-8` is STRUCK** (the engine's
`src/bin/gnosis_server.rs` is not readable in this session) and re-pointed at the Gnosis specs that
carry the route table. `S-1` covers the window title/nameplate; `S-3` is used for C1–C20 but never as
a count source.

**`A-6` — the destination is corrected (answers `C-17`, `C-18`, `F-25`).** The staged set's destination
is **`<astrographer>/docs/user-guide/`** — **not** `docs/guide/`, which does not exist there and would
collide with the foundation's 16-page guide. The handoff row owes: the copy, the `docs/FORKER.md`
ships-table entry (it is a **table**, not a row), and re-runs of the blind + live layers in the app's
own repository. The README's HEAD pin (`R-15`) is what makes a stale staged copy detectable.

**`A-7` — gates are mapped to this repository's own conventions (answers `F-20`, `F-21`).** The gate
ids used in §6 are this session's supervisor topology; where this repository's `AGENTS.md` carries a
process item, that item is cited alongside (item 1 proposal gate → the present gate 1; item 2 spec gate
→ gate 2; item 3 TDD → **exempt, DOC-LAYER**; item 4 adversarial → gate 4; item 5 blind-greens +
live-scenario + doc-review → gates 5/6/7/8; item 6 trio → gate 9, **as a regression reading only**;
item 11 PBT → **exempt, 0 rows, 0 attempts, recorded**). The gate-1 verdict vocabulary stays the closed
five; where this repo's records use `PROCEED-WITH-AMENDMENTS`, that is recorded as the equivalent of
`APPROVE-WITH-CONDITIONS` in the verdict block, not as a sixth verdict word.

---

## 1. What the proposal asks

Author a **small, capped, honest set of END-USER guide documents** for the **shell side of the
rebuilt app**: what a person sitting in front of Astrographer actually sees, clicks, types and gets
back — today, from the shipped source — plus an explicit, plainly-labelled record of what the app
does **not** yet do.

The guide is **not** a developer document, **not** an architecture record, and **not** a copy of the
repo's specs. Its evidence is the source of truth; its honesty is its acceptance criterion.

## 2. Audience and scope

**Audience:** a competent non-developer who has just launched the app (or is about to): a wiki
author, an operator, or an agent-driving human supervisor. Assume **no** knowledge of Provident,
provident-ssr, Gnosis internals, the PD-UI adoption program, or the repo's test suite.

**In scope (shell side, as implemented):**

1. Launching the app locally and what it needs (dev launch path, userData location, the optional
   Gnosis engine).
2. Window chrome, zones/layout, panes and their inventory, gutters, collapsing/minimising, the
   native menu (`File → Import…`, `File → Import folder…`, `View → Panes`), the settings modal.
3. Tabs and the main-focus model; the stage; whole-page editing; commit-on-blur; HTML ⇄ Markdown
   representation; Undo/Redo/History; shared-node fork/mutate; the exact commit-failure strings.
4. Import (`.md`/`.markdown`, the 512-file cap) and the RAG store registry (add/rename/remove/
   set-default) plus persistence files and boot behaviours that a user can hit.
5. Search and retrieval: the Search pane, the advanced-search argument surface, result rows,
   opening a result in a tab, the Links pane and hover preview.
6. The **Gnosis engine** chapter: how the shell reaches it, the four engine states and the
   subsystem flags, the Gnosis panes, the 409 conflict flow, and the group-disabled messages.
7. Operator settings, security/agent permissions, modules, and the **MCP** surface with its
   GUI-analogue parity table.
8. A consolidated **troubleshooting** chapter: every user-visible failure string with its cause,
   and a **known-limits** chapter of what is deliberately absent or parked.

**Out of scope:** engine internals and the Gnosis wire contract (only what a shell user sees);
the vendored foundation's own `docs/guide/` (upstream, `../Provident-Electron`); the PD-UI rebuild
program's mechanism adoption (**no unit in it changes what a user can do** — it is internal); the
repo's internal process docs; packaging/distribution (none exists).

## 3. Evidence base — the only admissible sources of truth

Every factual claim in every guide MUST resolve to one of these, read **read-only**:

| # | Source | What it settles |
| --- | --- | --- |
| S-1 | Astrographer `src/renderer/*.ts`, `src/renderer/index.html`, `src/main/*.ts` | Every label, pane title, button, field, message string, menu item, persisted file name |
| S-2 | Astrographer `package.json`, `scripts/start-app.sh`, `opencode.json` | Launch paths, env vars, transports, ports, the engine binary default |
| S-3 | Astrographer `docs/specs/ui-overhaul.md` (constraint table C1–C20) | The per-capability contract the UI was built to |
| S-4 | Astrographer `docs/specs/user-flow-audit-checklist.md`, `docs/specs/live-user-flow-scenarios.md` | The user-reachable action inventory and its observable outcomes |
| S-5 | Astrographer `docs/pending.md`, `docs/defects.md`, `docs/decisions.md` | What is PARKED, what is open, what is DECIDED — the basis of the limits chapter |
| S-6 | Astrographer `tests/**` (filenames + targeted greps) | Whether a behaviour is covered (a coverage note, never a substitute for the source) |
| S-7 | Gnosis `docs/specs/engine-transport-auth-spec.md`, `engine-wire-contract.md`, `docs/defects.md` | Engine state semantics, the readiness probe, the boot-time-snapshot caveat, open engine defects |
| S-8 | The Gnosis engine's own `src/bin/gnosis_server.rs` route table (via the Gnosis specs) | Which engine capabilities exist at all (so the guide promises none that do not) |

**Citation discipline:** `path` + symbol / label / row id / `§section`. Labels and message strings are
**quoted verbatim from source** and attributed to the file that renders them. No invented UI, no
"you can also…" for a control that does not exist.

## 4. The deliverable set (capped: one index + **8** guides)

| # | Artifact (`docs/user-guide/…`) | Content spine |
| --- | --- | --- |
| 0 | `README.md` | What this set is, who it is for, the version/HEAD it was written against, the layer declaration, how to read the limits, the destination note |
| 1 | `01-getting-started.md` | Launch (dev path), first-run screen and landing, window chrome + nameplate, userData files, the optional engine, "what you can do in five minutes" |
| 2 | `02-window-layout-panes-and-tabs.md` | Zones, gutters/resize, collapse/minimise, drag-to-zone, the pane inventory (exact titles), `View → Panes`, the tab strip and main-focus, the settings modal |
| 3 | `03-documents-and-editing.md` | The Documents pane and its tree, the stage, whole-page editing, commit-on-blur, representation toggle, Undo/Redo/History, shared-node fork/mutate, commit failures |
| 4 | `04-import-and-stores.md` | `File → Import…` / `Import folder…`, the accepted file types, the 512-file cap and its silence, the store registry controls, persistence and boot outcomes |
| 5 | `05-search-and-retrieval.md` | The Search pane, the advanced-search fields one by one, result rows, "Open in a tab", the Links pane, hover preview, graph-mode retrieval |
| 6 | `06-gnosis-engine.md` | Engine reachability and config, the four states + six subsystem flags and how to read them together, the three Gnosis panes + two CRUD panes, publish/unpublish/archive/delete, the 409 flow, group-disabled and engine-absent messages |
| 7 | `07-operator-settings-security-and-mcp.md` | Settings modal panels (Security & agent permissions, Debug, Modules), the token/groups/journal, the MCP endpoint (transports, port, auth, 401), the GUI↔MCP parity table, and its documented carve-outs |
| 8 | `08-troubleshooting-and-known-limits.md` | Every user-visible failure string → cause → remedy; the known-limits list (no in-app theme control, import outcome not displayed, no menu accelerators, no packaging, unpromised/parked features) |

The cap is **8 guides + the index**. A ninth subject opens its own unit; it is not folded in.

## 5. Hard authoring rules (each is a review finding if broken)

- **R-1 — Label truth.** Every control label, pane title, menu item, empty-state and error string is
  quoted from source with its file cited. A guide that renames a control is wrong.
- **R-2 — No phantom controls.** The guide must NOT document: menu accelerators (none are set), an
  in-app theme/appearance control (none exists — only the OS preference applies), an in-page Find
  (absent), a packaging/installer flow (none exists), an import-status toast (the outcome is never
  rendered), a Gnosis "update document" control (deliberately parked), or any parked console.
- **R-3 — Silence is documented.** Where the app is silent (an unsupported import selection, a
  cap-exceeded selection), the guide says so plainly and tells the user what they will and will not
  see.
- **R-4 — Limits are first-class.** Each guide carries a `Limits and open items` section; the
  consolidated chapter 8 carries the full list, each entry tied to a PARKED/OPEN/DECIDED source.
- **R-5 — Engine honesty.** Chapter 6 must state: `Ready` does not mean every subsystem flag is
  `true`; state and capability are independent axes; the status surface is a **boot-time snapshot**
  (a post-boot provider loss is not reflected); the vector index can be stale while the engine still
  reads `Ready`; and there is no reranker. It must not promise routes that do not exist.
- **R-6 — Layer declaration.** Every artifact declares **DOC-LAYER**, verifying documented behaviour
  against **source**, and claims nothing app-green or live-green. Where a claim rests on an
  unexercised live surface, it says so inline.
- **R-7 — Audience register.** Second person, task-oriented, no repo jargon (`unit`, `gate`, `RCA`,
  `PD-UI`, `§`) in the user-facing prose; internal ids appear only in the evidence footer.
- **R-8 — Troubleshooting by string.** Failure entries quote the exact UI string so a user can match
  what they see, then give the cause and the remedy.

## 6. Process shape this unit asks for

- **Gate 1** — validity ∥ critique → architecture review → change analysis, with the STEP-0 adoption
  determination in §8 and the closed verdict vocabulary
  (`PROCEED | APPROVE-WITH-CONDITIONS | BLOCKED-ON-SEMANTICS | FLAWED | REJECTED`).
- **Gate 2** — one spec for the set (`docs/specs/ag-ug-1-user-guide-set.md`), with the per-chapter
  skeleton, the terminology table, the source-of-truth mapping, and the acceptance checks.
- **Authoring** — delegated **per chapter pair**, never one inline pass.
- **Gate 4** — read-only adversarial pass over the guides: a label/claim audit against source, plus a
  check that R-1..R-8 hold.
- **Gate 5** — blind greens: an agent that has **not** read the guides derives its own checklist from
  the *source* and independently confirms each guide claim, filing contradictions.
- **Gate 6** — live layer: attempt a real run of the app; if the surface is structurally
  non-exercisable in this environment, record the park reason and file the pending battery
  (**never** park by default, never call a parked battery green).
- **Gates 7/8** — proofreader + documentation review against the actual source.
- **Gate 9** — the trio of this repository as a **regression reading only**.
- **Gate 10/11** — tracker rows; the **DOC-LAYER exemption** from TDD/PBT is recorded explicitly
  (0 register rows, 0 attempts, no red set), never left silent.
- **Gate 12** — the layer statement: this unit verifies **documentation vs source**; it asserts
  nothing about the assembled rendered app beyond what a source reading can establish, and nothing
  about the engine beyond its own specs.

## 7. Placement, and the handoff this unit owes

- Authored at `docs/user-guide/` in **this** workspace (staging), each artifact headed with its
  **intended destination** `<astrographer>/docs/guide/`.
- The unit owes a **pending/handoff row**: *copy the staged guide set into the Astrographer tree,
  add its `docs/FORKER.md` ships/does-not-ship row, and re-run the blind + live layers there in the
  app's own repository* — with the recorded constraint that this session cannot write outside its
  workspace (and therefore cannot itself file the Astrographer tracker rows).

## 8. The STEP-0 adoption question (stated for the reviewer, not answered here)

The guide set's vocabulary — pane titles, menu items, MCP tool names, env-var names, persisted file
names, engine state names — **originates outside this repository** (Astrographer and the Gnosis wire
contract). The change-analysis role MUST therefore:

(a) state the STEP-0 determination (triggered / not triggered, with its reason), and
(b) if triggered, file `docs/specs/ag-ug-1-adoption-dossier.md` with **≤ 8 identifier rows**, each
    with its **source citation** (S-1..S-8 above) and a `STATUS` of `defined` or
    `undefined-until-answered` — the sources are **inspectable in this session**, so a row that is
    answerable from source MUST be answered in this pass and MUST NOT be deferred; and
(c) carry the **collision block**: each adopted identifier checked against this repository's own
    prohibition/vocabulary rows — in particular the Gnosis constitution's rule that **Gnosis is a
    headless backend with no MCP surface and no GUI surface, D4 parity applying at the shell** — and
    each hit reconciled **by row id** (`banned by row <R-id> for reason <Y>; legitimate in this layer
    because <Z>`) or escalated as a re-name request. **No prohibition is relaxed.**

Any row left `undefined-until-answered`, or any open semantics entry, forces the verdict
`BLOCKED-ON-SEMANTICS` with the open list attached **in this pass**.

## 9. Costs and benefits

**Benefits.** The app has **no end-user documentation of any kind** (verified: no guide/manual/help
artifact exists in the Astrographer tree, no requirement id covers one, and the root `README.md` is
developer-facing and stale as a product document). The honest-limits material already exists in the
trackers but is unreadable to a user. A guide set converts a large body of internal verification work
(specs, defect rows, live batteries) into something a person can act on — and makes the app's gaps
legible instead of surprising.

**Costs.** Eight chapters plus an index, each with source verification; one adversarial pass; one
blind pass; one spec; and the tracker/handoff rows. Residual risk: the guides describe a build that
**is not packaged** and whose live layer is currently **recorded PRECONDITION-FAILED**
(`/dev/shm` denial → `SIGTRAP`), so chapter-level claims are **source-verified, not live-verified** —
which is exactly the limitation the layer declaration must carry.

## 10. Non-goals

- No code, no test, no config, and no tracker file beyond the rows this unit's landing owes.
- No editing of the Astrographer tree (unwritable in this session) and no patch of any upstream or
  vendored artifact.
- No engine-side behaviour change and no promise of engine routes that do not exist.
- No re-litigation of the PD-UI rebuild program, and no claim that the rebuild changed any
  user-visible behaviour (it did not).

---

## AMENDMENT B — the gate-1 verdict's binding reshape (2026-09-28)

**The gate-1 verdict is `APPROVE-WITH-CONDITIONS`, approved AS RESHAPED**
(`docs/specs/ag-ug-1-user-guide-set-review.md` §3 + `docs/specs/ag-ug-1-architecture-review.md`
§"Reshape the supervisor must apply"). The following clauses are **binding on the spec and on every
chapter**, and supersede the corresponding v1/`AMENDMENT A` text:

1. **Cap = 9 chapters + the index** (was 8). `04-import-and-store-registry.md` and
   `05-your-data-on-disk.md` are separate; the ≤40-entry **troubleshooting reference** and the
   **known-limits** narrative are separate chapters; chapter 02 owns the pane **census only** (nine
   titles, exact spelling, scope-annotated, `orderPaneCatalog` order) — pane *semantics* live with each
   subject's chapter. The three-part admission test for a tenth chapter stands.
2. **`R-9` is replaced by the evidence-table rule:** every chapter carries an evidence table
   (`claim id · artifact path · symbol/label (verbatim) · status`); `status` is the CLOSED set
   `{source-verified, live-unverified}`; inline `[live-unverified]` only where the observable depends
   on the assembled renderer or the live engine; **one declared certifying gate per chapter**; a
   per-chapter **claim census** re-derived at the blind gate; **no absolute counts of tool or pane
   enumerations in prose** (cite the derivation site instead); gate 5's attestation is a **claim-id
   list**, never a verdict word.
3. **The authority boundary is mandatory on every page and in the README:** *end-user guide for the
   assembled Astrographer app as launched on this machine — **not** `docs/guide/`, the
   Provident-Electron foundation's own guide, which documents the vendored mechanisms' contracts, not
   this app's behaviour.*
4. **`R-15` is strengthened:** the README pins the source repo, branch, **exact SHA**
   (`7df7571da78e8ae500b350c540a013a0e94e18dc`), commit date, covered path set, page inventory (pages /
   claim totals / `live-unverified` totals) and the destination `<astrographer>/docs/user-guide/`; the
   drift check is a **recorded manual procedure** and the machine check is **owed to the landing pass**.
5. **STEP 0 is engaged** and discharged: `docs/specs/ag-ug-1-adoption-dossier.md` — 8 rows, all
   `defined`, open-semantics list empty, the `<HEADLESS>` / `<D4>` collisions reconciled by row id. No
   chapter may claim the app displays, manages or sends the **engine transport token**.
6. **The exempted gates are recorded verbatim** and the gate path is mapped onto this repository's own
   `AGENTS.md` items (`docs/specs/ag-ug-1-user-guide-set-review.md` §9).

