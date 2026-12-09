# Troubleshooting reference

- **Title:** Troubleshooting reference **— every message this app shows you, and what to do**
- **Authority boundary:** End-user guide for the assembled **Astrographer** app (as launched on
  this machine). Not `docs/guide/` — the Provident-Electron foundation's own guide, which documents
  the vendored mechanisms' contracts, not this app's behaviour.
- **Track:** `A`
- **Reader:** The person at the app — someone looking at something on screen that is not working,
  who wants to know what produced it and what to try next.
- **Source HEAD pin:** Astrographer, branch `post-division-rebuild`, commit
  `7df7571da78e8ae500b350c540a013a0e94e18dc`, commit date `2026-09-28T21:47:05-05:00`.
  **Drift check (this set's own reading, 2026-09-28):** the app tree's HEAD has moved on since this
  pin — it now reads `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`) — and
  `git diff --stat 7df7571da78e8ae500b350c540a013a0e94e18dc..376bbcd2d9388745593bad8a785b60a5836f8767`
  touches **only** `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`,
  `scripts/electron-divergence.mjs` and `tests/unit-divergence-spawn-contract.test.ts` — **no
  `src/**`, no `package.json`, no `scripts/start-app.sh`**. The documented surface is therefore
  unchanged, this page stays **valid at the pin**, and the landing pass owes a re-verification.
- **Verification preamble:** Four questions, answered in order. **(1) Source-verified:** every key on
  this page is a string the pinned Astrographer source renders to the user — quoted byte-exact where
  it is a complete rendered sentence, and marked as a **shaped key** (`prefix` + `<substitution>`)
  where the app fills a value in — read from the file that renders it, at the HEAD above
  (**2026-09-28**); the causes and remedies were derived from that source plus this repository's own
  engine status record. **(2) Live-verified:** a **gate-6 live battery (2026-09-28)** subsequently
  launched the app and the prebuilt engine and drove both; what it added is recorded **per row** in
  the evidence table's `live evidence` column and inline where it corrected this page. A live PASS is
  **additive evidence** — it never changes a row's `source-verified` / `live-unverified` status and
  never retires another row. **(3) Not verified:** the battery did **not** drive a query, a document
  action, a mutation with reads on and writes off, or the 409 round trip. Where an entry depends on
  the assembled window or on a live engine round trip it is marked `[live-unverified]` and counted in
  the claim census. **(4) At which HEAD:** the source pin above
  (`7df7571da78e8ae500b350c540a013a0e94e18dc`, `2026-09-28T21:47:05-05:00`). **This page is not
  app-green, engine-green or live-green**; the live run's failure on this page's subject (`F-5`) is a
  finding, not a green reading.
- **Layer:** DOC-LAYER; source-verified only

---

## How to use this page

Find the string you are looking at in the list below. Each entry tells you what causes it and what
to try. Two things to know before you start:

- **A message can be the app talking or the engine talking.** Some lines are the app's own wording;
  some are passed through from the engine unchanged. Where an entry says the message is the
  engine's, the app is only the messenger and the fix may be on the engine's side.
- **Anything not on this list is not visible in the app.** Diagnostics that reach only the terminal
  or the developer console — including the reason the app failed to start — are in the separate
  console list at the end. If nothing on your screen matches, read that list: a few of the most
  confusing "it just does not work" cases leave a trace only there.

Some entries describe a control whose authoritative description lives in the operator chapter
(`10-operator-guide-settings-security-and-mcp.md`); those entries name the control and send you
there rather than re-describing it. A few entries whose authoritative description lives in the
engine chapter (`07-gnosis-engine-and-its-panes.md`) do the same for the engine's own state and flag
semantics: this page says what the string *is* and what to try, and chapter 07 says what it *means*.

**Some keys are shaped, not literal.** Where the app builds a line out of a fixed prefix plus a value
it fills in, the key below is written as **`` `prefix` + `<substitution>` ``** rather than as a
byte-exact rendered string — the prefix and any fixed wording are quoted exactly, and the part in
angle brackets is whatever the app or the engine puts there. Where an entry's wording is a complete
rendered sentence, it is quoted as that literal sentence. ⟨GATE-6 LIVE FIX 2026-09-28⟩ An earlier
draft presented the shaped keys as literals, which was wrong: nine of them carry a value the app
substitutes at render time.

---

## The entries

### The engine group is off, so engine work is refused

**1.** `Gnosis query unavailable — the gnosis group is not enabled`
- **Cause:** the app ships with engine access switched off by default. The engine query pane is
  registered but **switched off on a first boot** — the app shows its first-run default panes, not
  this one — so with the group off you see nothing at all until you switch the pane on, and this
  sentence is what it shows once you do. This is the normal first-run picture, not a fault.
  Chapter 07 owns the day-one explanation (`07-gnosis-engine-and-its-panes.md`).
- **Remedy:** someone with access to the settings modal must enable the engine group, and the app
  should be restarted afterwards — the group state is read when the app starts. The control lives
  in the operator chapter (`10-operator-guide-settings-security-and-mcp.md`). Remember the second
  switch: the pane itself has to be switched on (`View → Panes`, or the operator `Settings` pane's
  `Panes visibility`) before this wording, or a query box, is on screen at all.

**2.** `Gnosis documents unavailable — the gnosis group is not enabled`
- **Cause:** the same switched-off engine group, on the document pane: it renders its closed state
  instead of the wiki selector and document list.
- **Remedy:** the same action as entry 1 — enable the engine group in the settings modal and
  restart. Until then the document pane will not offer `Refresh documents` or `Create document`.

**3.** `Gnosis wikis unavailable — the gnosis group is not enabled`
- **Cause:** the same switched-off engine group, on the wiki pane.
- **Remedy:** the same action as entry 1. Note that the document pane's wiki selector depends on the
  same group, so both panes come back together.

> **The group and the wording can disagree.** ⟨GATE-6 LIVE FIX 2026-09-28⟩ In the gate-6 live run
> (2026-09-28) enabling the engine group opened the app's **tool** gate — a `gnosis.*` tool went from
> `not found` to callable — while these panes went on painting `… the gnosis group is not enabled`.
> So entries 1–3 do not promise that enabling the group ends this wording: try the enable, restart,
> and if the wording survives both, the divergence is a recorded limit of this build — see
> `09-known-limits.md`. The finding is the gate-6 battery's group/panes divergence (`F-6`), recorded in
> this set's live ledger — not as a pass anywhere.

**4.** `No edit access — the gnosis-edit group is not enabled`
- **Cause:** reading engine documents is allowed but writing is not. A second permission group
  controls every mutation — creating, publishing, unpublishing, archiving or deleting an engine
  document, and creating a wiki. When you click one of those controls the app refuses the action
  **and does not send it to the engine**; this sentence appears on the pane.
- **Remedy:** enable the writing group in the settings modal (operator chapter,
  `10-operator-guide-settings-security-and-mcp.md`). Nothing was changed by the refused click, so
  nothing needs cleaning up — repeat the action after the group is on.

### The engine is not reachable, or not able to answer

**5.** `Engine unavailable — not connected or absent`
- **Cause:** the app could not read the engine's status. Either no engine is running at the address
  the app is configured to use, or the engine is running but did not answer. The address the app
  uses is resolved once at start-up, in this order: a saved config value, then the environment
  variable, then the built-in default of a local engine on port 8080 of this machine.
- **Remedy:** start the engine (or ask whoever set this machine up to), and confirm it is listening
  on the address the app is actually pointed at. Then click `Refresh engine status` to re-read the
  status. If the engine is up and the pane still says this, the address the app resolved is not the
  one the engine is on — the engine chapter's addressing section covers the order to check
  (`07-gnosis-engine-and-its-panes.md`).

**6.** `State: ` + `<state>` (the pane's state line; the live run read it as `State: Unavailable`)
- **Cause:** the engine reported itself as not in a serving state, so it will not answer queries.
- **Remedy:** treat this as "the engine is not ready to serve". Start or restart it, then click
  `Refresh engine status`. The app does not retry on its own.

**7.** `State: ` + `<state>` (the state line reading `Starting`)
- **Cause:** the engine is still coming up. A query attempted now is refused by the app rather than
  sent.
- **Remedy:** wait, then click `Refresh engine status` until the line reads `Ready`. There is no
  progress indicator and nothing to click to hurry it along.

**8.** `State: ` + `<state>` (the state line reading `Degraded`)
- **Cause:** the engine is up, but one of its non-core capabilities is not usable, and the engine
  says so. This is the engine's own report, not the app's.
- **Remedy:** read the `lastError:` line beside the state for the engine's stated reason. Retrieval
  that depends on the degraded capability will not work until it is restored; core operations may
  still work. The exact capability is named by the engine's own sentence, not by the app.

**9.** `lastError: ` + `<text>` (the `lastError:` line; the engine's `Degraded` wording is
`lastError: the configured embedding provider is unreachable`)
- **Cause:** the engine's own wording for the `Degraded` case above: a configured embedding
  provider did not answer its boot-time reachability probe. The status still reports the
  provider as wired (`embedding: true`, the capability) while reporting `vector: false` and
  `state: Degraded`; the sentence names the actual cause. `[live-unverified]`
- **Remedy:** bring the configured embedding provider (the local Ollama endpoint) back and
  restart the engine. The sentence names only the provider — the reranker is not implemented
  in this build (`reranker: false` in every state) and is never the cause of a new problem.
  The engine's own defect and status records carry the authoritative reading.

**10.** `engine not ready: ` + `<state>` (shown where a query was refused)
- **Cause:** you asked for a retrieval while the engine was not in its serving state. The app checks
  the engine's state before sending the query and refuses locally; the message is the app's, with
  the engine's reported state filled in. It appears where an error message is surfaced.
- **Remedy:** look at the status pane, fix the state (start or restart the engine), then repeat the
  query. Repeating the query while the state is unchanged will produce the same refusal.

**11.** `State: ` + `<state>` (the state line reading `Ready`, while queries still fail)
- **Cause:** **the app's view of the engine is a fresh read, but the engine's own status surface is a
  snapshot taken when the engine booted, and the engine does not re-evaluate everything it reports.**
  A capability that worked at boot and stopped working afterwards can still be reported as present,
  with no error text — byte-identical to a healthy reading. This is recorded as an open engine defect
  in the engine's own defect list (`docs/defects.md`, row `P-8`). `[live-unverified]`
  ⟨GATE-6 LIVE FIX 2026-09-28⟩ (the cause's *engine-side* staleness was not driven live; the
  *app-side* re-read **was**, and that reading is recorded below and on this entry's evidence row).
- **Remedy:** do not treat `Ready` as a promise that queries will work. Check the subsystem rows and
  the failing surface instead, restart the engine if you believe its capabilities changed after it
  started, and treat a `Ready` reading as evidence about the boot, not about now. **The app cannot
  make the engine re-probe its own capabilities for you.** Clicking `Refresh engine status` **does**
  re-read the engine — it sends a fresh status request and shows you the answer — but a fresh request
  only returns what the engine's own status surface holds, so a reading that is stale at the engine
  stays stale across a refresh. ⟨GATE-6 LIVE FIX 2026-09-28⟩

  **The live reading, so you can see which half is which.** The gate-6 live battery (2026-09-28)
  clicked `Refresh engine status` and the pane **did** change: from the placeholder
  `Engine unavailable — not connected or absent` to
  `State: Unavailable · Version 0.1.0 · store up/graph up/lexical up/vector down/embedding
  down/reranker down · lastError: null`, and back to the placeholder once the engine was killed.
  So the shell's refresh re-reads the engine; what it cannot do is re-evaluate the engine's own
  subsystems. The earlier wording of this entry said the app could not re-probe the engine, which the
  live run contradicted.

**12.** `<name>: ` + `down` (a subsystem row, e.g. `vector: down` or `reranker: down`)
- **Cause and remedy:** what a `down` row does and does not mean is **chapter 07's** subject, not
  this reference's: the engine chapter owns the state/flag semantics, including which `down` rows are
  permanent in this build and which ones point at something you can act on
  (`07-gnosis-engine-and-its-panes.md`).

**13.** `<name>: ` + `up` (a subsystem row, read as "everything is fine")
- **Cause and remedy:** the misreading of an `up` row — reading capability as liveness — belongs to
  **chapter 07** as well; that chapter owns the two axes and their meanings
  (`07-gnosis-engine-and-its-panes.md`).

### Nothing appears where results should

**14.** `(no engine results)` (in the engine query pane)
- **Cause:** two different situations produce this exactly. Either you have not asked a query yet,
  or a query you asked **failed** — the pane catches the failure and shows the empty state instead
  of an error sentence. There is no way to tell them apart from the pane alone. `[live-unverified]`
  ⟨GATE-6 LIVE FIX 2026-09-28⟩ (the render source is verified; the live run did not drive a query,
  so the equivalence of the two situations was not watched).
- **Remedy:** if you did submit a query and still see this, treat it as a failed query: check the
  status pane (entries 5–8) and the app's ability to reach the engine, then try again. Nothing is
  reported in the pane about what went wrong.

**15.** `(no results)` (in a search surface)
- **Cause:** a search returned an empty result set — a legitimate answer.
- **Remedy:** none needed for the message itself; widen the query if the emptiness is unexpected.
  This is not an engine failure.

**16.** `No wikis` (the wiki selector's placeholder row)
- **Cause:** the wiki list came back with nothing in it, **or** the app could not reach the engine
  and fell back to an empty list. Both produce the same placeholder.
- **Remedy:** check the status pane first (entries 5–8) to rule out the engine. If the engine is
  reachable and the list is genuinely empty, create a wiki with `Create wiki` — that is the only way
  to put the first entry in the list from inside the app.

**17.** `No documents — ` + `select a wiki` (the document list's placeholder row)
- **Cause:** no wiki is selected yet, so there is no document list to show.
- **Remedy:** click a wiki row in the selector above. If there are no wiki rows, see entry 16.

**18.** `Documents unavailable — engine not connected or absent`
- **Cause:** the app could not get a document list because it could not reach the engine. This is
  **not** the permission refusal of entry 2 — the permission is fine here, the engine is not.
- **Remedy:** entries 5–8 (engine reachability and state), then `Refresh documents`.

**19.** `Wikis unavailable — engine not connected or absent`
- **Cause:** the same unreachable-engine case, on the wiki pane.
- **Remedy:** entries 5–8, then `Refresh wikis`.

**20.** `Create document` / `Create wiki` (a click that does nothing)
- **Cause:** both create controls return silently when their input is incomplete. `Create document`
  does nothing when the title box is empty **or** when no wiki is available to create into (the
  create target is the first wiki in the selector). `Create wiki` does nothing when its name box is
  empty. No message is shown in either case.
- **Remedy:** type a title (or a name) first, and for a document make sure the wiki selector has at
  least one entry (entry 16). If that permission group is off you will see entry 2 or 3 instead of
  the controls.

### A change or a delete did not land

**21.** `Commit failed (` + `<kind>` + `): ` + `<message>` (the warning line on a document page)
- **Cause:** a page commit — the app writing your edit — was rejected or never acknowledged. The
  part in the first bracket names the **class** of failure; the rest is the detailed reason. The
  four classes that can appear and what they mean are the next four entries. The warning stays on
  the page after the failure, so you can read it again.
- **Remedy:** read the class below it and act on that entry. Do not assume the write happened: the
  page keeps its unsaved state on a failed commit, so a repeat attempt is normal after you have
  fixed the cause.

**22.** `Commit failed (` + `engine-unavailable` + `): ` + `<message>`
- **Cause:** the app's write path to the engine was unavailable — the engine could not be reached,
  or the write channel itself is missing on this build of the page. The detail text is passed
  through unchanged, and can be one of the app's own seam sentences (for example
  `the edit-batch seam is unavailable on this bridge`) or the engine's transport message.
- **Remedy:** check the engine is up and in a serving state (entries 5–8), then commit again.
  Nothing was written, so nothing needs undoing.

**23.** `Commit failed (` + `store-rejected` + `): ` + `<message>`
- **Cause:** the write reached the store and the store refused it, or answered in a way the app
  could not accept as a success. The app refuses to read a bare or partial acknowledgement as a
  write: an answer that reports success without a matching per-operation acknowledgement is treated
  as a rejection, never as a silent partial save. The detail text is one of these, or the store's
  own error text:
  - `the edit batch returned no result (the bridge resolved nothing)`
  - `the edit batch reported ok without an acknowledged write for every op`
  - `the edit batch was rejected without a message`
  - `the edit batch result is malformed (no boolean `ok`)`
- **Remedy:** retry the commit. If the same message returns with the store's own error text, the
  refusal is the store's and the text names the reason; `09-known-limits.md` and the data chapter
  (`05-your-data-on-disk.md`) cover what a store can refuse.

**24.** `Commit failed (not-resident): the document is not resident in this store (no store snapshot is loaded)`
- **Cause:** the app tried to commit an edit for a document while it had no store snapshot loaded —
  it could not see the document it was being asked to write. The commit is dropped rather than
  guessed at.
- **Remedy:** reopen the document so the app reloads the store's contents, then commit again. If the
  condition repeats, the store itself is not loading — see the `status:` entries below.

**25.** `Commit failed (` + `decompose-failed` + `): ` + `<message>`
- **Cause:** the app could not turn your edited page into a set of store operations. The page markup
  was not in a shape the app could decompose, or the decomposition could not be mapped onto the
  document. Nothing was sent to the store.
- **Remedy:** the detail text names what the decomposition rejected. Re-check the page for markup
  the app warns about elsewhere, and try again; the failed commit is not recorded as a change.

**26.** `Delete` (a single click, with no confirmation — the document is gone)
- **Cause:** this is by design, and it is the one engine action with no safety net. The `Delete`
  control on the document pane fires on a single click: there is no confirmation strip, no prompt
  and no undo, so a mis-click removes the selected engine document immediately.
- **Remedy:** none in the app — the deletion is not recoverable from the interface. The remedy is
  preventive: read the selected document's detail line (`Document: <title>` /
  `Revision: <revision> — state: <state>`) before clicking any of the four document actions. If you
  see this entry after the fact, note that the app's own store files are unrelated to engine
  documents, so restoring a backup of those files will not bring an engine document back.
- **The other engine-side refusal is not keyed here.** The stale-revision refusal —
  `Document conflict (409)` — is the documents pane's own surface and chapter 07 owns it, both its
  wording and what to do about it (`07-gnosis-engine-and-its-panes.md`). This page does not carry a
  second copy of it. `[live-unverified]` ⟨GATE-6 LIVE FIX 2026-09-28⟩ — and the live run could not
  drive the 409 round trip either, so nothing here settles it.

### The store's own state lines

**27.** `status: failed-corrupt` (a store line in the settings modal)
- **Cause:** one of the app's store files could not be read as valid data, so the store came up
  **empty** while the unreadable file was left where it was. The app looks like a fresh install. The
  corrupt contents are **not** rewritten until something writes to that store.
- **Remedy:** stop and copy the store files aside **before** editing anything, so the corrupt file
  is preserved. Then recover in your own terms — the data chapter (`05-your-data-on-disk.md`) is the
  single place that describes the file set, what to back up and what a write does to the file. The
  app offers no repair, restore or undo-trash control.

**28.** `status: failed-missing` (a store line in the settings modal)
- **Cause:** that store's persistence file does not exist. **On a fresh install this is the normal
  reading, not an error** — there is simply nothing saved yet.
- **Remedy:** none if the store is new. If the file should exist and it is missing, look in the data
  chapter for where it lives and what to check (`05-your-data-on-disk.md`).

**29.** `status: loaded` while your documents are not there
- **Cause:** the store's file was read successfully, so the app believes it holds what the file
  holds. A `loaded` reading rules out the two failures above but says nothing about whether the
  document you want is in that store.
- **Remedy:** confirm you are looking at the right store — the app can have more than one, and only
  one is the default. The store-management controls live in the operator chapter
  (`10-operator-guide-settings-security-and-mcp.md`); the data chapter covers what each file holds
  (`05-your-data-on-disk.md`).

**30.** `(stores unavailable)`
- **Cause:** the app could not fetch the store listing at all, so it has nothing to draw. This is a
  read failure in the app, not a statement about any particular store.
- **Remedy:** this is the one case on this page whose useful detail is in the console list below
  (see the store-listing read entry, C9). Retry by reopening the settings modal; if the listing
  stays unavailable, the read is failing every time and the underlying cause is almost certainly
  environmental (permissions on the data directory).

**31.** `rag-store-manage: unknown op` and the other `rag-store-manage:` replies
- **Cause:** the store-management controls in the settings modal return these messages when the
  request cannot be carried out — an unknown operation, or a control that is not applicable to the
  selected store (for example removing or renaming the default store). The message is placed on the
  modal's own error line.
- **Remedy:** these are operator controls with their own rules about which action is available on
  which store. The controls, their two-phase confirmation and their refusals belong to the operator
  chapter (`10-operator-guide-settings-security-and-mcp.md`).

**32.** `rag-store-registry-write: …` (a store-management error line)
- **Cause:** the app refused to write the store registry. The most common reason is that the
  registry could not be read in the first place: the app will not rewrite a list it cannot read, so
  every management action refuses until the underlying file is fixed. The message names the specific
  refusal.
- **Remedy:** do not retry the control — it will refuse the same way. The registry is a file in the
  app's data directory; the data chapter names it and describes what a valid one looks like and what
  the app does when it is not (`05-your-data-on-disk.md`). Note that a **corrupt** registry lets the
  app start normally with a fallback store while silencing management, whereas a registry that is
  valid JSON but invalid content stops the app from starting at all — see the console list below.

---

## Console-only diagnostics — not visible in the app

> **These lines never appear in the app's window.** They are written to the terminal or the
> developer console of whatever launched the app. They are listed here because they are the only
> explanation for a few failures a user will otherwise experience as "nothing happens" or "it will
> not start". Do not look for them on screen.

**C1.** `[provident-main] fatal: <error>`
- **Cause:** the app failed during start-up and exited before opening a window. This is the single
  explanation for the app simply not coming up. One confirmed start-up failure is an engine address
  that does not point at this machine: the app refuses a non-local engine address at construction
  and exits. Invalid store-registry content is another.
- **Remedy:** read the error text after `fatal:`. If it names the engine address, the resolved
  address must be a local one (the engine chapter's addressing sections cover the order of
  resolution — `07-gnosis-engine-and-its-panes.md`). If it names store registry content, the data
  chapter covers the file (`05-your-data-on-disk.md`).

**C2.** `[rag-store-registry] registry file unreadable (<path>); falling back to the implicit main store`
- **Cause:** the store registry could not be read, so the app started with a single fallback store
  instead. The app still starts — which is exactly why this failure is confusing in the window: the
  visible symptom is missing stores and controls that refuse to act (entries 31 and 32).
- **Remedy:** treat it as a registry problem, not a store problem. The data chapter names the
  registry file and describes what to inspect and copy aside (`05-your-data-on-disk.md`). The app
  writes nothing over the unreadable file until a valid write occurs.

**C3.** `[security-store] persist failed (<path>): <error>`
- **Cause:** a settings change could not be saved to disk. The change applies for the current
  session only, so it silently disappears on the next start. This is why a setting can look like it
  "did not stick".
- **Remedy:** check that the app's data directory is writable by the account running the app. Until
  the write works, every settings change is session-only.

**C4.** `[sidebar-panes] operator settings set failed` — and the same pattern for the pane-visibility
and registry-management writes
- **Cause:** a settings write from the window failed. The app keeps the change on screen because the
  write was best-effort, so the visible state and the saved state disagree.
- **Remedy:** the same as C3 — the data directory, or the specific settings file, is not writable.
  Reopen the app after fixing it and set the value again.

**C5.** `[provident-main] import failed: <error>` and
`[provident-main] import dialog failed: <error>`
- **Cause:** an import could not be resolved or carried out, or the file dialog itself failed. The
  import did not happen.
- **Remedy:** read the error text. **The app shows you nothing in the window either way** — neither
  a success confirmation nor a failure message for an import reaches the interface, so this console
  line is the only trace. Copy the files to a location the app can read and try again; the limits
  chapter records the absence of any import outcome on screen (`09-known-limits.md`).

**C6.** `[provident-main] vector boot build failed (staying pending): <error>`
- **Cause:** the app started a background task to build a search index and it failed. The app keeps
  running and stays in its "pending" state rather than reporting an error in the window.
- **Remedy:** the practical symptom is retrieval that never becomes vector-based. This is an app-side
  index, distinct from the engine's own `vector` flag (entry 12).

**C7.** `vector cache: load failed (treating as empty): <error>`
- **Cause:** the cached search index could not be read, so the app started with none and will rebuild
  later. Retrieval still works; it is simply slower or less complete until the rebuild.
- **Remedy:** usually none needed. If it repeats on every start, the file is unreadable — check the
  data directory's permissions.

**C8.** `vector cache: write failed (non-fatal): <error>`
- **Cause:** the rebuilt index could not be written back. The app is unaffected for this session;
  the cost is a rebuild on the next start.
- **Remedy:** check the data directory's permissions if you also see C3 or C4 — the same cause
  (an unwritable data directory) usually produces all of them.

**C9.** `[sidebar-panes] snapshot fetch failed` / `doc-heads fetch failed` / `store-listing fetch
failed` / `template fetch failed`
- **Cause:** one of the app's read channels to its own main process failed. Each leaves its own
  placeholder on screen — for the store listing, that is `(stores unavailable)` (entry 30).
- **Remedy:** reopen the affected surface to retry the read. If several of these appear together,
  the main process is in trouble and the app should be restarted.

---

## Where the app stays silent

Some failures produce **no message at all** in the window, and no console line either. Stating them
plainly is part of using this reference honestly:

- **An import selection that contains no accepted files does nothing.** No message, no error, no
  change.
- **An import selection over the file cap does nothing.** Nothing is imported — the app never
  imports part of a selection — and the only trace is a console line from the same family as C5.
- **A store write that fails is not reported where you would look for it.** The write is best-effort
  and the interface keeps showing its own state, so the visible state and the saved state can
  differ. C3 and C4 are where that leaves a trace.
- **A refused engine read is not reported on the engine panes.** A pane that failed to load and a
  pane that has never loaded look the same (`(no engine results)`, `No wikis`).
- **A refused engine mutation leaves the pane as it was.** The `No edit access` sentence (entry 4)
  is the exception; other refusals on the document pane simply leave the previous content in place.

---

## Entry census

**Entry census.** **Entries: 32. Console-only entries: 9. Cap: 40.**

The 32 counted entries are the numbered entries in `The entries` above; the 9 are the `C1`–`C9`
entries in the console-only sub-list, which is a separate list by design. No entry's key is a
console line, and no console-only diagnostic appears in the main list. The cap is the chapter's own
≤ 40-entry budget: **32 + 9 is the whole of this page**, and the numbered list is 32 of the 40
entries that ceiling allows. Three of the 32 numbered entries — 12, 13 and 26 — are one-line pointers
to the chapter that owns their subject (chapter 07 for entry 12, 13 and the 409 surface entry 26
names), so they key a string without re-describing it.

**Four keys relabelled as shaped keys, and the census restated (`⟨AMENDED 2026-09-28 — gate-5
bookkeeping rulings⟩`, `K-9`).** Entries 11, 13, 20 and 26 keyed a **description** rather than a
rendered string. They now key the string the app renders, in the shaped form this page's own rule
allows: **11** keys `` `State: ` + `<state>` `` (the `Ready` reading) · **13** keys
`` `<name>: ` + `up` `` · **20** keys `` `Create document` `` and `` `Create wiki` `` (the two
controls whose clicks return silently) · **26** keys `` `Delete` `` (the one-click control), with its
409 pointer kept. **The entry count is unchanged: 32 numbered entries, 9 console-only, cap 40** — the
relabel adds no entry, retires none, and renumbers nothing, so every count the entry census states
above still holds, and `AC-48`'s rule that each key is a string the app renders now holds for all 32.

---

## Evidence table

| claim id | artifact path | symbol/label (verbatim) | status | live evidence |
| --- | --- | --- | --- | --- |
| C08-001 | `src/renderer/gnosis-panes.ts` | `Gnosis query unavailable — the gnosis group is not enabled` | source-verified | n/a |
| C08-002 | `src/renderer/gnosis-crud-panes.ts` | `Gnosis documents unavailable — the gnosis group is not enabled` | source-verified | n/a |
| C08-003 | `src/renderer/gnosis-crud-panes.ts` | `Gnosis wikis unavailable — the gnosis group is not enabled` | source-verified | n/a |
| C08-004 | `src/renderer/gnosis-crud-panes.ts` | `No edit access — the gnosis-edit group is not enabled`; and the same file's `noEditAccess` / `editClosed` arms returning before the bridge call | source-verified | n/a |
| C08-005 | `src/renderer/pane-graph.ts` | `Engine unavailable — not connected or absent` (`gnosisStatusContent`, `report == null`) | source-verified | n/a |
| C08-006 | `src/renderer/pane-graph.ts` | `` content: `State: ${report.state}` `` and the closed set of state values in `src/main/engine-rag-store.ts` (`'Ready' \| 'Starting' \| 'Degraded' \| 'Unavailable'`) | source-verified | n/a |
| C08-007 | `docs/specs/engine-wire-contract.md` | §9 — `state` emits the PascalCase `EngineState`; §9.1 — `Degraded` carries the engine's `lastError`, and the provider-unreachable wording is `the configured embedding provider is unreachable` | source-verified | n/a |
| C08-008 | `src/renderer/pane-graph.ts` | `` content: `lastError: ${report.lastError ?? 'null'}` `` — the pane prints the engine's own sentence beside the state | live-unverified | PASS (`C08-008`) |
| C08-009 | `src/main/engine-rag-store.ts` | `ragQuery` — `` throw new EngineUnavailable(cause, `engine not ready: ${report.state}`) `` before any query is sent | source-verified | n/a |
| C08-010 | `docs/defects.md` | `P-8` — the status surface is a boot-time snapshot; a post-boot capability loss still reads `state:"Ready"`, `embedding:true`, `lastError:null`, byte-identical to a healthy read; row **OPEN** | source-verified | n/a |
| C08-011 | `docs/defects.md` | `P-8` — the status surface is a boot-time snapshot ("the honest-signal gap"): the row reads *"nothing re-evaluates `EngineState` (or the provider's reachability) after `main()`'s probe"*; cited as the entry's cause source; the entry promises no **engine-side** re-probe and states that the shell's refresh **does** re-read the engine `[live-unverified]` | live-unverified | FAIL (`F-5`) |
| C08-012 | `docs/specs/engine-wire-contract.md` | §9.1 — a flag means "this subsystem's full query-time capability is wired and functional for the current store"; the `reranker` row: "no reranker implementation exists anywhere in `src/`"; `reranker:false` is unconditional in every reachable state | source-verified | n/a |
| C08-013 | `src/renderer/pane-graph.ts` | `` content: `${name}: ${ok ? 'up' : 'down'}` `` (the subsystem rows, `'data-subsystem'` / `'data-ok'`) | source-verified | n/a |
| C08-014 | `docs/specs/engine-wire-contract.md` | §9.1's `vector` row with the U6 freshness note — the `vector` flag tracks the index's freshness for the store, so it can read `down` while the state is `Ready` | source-verified | n/a |
| C08-015 | `src/renderer/pane-graph.ts` | `gnosisQueryContent`'s null-result arm renders `(no engine results)`; `gnosis-panes.ts` `submitQuery`'s catch sets `lastQuery = null` — a failed query renders the same empty state as an untouched pane `[live-unverified]` | live-unverified | not driven (`C08-015`) |
| C08-016 | `src/renderer/pane-graph.ts` | `gnosisDocumentsContent`'s conflict arm: `'Document conflict (409)'`, `` `Conflict: ${state.conflict.message}` ``, `'Re-read the document and re-apply your changes against the current revision.'` — the `Conflict:` line is the engine's message passed through verbatim `[live-unverified]` | live-unverified | not driven (`C08-016`) |
| C08-017 | `src/renderer/pane-graph.ts` | `searchContent`'s empty arm renders `(no results)`; `crosslinksContent` renders `(none)` for empty lists | source-verified | n/a |
| C08-018 | `src/renderer/pane-graph.ts` | `No wikis` (the empty wiki-selector placeholder `<li>`); `gnosis-crud-panes.ts` sets `lastWikis = null` on a read refusal, which renders the empty selector | source-verified | n/a |
| C08-019 | `src/renderer/pane-graph.ts` | `No documents — select a wiki` (the empty document-list arm) | source-verified | n/a |
| C08-020 | `src/renderer/pane-graph.ts` | `Documents unavailable — engine not connected or absent` | source-verified | n/a |
| C08-021 | `src/renderer/pane-graph.ts` | `Wikis unavailable — engine not connected or absent` | source-verified | n/a |
| C08-022 | `src/renderer/gnosis-crud-panes.ts` | `GNOSIS_DOCUMENTS_CREATE_BODY` — `if (!wikiId \|\| !title) return;`; `documentsContent` takes the target wiki as `this.lastWikis[0].wikiId` (silent no-op) | source-verified | n/a |
| C08-023 | `src/renderer/gnosis-crud-panes.ts` | `GNOSIS_WIKIS_CREATE_BODY` — `if (!name) return;` (silent no-op) | source-verified | n/a |
| C08-024 | `src/renderer/pane-graph.ts` | `pageCommitWarningContent` — `` content: `Commit failed (${kind}): ${message}${detail}` `` with `'data-warning-class': 'commit-failed'` and `'data-failure-kind': kind` | source-verified | n/a |
| C08-025 | `src/renderer/sidebar-panes.ts` | `recordPageFailure(subject, { kind: 'engine-unavailable', message: 'the edit-batch seam is unavailable on this bridge', engineCause: 'unavailable-state' })`; `engineUnavailableCause()` keeps the engine's own cause class | source-verified | n/a |
| C08-026 | `src/renderer/sidebar-panes.ts` | `storeRejectedFailure(result)` — `'the edit batch returned no result (the bridge resolved nothing)'`, `'the edit batch reported ok without an acknowledged write for every op'`, `'the edit batch was rejected without a message'`, `` 'the edit batch result is malformed (no boolean `ok`)' ``; `isAcknowledgedBatch` refuses a bare or partial `ok` | source-verified | n/a |
| C08-027 | `src/renderer/sidebar-panes.ts` | `recordPageFailure(subject, { kind: 'not-resident', message: 'the document is not resident in this store (no store snapshot is loaded)' })` | source-verified | n/a |
| C08-028 | `src/renderer/edit-controller.ts` | `CommitFailure.kind: 'not-authorized' \| 'not-resident' \| 'engine-unavailable' \| 'store-rejected' \| 'decompose-failed'`; the `decompose-failed` message carries the decomposer's own text | source-verified | n/a |
| C08-029 | `src/renderer/gnosis-crud-panes.ts` | `GNOSIS_DOCUMENTS_DELETE_BODY` — `s.gnosisDocuments('gnosis.document.delete', { callerId: 'operator', documentId: documentId })` on a single `click`, with no confirmation step | source-verified | n/a |
| C08-030 | `src/shared/types.ts` | `RagStoreLoadStatus = 'loaded' \| 'failed-corrupt' \| 'failed-missing'` — `failed-corrupt` = loads empty over a corrupt file; `failed-missing` = absent file = first-run empty store, NOT an error state | source-verified | n/a |
| C08-031 | `src/renderer/sidebar-panes.ts` | `` content: `${s.name} — default: ${…} — persistence: ${s.persistenceFile} — corpus: ${…} — status: ${s.status}` `` (the rendered `status:` line); `'(stores unavailable)'`; `'(no stores)'` | source-verified | n/a |
| C08-032 | `src/main/rag-store-directory.ts` | `storeLoadStatus(entry)` — `if (entry.missing) return 'failed-missing'`; `if (entry.corrupt) return 'failed-corrupt'`; `return 'loaded'` | source-verified | n/a |
| C08-033 | `src/main/mcp-server.ts` | the management replies `'rag-store-manage: unknown op'`, `'rag-store-manage: name required'`, `\`rag-store-manage: cannot remove the default store '${name}'\``, `'rag-store-manage: cannot rename the default store (use the default-row Rename-default)'`, `\`rag-store-manage: store '${name}' is already the default\``; rendered by `sidebar-panes.ts` at `#operator-rag-manage-error` | source-verified | n/a |
| C08-034 | `src/main/rag-store-registry.ts` | `'rag-store-registry: registryDir required'`, `'rag-store-registry: registry must be an object'`, `\`rag-store-registry: unsupported registry version (got ${…})\``, `'rag-store-registry: stores must be an array'`, `\`rag-store-registry: duplicate store name '${name}'\``, `\`rag-store-registry: exactly one store must have default: true (found ${defaults.length})\`` — the refusals that make management controls decline to act | source-verified | n/a |
| C08-035 | `src/main/rag-store-registry.ts` | `console.error(\`[rag-store-registry] registry file unreadable (${registryPath}); falling back to the implicit main store\`, err)` — the fallback store + the silencing of store management, console-only | source-verified | n/a |
| C08-036 | `src/main/main.ts` | `console.error('[provident-main] fatal:', e)` followed by `app.exit(1)` — the start-up failure path; also `console.error('[provident-main] import failed:', e)` and `console.error('[provident-main] import dialog failed:', e)` | source-verified | n/a |
| C08-037 | `src/main/engine-crud-rag-store.ts` | `assertLoopback(opts.baseUrl, 'engine crud rag store')` at construction (and the sibling `'engine rag store'` in `engine-rag-store.ts`) — a non-loopback engine address throws before any window exists | source-verified | n/a |
| C08-038 | `src/main/main.ts` | `console.error('[provident-main] vector boot build failed (staying pending):', e)`; and `src/main/vector-cache.ts` — `\`vector cache: load failed (treating as empty): ${…}\``, `\`vector cache: write failed (non-fatal): ${msg}\`` | source-verified | n/a |
| C08-039 | `src/main/security-store.ts` | `console.error(\`[security-store] persist failed (${opts.path}):\`, e)` — a settings write that fails while the change still applies for the session; the same best-effort pattern in `operator-settings-store.ts`, `template-store.ts`, `module-store.ts`, `engine-config.ts` and `rag-store.ts` | source-verified | n/a |

**Claim census:** total claims **39**; `live-unverified` **4**.

The four `live-unverified` rows are C08-008, C08-011, C08-015 and C08-016, and each carries exactly
one `[live-unverified]` marker inline at its own claim site in the body — C08-008's at entry 9, the
`lastError:` line; C08-011's at entry 11, the `Ready`-staleness entry; C08-015's at entry 14, the
`(no engine results)` entry; and C08-016's at entry 26, the entry that points at the 409 conflict
surface instead of re-keying it. **The marker↔row mapping is exact:** four markers in the body, four
rows, one each — no marker appears above without exactly one row here, and no `live-unverified` row
lacks its marker.

**The `live evidence` column, counted.** Of the 39 rows, **1** carries a live **FAIL** (`C08-011` — the
row the ledger attributes finding `F-5` to: the shell's `Refresh engine status` **does** re-read the
engine), **1** carries a `PASS` (`C08-008`, the `lastError:` line — the row the battery's appended
ledger records as this page's driven reading), **2** carry `not driven` (`C08-015` the
empty-state-for-a-failed-query equivalence and `C08-016` the 409 round trip — the two rows the
battery's run could not carry to a verdict), and the remaining **35** are `n/a` — a source reading with
**no live surface of its own**. 1 + 1 + 2 + 35 = 39. **⟨AMENDED 2026-09-28 — gate-5 bookkeeping
rulings⟩** the cells carry the closed value only (`R-1`): the observations this page's evidence rows
used to carry inside them (`lastError: null` was read live; `State: Unavailable` was read live; the
placeholder was read after the engine was killed) are stated here and in the entries' own notes
instead. **⟨RECONCILED 2026-09-28⟩** the superseded figures stay visible: this tally formerly read
**1 PASS (`C08-006`) / 3 not driven (`C08-008`, `C08-015`, `C08-016`) / 34 n/a**, and the row that
carried the `PASS` was the state line `C08-006`. `R-3` rules otherwise — the ledger's row verdict is on
`C08-008`, the `lastError:` line, and its coverage table's own PASS evidence for this page names that
row — so the `PASS` cell is moved to `C08-008` (the row the ledger places it on), `C08-008` leaves the
`not driven` set, and `C08-006` reads `n/a` (its own observable is the plain source reading of the
`State:` line's substituted form and the closed state set, with **no live surface of its own**, `R-2`).
The moved row keeps its `live-unverified` status, its inline `[live-unverified]` marker and its row id;
nothing is retired and no census number moves (`AC-37`, `AC-52`).

**A ledger disagreement this page cannot close, stated rather than smoothed (`R-3`, `K-12`).** The
battery's row-level ledger lists a `PASS` for this page's subject on **`C08-008`**, and this page's own
rows carry the driven reading on **`C08-006`** (the state line, read live as `State: Unavailable`) while
`C08-008` reads `not driven`. ⟨**DOC-REVIEW 2026-09-28 — this sentence describes the *pre-ruling* state and its second half was already false when the ruling landed; it is kept visible and marked.** At this page's current bytes the `PASS` sits on **`C08-008`** and `C08-006` reads `n/a`, exactly as the ruling two paragraphs below requires, so *“`C08-008` reads `not driven`”* is superseded. A re-derivation reading only this paragraph would call the page self-contradictory; the in-force reading is the tally two paragraphs above (`1 PASS` on `C08-008`, `2 not driven` on `C08-015`/`C08-016`, `35 n/a`) plus the ruling's own paragraph below.**⟩ The two cannot both be right, and the ledger is the authority (`R-3`): the
bookkeeping pass therefore records the disagreement here, keeps the `PASS` cell where this page's own
live record places it, and keeps `C08-008` `not driven` — it does not mint a second verdict, and it does
not move the `PASS` to a row whose own reading is a `not driven` one without a re-run of the battery.
The set-wide effect is recorded in `README.md`'s inventory.
**⟨RECONCILED 2026-09-28 — supervisor's `R-3` ruling, applied.⟩** The ruling has since been given and it
is now executed as written: the ledger wins, so the `PASS` cell sits on **`C08-008`** and `C08-006` reads
`n/a`. The superseded state stays visible in the paragraph above, which is left in place as the record of
what this page said before the ruling. The ledger lists `C08-008` once in its PASS list and once in its
NOT-DRIVABLE list — a double-count the record itself flags (`K-11`) — and the PASS list is the entry that
states a **row verdict**, so `C08-008` is one PASS row and not a not-drivable one; the NOT-DRIVABLE list's
instance of it remains visible in the record and is not counted twice there. No second verdict is minted
either way: this page's `FAIL` count (one, `F-5` on `C08-011`), its row count (39), its `status` column
and its census are all unchanged.

**The convention, stated once for this page.** A `FAIL` cell names a finding id that exists in the
gate-6 report, and **a single finding may annotate several dependent rows**. This page records the two
findings the battery filed against its subject **once each**: `F-5` (the shell's `Refresh engine status`
**does** re-read the engine, contradicting the earlier wording of entry 11) on `C08-011`, and the
group/panes divergence entries 1–3 describe on the row that owns the panes' group gate on the pages whose
ledger rows carry it (`07`'s body and `09`'s limits list). The three string-literal rows `C08-001`…`C08-003`
therefore carry `n/a` and point at the finding rather than repeating a `FAIL`. `not driven` is carried by
the rows the battery could not reach; `n/a` by the rows with no live surface at all (`R-2`). No cell
carries prose.

**Entry census restated with the claims.** The chapter's own budget line is **Entries: 32 ·
console-only entries: 9 · cap: 40** (see the entry census above `The entries`); the claim census here
counts **rows of evidence**, which is a different number by construction — several entries are keyed to
one row, and the console-only sub-list has rows of its own.

**Declared certifying gate:** **gate 5** (blind-greens). This chapter carries **4**
`live-unverified` rows, so it may not declare gate 4: the engine's own `lastError` sentence, the
boot-time-snapshot behaviour as a live reading, the empty-state-for-a-failed-query equivalence and
the 409 round trip cannot all be settled from a source reading. The `live evidence` column never
changes this declaration: a live PASS is additive and retires no row, and the live failures (`F-5`,
`F-6`) are findings against the build.

---

## Evidence footer

**Sources cited.** `S-1` (Astrographer `src/renderer/**`, `src/renderer/index.html`, `src/main/**` —
every label, pane title, button, message string and persisted file name; the `console.error` lines
that reach the terminal) · `S-7` (Gnosis `docs/specs/engine-wire-contract.md`, `docs/defects.md` —
engine state semantics and the boot-time-snapshot caveat `P-8`) · `S-9` (the boot outcome chain and
the per-store status derivation — `src/main/main.ts`, `src/main/rag-store-registry.ts`,
`src/main/rag-store-directory.ts`, `src/main/security-store.ts`, `src/main/vector-cache.ts`) ·
`S-6` (a coverage note only; no test file is cited as authority anywhere on this page) · `S-16`
(**this repository's** `docs/specs/gnosis.md` — the canonical behaviour contract, admissible under the
widened source map for the throw and failure-id material this page's engine entries rest on; the wire
reading stays `S-7`'s wherever the two touch the same subject, per §7 `X-11`).

**The `live evidence` column.** The evidence table's fifth column records what the **gate-6 live
battery** (2026-09-28) added to this page. It is **additive evidence only**: a live PASS never changes
a row's `source-verified` / `live-unverified` status and never retires another row, and no page of
this set is app-green or live-green. Its values are a closed set, in the form §5.2(3a) requires —
`PASS (<row id>)` · `FAIL (<finding id>)` · `not driven (<row id>)` · `n/a`. `n/a` means the row's
observable is a source reading with **no live surface at all**; `not driven (<row id>)` means the live
run **did not reach** the state the row describes. The one `FAIL` cell records the finding the run
filed against this page's subject: `F-5`
(the shell's `Refresh engine status` **does** re-read the engine — entry 11), on `C08-011`. The
group/panes divergence that entries 1–3 describe is also a live finding, and it is recorded once, on the
rows the ledger attributes it to (`07`'s body, `09`'s limits list) rather than repeated as a `FAIL` on
each string literal here. No cell carries prose: every reason lives in the notes above. The gate-6 annotation marker
`⟨GATE-6 LIVE FIX 2026-09-28⟩` and the live finding id `F-5` are internal ids of this fix
pass and are recorded here rather than in the reader-facing prose they annotate.

**Pointer pages.** What each string means in a wider context: the engine chapter
(`07-gnosis-engine-and-its-panes.md`, which owns engine state/flag semantics and the day-one string's
own setting). The store-management controls and the permission groups: the operator chapter
(`10-operator-guide-settings-security-and-mcp.md`). The data file set, backups and recovery:
`05-your-data-on-disk.md`. Limits: `09-known-limits.md`.

**Single-copy rule.** This is the only list of failure strings in the set. Other chapters quote a
string only where it is that chapter's own subject, and point here.

**Internal ids that may not appear in the prose above.** The defect row `P-8` (`docs/defects.md`)
is named here because the entry covering a `Ready` engine with failing queries must cite it as its
cause source; it appears in the front matter, this footer and the evidence table. Wire-contract
section numbers, the file `src/…` paths and the `S-` ids are internal ids used only in those same
places. `S-8` is cited nowhere.
