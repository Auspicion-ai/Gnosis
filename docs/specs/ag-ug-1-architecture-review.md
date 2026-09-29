# `AG-UG-1` — gate-1 record, step 3: **ARCHITECTURE REVIEW** (the architect's binding ruling)

- **Role:** architecture reviewer (step 3 of the gate-1 proposal review); architect for this unit.
  **Tool wall:** read/search — this record was returned by the role and filed verbatim by the supervisor.
- **Inputs:** `docs/specs/ag-ug-1-user-guide-proposal.md` (v1 + `AMENDMENT A`/v2) ·
  `docs/specs/ag-ug-1-validity.md` (`F-01`–`F-25`) · `docs/specs/ag-ug-1-critique.md` (`C-1`–`C-19`) ·
  this repository's `AGENTS.md` (full) · read-only source checks in the Astrographer tree.
- **Date:** 2026-09-28.
- **Layer statement:** **nothing was run** — no `cargo test`/`clippy`/`build`, no npm/vitest/Electron
  boot, no script. Nothing here is **app-green, envelope-green, store-green, engine-green or
  live-green**; every factual check below is a verified-by-read of source at the cited path.

## Resolutions

**1 · Two-track structure (`A-1`/`A-2`) — `ACCEPT`, criterion named.** One capped set with a
clearly-separated operator chapter is sufficient; the material must **not** leave the unit. The
two-scope partition is the app's own (`PaneScope = 'app-graph' | 'operator'`,
`src/renderer/pane-registry.ts:12`) and it draws the line at *pane granularity inside one product*, not
at document granularity — exactly two registrations are operator-scoped: `settings`
(`sidebar-panes.ts:1606`) and `gnosis-status` (`gnosis-panes.ts:102`); the other seven are app-graph.
The operator is a *different depth of attention on the same shell*, not a different product.
**The criterion that would force the split:** if Track A acquires a dependency on any Track-B control to
complete a Track-A task, or if a Track-A chapter must define a term that appears in no Track-A chapter
(security groups, transports, the parity table), the operator material leaves the unit as its own
deliverable. **Demanded change:** chapter 02 must record the two scopes and that `Settings` and
`Gnosis Status` are the only operator-scoped registrations, and gate 4 must apply the criterion above
chapter by chapter.

**2 · Chapter partition — `RESHAPE`; the cap rises to 9.** The cut is still mis-cut in three places:
(a) **ch. 02 must not own pane *semantics*** — it carries the census (9 titles, exact,
scope-annotated, in `orderPaneCatalog` order) and the `View → Panes` grouping, while each pane's *what
it does* lives with its subject (ch. 06 for engine panes): one authoritative census, no second pane
table. (b) **ch. 04 is two chapters, and the reviews' demanded content (`C-9`, `F-16` batch poisoning,
corruption outcomes) has no home in it** — split into `04-import-and-store-registry.md` and
`05-your-data-on-disk.md`. (c) **ch. 07's two halves must separate** — the ≤40-entry troubleshooting
*reference* (lookup, keyed by exact string) and the *known-limits* list (narrative, PARKED/OPEN/DECIDED)
have different readers and different success criteria. **A ninth chapter is admitted**, the three-part
admission test (`C-5`) is **confirmed and adopted as required wording**, the cap becomes 9, and each
chapter's one-line `Limits` pointer stays with the known-limits chapter as the only full copy.

**3 · Verification architecture (`R-9`, `R-6`, `A-4`) — `RESHAPE`; preamble + inline marker is not
sufficient as written.** Inline markers alone are unauditable ("per-claim" has no defined granularity)
and the evidence base carries contradictory counts (`F-17`). Required form, checkable with no judgement
calls: **(i)** every claim sits in a chapter **evidence table** with columns
`claim id · artifact path · symbol/label (verbatim) · status`; **(ii)** `status` is a **closed
two-member set** — `source-verified` or `live-unverified` — and inline `[live-unverified]` appears only
where the observable depends on the assembled renderer or the live engine; **(iii)** one declared
certifying gate per chapter, recorded in a single row, never "all chapters verified"; **(iv)** **counts
are not prose** — each chapter's preamble carries a **claim census** (total, `live-unverified` count)
re-derived at the blind gate; **(v)** **absolute counts of external enumerations (tool count, pane
count) are forbidden in prose** — the guide cites the derivation site instead. Gate 5 is the certifying
gate; the blind reviewer's attestation must be a **claim-id list**, not a verdict word.

**4 · Staging and drift (`C-17`, `R-15`) — `ACCEPT` with a demanded floor.** The README must pin the
source repo, branch, exact commit SHA and commit date, the covered path set, the page inventory (pages,
claim totals, `live-unverified` totals) and the destination `<astrographer>/docs/user-guide/`. The
handoff row must carry the copy, the `docs/FORKER.md` **ships-table** entry (a table, per `C-18`), and
the owed re-runs of the blind + live layers in the app's own tree. A drift check **is required**, and
its minimum form is a **recorded manual procedure**: `git -C <astrographer> rev-parse HEAD`,
`git log -1 --format=%cI`, then a re-read of the cited symbols — with the rule that a HEAD mismatch
makes the set **stale and untrusted** until re-verified; **no new script, manifest or tooling artifact
is in this unit's scope** — the machine check belongs to the **landing pass** in the app's repo.

**5 · Adoption (STEP 0) — `ACCEPT`; the trigger is ENGAGED.** It is engaged because these identifiers
are *published to users as reference vocabulary* — a wrong reading misleads a user even though no code
adopts them — and because the trigger is read/write-independent. The dossier's shape for a DOC-LAYER
unit: each row gives source path + row id, the **exact user-visible spelling**, and
`STATUS ∈ {defined, undefined-until-answered}`; there are **no semantics adoptions, no re-points, no
prohibitions relaxed**, and every row must be `defined`. Highest-risk rows (≤8): the two tokens; the
registry `Remove`/`Set default` one-click re-binding; the four states vs the six flags read
independently; `Ready` as a boot-time snapshot; import fail-loud-in-main / unrendered-in-UI; store
`status: failed-corrupt`; `gnosis.document.update` existing as an MCP tool with its GUI control parked;
`<title>Provident-Electron` vs the `Astrographer` nameplate. **Collision risk, named for reconciliation
by row id:** the Gnosis constitution says *Gnosis is a headless backend; no MCP surface, no GUI
surface; D4 parity applies at the shell* (`AGENTS.md` D4) — any sentence reading "Gnosis has a GUI/MCP
surface" is a collision reconciled as `banned by row <D4> for reason <the engine has no surface>;
legitimate in this layer because <the guide documents the SHELL's surface, which proxies the engine>`.

**6 · Gate path for a DOC-LAYER unit in a Rust repository — `ACCEPT` with exact wording.** Path:
`AGENTS.md` item 1 (this gate) → change analysis → item 2 spec gate → (no red/green) → item 4
adversarial → item 5 blind-greens + live-scenario + doc-review → item 6 trio **as an exemption** →
trackers/DONE row → PBT exemption. Exemptions recorded verbatim:

- **TDD** — *"EXEMPT, DOC-LAYER: this unit authorises no code; there is no red set and no green, and
  none is owed."*
- **Property register / PBT** — *"EXEMPT: 0 register rows, 0 attempts, 0 property rows added; no Rust
  source is touched."*
- **Trio** — *"NOT OWED (not green): this unit changes no Rust source, no test, no config and no
  script, so the trio measures no delta. `cargo test` / `cargo clippy` / `cargo build` were NOT run;
  the last recorded reading is CARRIED, not re-measured."*

For a unit that changes no Rust source the trio is **not owed at all** — running it would produce a
reading about someone else's state, and calling it green would be a false-green.

**7 · The biggest unaddressed structural risk — `RESHAPE`; resolved by a boundary declaration.** On
landing, the new guide set will **coexist inside the Astrographer tree with the foundation's own
16-page `docs/guide/`**, which documents the *same* chrome, panes and overlay/gutter/theme machinery
from the *module-contract* side — two guide sets in one tree, near-identical vocabulary, no stated
boundary. That is a reader-misaddressing and second-authoritative-copy risk the destination-collision
rule (`C-17`) does not cover. Resolution: every page's header carries a one-line **authority boundary**
— *"End-user guide for the assembled **Astrographer** app (as launched on this machine). Not
`docs/guide/` — the Provident-Electron foundation's own guide, which documents the vendored
mechanisms' contracts, not this app's behaviour"* — and the README states the same boundary explicitly.

## Reshape the supervisor must apply before the spec gate

1. Restructure to **9 chapters**: split ch. 04 → `04-import-and-store-registry.md` +
   `05-your-data-on-disk.md`; split the troubleshooting reference from the known-limits chapter;
   renumber; cap = 9 (the admission test is unchanged, its wording recorded).
2. Amend the chapter-02 spine: **census only** (9 titles, the two operator-scoped ones annotated);
   semantics relocated to each subject's chapter; a single authoritative pane census.
3. Replace `R-9` with the strengthened verification rule: chapter evidence table, closed
   `{source-verified, live-unverified}` status set, per-chapter certifying gate, claim census, ban on
   prose counts of external enumerations, gate-5 attestation as a claim-id list.
4. Amend `R-15` + the handoff row: README pins repo/branch/SHA/commit-date/covered path set/page
   inventory/destination; drift check = recorded manual procedure with the staleness rule; the machine
   check is owed to the **landing pass** in the app repo.
5. Insert the **STEP-0 dossier** as engaged, vocabulary-only, ≤8 rows, all `defined`, with the D4
   collision reconciled by row id.
6. Record the three exemptions verbatim (§6 above) and the gate map onto `AGENTS.md` items 1/2/4/5/6;
   drop the unmapped gate numbers except as labels for gates 7/8/9.
7. Add the **authority-boundary line** to every page header and to the README, per §7.
