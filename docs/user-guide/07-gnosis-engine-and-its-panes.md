# The Gnosis engine and its panes

- **Title:** The Gnosis engine and its panes **— day one, and every day after**
- **Authority boundary:** End-user guide for the assembled **Astrographer** app (as launched on
  this machine). Not `docs/guide/` — the Provident-Electron foundation's own guide, which documents
  the vendored mechanisms' contracts, not this app's behaviour.
- **Track:** `A`
- **Reader:** The person at the app — someone who has the app open in front of them and wants to
  know why the engine panes look the way they do, and what each engine control does.
- **Source HEAD pin:** Astrographer, branch `post-division-rebuild`, commit
  `7df7571da78e8ae500b350c540a013a0e94e18dc`, commit date `2026-09-28T21:47:05-05:00`.
  **Drift check (this set's own reading, 2026-09-28):** the app tree's HEAD has moved on since this
  pin — it now reads `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`) — and
  `git diff --stat 7df7571da78e8ae500b350c540a013a0e94e18dc..376bbcd2d9388745593bad8a785b60a5836f8767`
  touches **only** `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`,
  `scripts/electron-divergence.mjs` and `tests/unit-divergence-spawn-contract.test.ts` — **no
  `src/**`, no `package.json`, no `scripts/start-app.sh`**. The documented surface is therefore
  unchanged, this page stays **valid at the pin**, and the landing pass owes a re-verification.
- **Verification preamble:** Four questions, answered in order. **(1) Source-verified:** every label,
  message, status string and behaviour on this page was verified by **reading the pinned Astrographer
  source at the HEAD above (2026-09-28)** — the renderer's engine panes, the main-process engine
  clients, and the engine base-URL/config seams — plus this repository's own engine wire contract and
  defect records for the engine's **status** semantics. **(2) Live-verified:** a **gate-6 live
  battery (2026-09-28)** subsequently launched the app and the prebuilt engine and drove both; what
  it added is recorded **per row** in the evidence table's `live evidence` column and inline where it
  corrected this page. A live PASS is **additive evidence** — it never changes a row's
  `source-verified` / `live-unverified` status and never retires another row. **(3) Not verified:**
  the engine's `Ready` reading, the 409 round trip and the day-one form of the engine-unavailable
  reading were **not driven** (the engine ran, but the battery did not reach those states); **no**
  query, create, publish, unpublish, archive or delete was performed. Anything that can only be seen
  in the assembled, running window or against a running engine is marked `[live-unverified]` and
  counted in the claim census below; the battery's one divergence on this page's subject — the
  `gnosis` group opening the tool gate while the engine panes still painted the closed wording — is
  recorded as a **finding** on the row the ledger attributes it to, not as a green. **(4) At which HEAD:** the source pin above
  (`7df7571da78e8ae500b350c540a013a0e94e18dc`, `2026-09-28T21:47:05-05:00`). **This page is not
  app-green, engine-green or live-green**; the one live divergence on this page's subject is a
  finding, not a green reading.
- **Layer:** DOC-LAYER; source-verified only

---

## The day-one surprise: the panes are registered, and switched off

Open the app for the first time and you will **not** find the engine panes in the window. They are
registered and ready, and they are **switched off**: on a first boot the app forces the visible
panes to its first-run default, which is the `Search` pane and the `Documents` pane. Two pane frames
is the whole picture. ⟨GATE-6 LIVE FIX 2026-09-28⟩ The live run saw exactly that — two pane frames
in the assembled window, with the engine's app-body panes registered but not visible.

So the day-one engine experience is a **switch to throw before there is anything to read**. Once you
switch `Gnosis Query` on — the `View → Panes` submenu, or the operator `Settings` pane's
`Panes visibility` control — the pane draws itself, and the first thing it shows you is a single
grey sentence instead of a query box:

> `Gnosis query unavailable — the gnosis group is not enabled`

That is not a crash, an install problem, or a missing engine. It is a deliberate permission. The app
ships with a small set of permission groups switched on, and the one that engine work needs is
**not** among them. In this build the switched-on groups are exactly the ones named in the app's own
default security configuration, and anything else — engine queries among them — is off until
someone turns it on.

The other engine pane is quiet on day one for a different reason: `Gnosis Status` is one of the two
panes that live **inside the settings modal** rather than the app body, so you will not see it in the
window either until you open the modal. It always draws itself there, and with nothing to report it
shows:

> `Engine unavailable — not connected or absent`

There are two independent reasons you can see that sentence, and the remedy differs:
the app may simply have no engine running at the address it is configured to use, **or** the engine
is running fine and the shell has never managed to read its status. Fixing the permission and
starting an engine are separate actions. `[live-unverified]` — this pane's rendered day-one form is
an assembled-window observable (the row `C07-047`), and the live run did not read it in that state.

**What to do about it.** The group that opens the engine panes is switched on **inside the settings
modal**, by the operator, and that control's own description lives in the operator chapter. See
*Settings, security and the MCP endpoint* (`10-operator-guide-settings-security-and-mcp.md`). One
sentence of it belongs here because it is a remedy, not a description: **ask whoever set this
machine up to enable the engine group in the settings modal, and ask them to restart the app** — the
group is read at boot, and a change takes effect on the next read of the group state.

> **Do not expect the two switches to be the same switch.** Switching `Gnosis Query` on makes the
> **pane** visible; enabling the group is a **different** control in a different surface, and in the
> live run the two did not stay in step. ⟨GATE-6 LIVE FIX 2026-09-28⟩ The battery enabled the
> `gnosis` permission group and the app's **tool** gate opened for it — a `gnosis.*` tool went from
> `not found` to callable — while the engine **panes still painted** «… the gnosis group is not
> enabled». So this page does **not** promise that enabling the group makes the panes work: the two
> halves can disagree in the assembled app, and the disagreement is recorded as a known limit in
> **chapter 09** (`09-known-limits.md`), which owns the limits list.

There is one more day-one expectation to set: **the app does not write the engine address for
you.** The config file exists on disk and the app reads it, but no control in the window writes it,
so the value that decides which engine the app talks to is set outside the app.

---

## How the shell reaches the engine

The shell talks to an engine over an HTTP address. That address is resolved once, when the app
starts, in a fixed three-step order — **first match wins**:

1. **The saved config value.** If the app's engine-config file holds a base address, that address is
   used. The file lives in the app's data directory as
   `provident-engine-config.json`, and the stored field is `engineBaseUrl`. If nothing has set it,
   the value is unset and the chain moves on.
2. **The environment variable.** If the config value is unset, the app reads the environment
   variable **`PROVIDENT_ENGINE_BASE_URL`** and uses it when it is present and non-empty.
3. **The built-in default.** If neither of the above is set, the address is
   **`http://127.0.0.1:8080`**.

So the practical question — "which engine is the app talking to?" — has a three-part answer you can
read off in that order. On a machine nobody has configured, it is the third one: a local engine on
port **8080** of this machine.

**The loopback rule.** Whatever ends up resolving out of that chain must be a **loopback** address.
A loopback address means the connection stays on this machine: `127.0.0.1`, the IPv6 form `::1`, the
IPv4-mapped IPv6 forms of the same addresses, or the name `localhost`. If the resolved address
points anywhere else, the app **refuses to build its engine client and the app fails to start** —
you see the app not come up, not an error screen inside it. The engine address is therefore not a
setting that can silently point your documents at another machine: a non-local address is a
start-up failure, on purpose.

**Two consequences worth knowing.**

- The engine address is read at start-up only. Changing the config file or the environment variable
  while the app is running changes nothing until you restart it.
- The app sends **no credential** with engine calls. It has no engine token control, it never
  displays one, and it never stores one; if your engine requires a token, that is outside what the
  shell does today, and no control on any pane will fix it.

---

## Reading the engine status: state and flags are independent axes

The status pane reports the engine in three separate pieces, and the single most common misreading
of this app is to treat those pieces as one.

### The state line

The pane prints one line in this exact shape:

```
State: <state>
```

`<state>` is one of the values `Starting`, `Ready`, `Degraded` and `Unavailable`:

| State | What it means |
| --- | --- |
| `Starting` | The engine is coming up and is not yet serving retrieval. |
| `Ready` | The engine's start-up wiring completed and its core is serving. |
| `Degraded` | The engine is up but a non-core subsystem is not usable; it reports a reason. |
| `Unavailable` | The engine is not in a serving state. |

The `Unavailable` reading is one the live run reached, and it looked like this in the assembled
app: `State: Unavailable · Version 0.1.0 · store up/graph up/lexical up/vector down/embedding
down/reranker down · lastError: null`. ⟨GATE-6 LIVE FIX 2026-09-28⟩

A `Starting` engine will not answer a query, and neither will a `Degraded` or `Unavailable` one. If
a query is attempted against an engine that is not `Ready`, the shell raises its own refusal and
does not send the query — in the search surface that refusal is shown to you as the text
**`engine not ready: <state>`**, with the state filled in.

When the engine is `Degraded` it also reports a reason, printed on the pane's `lastError` line. The
engine's own wording for the configured-but-unreachable provider is
`the configured embedding provider is unreachable`.

### The flag list

Under the state line the pane prints one row per subsystem, each in this exact shape:

```
<name>: up
<name>: down
```

The rows are named `store`, `graph`, `lexical`, `vector`, `embedding`, `reranker`.

Read these as **capability**, not as **liveness**, and read them **independently of the state
line**:

- `up` means *this subsystem's full query-time capability is wired and functional for the current
  store*. It does not mean "a provider exists", and it does not mean "the subsystem is busy" or
  "healthy right now".
- `down` means the capability is not complete for this store — most often because an index has not
  been built, or because the subsystem has no implementation at all.

**`Ready` does not imply every flag is `up`.** This is by design and is the single most important
sentence on this page. An engine can report `Ready` while individual flags are `down`; the state
line answers "did start-up complete and is the core serving", and the flags answer "which
capabilities are wired". Two of the flags behave this way structurally:

- **`reranker: down` is expected and permanent in this build.** There is no reranker in the engine
  at all, so no state of this app can make that row read `up`. If you are waiting for `reranker` to
  turn `up`, stop waiting.
- **`vector` can be `down` on a `Ready` engine**, because a vector flag reflects an index being
  built and current for the store, not the engine being up.

`embedding` is the flag that tracks whether an embedding provider is wired — so
`{State: Ready, embedding: down}` is a legitimate combination and points at the provider, not at
the engine's start-up.

### The staleness caveat — read this before you trust the pane

**The status you are looking at is a snapshot, and the app does not re-probe the engine.**
`[live-unverified]` — **this is the row `C07-024`'s marker:** what this row's own record leaves
`not driven` is the pane's rendered staleness behaviour and its re-read in the assembled window, and
this row is the one the battery's group/panes divergence is recorded against.
⟨GATE-6 LIVE FIX 2026-09-28⟩ The engine's status surface is derived once when the engine boots; a
capability that is lost *after* that boot can still be reported as present. This repository records
exactly this as an open engine defect (`docs/defects.md`, row `P-8`): an engine whose embedding
provider was reachable at boot and then became unreachable still reports the healthy reading — same
state, same flags, no error text — byte-identical to a genuinely healthy engine.

What that means for you, concretely:

- **A `Ready` reading is not a promise that queries will work.** A query failure alongside a
  `Ready` state is a real and expected combination, not a contradiction, and it is not fixed by
  staring at the pane.
- **Do not read the flags as a live health monitor.** They describe what was wired at the engine's
  boot, and the app does not re-derive them for you.
- **The pane's own refresh button re-reads the status surface — it does not re-probe it.**
  `Refresh engine status` sends the engine a **fresh status request** and shows you what comes
  back; that is useful after the engine restarts, because a restarted engine has a new boot behind
  it. What it cannot do is make the engine re-evaluate its own subsystems: if the engine's own
  status surface is stale from its boot, the fresh request returns the same stale reading.
  ⟨GATE-6 LIVE FIX 2026-09-28⟩ The live run settled the distinction: the refresh **did** re-read
  the engine — from the placeholder `Engine unavailable — not connected or absent` to the reading
  `State: Unavailable · Version 0.1.0 · store up/graph up/lexical up/vector down/embedding
  down/reranker down · lastError: null`, and back to the placeholder once the engine was killed.
  So the refresh is real; the staleness caveat is about the **engine's own** status surface, not
  about the button.

### What the status pane shows, line by line

The pane is headed `Gnosis engine`, and prints, in order:

- the state line (`State: <state>`) as described above;
- a version line (`Version: <version>`);
- the flag list (`<name>: up` / `<name>: down`);
- a final line (`lastError: <text>`) that carries the engine's own reported reason, or the literal
  word `null` when the engine reports none.

The pane is headed `Gnosis engine`, and prints those four lines in the order above. **The marker for
this pane stands at its own claim site above** — one marker, one row.

The button at the bottom of the pane, `Refresh engine status`, is the re-read described above. The
whole pane is one of the operator-scoped panes — it is visible inside the settings modal rather
than in the app body; the window chapter covers where each pane lives
(`02-window-layout-panes-and-tabs.md`). The lines, the flag rows and the button are read here from
the source that authors them; the pane's appearance in the assembled window is not something this
page observed in that day-one form. ⟨GATE-6 LIVE FIX 2026-09-28⟩ The live run
did read the state line, the version line and the flag rows in the assembled window (the
`Unavailable` reading quoted above) — as **live evidence on those rows**, which does not change their
status and does not settle this row's day-one `report == null` form. **The markers for this pane
stand at the claim sites above:** the row `C07-024` at "What the status pane shows, line by line",
and the day-one `report == null` form as the separate row `C07-047`, marked where it is described.

---

## The four engine panes

The engine contributes four panes to the window. Their titles, exactly as the app spells them:

| Pane title | What it shows | Controls on it |
| --- | --- | --- |
| `Gnosis Status` | the engine's state, version, subsystem flags and last reported error | `Refresh engine status` |
| `Gnosis Query` | a query box, and the engine's answer below it | `Query engine` |
| `Gnosis Documents` | the wiki selector, the document list for the selected wiki, the selected document's detail, and the document actions | `Refresh documents`, `Create document`, and — with a document selected — `Delete`, `Publish`, `Unpublish`, `Archive` |
| `Gnosis Wikis` | the list of wikis and the selected wiki's detail | `Refresh wikis`, `Create wiki` |

Points about the set that prevent the usual confusion:

- **`Gnosis Query` renders its query box only when the engine group is on.** With the group off, the
  pane draws the closed state and the one sentence quoted at the top of this page, and no query box
  at all.
- **`Gnosis Documents` and `Gnosis Wikis` render a closed state for the same reason**, each with its
  own sentence; both are in the failure reference (`08-troubleshooting-reference.md`). Note the live
  divergence quoted at the top of this page: enabling the group opened the **tool** gate while these
  panes still painted the closed wording, so the closed state can outlive the permission that is
  supposed to end it. ⟨GATE-6 LIVE FIX 2026-09-28⟩
- **`Gnosis Status` is not behind that permission.** It always renders, and it is where you go to see
  whether the app can reach an engine at all. (It renders inside the settings modal — it is one of
  the two operator-scoped panes, so toggling it on shows nothing in the app body.)
- **The three app-body panes are driven by what the engine returns.** With the engine absent they
  show "unavailable" wording rather than an empty list; with the engine present but a wiki list
  empty, the document list shows its own "select a wiki" prompt.

### Answering a query

Type into `Gnosis Query`'s box and press `Query engine`. The result area then shows, in order: the
query you asked (`Query: <your text>`), the result rows, a heading `Citations`, the citation rows,
a trace-mode line (`Trace mode: <mode>`), and — only when the engine reports blocked results — a
heading `Blocked by` followed by those rows. Each result row is printed in this shape:

```
<documentId>/<nodeId> — score <score> — <snippet>
```

The rendered result rows themselves can only be produced by a real engine answer, so their
appearance in the window was not observed — only the code that prints them was read.
`[live-unverified]` — **this is the row `C07-037`'s marker:** the result lines and the pane's empty
state are the assembled-renderer observable this row records as `not driven` (the engine ran, but no
query result was driven). Before you have
asked anything, the result area holds the literal text
`(no engine results)`. That is also what you are left with when a query call **fails**: the pane
catches the failure and shows the empty state rather than an error sentence, so a swallowed failure
and an untouched pane look the same. If a query appears to do nothing, check the status pane first,
and then the failure reference.

### Selecting, refreshing and creating documents and wikis

- **Selecting is clicking.** Click a wiki row in `Gnosis Documents` to load its document list; click
  a document row to load that document's detail. `Gnosis Wikis` works the same way for a single
  wiki.
- **`Refresh documents` reloads the wiki list; `Refresh wikis` reloads the wiki list too.** Both are
  manual reloads — the panes do not poll the engine.
- **`Create document` makes a document in the first wiki of the selector**, taking its title from
  the text box above it. If the wiki list is empty, or the title box is empty, the click does
  nothing at all — there is no message.
- **`Create wiki` makes a wiki**, taking its name from the text box above it. An empty name makes the
  click do nothing, with no message.

### The document actions, and the one that cannot be undone

With a document selected, four buttons appear: `Publish`, `Unpublish`, `Archive`, `Delete`.

> **Warning — `Delete` has no confirmation step.** One click deletes the selected engine document.
> The app does not ask, does not show a confirmation strip, and does not offer an undo. `Publish`,
> `Unpublish` and `Archive` change the document's state; `Delete` removes it. If you are not sure
> which document is selected, read the detail line above the buttons
> (`Document: <title>` / `Revision: <revision> — state: <state>`) before you click anything.

**What you can lose:** the selected engine document, on a single click, with no prompt and no
undo. There is no GUI control that updates an existing document's content in this build, so the
engine documents you are deleting were made through `Create document` or by another client — that
does not make the deletion recoverable.

### When a mutation is refused for permission

Reading and writing are controlled by two different groups. If reads are allowed but writes are not,
the pane stays usable and read-only, and attempting a mutation puts this sentence on the pane:

> `No edit access — the gnosis-edit group is not enabled`

The mutation is not sent. This is a permission refusal, not an engine fault, and the remedy is the
same shape as day one: the writing group is switched on in the settings modal by the operator. See
the operator chapter for the control itself
(`10-operator-guide-settings-security-and-mcp.md`). ⟨GATE-6 LIVE FIX
2026-09-28⟩ — the refusal wording was read from source; the live run did not drive a mutation
against a pane with reads allowed and writes refused. What the live run **did** reach is the
divergence quoted at the top of this page, where the group and the pane wording disagreed; that is
recorded in **chapter 09** (`09-known-limits.md`) as a known limit of this build. **No marker stands
here:** this refusal's own rendered form is not one of the four `live-unverified` rows on this page.

---

## When two people changed the same document

The engine protects documents from silent overwrites. If a change is submitted against a revision
that is no longer current, the engine refuses it and the shell shows a conflict state instead of
applying anything. The pane prints, in order:

```
Document conflict (409)
Conflict: <the engine's own message>
Re-read the document and re-apply your changes against the current revision.
```

The middle line is the engine's message, passed through by the shell; the first and third lines are
the shell's own wording. `[live-unverified]` — **this is the row `C07-033`'s marker** (one marker, one
row: the 409 surface above is not marked a second time), and this state can only be reached against a
running engine with a genuinely stale revision, so its rendered form was read from source, not
observed.
⟨GATE-6 LIVE FIX 2026-09-28⟩ The live run could not drive this state either: the engine ran, but the
battery never reached the 409 round trip, so this row is recorded `not driven` rather than settled.

**What the operator should do:** re-read the document in the pane (select it again) so you are
looking at the current revision, then re-apply the change against that revision. The conflict state
clears on the next successful call; it has no dismiss control of its own.

Note the practical consequence: the conflict wording appears on the **documents** pane, and the
current build does not offer a content-editing control on the engine document itself — a mutation
that carries a stale revision is what produces this state.

---

## What this page is not the authority for

- **Failure strings** — the full keyed list, with causes and remedies, is the troubleshooting
  reference (`08-troubleshooting-reference.md`). This page quotes only the strings that are its own
  subject.
- **The permission groups themselves** — their names as they appear in the settings modal, what each
  one opens, and how to switch one on: the operator chapter
  (`10-operator-guide-settings-security-and-mcp.md`). This page names the two that engine work
  depends on and stops there.
- **Where each pane lives, how panes are toggled and collapsed, and the full pane list** — the window
  chapter (`02-window-layout-panes-and-tabs.md`). This page describes what the four engine panes
  show, not where they sit.
- **Limits** — what the app deliberately does not do: known-limits chapter
  (`09-known-limits.md`).

---

## Evidence table

| claim id | artifact path | symbol/label (verbatim) | status | live evidence |
| --- | --- | --- | --- | --- |
| C07-001 | `src/renderer/gnosis-panes.ts` | `Gnosis query unavailable — the gnosis group is not enabled` (`queryContent`, the `queryClosed` arm) | source-verified | n/a |
| C07-002 | `src/renderer/gnosis-panes.ts` | `registerPanes()` registers titles `'Gnosis Status'` (scope `'operator'`) and `'Gnosis Query'` (scope `'app-graph'`); `enable(id)` for both | source-verified | n/a |
| C07-003 | `src/renderer/gnosis-panes.ts` | `boot()` — `this.queryClosed = !(this.security?.enabled.includes('gnosis') ?? false)` | source-verified | n/a |
| C07-004 | `src/renderer/gnosis-panes.ts` | `'Query engine'`; `'Refresh engine status'`; `GNOSIS_QUERY_SUBMIT_BODY` reaches `s.gnosisQuery(value)` | source-verified | n/a |
| C07-005 | `src/main/security.ts` | `defaultSecurityConfig()` returns `{ token: null, enabled: ['read', 'dispatch'] }` — the `gnosis` group is absent by default | source-verified | n/a |
| C07-006 | `src/main/main.ts` | `resolveEngineBaseUrl()` — step 1 `getEngineConfigBaseUrl()`, step 2 `process.env.PROVIDENT_ENGINE_BASE_URL`, step 3 `'http://127.0.0.1:8080'` | source-verified | n/a |
| C07-007 | `src/main/engine-config.ts` | `createEngineConfigStore({ path: … })`; the stored field `engineBaseUrl`; `getEngineConfigBaseUrl()` / `setEngineConfigBaseUrl()` | source-verified | n/a |
| C07-008 | `src/main/main.ts` | `join(app.getPath('userData'), 'provident-engine-config.json')` passed to `createEngineConfigStore`; `setEngineConfigBaseUrl(engineConfigStore.get().engineBaseUrl)` is the only mount site | source-verified | n/a |
| C07-009 | `src/main/engine-transport.ts` | `assertLoopback(baseUrl, prefix)` throws `Error('${prefix}: baseUrl must be loopback')`; `isLoopbackHost` accepts `127.0.0.1`, `::1`, the `::ffff:` forms and `localhost` | source-verified | n/a |
| C07-010 | `src/main/engine-rag-store.ts` | `createEngineRagStore(opts)` calls `assertLoopback(opts.baseUrl, 'engine rag store')` at construction | source-verified | n/a |
| C07-011 | `src/main/engine-crud-rag-store.ts` | `createEngineCrudRagStore` calls `assertLoopback(opts.baseUrl, 'engine crud rag store')` at construction | source-verified | n/a |
| C07-012 | `src/main/main.ts` | both engine stores are constructed at boot (`createEngineRagStore` / `createEngineCrudRagStore` with `baseUrl: resolveEngineBaseUrl()`) before `new BrowserWindow(…)`; a throw reaches `app.whenReady().then(() => { void main().catch((e) => { console.error('[provident-main] fatal:', e); app.exit(1) }) })` | source-verified | n/a |
| C07-013 | `src/main/preload.ts` | `gnosis: { status(), query(query, opts?), documents(tool, args), wikis(tool, args) }` — no token, no base-URL, no appearance control | source-verified | n/a |
| C07-014 | `src/main/main.ts` | `ipcMain.handle(IPC_GNOSIS_STATUS, () => handleGnosisTool(engineRagStore, 'gnosis.status', {}))` | source-verified | n/a |
| C07-015 | `src/main/engine-rag-store.ts` | `HealthReport.state: 'Ready' \| 'Starting' \| 'Degraded' \| 'Unavailable'`; `subsystems: { store, graph, lexical, vector, embedding, reranker }` | source-verified | n/a |
| C07-016 | `src/renderer/pane-graph.ts` | `gnosisStatusContent` renders `` content: `State: ${report.state}` `` | source-verified | n/a |
| C07-017 | `src/renderer/pane-graph.ts` | `gnosisStatusContent` renders `` content: `${name}: ${ok ? 'up' : 'down'}` `` with `'data-subsystem'` / `'data-ok'` props | source-verified | n/a |
| C07-018 | `src/renderer/pane-graph.ts` | `gnosisStatusContent` renders `'Gnosis engine'`, `` `Version: ${report.version}` `` and `` `lastError: ${report.lastError ?? 'null'}` `` | source-verified | n/a |
| C07-019 | `src/renderer/pane-graph.ts` | `Engine unavailable — not connected or absent` (`gnosisStatusContent`, the `report == null` arm) | source-verified | n/a |
| C07-020 | `docs/specs/engine-wire-contract.md` | §9.1 — a subsystem flag means "this subsystem's full query-time capability is wired and functional for the current store"; `reranker` row: **"no reranker implementation exists anywhere in `src/`"**; §9.1 note — `reranker:false` is **unconditional** in every reachable state | source-verified | n/a |
| C07-021 | `docs/specs/engine-wire-contract.md` | §9 — `state` emits the PascalCase `EngineState` (`"Ready"`/`"Starting"`/`"Degraded"`/`"Unavailable"`); §9.1's degraded reading `Degraded` with `lastError` = `the configured embedding provider is unreachable` | source-verified | n/a |
| C07-022 | `docs/specs/engine-wire-contract.md` | §9.1's `vector` row and the U6 note — the `vector` flag is the freshness predicate's, and a per-value comparison of the store's index is what turns it `down` while the state stays `Ready` | source-verified | n/a |
| C07-023 | `docs/defects.md` | `P-8` — "the status surface is a boot-time snapshot": `GET /engine/status` after a post-boot provider loss still returns `state:"Ready"`, `embedding:true`, `lastError:null`, byte-identical to the healthy read; the row is **OPEN**, owner = a later transport/status unit | source-verified | n/a |
| C07-024 | `docs/specs/engine-wire-contract.md` | §9.1 (additive amendment clause) — an additive `HealthReport` field or a documented value convention is what would express "capability wired vs index built"; no re-probe of `state`/`last_error` is promised | live-unverified | not driven (`C07-024`) |
| C07-025 | `src/main/engine-rag-store.ts` | `ragQuery` — `` throw new EngineUnavailable(cause, `engine not ready: ${report.state}`) `` when the fresh status read is not `Ready` | source-verified | n/a |
| C07-026 | `src/renderer/pane-graph.ts` | `searchContent` renders the surfaced failure verbatim: `children.push({ type: 'p', props: { id: ADVANCED_SEARCH_IDS.error }, content: String(error) })` (`advanced-search-error`) | source-verified | n/a |
| C07-027 | `src/renderer/gnosis-crud-panes.ts` | `registerPanes()` registers titles `'Gnosis Documents'` and `'Gnosis Wikis'`, both scope `'app-graph'`; `'Refresh documents'`; `'Refresh wikis'`; `'Create document'`; `'Create wiki'` | source-verified | n/a |
| C07-028 | `src/renderer/gnosis-crud-panes.ts` | `'Delete'`, `'Publish'`, `'Unpublish'`, `'Archive'` buttons inside the `data-document-id` / `data-revision` wrapper; each body fires its tool on one `click` | source-verified | n/a |
| C07-029 | `src/renderer/gnosis-crud-panes.ts` | `GNOSIS_DOCUMENTS_DELETE_BODY` — `s.gnosisDocuments('gnosis.document.delete', { callerId: 'operator', documentId: documentId })`; no confirmation step precedes it (contrast the two-phase `confirmationRequired` registry ops) | source-verified | n/a |
| C07-030 | `src/renderer/gnosis-crud-panes.ts` | `No edit access — the gnosis-edit group is not enabled` with `props: { 'data-gnosis-state': 'no-edit-access' }` | source-verified | n/a |
| C07-031 | `src/renderer/gnosis-crud-panes.ts` | `gnosisDocuments` — `if (mutating && !editOk) { … this.noEditAccess = true; this.onChanged(); return }` — the mutation is not sent | source-verified | n/a |
| C07-032 | `src/renderer/gnosis-crud-panes.ts` | `MUTATING_TOOLS` includes `'gnosis.document.create'`, `'gnosis.document.update'`, `'gnosis.document.delete'`, `'gnosis.document.publish'`, `'gnosis.document.unpublish'`, `'gnosis.document.archive'`, `'gnosis.wiki.create'` | source-verified | n/a |
| C07-033 | `src/renderer/pane-graph.ts` | `gnosisDocumentsContent` conflict arm — `'Document conflict (409)'`, `` `Conflict: ${state.conflict.message}` ``, `'Re-read the document and re-apply your changes against the current revision.'` | live-unverified | not driven (`C07-033`) |
| C07-034 | `src/renderer/gnosis-crud-panes.ts` | the rejection router matches `/conflict\|409\|revision/i` and sets `this.lastConflict` (the 409 flow), and `/no edit authority/i` for a caller-side deny | source-verified | n/a |
| C07-035 | `src/renderer/gnosis-crud-panes.ts` | `Gnosis documents unavailable — the gnosis group is not enabled` / `Gnosis wikis unavailable — the gnosis group is not enabled` (the `readClosed` arms) | source-verified | n/a |
| C07-036 | `src/renderer/pane-graph.ts` | `Documents unavailable — engine not connected or absent`; `Wikis unavailable — engine not connected or absent` (the `state.wikis == null` arms) | source-verified | n/a |
| C07-037 | `src/renderer/pane-graph.ts` | `gnosisQueryContent` — the null-result arm renders `(no engine results)`; the populated arm renders `` `${r.documentId}/${r.nodeId} — score ${String(r.score)} — ${String(r.snippet ?? '')}` ``, `'Citations'`, `` `Trace mode: ${result.trace.mode ?? 'flat'}` `` and the conditional `'Blocked by'` block | live-unverified | not driven (`C07-037`) |
| C07-038 | `src/renderer/gnosis-panes.ts` | `queryContent` passes `this.lastQuery` to `gnosisQueryContent`; `submitQuery`'s catch sets `this.queryError = true; this.lastQuery = null` — a failed query renders the empty state, not an error sentence | source-verified | n/a |
| C07-039 | `src/renderer/pane-graph.ts` | `No wikis` (the empty wiki-selector placeholder) and the `Documents` empty arm `No documents — select a wiki` | source-verified | n/a |
| C07-040 | `src/renderer/gnosis-crud-panes.ts` | `GNOSIS_DOCUMENTS_CREATE_BODY` — `if (!wikiId \|\| !title) return;` and the wikiId source `this.lastWikis[0].wikiId` in `documentsContent` (the create target is the selector's first wiki) | source-verified | n/a |
| C07-041 | `src/renderer/gnosis-crud-panes.ts` | `GNOSIS_WIKIS_CREATE_BODY` — `if (!name) return;` (an empty name produces no call and no message) | source-verified | n/a |
| C07-042 | `src/main/main.ts` | `IPC_GNOSIS_DOCUMENTS` / `IPC_GNOSIS_WIKIS` route to `handleGnosisTool(engineRagStore, tool, …, engineCrudRagStore, authorityStore, idempotency)` — the same main-process handler the `gnosis.*` tools use | source-verified | n/a |
| C07-043 | `docs/specs/ag-ug-1-adoption-dossier.md` | `A-6` — the engine transport token is `gnosis-server: transport token: <64 lower-case hex>`; "**The shell does not read, send or display it**" | source-verified | n/a |
| C07-044 | `src/main/main.ts` | the engine stores are constructed with `{ baseUrl: resolveEngineBaseUrl() }` only — no `auth.token` is passed, so no credential is attached to engine calls | source-verified | n/a |
| C07-045 | `src/main/main.ts` | `loadAuthorityMapping()` reads `process.env.PROVIDENT_OPERATOR_CREDENTIAL` once at boot; the mapping is immutable for the process lifetime ("a change requires a restart") | source-verified | n/a |
| C07-046 | `src/renderer/gnosis-panes.ts` | `GnosisPanes.boot()` calls `this.refreshStatus()` (a boot-time status read) while `submitQuery` re-reads `bridge.security.get()` on each submit | source-verified | PASS (`C07-046`) |
| C07-047 | `src/renderer/pane-graph.ts` | `gnosisStatusContent`'s `report == null` arm as an assembled observable — the day-one `Engine unavailable — not connected or absent` reading `[live-unverified]` | live-unverified | not driven (`C07-047`) |
| C07-048 | `src/renderer/sidebar-panes.ts` | `content: 'Panes visibility'` (the operator `Settings` pane's per-pane visibility control, `props: { id: 'operator-pane-visibility-${p.id}' }`) — the second route by which an engine pane is switched on | source-verified | n/a |
| C07-049 | `src/renderer/sidebar-panes.ts` | `applyPersistedPaneVisibility(settings)` — `private static readonly FIRST_RUN_DEFAULT_APP_PANES: ReadonlySet<string> = new Set(['search', 'doc-nav'])` and `registry.setEnabled(p.id, … FIRST_RUN_DEFAULT_APP_PANES.has(p.id))`: on a first boot (`appList.length === 0 && settings?.panesInitialized !== true`) every other `app-graph` pane — the engine's `gnosis-query`, `gnosis-documents` and `gnosis-wikis` among them — is set **disabled**, while the operator scope keeps its all-enabled default | source-verified | n/a |

**Claim census:** total claims **49**; `live-unverified` **4**.

The four `live-unverified` rows are **C07-024**, **C07-033**, **C07-037** and **C07-047**, and each
carries its `[live-unverified]` marker inline at its own claim site — C07-024's at the status pane's
staleness caveat (the underlying "no re-probe" fact is C07-023 and is
source-verified), C07-033's at the 409 conflict surface (the render source is verified; a real 409
round trip was not), C07-037's at the query result rows in the live pane, and C07-047's at the
day-one engine-unavailable reading. Four markers, four rows, one each: every `[live-unverified]`
marker in the body above has exactly one row here, and no `live-unverified` row lacks its marker.

**The `live evidence` column, counted.** Of the 49 rows, this page carries **1** `PASS` cell (`C07-046` — the battery enabled the `gnosis` group and the tool gate opened for a `gnosis.*` call), **0** `FAIL` cells, **4** `not driven (<row id>)` cells — `C07-024` (the status pane's day-one form and its re-read), `C07-033` (the 409 round trip), `C07-037` (the query result rows) and `C07-047` (the day-one no-engine reading: the engine ran, so that form was not observed) — and **44** `n/a` cells: a source reading with **no live surface of its own**. The count is stated so a re-derivation can check the column against the table: 1 + 0 + 4 + 44 = 49. **⟨AMENDED 2026-09-28 — gate-5 bookkeeping rulings⟩** the cells carry the closed value only (`R-1`); the readings this page's prose quotes (`State: Unavailable`, `Version 0.1.0`, `lastError: null`, the flag rows, the empty engine state) are observations carried in the body and in the notes here, never inside a cell, and the rows this page earlier marked `not driven` while their observables were plain source readings now read `n/a` (`R-2`). **This page's ledger record holds no `FAIL` row**; the divergence the battery found on this page's subject — the `gnosis` group opening the tool gate while the engine panes went on painting `… the gnosis group is not enabled` — is recorded in the body above and as a known limit in `09-known-limits.md`.

**The convention, stated once for this page.** A `FAIL` cell names a finding id that exists in the
gate-6 report, and **a single finding may annotate several dependent rows**. This page carries **no
`FAIL` cell**, because the ledger records no FAIL among its rows: the group/panes divergence the battery found is
recorded on the pages whose ledger rows it belongs to (`08`'s entries 1–3 and `09`'s limits list), and this page states it in the body as a finding rather than minting a `FAIL` of its own.

**Declared certifying gate:** **gate 5** (blind-greens). This chapter carries **4**
`live-unverified` rows, so it may not declare gate 4 — the assembled-renderer and live-engine
observables above cannot be settled by a source reading alone.

---

## Evidence footer

**Sources cited.** `S-1` (Astrographer `src/renderer/**`, `src/renderer/index.html`, `src/main/**` —
every label, pane title, button, message string, menu item and persisted file name) ·
`S-7` (Gnosis `docs/specs/engine-wire-contract.md`, `docs/defects.md` — engine state semantics, the
readiness probe, the boot-time-snapshot caveat `P-8`, and the subsystem-flag capability semantics) ·
`S-11` (engine addressing — `resolveEngineBaseUrl`, `src/main/engine-config.ts`,
`src/main/engine-transport.ts`, `src/main/engine-rag-store.ts`) · `S-10` (the pane inventory and the
`View → Panes` ordering — cited only for the cross-reference to the window chapter's pane list) ·
`S-9` (the boot outcome chain, `src/main/main.ts` — the engine clients' construction site, the
`userData` config path and the fatal path) · `S-16` (this repository's `docs/specs/gnosis.md` — the
canonical contract, admissible for its own semantics where `S-7` does not pin the reading) · `S-15`
(this unit's own contract file and its adoption dossier — cited for the adopted identifier `A-6`, the
engine-token distinction, **never** for app behaviour).

**The `live evidence` column.** The evidence table's fifth column records what the **gate-6 live
battery** (2026-09-28) added to this page. It is **additive evidence only**: a live PASS never
changes a row's `source-verified` / `live-unverified` status and never retires another row, and no
page of this set is app-green or live-green. Its values are a closed set —
`PASS (<row id>)` · `FAIL (<finding id>)` · `not driven (<row id>)` · `n/a`. `n/a` means the row's
subject is a source constant, a declaration or a contract clause with **no live surface at all**;
`not driven (<row id>)` means the live
run **did not reach** the state the row describes, and the cell states the reason. The two states it
could not reach on this page's subject are the engine's `Ready` reading and the 409 round trip — the
engine ran, but the battery never got there — which is why the `P-8` stale-snapshot caveat and the
no-reranker statement still carry **no** live reading either way. **This page mints no `FAIL` cell of its own** — the row the ledger attributes the group/panes divergence to is `08`'s and `09`'s, and `C07-024` above reads `not driven (<row id>)` like the other three rows the battery could not reach, as the tally just above states (0 `FAIL` cells over the 49 rows): the divergence is recorded once, on the row the ledger carries it on, and the other rows that describe the same behaviour point at it rather than repeating it. The gate-6 annotation marker `⟨GATE-6 LIVE FIX 2026-09-28⟩` and
the live finding id `F-6` are internal ids of this fix pass and are recorded here rather than in the
reader-facing prose they annotate.

**Pointer pages.** Failure strings → `08-troubleshooting-reference.md` (single authoritative copy).
Permission groups, the settings modal's controls and the engine-config value → 
`10-operator-guide-settings-security-and-mcp.md`. Pane locations, toggling and the pane list →
`02-window-layout-panes-and-tabs.md`. Limits list → `09-known-limits.md`.

**Internal ids that may not appear in the prose above.** The engine group names `gnosis` and
`gnosis-edit` (`ToolGroup`, `src/main/security.ts`) are named here because they are printed inside
the two refusal sentences the app itself renders; their authoritative description belongs to the
operator chapter. The defect row `P-8` (`docs/defects.md`) and the wire-contract section numbers are
internal ids and appear only in the front matter, this footer and the evidence table. `S-8` is cited
nowhere.
