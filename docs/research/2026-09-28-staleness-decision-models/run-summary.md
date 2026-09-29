# Run Summary — 2026-09-28-staleness-decision-models

## Run Identity

- **runId:** `2026-09-28-staleness-decision-models`
- **createdAt:** `2026-09-28T21:20:52.469Z` (authoritative manifest snapshot)
- **projects:** Gnosis, Astrographer, Emerald, Familiar, Firmament, Solomon,
  Zodiac, Astral (8 projects)
- **preflight:** webSearch enabled (`probedAt: 2026-09-28T21:20:52.469Z`)

## Degraded Posture

Research posture was **nominal**: the preflight web-search capability was
available (`webSearch: true`) and no reduced-capability research mode was
engaged.

**One degraded sub-posture was recorded — documentation persistence.** The P0
docs-persister did not return a verified write of the initial manifest, recorded
as escalation `docs-persist-failed` with `topicId: null`. The effect is
observable in the working tree: the durable `manifest.json` on disk still holds
the **pre-resume** state (`createdAt: 2026-09-28T19:35:34.940Z`, `P5`–`P7`
pending, `gapMarkers: []`, `escalations: []`, plus the supervisor
`resumedAt`/`resumeNote` block), while the authoritative snapshot carried by
this run records the **post-resume** state (`createdAt:
2026-09-28T21:20:52.469Z`, `P0`–`P6` complete, `P7` pending, the escalation
above). Treat the snapshot reproduced in this file as authoritative for run
state; the on-disk manifest is stale pending a persisted re-write.

## Completeness

Phase status at run close:

| Phase | Status |
| --- | --- |
| P0 | complete |
| P1 | complete |
| P2 | complete |
| P3 | complete |
| P4 | complete |
| P5 | complete |
| P6 | complete |
| P7 | complete *(supervisor close-out, 2026-09-28 — see the addendum at the foot of this file; this cell read `pending` at the moment the summary was written)* |

Level-barrier outcomes (P5 / P6):

| Barrier | P5 | P6 |
| --- | --- | --- |
| L1 | complete | complete |
| L2 | complete | complete |
| L3 | complete | complete |
| L4 | complete | complete |
| L5 | complete | complete |
| L6 | complete | complete |

**Overall:** P0–P6 complete; **P7 pending** — the run is **not fully complete**.
All remaining work is confined to phase P7. No phase above P7 was skipped,
deferred, or failed.

Artifacts on disk at the time of this summary:

- `reports/` — 28 report pairs (28 `.md` + 28 `.json`) for topic rows T1–T27
  and T29.
- `levels.json` — 28 rows, recomputed dependency depths: L1 = 11, L2 = 5,
  L3 = 7, L4 = 2, L5 = 2, L6 = 1 (the pre-resume all-level-1 defect is
  corrected; each row preserves its prior value as `levelCorrectedFrom`).
- `notes/` — 5 files (`filled-notes.md`, `verified-notes.md`, and three
  per-topic notes for T8, T11, T12).
- `topics.json` — 29 rows; `topic-extraction.json`, `ingest-log.jsonl` (50
  entries), `injections-ledger.json` present.

## Gap Markers

The authoritative manifest records **no gap markers** (`gapMarkers: []`).

**Reconciliation finding (recorded rather than silently accepted):** the run
directory contains one topic row that is itself marked unresolved —
`T28`, `scopeUnresolved: true`, `uncertainty: true`, titled
"UNRESOLVED ROW — referenced only in 'T2, T3, T5, T6, T7, T10, T18 and
T23-T28 still owe a report', with no describing cross-reference. No title
invented." It is the single topic row of 29 without a report pair in
`reports/`. Since `gapMarkers` is empty, this row is **not** reflected as a gap
marker in the manifest; it is surfaced here so the close-out does not treat it
as covered. It is a P7/close-out reconciliation item, not a P5/P6 barrier
failure.

## Level Barrier Outcomes

All level barriers L1–L6 for **both** P5 and P6 completed successfully (12 of 12
barrier-phase pairs complete). No barrier was skipped, deferred, or failed. The
only partial outcome is the pending phase P7, which is outside the level-barrier
set.

## Escalations

One escalation was recorded for this run:

| # | topicId | reason | detail |
| --- | --- | --- | --- |
| 1 | `null` | `docs-persist-failed` | P0 docs-persister did not return a verified write of the initial manifest |

This is a persistence/plumbing escalation with no topic attached, not a research
content failure; no topic row was blocked by it. Its concrete residual effect is
the stale on-disk `manifest.json` noted under **Degraded Posture**.

## Close-out addendum (supervisor, 2026-09-28)

**P7 completed and the two doc-side reconciliation items above are discharged.**
This addendum is the in-force reading wherever it differs from the body of this
summary; nothing above is deleted.

1. **P7 is complete.** The on-disk `manifest.json` was re-persisted by the
   supervisor's close-out, so the "Degraded Posture" paragraph's claim that the
   durable manifest still holds the pre-resume state is **superseded in fact**:
   the manifest now carries `P0`–`P7` all `complete`, the level barriers
   `P5:L1`–`P5:L6` / `P6:L1`–`P6:L6`, the single P0 `docs-persist-failed`
   escalation above, the `resumeNote`, the authoritative `levels` array and a
   final artifact census. The authoritative-snapshot-vs-disk discrepancy that
   paragraph describes no longer exists.
2. **The artifact census, re-measured at close-out:** `topics.json` **29** rows ·
   `levels.json` **28** rows (+ `parked` [T28], `cycles` []) · `reports/`
   **28** pairs · `injections-ledger.json` **62** entries · `ingest-log.jsonl`
   **50** lines, **0** with `success: true` except one soft `exitCode 0` (the
   pinned `rag-ingester` CLI is absent in this environment — `exitCode 127`
   throughout; bulk-research §5.10's fail-soft posture, no barrier blocked).
3. **`T28`'s disposition is a close-out item, not a research gap — and it is
   now RESOLVED as a park.** Its two candidate scopes were (a) the typed
   spec/test vocabulary and fail-states for a TestWriter (formerly the row the
   30-row extraction numbered `T8`/`T28`) and (b) a wrong-name / mis-expansion /
   provenance-audit row (formerly old `T9`). **(b)'s findings are carried in
   `reports/T1.md`'s marker status and in `T4.md`/`T5.md`/`T7.md`'s
   resolutions; (a)'s substance is carried by `reports/T9.md` (the typed-decision
   vocabulary), `T25.md` (the caps, the overflow rule, the worklist),
   `T26.md` (placement and the tier boundary) and `T27.md` (the decision record
   and the derived-artifact prohibition).** No report is authored for `T28` and
   no scope is invented for it: the row stays `parked`, its reason recorded in
   `levels.json` and here. **No T30 row exists** in the authoritative
   `topics.json` — the 30-row numbering this run started from was superseded by
   the re-extraction recorded in point 4, and nothing may be authored against
   the retired id.
4. **Concurrency hazard, recorded rather than hidden (the reason the id space
   moved).** Two bulk-research passes ran against this run directory between
   **16:40 and 17:38 local**: an earlier pass authored reports `T1`–`T27`, `T29`,
   and a resume pass (driven by the supervisor from the run's own topics/levels
   artifacts, so that no row was renumbered) drove the remainder. The later
   pass's `topics.json` / `levels.json` re-extraction is the **authoritative
   numbering** (29 topics, six levels, `T28` parked); **all 28 reports were
   verified title-by-title against it** — every report's `.md` title matches its
   `topics.json` row — so no report is orphaned, none was regenerated over, and
   no row was re-authored under a stale id. One supervisor delegation prepared
   against the retired 30-row numbering was **killed before writing** for this
   reason (two files that pass would have written — `T28`/`T30` — exist nowhere
   on disk; confirmed absent).
5. **The engine-side close-out is the trackers, not this run:** the intake row
   landed in `docs/pending.md` §SPECULATIVE (`STALENESS-DECISION-MODEL`,
   PARKED SPECULATIVE with its revisit measurement), with **no defect row, no
   decision row, no unit and no code owed**.

