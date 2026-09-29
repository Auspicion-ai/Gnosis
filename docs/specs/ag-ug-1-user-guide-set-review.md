# `AG-UG-1` — gate-1 change-analysis review (step 4) → **GATE VERDICT**

- **Proposal:** `docs/specs/ag-ug-1-user-guide-proposal.md` (v1 + `AMENDMENT A`) — the unit is
  **`AG-UG-1`: the Astrographer shell END-USER GUIDE SET** (9 chapters + index), authored in this
  workspace (`docs/user-guide/`) against the read-only Astrographer tree, destination
  `<astrographer>/docs/user-guide/`.
- **Reviewer role:** change analysis (step 4, the last step of the gate-1 proposal review) + STEP-0
  adoption semantics. **Tool wall:** read/search — this record was returned by the role and is filed
  verbatim by the supervisor.
- **Inputs:** the proposal; `docs/specs/ag-ug-1-validity.md` (`F-01`…`F-25`);
  `docs/specs/ag-ug-1-critique.md` (`C-1`…`C-19`); `docs/specs/ag-ug-1-architecture-review.md`
  (step 3, binding); this repo's `AGENTS.md`; the read-only Astrographer tree; `docs/decisions.md`;
  `docs/defects.md` (`P-8`); `docs/HANDOFF.md`; `docs/pending.md`.
- **Date:** 2026-09-28.
- **Nothing was run.** No test, no script, no app launch, no build. **Nothing here is app-green,
  envelope-green, store-green or live-green.**

## Verdict: `APPROVE-WITH-CONDITIONS` — approved **as reshaped** (the step-3 reshape list is binding; the §3 conditions are checkable one by one)

## §1 What the proposal asks

A capped set of end-user guide documents for the shell side of the rebuilt Astrographer app — what a
person sees, clicks and gets back **today**, derived from source — plus an explicit known-limits
record. Authored in this workspace as a staging deliverable (`docs/user-guide/`), source-verified only,
with no code, no test, no config and no script.

## §2 Feasibility verdict

**Feasible as reshaped, and genuinely useful.** The pivotal claims were re-verified in source and hold:
nine `registry.register` sites (5 + 2 + 2) with the exact titles · `PaneScope = 'app-graph' |
'operator'` · `'Loopback token'` / `'Clear'` / `'Regenerate'`, `'Max journal entries'` / `'Apply'` ·
`Add store` / `Rename` / `Remove` / `Set default` / `Rename default` · `'Ready' | 'Starting' |
'Degraded' | 'Unavailable'` with six subsystem flags · `MAX_IMPORT_FILES = 512` fail-loud with
`IPC_IMPORT_RESULT` declared but consumed by **no** renderer subscriber · `'failed-corrupt'` ·
`<title>Provident-Electron</title>` vs the `Astrographer` nameplate · the parked Update control. The
v1 shape was **not** deliverable as written (five must-fix validity rows, nine must-fix critique rows);
`AMENDMENT A` plus the step-3 reshape answer them.

## §3 The reshape the supervisor must apply (checkable)

1. Operator track = the **last** chapter; ch. 02 records both scopes; **split the operator chapter out**
   if any Track-A chapter needs a Track-B control or a Track-B-only term (gate 4, chapter by chapter).
2. **Cap 9**: ch. 02 = **census only** (nine titles, exact, scope-annotated, `orderPaneCatalog` order);
   split `04-import-and-store-registry.md` / `05-your-data-on-disk.md`; split the ≤40-entry
   troubleshooting **reference** from the **known-limits** narrative; the three-part admission test
   recorded verbatim.
3. Per-chapter **evidence table** (`claim id · artifact path · symbol/label (verbatim) · status`);
   status **closed** to `{source-verified, live-unverified}`; inline `[live-unverified]` only for
   assembled-renderer/live-engine observables; **one** certifying gate per chapter; a per-chapter claim
   census; **no absolute counts of tool/pane enumerations in prose** (cite the derivation site);
   gate 5 attests a **claim-id list**.
4. README pins repo / branch / **exact SHA** / commit date / covered path set / page inventory /
   destination; the handoff row carries the copy, the `docs/FORKER.md` **ships-table** entry, and the
   owed blind+live re-runs; the drift check is a recorded manual procedure; the machine check is owed
   to the **landing pass**.
5. Every page header carries the **authority boundary** vs the foundation's `docs/guide/`.
6. The exempted gates are recorded verbatim (§9).
7. **New this pass (from STEP 0):** no chapter may claim the app displays, manages or sends the
   **engine transport token** (dossier row `A-6`); the troubleshooting chapter cites `P-8` for `Ready`
   staleness.

## §4 Preserved / dropped / deferred

**Preserved:** the honest-limits spine; R-1 label truth; R-5 engine honesty (five clauses); the source
map `S-1`…`S-13` with `S-8` struck; per-chapter-pair authoring; the two-track register. **Dropped:** the
`docs/guide/` destination; "silent import cap"; "only the OS preference applies"; "every failure
string" uncapped; the 8-chapter cap. **Deferred:** packaging/installer, an in-app theme control,
in-page Find, accelerators, parked consoles, engine routes that do not exist, and the machine drift
check.

## §5 Costs and benefits

**Benefits:** the app has **no** end-user documentation; the guide converts internal verification work
into user-actionable text and makes the gaps legible instead of surprising. **Costs:** 9 chapters + an
index, one spec, one adversarial pass, one blind pass, per-chapter evidence tables and claim censuses,
and the tracker/handoff rows. **Residual risk:** every claim is `source-verified, not live-verified`
(the app's live layer is recorded `PRECONDITION-FAILED` — `/dev/shm` denial → `SIGTRAP`), which the
layer declaration must carry; the evidence-table overhead is the price of that honesty.
`⟨DEFECTS-REVIEW FIX 2026-09-28, finding 6 — a pointer-only mark; this gate-1 record's verdict
(`APPROVE-WITH-CONDITIONS`) and its § numbering are unchanged by it.⟩` **Superseded in fact by the
contract's amended layer declaration, and pointed at rather than rewritten:** the
`PRECONDITION-FAILED (/dev/shm denial → SIGTRAP)` reading above is this record's **gate-1-era** state.
The **gate-6 live battery of 2026-09-28** subsequently launched the assembled app and a prebuilt engine
and drove them; its readings are recorded **per evidence row** in each chapter's `live evidence` column
and in `docs/specs/ag-ug-1-live-report-2026-09-28.md`, and the **layer** is stated in the contract
`docs/specs/ag-ug-1-user-guide-set.md` **§5.3(8)** and **§5.12**: the set remains **DOC-LAYER,
`source-verified` only**; a live PASS is **additive** and retires no row; **five live rows FAILED** and
are recorded as findings; and **nothing in this set is app-green or live-green** (`AC-51`…`AC-54`). The
residual-risk clause is therefore read **with** that amended layer declaration — the consumer-side half
of the `P-8` refinement, which the pages now carry (a live PASS on the shell's status button is not a
statement about the **engine's** boot-time snapshot) — and not against it.

## §6 Does a better solution exist?

No materially better one within this sandbox. A single-document guide fails the two-reader split;
deferring the set until the app is packaged fails the readers now; a separate repository for the guide
set is out of scope. The reshaped capped set with per-chapter evidence tables and an explicit authority
boundary is the best available construction.

## §7 Final recommendation + verdict path

Proceed **as reshaped**, satisfying §3.
**Verdict path:** gate 1 (`APPROVE-WITH-CONDITIONS`, this record) → **the user's go-ahead** (given:
*"Draft user guide documents…"* + *"Write guide locally"*) → gate 2 spec
(`docs/specs/ag-ug-1-user-guide-set.md`) → authoring per chapter → gate 4 (adversarial, read-only) →
gate 5 (blind greens) → gate 6 (live attempt; park only with a recorded structural reason) → gates 7/8
(proofreader + documentation review) → gate 9 (trio **as exemption**) → trackers / DONE row → the PBT
exemption.

## §8 THE SEMANTICS BLOCK (STEP 0 — MANDATORY)

- **STEP 0 run:** **YES** — trigger **ENGAGED** (identifiers are published to users as reference
  vocabulary; the trigger is read/write-independent).
- **Dossier path:** `docs/specs/ag-ug-1-adoption-dossier.md`.
- **Content-hash snapshot:** `sha256 = d73b99e90ec93ac6fc8b566920a1d98f9bf679eaf0dae7c774650931d72d17b6`
  (taken by the supervisor **after** this pass's write, at this repository's HEAD
  `1c0ea1accab8ce682a3e8a4e1d9049e7f6bada2b`). The hash — not the prose — is what a later pass
  re-checks; any post-gate-1 change to that file requires a recorded amendment row (gate-10 rule).
- **Rows:** **8 of a maximum 8 — the cap, and it is FULL. Every row `defined`.**
- **Open rows:** **none.** **Open-semantics list:** **none** (no overflow).
- **Architect answers owed this pass:** **none.**
- **Effect on the verdict:** **no `BLOCKED-ON-SEMANTICS`**; the delegable verdict stands.
- **Pinned source HEADs for this unit:** Astrographer `post-division-rebuild` @
  `7df7571da78e8ae500b350c540a013a0e94e18dc` (commit date `2026-09-28T21:47:05-05:00`) — the tree the
  guides document; Gnosis `main` @ `1c0ea1accab8ce682a3e8a4e1d9049e7f6bada2b` — the tree the guides are
  staged in.

## §9 The exemptions, verbatim (`AGENTS.md` item mapping: item 3 TDD, item 11 PBT, item 6 trio)

- **TDD** — *"EXEMPT, DOC-LAYER: this unit authorises no code; there is no red set and no green, and
  none is owed."*
- **PBT / property register** — *"EXEMPT: 0 register rows, 0 attempts, 0 property rows added; no Rust
  source is touched."*
- **Trio** — *"NOT OWED (not green): this unit changes no Rust source, no test, no config and no
  script, so the trio measures no delta; `cargo test` / `cargo clippy` / `cargo build` were NOT run;
  the last recorded reading is CARRIED, not re-measured."*

## §10 Ledger/verdict requirements the landing DONE row owes (gate-10 discipline)

The DONE row must cite **§-numbers and row ids** for every claim it asserts — the unit spec's §, the
dossier rows `A-1`…`A-8`, and the tracker row it lands against — and **must not re-quote signatures**:
no re-pasted function/type/const signatures, no re-typed tool or pane lists, no re-stated counts. It
cites the **derivation site** (file + symbol) and this review record, and it carries the three
exemptions of §9 verbatim. It must also state, in the same row, that the staged set is **DOC-LAYER**
and that the app-side landing (copy + `FORKER.md` ships-table entry + the blind/live re-runs) is
**owed**, not done.
