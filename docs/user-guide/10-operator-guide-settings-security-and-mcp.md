# Operator guide: settings, security and the MCP endpoint

- **Title:** Operator guide — settings, security and the MCP endpoint.
- **Authority boundary:** *End-user guide for the assembled **Astrographer** app (as launched on this machine). Not `docs/guide/` — the Provident-Electron foundation's own guide, which documents the vendored mechanisms' contracts, not this app's behaviour.*
- **Track:** `B` (operator chapter — the last page of the set).
- **Reader:** the operator, or the human supervising an agent — someone who will change security groups, choose which tool surface an agent may reach, manage the document stores, or point an agent at the app.
- **Source HEAD pin:** Astrographer, branch `post-division-rebuild`, SHA `7df7571da78e8ae500b350c540a013a0e94e18dc`, commit date `2026-09-28T21:47:05-05:00`. **Drift check (this set's own reading, 2026-09-28):** the app tree's HEAD has moved on since this pin — it now reads `376bbcd2d9388745593bad8a785b60a5836f8767` (`2026-09-28T22:27:44-05:00`) — and `git diff --stat 7df7571da78e8ae500b350c540a013a0e94e18dc..376bbcd2d9388745593bad8a785b60a5836f8767` touches **only** `docs/decisions.md`, `docs/defects.md`, `docs/next-steps.md`, `docs/pending.md`, `scripts/electron-divergence.mjs` and `tests/unit-divergence-spawn-contract.test.ts` — **no `src/**`, no `package.json`, no `scripts/start-app.sh`**. The documented surface is therefore unchanged, this page stays **valid at the pin**, and the landing pass owes a re-verification.
- **Verification preamble:** Four questions, answered in order. **(1) Source-verified:** every label, header, hint, button, message and file name on this page was read out of the pinned Astrographer source at the HEAD above, from the files and symbols in the evidence table; the engine-side distinction in §2 rests on this repository's `docs/defects.md` `P-8` and `docs/specs/engine-transport-auth-spec.md`. Absences are cited as the seam that was read or searched, never asserted bare. **(2) Live-verified:** a **gate-6 live battery (2026-09-28)** subsequently launched the app and a prebuilt engine and drove both; what it confirmed is recorded **per row** in the evidence table's `live evidence` column, and what it contradicted is recorded inline as a finding. A live PASS is **additive evidence** — it never changes a row's `source-verified` / `live-unverified` status and never retires another row. **(3) Not verified:** no token was generated or cleared (the token input was read with no token set), no module tool was run, no management action was attempted against an unreadable registry, and no off-path or non-`POST` request was sent — those cells say `not driven` with the reason. Every statement about how a control *renders* or how the endpoint *answers* is marked `[live-unverified]` inline and carries a `live-unverified` row. **(4) At which HEAD:** the source pin above (`7df7571da78e8ae500b350c540a013a0e94e18dc`, `2026-09-28T21:47:05-05:00`). **This page is not app-green, engine-green or live-green**; the live run's failures (`F-6`, `F-8`, `F-9`) are findings, not green readings.
- **Layer:** `DOC-LAYER; source-verified only`.

---

This page is written for the operator and for the human supervising an agent. It is the last page of
the set because it is the only one that assumes you will change how the app *guards itself*. The
person-at-the-app material is chapters 01–09; this chapter owns the settings modal, the security
groups, the two secrets, the module list, the store-management controls and the MCP endpoint — including
the tool-surface/interface parity table with its carve-outs.

Two rules govern everything below. First, **the security controls exist only in the interface** — they
are reachable from the settings modal and from nowhere else, so an agent can never grant itself
capabilities. Second, **the interface and the tool surface are one application, two doors**: most
actions that an agent can invoke as a tool have a control you can click, and the table in §7 is the
audited map of where the two doors are *not* the same — read it before you tell an agent what it can
do.

## 1. Getting to the controls: the settings modal

The modal is shell chrome that lives outside the main layout and is **closed when the app starts**.
The frame carries the alternating class tokens `is-open` and `is-closed`, and a closed modal is hidden
by the stylesheet rule `#settings-modal.is-closed { display: none; }`. Three affordances are wired at
install: one click on the **`Settings`** toggle button, one document-level keydown that closes on the
literal key `Escape`, and one direct click listener on the dedicated scrim (`#settings-modal-scrim`) —
a click on the modal's *content* does not reach it. An idempotent dismissal reports no change and
therefore performs **no class write**. `[live-unverified]`

Both operator mount points are **re-parented into the modal body at install**: the mount that hosts
the security, debug and module panels, and the mount that hosts the operator store/document panels.
This is why the operator panels are not part of the main window's layout: they live inside the modal
frame, and their visibility toggles only take effect once the modal is open. Chapter 02 owns the pane
census, the tab strip and the general window behaviour; this page owns the modal as the operator's
working surface.

## 2. The security panel, and the two secrets you must not confuse

The first panel in the modal is headed **`Security & agent permissions`**, with this hint beneath it:

> `Manual-UI only — never exposed over MCP (an agent cannot grant itself capabilities).`

Below the hint, a status line renders the current configuration in the form
`token: <masked or "(none)"> · enabled: [<group>, <group>]` followed by ` · journal: ≤<N>` when a cap
is set or ` · journal: ∞` when none is — the token is shown as a four-bullet mask when set, and the
enabled list is the current permission groups. `[live-unverified]` — **this is the row `C10-011`'s
marker:** the rendered status line and the group rows are that row's observable. The live run read
exactly this line in the form
`token: (none) · enabled: [read, dispatch, code] · journal: ∞` — a live reading recorded as a `PASS`
on `C10-011`'s own row below, not as a change to the row's status.

### 2.1 The MCP loopback token

The token controls are labelled exactly:

- **`Loopback token`** — the field label.
- the input beside it, marked **read-only** in the markup (`readonly: true`) with the placeholder
  **`(none)`** — the panel writes the current token value into that field as a content change, so with
  a token set it shows the token rather than the placeholder. `[live-unverified]` — **this is the row
  `C10-086`'s marker:** the field's substituted rendered value is that row's observable, and the ledger
  records it `not driven`. ⟨GATE-6 LIVE FIX
  2026-09-28⟩ The **read-only marking** is a source fact; the **content-to-value mapping** — that the
  panel's content write reaches the field's displayed value — is a renderer mapping this page's source
  map does not pin, and the live run read the field only with **no** token set
  (`token: (none)`), so it did not settle the substituted value; the ledger records that reading as
  `not driven` (`C10-086`).
- **`Clear`** — clears the token;
- **`Regenerate`** — generates a new token and stores it.

`Regenerate` and `Clear` write the stored security setting directly (the two handler bodies set a fresh
random string, or null). **What the token is for:** it is the secret that the MCP endpoint checks on
every HTTP request — see §6. Setting it turns the endpoint from "loopback and open" into "loopback and
token-gated". Clearing it returns the endpoint to open-on-loopback.

**This is a different secret from the engine's transport token.** The engine generates its own
per-boot transport token on its spawn channel, and the shell's MCP loopback token is not it: **the app
does not read, display, send or store the engine's per-boot transport token anywhere.** There is no
control for it on this page or in the app, and nothing in the settings panel shows it. If you see a
token field here, it is the loopback token for the app's own endpoint — never the engine's.

### 2.2 The permission groups

Each group is rendered as one toggle row whose text is the group's name plus what it covers. The
groups are the members of the permission-group union declared in `ToolGroup` (main `security.ts`), and
the rows are rendered from the renderer's own group list in `secure-panels.ts` — the two are kept
identical by construction, and this page cites those two sites rather than printing a count.

| Group | Rendered text (verbatim) | Default |
| --- | --- | --- |
| read | `read (get_rendered_html, get_markdown, list_targets, get_node_state, code.get, code.validate)` | **on** |
| dispatch | `dispatch (synthetic event driving)` | **on** |
| graph | `graph (load, op, export, validate, teardown)` | off |
| code | `code (code.set/create/delete/load — evaluates handler bodies)` | off |
| module | `module (module.install/update/list + module:<name>.<tool> extensions — trusted-equivalent to code)` | off |
| rag | `rag (rag.query, rag-stream, get_document, list_nodes, get_edges, backlinks, get_query_audit_log, list_documents — read-only retrieval)` | off |
| edit | `edit (edit.set_content/create_node/delete_node/split_node/merge_node/set_edge — mutating)` | off |
| gnosis | `gnosis (gnosis.query, gnosis.stream, gnosis.status + the read-only gnosis.document.*/gnosis.wiki.* — the Gnosis engine retrieval trio + document/wiki reads)` | off |
| gnosis-edit | `gnosis-edit (gnosis.document.create/update/delete/publish/unpublish/archive + gnosis.wiki.create — mutating Gnosis document/wiki CRUD)` | off |

**The enabled/disabled state and its default.** A fresh app — no stored security file — starts with
`{ token: null, enabled: ['read', 'dispatch'] }`: **read and dispatch on, every other group off**. The
same groups — `read` and `dispatch`, which is what the stored value names — are the fallback when the
stored file is missing or corrupt, and they are also the in-panel default the security panel itself
shows before it has read the stored config; the derivation site is `defaultSecurityConfig()`
(`src/main/security.ts`), which the evidence rows cite. The panel prints no count of the groups, and
neither does this page. **⟨RECONCILED 2026-09-28⟩** the superseded wording stays visible: this sentence
formerly read "the same groups on the same **two names** are the fallback", printing a count of an
external enumeration in a sentence asserting that no count is printed — the ban §5.3(4) states and
`AC-35` checks. The groups are named instead, with their derivation site cited. A
group that is off means **its tools are not registered at all** — the tool surface simply does not
advertise them — so "turn the group on" is the first step for any agent work outside read-and-dispatch.

**This is the day-one reason the engine panes look unusable:** the `gnosis` group is off by default, so
the engine-backed panes render their closed/unavailable states until you enable `gnosis` here.
Chapter 07 owns the engine panes and the day-one explanation; this page owns the control.

Two operational notes. A toggle row flips only the group named on that row (`data-group`) based on
whether the row is currently on (`data-on`). And the stored security file is written through the
managed channel: unknown group names are filtered out on the way in, and a patch of the wrong *shape*
is rejected whole rather than partially applied — so a control that appears to do nothing usually
means a rejected patch or a filtered group name, not a broken toggle.

### 2.3 The journal cap

The last row of the security panel is labelled **`Max journal entries`**, with a number input whose
placeholder is **`(never condense)`** and a button labelled **`Apply`**. The value persists as the
journal cap in the stored security settings; leaving the field empty (or entering zero or a negative
number) clears the cap back to "never condense", which is what the placeholder says. The in-panel
status line reports the current cap as `journal: ≤<N>` when one is set and `journal: ∞` when none is.
The file this value lands in is the shell's security settings file in the app's data directory —
**chapter 05** owns that file set and what to back up. The live run read this status line as
`… · journal: ∞` (with no cap set), which is the no-cap form of the same line — a live reading used as
evidence `PASS (C10-011)`, recorded on that row rather than as a second marker here, because it is
one line. (The rendered field value itself and the capped form of the status text are
covered by the same `live-unverified` row's existing marker, not by a second one. The cap is one of the enumerations this page cites by
derivation site rather than counting.)

## 3. The debug panel

The second panel is headed **`Debug / agent visibility`**. It renders a single status line whose
initial text is **`booting…`**.

**What it is supposed to hold, and what it actually paints.** ⟨GATE-6 LIVE FIX 2026-09-28⟩ By design
that line holds the app's own census in the form
`inTree <n> · registered <n> · unplaced <n> · destroyed <n> · prototypes <n>`, followed on the next
line by a whitespace-collapsed preview of the app graph's rendered HTML, truncated to a fixed preview
length with an ellipsis, or **`(empty)`** when there is nothing to preview. `[live-unverified]` — **this
is the row `C10-042`'s marker:** the census line and the preview are that row's observable. In the
live run it painted **neither**: the panel showed the **source text of the panel's own accessor** —
literally `debugText() { return this.debugValue; }` — instead of the census line, because the app
hands the node that accessor itself rather than the text it returns (the finding `F-8`, recorded on
that row).

So **do not use this panel as the operator's "is the app graph actually there" check** in this build:
what it shows about the app graph is not the census, and reading it as if it were will mislead you.
Use the app itself — the panes, the landing page and your own documents — and treat the census line
above as what this panel is meant to show once the defect is fixed. The limit is recorded in
**chapter 09** (`09-known-limits.md`), which owns the limits list. Nothing in this panel changes
anything.

## 4. The module panel and the operator-only tool runner

The third panel is headed **`Modules / extensions`**, with the hint:

> `Manual-UI only — installed modules + versions + quarantine status.`

and a status line that renders as
`corrupt: <true|false> · quarantined: [<names>] · loaded: [<names>]`. Beneath it, a module list renders
one line per installed module in the form `☑ <name>@<version>` (or `☐` when the module is disabled),
with the suffix ` (quarantined)` on a quarantined entry. If the panel has not yet read the module store,
the status line shows **`loading…`**. `[live-unverified]` — **this is the row `C10-044`'s marker:** the
status line and the module list are that row's observable (read live as
`corrupt: false · quarantined: [] · loaded: []`).

What the words mean:

- **quarantined** — the module is kept in the store but was **not** loaded, because its hash
  verification failed at boot. A quarantined module is excluded from the loaded set and never becomes
  live; its own line in the list says so.
- **corrupt** — the module registry file itself could not be read. The app **fails disabled**:
  no modules load, the status reads `corrupt: true`, and the app itself still starts. A corrupt module
  registry does not boot a partial registry.
- **loaded** — active: installed, not disabled, not quarantined. Only loaded modules contribute tools
  to the tool surface.

The panel also hosts the **operator-only module-tool runner**, with this hint:

> `Operator-only module-tool runner — invokes a registered module tool through the module + code two-gate (never exposed over MCP).`

The runner renders: a list of the registered module tool names (or a single **`(no module tools)`**
entry when there are none), a text field whose placeholder is **`args (JSON, optional)`**, a button
labelled **`Run tool`**, and a result line. A successful invocation renders `ok` when the tool returns
nothing and `ok: <result>` otherwise; a failure renders one of `error: no module runner configured`,
`error: no tool selected`, `error: invalid JSON args: <the text you typed>` or
`error: <message>`. `[live-unverified]` — **this is the row `C10-048`'s marker:** the runner's result
strings are that row's observable (read live as `error: no tool selected`).

Two rules to respect. The runner executes through the **module + code two-gate**: a module tool that
carries an executable body is trusted-equivalent to the code group, so it needs **both** `module` and
`code` enabled at the moment of invocation — enabling `module` alone is not enough. And the runner is
**operator-only**: it is authored in the isolated operator scope, it registers no new tool, and it is
never exposed over the tool surface. Chapter 07 owns nothing here; this panel is entirely the
operator's.

## 5. Managing the document stores (this page owns these controls)

The operator panel lists the **`RAG stores`** a user can see and the **`Manage RAG stores`** section
that changes them. The listing is read-only — no handler is attached to any listing node, and there is
no store switcher in the main window. Each listing row reads, in order:

`<name> — default: <yes|no> — persistence: <file> — corpus: <root or (project root)> — status: <status>`

The raw `status:` field is the store's own load status, rendered verbatim; it is not a friendliness
statement and it is not a health check. `[live-unverified]` — **this is the row `C10-054`'s marker:**
the rendered listing line is that row's observable (the battery read it live in the operator modal).

The management section then offers these controls, exactly as labelled:

- **`Add store`** — one phase. Typing a name and pressing it adds a store immediately.
- **`Remove`** — per non-default store. Two-phase.
- **`Rename`** — per non-default store, with the new name typed into the row's input. Two-phase.
- **`Set default`** — per non-default store. Two-phase.
- **`Rename default`** — on the default row only, with the new name typed into its input. Two-phase.
- a **confirmation strip** containing the operation's own summary text and two buttons,
  **`Confirm`** and **`Cancel`**;
- an error strip, which renders only when an operation failed.

**How the two phases actually behave** (this is what you will see, and it is not "one click"):

1. Your first press sends the request *without* confirmation. A destructive operation invokes nothing
   and returns a summary — the strip appears with the summary text and the `Confirm` / `Cancel`
   buttons.
2. Pressing **`Confirm`** re-sends the same operation with the confirmation flag set; only now does it
   run. Pressing **`Cancel`** clears the pending request without invoking anything.
3. While a confirmed apply of the same operation is in flight, a second press is ignored — a fast
   double-click on `Confirm` does not re-fire the operation.
4. A failure clears the pending request and shows the error strip; the live registry is unchanged.
   `[live-unverified]` — **this is the row `C10-056`'s marker:** the confirmation strip and the error
   strip as rendered are that row's observable (the battery saw the rename confirmation appear with
   `Confirm` / `Cancel`, and `Cancel` dismissed it without invoking anything).

The summary text itself is the authoritative warning, and it says what is at stake — for example, a
removal states that it unregisters the store and **strands its persistence file and journal**, that the
file is **never deleted**, and that it cannot be undone.

> **Warning — what a store change costs.** `Set default` and `Rename default` **re-bind the whole
> interface**: after a successful default change the app re-derives against the new default store, so
> what you were looking at changes under you. `Remove` and `Rename` affect the **whole app** — a
> removed store is unregistered everywhere, and a rename strands the old persistence file. Each
> destructive operation is **two-phase**, and `Add store` is the exception that is not. **Removing a
> store never deletes the file on disk**: the data is stranded, not destroyed, so it remains
> recoverable by hand if you know the file name.

> **Warning — these controls refuse a registry they cannot read.** Every management action here is
> refused while the store registry file is unreadable: the app will not rewrite a list it could not
> read, so each control declines instead of repairing anything, and the registry's own error line is
> what you get back. **What you lose if you ignore this:** time — the controls refuse identically
> every time you retry, and nothing you click in the modal will fix the file. Fix the file first; it
> is a file in the app's data directory, and **chapter 05** is the single place that describes it,
> what to inspect and what to copy aside (`05-your-data-on-disk.md`). The same condition is keyed in
> the failure reference (`08-troubleshooting-reference.md`), which owns the failure strings.
> ⟨GATE-6 LIVE FIX 2026-09-28⟩

Two further facts you should hold. The registry-management controls are **manual-UI only**: they are
reachable from the interface and never from the tool surface, so an agent cannot add, remove, rename or
re-default a store for you — that is deliberate. And they are **not group-gated**: no permission group
gates them, because the interface is a trusted surface; the gate protects the tool surface, not the
operator. Chapter 04 owns the store listing a person sees and the import path; chapter 05 owns the
files these operations strand and how to recover them.

## 6. The MCP endpoint

The app hosts the tool surface on a loopback HTTP endpoint. Everything below is the shipped
configuration.

- **Transports.** Two are available: `http` and `stdio`. The choice is resolved from the command line
  first (`--mcp-transport=http|stdio`) and then from the environment, and the **default is `http`**.
  Only `http` and `stdio` are accepted values; anything else falls through to the default.
- **Address and port.** In `http` mode the app serves a Streamable HTTP endpoint on
  **`127.0.0.1:<port>/mcp`** with the server bound to the loopback interface only. The default port is
  **`3787`**; it is resolved from `--mcp-port=<n>` first, then from the environment, then the default.
- **Path gate.** Only the path `/mcp` is served. Any other path answers **`404`** with the body
  `not found`.
- **Methods.** `GET` and `DELETE` answer **`405`** with the JSON-RPC body
  `{"jsonrpc":"2.0","error":{"code":-32000,"message":"Method not allowed."},"id":null}`. Any other
  method than `POST` answers **`405`** with the body `method not allowed`. The endpoint is stateless
  in `http` mode: each `POST` builds a fresh server and transport, so there is no long-lived session to
  reconnect.
- **The auth gate — and what the live run found.** When a loopback token is set, a `POST` must carry
  it, or it is rejected **before any tool runs**. Accepted forms: an `Authorization: Bearer <token>`
  header, or an `mcp-token` header with the bare token. The header lookup is case-insensitive, and the
  comparison is a constant-time match. A rejected request answers **`401`** with the body
  `{"jsonrpc":"2.0","error":{"code":-32001,"message":"Unauthorized"},"id":null}`. `[live-unverified]` —
  **this is the row `C10-069`'s marker:** the endpoint's actual answers are that row's observable.
  ⟨GATE-6 LIVE FIX 2026-09-28⟩ **This page does not promise that the
  gate rejects.** In the live run (2026-09-28) a `tools/call` sent with **no** token and one sent with
  a **wrong** token were both **admitted**, not answered `401`: the gate did not reject either request.
  Treat the token as a setting this app **stores and offers**, not as the protection you can rely on —
  the protection the endpoint does have is that it is bound to **loopback only** (the finding `F-9`,
  recorded on that row).
  The limit is recorded in **chapter 09** (`09-known-limits.md`), which owns the limits list.
- **When no token is set.** A null or empty configured token means "no token required": requests are
  admitted, and an empty-string token authenticates nothing (it is treated as no token at all, so it
  can never be used as a bypass).
- **The security gate is manual-UI only.** The endpoint's token and the enabled permission groups come
  from the security settings you edit in the modal; the app reads that stored configuration, applies it
  to the live gate, and re-applies it when you change it. There is **no tool** that reads or writes the
  security configuration — a group that is off means its tools are not registered on the endpoint at
  all, and an agent can neither see nor change the gate. The gate is built from the persisted
  configuration at startup and re-patched from the store's own filtered result on each change.

## 7. The tool-surface ↔ interface parity table

Derived from the tool list the app can register — `ProvidentMcpServer.ALL_TOOLS` — joined to the group
map `TOOL_GROUPS` with the `ToolGroup` union (both in main `security.ts`). It is **not** derived from
any older interface spec: where a stale census disagrees with the tool list, the tool list wins here.

- **Table population:** the table carries one row per name in the tool list, **plus two carve-out
  rows** — the asymmetry row and the group-map-only row. That is the table's own row count, and it is
  the number a re-derivation from the two cited sites must reproduce.
- **The `interface control` column** names a control only where this reading verified one in the
  renderer sources, naming the file that renders it. Where a tool has no control, the cell says
  `none found` — an absence established **by reading the pinned sources** (the searched path set and
  symbol are recorded in `C10-052`), not by assuming anything from the rendered app.
- **Two journals are distinct, and the table says so:** the History pane's Undo/Redo and its
  click-to-undo entries drive the **project journal** through the interface bridge, while the engine's
  own journal read/op tools are a **different** mechanism — the interface's History pane is not the
  engine journal.

### 7.1 One row per registered tool

| tool | group | interface control (or `none found`) |
| --- | --- | --- |
| `provident.dispatch` | dispatch | the app graph's handler nodes — a DOM click and a dispatch are the same seam (`pane-graph.ts`) |
| `provident.focus` | dispatch | `TabStrip.focus` — the main-focus tab strip (`tab-strip.ts`, `renderer.ts`) |
| `provident.get_rendered_html` | read | none found |
| `provident.get_markdown` | read | the html ⇄ markdown representation toggle (`sidebar-panes.ts`, `pane-graph.ts`) |
| `provident.list_targets` | read | none found |
| `provident.get_node_state` | read | none found |
| `provident.get_journal` | read | none found (the History pane reads the project journal, a different seam) |
| `provident.code.get` | read | none found |
| `provident.code.validate` | read | none found |
| `provident.load` | graph | none found |
| `provident.op` | graph | none found |
| `provident.export` | graph | none found |
| `provident.validate` | graph | none found |
| `provident.teardown` | graph | none found |
| `provident.journal` | graph | none found (Undo/Redo and History drive the project journal, not the engine journal) |
| `provident.code.set` | code | none found |
| `provident.code.create` | code | none found |
| `provident.code.delete` | code | none found |
| `provident.code.load` | code | none found |
| `provident.code.loadBatch` | code | none found |
| `module.install` | module | none found |
| `module.update` | module | none found |
| `module.list` | module | none found (the module panel's list + status line read the module store over their own channel, not this tool) |
| `rag.query` | rag | the `Search` pane's submit and advanced-search submit (`sidebar-panes.ts`) |
| `rag.get_document` | rag | none found |
| `rag.list_nodes` | rag | none found |
| `rag.get_edges` | rag | none found |
| `rag.backlinks` | rag | the `Links` pane (`sidebar-panes.ts`) |
| `rag.list_documents` | rag | none found |
| `rag-stream` | rag | none found |
| `get_query_audit_log` | rag | none found |
| `edit.set_content` | edit | the page-edit surface's commit-on-blur (`sidebar-panes.ts`) |
| `edit.create_node` | edit | none found |
| `edit.delete_node` | edit | none found |
| `edit.split_node` | edit | none found |
| `edit.merge_node` | edit | none found |
| `edit.set_edge` | edit | none found |
| `edit.import_markdown` | edit | the `File → Import…` path (`app-menu.ts`, `main.ts`) |
| `edit.set_doc_meta` | edit | none found |
| `code.template.get` | code | the `Template` pane (reads the template through the same seam: `bridge.template.get` — `sidebar-panes.ts`, `template-pane.ts`) |
| `code.template.validate` | code | the `Template` pane's **`Validate`** control (`template-pane.ts`) |
| `code.template.set` | code | none found (the pane reaches create/delete/reset/validate over the bridge; no control calls the set seam) |
| `code.template.create` | code | the `Template` pane's **`Add zone`** control (`template-pane.ts`) |
| `code.template.delete` | code | the `Template` pane's zone-row remove (a zone row is clickable: `template-zone-remove` — `template-pane.ts`) |
| `code.template.reset` | code | the `Template` pane's **`Reset`** control (`template-pane.ts`) |
| `gnosis.query` | gnosis | the `Gnosis Query` pane's **`Query engine`** control (`gnosis-panes.ts`) |
| `gnosis.stream` | gnosis | none found |
| `gnosis.status` | gnosis | the `Gnosis Status` pane's **`Refresh engine status`** control (`gnosis-panes.ts`) |
| `gnosis.document.get` | gnosis | the `Gnosis Documents` pane's document selection (`gnosis-crud-panes.ts`) |
| `gnosis.document.list` | gnosis | the `Gnosis Documents` pane's wiki/document selection (`gnosis-crud-panes.ts`) |
| `gnosis.wiki.get` | gnosis | the `Gnosis Wikis` pane's wiki selection (`gnosis-crud-panes.ts`) |
| `gnosis.wiki.list` | gnosis | the `Gnosis Documents`/`Gnosis Wikis` refresh controls (`gnosis-crud-panes.ts`) |
| `gnosis.document.create` | gnosis-edit | **`Create document`** (`gnosis-crud-panes.ts`) |
| `gnosis.document.update` | gnosis-edit | **`none found` — the interface control for this tool is deliberately PARKED** (the old control sent an empty graph and could blank a document, so it was removed rather than shipped; there is no Update button in the pane) |
| `gnosis.document.delete` | gnosis-edit | **`Delete`** (`gnosis-crud-panes.ts`) |
| `gnosis.document.publish` | gnosis-edit | **`Publish`** (`gnosis-crud-panes.ts`) |
| `gnosis.document.unpublish` | gnosis-edit | **`Unpublish`** (`gnosis-crud-panes.ts`) |
| `gnosis.document.archive` | gnosis-edit | **`Archive`** (`gnosis-crud-panes.ts`) |
| `gnosis.wiki.create` | gnosis-edit | **`Create wiki`** (`gnosis-crud-panes.ts`) |

### 7.2 Carve-out row — names that exist in the group map but are not tools

| name | group | status |
| --- | --- | --- |
| `module.disable`, `module.enable` | module | present in the group map `TOOL_GROUPS`; **not** in the tool list and **no registered tool definition** — so they are never advertised on the tool surface, and they are not counted among the tool rows above |

### 7.3 Interface-only controls (the reverse asymmetry)

These are reachable from the interface and have **no** tool counterpart. That is deliberate: they are
the operator's, and an agent must not be able to reach them.

| interface control | where | why it is interface-only |
| --- | --- | --- |
| `Settings` toggle, modal open/close, `Escape`, scrim | the settings modal (`index.html`, `modal-state.ts`) | shell chrome; not a tool surface |
| `Loopback token`, `Clear`, `Regenerate`, every group toggle, `Max journal entries`, `Apply` | `Security & agent permissions` (`secure-panels.ts`) | the security channel is interface-only by design — an agent cannot grant itself capabilities |
| `Run tool` + the module-tool list and args field | the module panel's runner (`secure-panels.ts`, `extensions.ts`) | operator scope only; the runner registers no tool |
| `Add store`, `Remove`, `Rename`, `Set default`, `Rename default`, `Confirm`, `Cancel` | `Manage RAG stores` (`sidebar-panes.ts`) | registry management is manual-UI only (A-P2-6/A-P2-7) and is not group-gated |
| the operator pane-visibility toggles, `Switch to markdown` / `Switch to html`, top-K and default-document readouts | the operator `Settings` pane (`sidebar-panes.ts`) | operator settings, not an agent capability |
| the query-audit **log** | readable only through the tool surface (`get_query_audit_log`) | the log exists and the tool reads it; **no interface panel renders it** — the parity table's row for that tool says `none found`, and the limits chapter lists the panel among the parked surfaces |

## 8. Two things this page will not promise you

- **No reranker, and a boot-time status reading.** The engine's status is a snapshot taken during its
  start-up probe and is not re-evaluated afterwards, and the engine's reranker capability is false in
  every reachable state. Both are recorded as known limits — see the limits chapter — and neither is
  repaired by anything on this page.
- **No appearance control.** The stored appearance setting is applied at startup, and **no control in
  the app writes it**, including every control described on this page. See the limits chapter.

---

## Evidence table

| claim id | artifact path | symbol/label (verbatim) | status | live evidence |
| --- | --- | --- | --- | --- |
| `C10-001` | Astrographer `src/renderer/modal-state.ts` | `export function installSettingsModal(): void` | source-verified | n/a |
| `C10-002` | Astrographer `src/renderer/index.html` | `<div id="settings-modal" class="settings-modal is-closed">`, `#settings-modal-scrim`, `#settings-modal-body` | source-verified | n/a |
| `C10-003` | Astrographer `src/renderer/index.html` | `.settings-modal.is-closed { display: none; }` | source-verified | n/a |
| `C10-004` | Astrographer `src/renderer/modal-state.ts` | the literal `e.key === 'Escape'` close route; `scrim.addEventListener('click', …)`; the toggle `click → toggle` | source-verified | n/a |
| `C10-005` | Astrographer `src/renderer/modal-state.ts` | `keep.push(controller.isOpen() ? 'is-open' : 'is-closed')` | source-verified | n/a |
| `C10-006` | Astrographer `src/renderer/modal-state.ts` | `if (panes != null …) body.appendChild(panes)`; `if (opPanes != null …) body.appendChild(opPanes)` | source-verified | n/a |
| `C10-007` | Astrographer `src/renderer/index.html` | `<button id="settings-toggle" class="settings-toggle" type="button">Settings</button>` | source-verified | n/a |
| `C10-008` | Astrographer `src/renderer/renderer.ts` | `installSettingsModal()`; the mounts comment (`#panes` = SecurePanels, `#operator-panes` = the SidebarPanes operator graph) | source-verified | n/a |
| `C10-009` | Astrographer `src/renderer/secure-panels.ts` | `content: 'Security & agent permissions'` | source-verified | n/a |
| `C10-010` | Astrographer `src/renderer/secure-panels.ts` | `content: 'Manual-UI only — never exposed over MCP (an agent cannot grant itself capabilities).'` | source-verified | n/a |
| `C10-011` | Astrographer `src/renderer/secure-panels.ts` | status line `token: ${this.cfg.token ? '••••' : '(none)'} · enabled: [${…}]` + `journal: ≤${…}` / `journal: ∞` | live-unverified | PASS (`C10-011`) |
| `C10-012` | Astrographer `src/renderer/secure-panels.ts` | `content: 'Loopback token'` | source-verified | n/a |
| `C10-013` | Astrographer `src/renderer/secure-panels.ts` | `placeholder: '(none)'` (token input); `readonly: true` | source-verified | n/a |
| `C10-014` | Astrographer `src/renderer/secure-panels.ts` | `content: 'Clear'`, `content: 'Regenerate'`; `TOKEN_CLEAR_BODY` / `TOKEN_GEN_BODY` | source-verified | n/a |
| `C10-015` | Astrographer `src/main/security.ts`; `src/main/mcp-server.ts` | `export type ToolGroup = 'read' \| 'dispatch' \| 'graph' \| 'code' \| 'module' \| 'rag' \| 'edit' \| 'gnosis' \| 'gnosis-edit'`; the `#security-token` controls are never an MCP tool | source-verified | n/a |
| `C10-016` | this repo `docs/specs/engine-transport-auth-spec.md` (`S-7`) | the engine's **spawn-channel transport token** (§7.2/§7.3/§7.4) — the second secret | source-verified | n/a |
| `C10-017` | Astrographer `src/main/preload.ts` | the preload bridge exposes the security get/set channel only; no engine-token read/display/send anywhere in it | source-verified | n/a |
| `C10-018` | Astrographer `src/main/security.ts` | `const TOOL_GROUPS: Record<string, ToolGroup> = {…}` | source-verified | n/a |
| `C10-019` | Astrographer `src/renderer/secure-panels.ts` | `const GROUPS = ['read','dispatch','graph','code','module','rag','edit','gnosis','gnosis-edit'] as const` | source-verified | n/a |
| `C10-020` | Astrographer `src/renderer/secure-panels.ts` | `GROUP_LABELS` — `'read (get_rendered_html, get_markdown, list_targets, get_node_state, code.get, code.validate)'` | source-verified | n/a |
| `C10-021` | Astrographer `src/renderer/secure-panels.ts` | `'dispatch (synthetic event driving)'` | source-verified | n/a |
| `C10-022` | Astrographer `src/renderer/secure-panels.ts` | `'graph (load, op, export, validate, teardown)'` | source-verified | n/a |
| `C10-023` | Astrographer `src/renderer/secure-panels.ts` | `'code (code.set/create/delete/load — evaluates handler bodies)'` | source-verified | n/a |
| `C10-024` | Astrographer `src/renderer/secure-panels.ts` | `'module (module.install/update/list + module:<name>.<tool> extensions — trusted-equivalent to code)'` | source-verified | n/a |
| `C10-025` | Astrographer `src/renderer/secure-panels.ts` | `'rag (rag.query, rag-stream, get_document, list_nodes, get_edges, backlinks, get_query_audit_log, list_documents — read-only retrieval)'` | source-verified | n/a |
| `C10-026` | Astrographer `src/renderer/secure-panels.ts` | `'edit (edit.set_content/create_node/delete_node/split_node/merge_node/set_edge — mutating)'` | source-verified | n/a |
| `C10-027` | Astrographer `src/renderer/secure-panels.ts` | `'gnosis (gnosis.query, gnosis.stream, gnosis.status + the read-only gnosis.document.*/gnosis.wiki.* — the Gnosis engine retrieval trio + document/wiki reads)'` | source-verified | n/a |
| `C10-028` | Astrographer `src/renderer/secure-panels.ts` | `'gnosis-edit (gnosis.document.create/update/delete/publish/unpublish/archive + gnosis.wiki.create — mutating Gnosis document/wiki CRUD)'` | source-verified | n/a |
| `C10-029` | Astrographer `src/main/security.ts` | `defaultSecurityConfig()` → `{ token: null, enabled: ['read', 'dispatch'] }` | source-verified | n/a |
| `C10-030` | Astrographer `src/main/security-store.ts` | `current = { token: null, enabled: ['read', 'dispatch'], maxJournalLength: undefined }` (missing/corrupt file fallback) | source-verified | n/a |
| `C10-031` | Astrographer `src/renderer/secure-panels.ts` | `private cfg: SecuritySettings = { token: null, enabled: ['read', 'dispatch'] }` | source-verified | n/a |
| `C10-032` | Astrographer `src/main/security-store.ts` | `const VALID_GROUPS = new Set([…])`; the `set()` filter; `sanitize()` | source-verified | n/a |
| `C10-033` | Astrographer `src/main/security.ts` | `applyPatch` — a malformed `token`/`groups`/`disable` field returns the unchanged config (whole-patch rejection, never throws) | source-verified | n/a |
| `C10-034` | Astrographer `src/main/security.ts` | `TOOL_GROUPS` — `'module.disable': 'module'`, `'module.enable': 'module'` | source-verified | n/a |
| `C10-035` | Astrographer `src/main/mcp-server.ts` | `allowedToolNames()` → `registeredToolNames(this._gate, ProvidentMcpServer.ALL_TOOLS)` (a group that is off is not registered) | source-verified | n/a |
| `C10-036` | Astrographer `src/renderer/secure-panels.ts` | `TOGGLE_BODY` — reads `data-group` / `data-on`, then `s.set({ disable: [group] })` or `s.set({ groups: [group] })` | source-verified | n/a |
| `C10-037` | Astrographer `src/renderer/gnosis-crud-panes.ts`; `src/renderer/gnosis-panes.ts` | the fail-closed group gates (`readClosed` / `editClosed`; `the gnosis group is not enabled`) | source-verified | n/a |
| `C10-038` | Astrographer `src/renderer/secure-panels.ts` | `content: 'Max journal entries'` | source-verified | n/a |
| `C10-039` | Astrographer `src/renderer/secure-panels.ts` | `placeholder: '(never condense)'`; `content: 'Apply'`; `JOURNAL_LENGTH_BODY` | source-verified | n/a |
| `C10-040` | Astrographer `src/main/security-store.ts` | `maxJournalLength` sanitize/persist (`> 0 ? Math.floor(…) : undefined`); `provident-security.json` | source-verified | n/a |
| `C10-041` | Astrographer `src/renderer/secure-panels.ts` | `content: 'Debug / agent visibility'`; `content: 'booting…'` | source-verified | n/a |
| `C10-042` | Astrographer `src/renderer/secure-panels.ts` | `inTree ${…} · registered ${…} · unplaced ${…} · destroyed ${…} · prototypes ${…}`; `(empty)`; the `PREVIEW_MAX` ellipsis | live-unverified | FAIL (`F-8`) |
| `C10-043` | Astrographer `src/renderer/secure-panels.ts` | `content: 'Modules / extensions'`; `content: 'Manual-UI only — installed modules + versions + quarantine status.'`; `content: 'loading…'` | source-verified | n/a |
| `C10-044` | Astrographer `src/renderer/secure-panels.ts` | `corrupt: ${…} · quarantined: [${…}] · loaded: [${…}]`; `${m.disabled ? '☐' : '☑'} ${m.name}@${m.version}${m.quarantined ? ' (quarantined)' : ''}` | live-unverified | PASS (`C10-044`) |
| `C10-045` | Astrographer `src/main/module-store.ts` | `ModuleStoreStatus { corrupt, quarantined, loaded }`; `createModuleStore`; `setDisabled(name, disabled)`; the hash-failure quarantine (kept, never loaded); fail-disabled on a corrupt file | source-verified | n/a |
| `C10-046` | Astrographer `src/renderer/secure-panels.ts` | hint `Operator-only module-tool runner — invokes a registered module tool through the module + code two-gate (never exposed over MCP).` | source-verified | n/a |
| `C10-047` | Astrographer `src/renderer/secure-panels.ts` | `(no module tools)`; `placeholder: 'args (JSON, optional)'`; `content: 'Run tool'` | source-verified | n/a |
| `C10-048` | Astrographer `src/renderer/secure-panels.ts` | `ok` / `ok: ${…}`; `error: no module runner configured`; `error: no tool selected`; `error: invalid JSON args: ${raw}`; `error: ${message}` | live-unverified | PASS (`C10-048`) |
| `C10-049` | Astrographer `src/main/security.ts` | `moduleToolAllowed` — a `module:` tool with an executable body requires **module AND code** at each call | source-verified | n/a |
| `C10-050` | Astrographer `src/main/main.ts` | `IPC_MODULE_TOOL_INVOKE` → `mcp.invokeTool(tool, payload.args)`; `Manual-UI only: the MCP tool handlers never route here` | source-verified | n/a |
| `C10-051` | Astrographer `src/renderer/renderer.ts`; `src/renderer/extensions.ts` | the runner host wiring (`moduleBridge.listTools`, `moduleBridge.invoke`) and `CapabilityRouter.listTools`/`invokeTool` | source-verified | n/a |
| `C10-052` | Astrographer `src/renderer/**` — searched that path set for each tool name in `ALL_TOOLS` | the `interface control` column's `none found` cells: no renderer control calls that tool's seam (searched symbols: the `ALL_TOOLS` names) | source-verified | n/a |
| `C10-053` | Astrographer `src/renderer/sidebar-panes.ts` | `content: 'RAG stores'`; `U-MS5 — the read-only store-listing section (… NO handlers on any node — read-only, no switcher)` | source-verified | n/a |
| `C10-054` | Astrographer `src/renderer/sidebar-panes.ts` | `${s.name} — default: ${…'yes':'no'} — persistence: ${s.persistenceFile} — corpus: ${s.corpusRoot ?? '(project root)'} — status: ${s.status}` | live-unverified | PASS (`C10-054`) |
| `C10-055` | Astrographer `src/renderer/sidebar-panes.ts` | `content: 'Manage RAG stores'`; `content: 'Add store'`; `content: 'Remove'`; `content: 'Rename'`; `content: 'Set default'`; `content: 'Rename default'` | source-verified | n/a |
| `C10-056` | Astrographer `src/renderer/sidebar-panes.ts` | `content: 'Confirm'`; `content: 'Cancel'`; the confirm strip renders only when a pending request exists; the error strip only on failure | live-unverified | PASS (`C10-056`) |
| `C10-057` | Astrographer `src/main/mcp-server.ts` | `handleRagStoreManageIpc` — `{ confirmationRequired: true, summary }` without confirmation, `{ ok: true, done }` on success, `{ ok: false, error }` on failure (the live registry unchanged on failure) | source-verified | n/a |
| `C10-058` | Astrographer `src/main/mcp-server.ts` | the confirmation summaries — `Remove store '<name>'? This unregisters it and STRANDS its persistence file '<file>' + journal (never deleted). This cannot be undone.`; `Rename store '<from>' to '<to>'? … its file '<file>' is stranded.`; `Make store '<name>' the default? Queries and edits target the default until reassigned.`; `Rename the default store to '<to>'? It stays the default under the new name.` | source-verified | n/a |
| `C10-059` | Astrographer `src/main/mcp-server.ts` | `remove` / `rename` / `setDefault` / `renameDefault` return `confirmationRequired: true`; `add` applies immediately | source-verified | n/a |
| `C10-060` | Astrographer `src/renderer/sidebar-panes.ts` | `registryManage` — a repeat confirmed apply of the same op while in flight is ignored; a successful `setDefault`/`renameDefault` calls `requestRebuild()` | source-verified | n/a |
| `C10-061` | Astrographer `src/renderer/sidebar-panes.ts` | `registryManageDismiss` — clears the pending confirmation without invoking any seam | source-verified | n/a |
| `C10-062` | Astrographer `src/main/main.ts` | `Manual-UI only: never an MCP tool — an agent cannot manage the registry over MCP (A-P2-6/A-P2-7). NOT group-gated (IPC-SURFACE-NOT-GROUP-GATED).` | source-verified | n/a |
| `C10-063` | Astrographer `src/shared/types.ts` | `RagStoreManageOp = 'add' \| 'remove' \| 'rename' \| 'setDefault' \| 'renameDefault'`; `RagStoreManageResult` (the three result members) | source-verified | n/a |
| `C10-064` | Astrographer `src/main/main.ts` | `transportFromArgs` — `--mcp-transport=http|stdio`, else the environment, else `'http'` | source-verified | n/a |
| `C10-065` | Astrographer `src/main/mcp-server.ts` | the http transport — Streamable HTTP on `127.0.0.1:<port>/mcp`, loopback listen, stateless per request | source-verified | n/a |
| `C10-066` | Astrographer `src/main/main.ts`; `src/main/mcp-server.ts` | `portFromArgs` (`--mcp-port=`, environment, else `3787`); `this.port = opts.port ?? 3787` | source-verified | n/a |
| `C10-067` | Astrographer `src/main/mcp-server.ts` | `if (url.pathname !== '/mcp')` → `res.writeHead(404)` + `res.end('not found')` | source-verified | n/a |
| `C10-068` | Astrographer `src/main/mcp-server.ts` | `GET`/`DELETE` → `405` + `{"jsonrpc":"2.0","error":{"code":-32000,"message":"Method not allowed."},"id":null}`; any other non-`POST` → `405` + `method not allowed` | source-verified | n/a |
| `C10-069` | Astrographer `src/main/mcp-server.ts`; `src/main/security.ts` | `if (!this._gate.checkRequest(req.headers as never).ok)` → `401` + `{"jsonrpc":"2.0","error":{"code":-32001,"message":"Unauthorized"},"id":null}`; `authorized()` accepts `Authorization: Bearer <token>` or the `mcp-token` header, case-insensitive, constant-time compare `[live-unverified]` | live-unverified | FAIL (`F-9`) |
| `C10-070` | Astrographer `src/main/security.ts` | `if (token === null \|\| token === '') return token === null` — no token configured means requests are admitted; an empty token authenticates nothing | source-verified | n/a |
| `C10-071` | Astrographer `src/main/main.ts` | the gate is built from the persisted security configuration at startup and re-patched from the store's filtered result on each change; `IPC_SECURITY_GET`/`IPC_SECURITY_SET` are the manual-UI surface | source-verified | n/a |
| `C10-072` | Astrographer `src/main/mcp-server.ts` | `static readonly ALL_TOOLS: string[] = [ … ]` — the derivation site of the parity table's tool rows | source-verified | n/a |
| `C10-073` | Astrographer `src/main/security.ts` | `TOOL_GROUPS` + `ToolGroup` — the derivation site of the parity table's group column | source-verified | n/a |
| `C10-074` | Astrographer `src/main/mcp-server.ts` | `'gnosis.document.update'` in `ALL_TOOLS` (the tool exists) | source-verified | n/a |
| `C10-075` | Astrographer `src/renderer/gnosis-crud-panes.ts` | comment `W1-Q12 (U-PARITY-PARTIALS §1.2) — the Update control is PARKED` (no Update control authored) | source-verified | n/a |
| `C10-076` | Astrographer `src/renderer/gnosis-crud-panes.ts` | `content: 'Create document'`, `content: 'Delete'`, `content: 'Publish'`, `content: 'Unpublish'`, `content: 'Archive'`, `content: 'Create wiki'` | source-verified | n/a |
| `C10-077` | Astrographer `src/renderer/gnosis-panes.ts` | `title: 'Gnosis Status'`, `title: 'Gnosis Query'`; `content: 'Refresh engine status'`, `content: 'Query engine'` | source-verified | n/a |
| `C10-078` | Astrographer `src/renderer/pane-graph.ts`; `src/renderer/sidebar-panes.ts` | `content: 'Open in a tab'`; `title: 'Search'`, `title: 'Documents'`, `title: 'Links'`, `title: 'Template'`, `title: 'Settings'` | source-verified | n/a |
| `C10-079` | Astrographer `src/renderer/pane-graph.ts`; `src/renderer/sidebar-panes.ts` | `content: 'Undo'`, `content: 'Redo'`, `History`; the project-journal seams `historyUndo`/`historyRedo`/`historyEntryClick` → `journalOp` | source-verified | n/a |
| `C10-080` | Astrographer `src/renderer/tab-strip.ts` | `focus(payload)` — the shared focus-selection seam the tool `provident.focus` reaches | source-verified | n/a |
| `C10-081` | Astrographer `src/renderer/pane-graph.ts`; `src/renderer/render-shared.ts` | clickable/`provident.dispatch` equivalence on authored handler nodes; `content: 'Switch to markdown'` / `content: 'Switch to html'` rendering in the operator pane | source-verified | n/a |
| `C10-082` | Astrographer `src/main/app-menu.ts`; `src/main/main.ts` | `File → Import…` (`label: 'Import…'`) routing to the import path (`edit.import_markdown` server-side equivalent) | source-verified | n/a |
| `C10-083` | this repo `docs/decisions.md` (`S-17`) | `SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS` — `reranker: true although no reranker implementation exists anywhere in src/` | source-verified | n/a |
| `C10-084` | this repo `docs/defects.md` (`S-7`) | `P-8` — the status surface is a boot-time snapshot (`the boot sets engine_state once`) | source-verified | n/a |
| `C10-085` | Astrographer `src/renderer/modal-state.ts`; `src/renderer/index.html` | the modal's rendered behaviour: the `is-open`/`is-closed` class token swap, hidden-when-closed, `Escape` closes, a scrim click closes, a content click does not (`installSettingsModal`) `[live-unverified]` | live-unverified | PASS (`C10-085`) |
| `C10-086` | Astrographer `src/renderer/secure-panels.ts` | the token input's rendered value as a substituted value: `syncConfig` writes `mutation.push({ targetProp: 'content', value: this.cfg.token ?? '' })` for `#token-input`, whose authored props are `{ id: 'token-input', placeholder: '(none)', readonly: true }` `[live-unverified]` | live-unverified | not driven (`C10-086`) |
| `C10-087` | Astrographer `src/main/rag-store-registry-write.ts` | `rag-store-registry-write: registry file unreadable (<path>); refusing to mutate a corrupt registry` — the refusal every management action returns while the registry cannot be read (the warning in §5's consequence statement) | source-verified | n/a |

## Claim census

- **Total claims: 87. `live-unverified`: 9.**

**Census arithmetic, stated so it is checkable.** The evidence table above carries **87 rows**: the
rows `C10-001`…`C10-087` — `C10-084` and `C10-085` were the chapter's last two rows as authored, and
`C10-086` (the token input's substituted value) and `C10-087` (the registry-write refusal behind §5's
consequence warning) were added by the fix pass before this one, immediately after them. Of those **87
rows, 9 are `live-unverified`**: `C10-011` (the security status line and group rows), `C10-042` (the
debug census/preview line), `C10-044` (the module status line and module list), `C10-048` (the
runner's result strings), `C10-054` (the store listing line), `C10-056` (the confirm strip and the
error strip), `C10-069` (the endpoint's actual `401`/`405` answers), `C10-085` (the modal's rendered
open/close behaviour) and `C10-086` (the token input's substituted value). **Each of the nine carries
the inline marker `[live-unverified]` at its claim's site in the body**: §1 (the modal's open/close
behaviour), §2.1 (the token input's value), §2.2 (the rendered status line and group rows), §3 (the
debug status line), §4 (the module status/list and the runner result), §5 (the store listing line and
the confirm/error strips) and §6 (the endpoint's answers). **The marker set and the row set agree
exactly: nine markers, nine rows, one marker per row** — no `live-unverified` claim lacks its inline
marker, and no inline marker lacks a row. The remaining **78 rows are `source-verified`** — including
`C10-052`, the searched-absence row behind the parity table's `none found` cells and `C10-087`, the
registry-write refusal — which are readings of the pinned sources and are therefore **not** marked
inline.

## Declared certifying gate

- **Certifying gate: gate 5 (blind greens).** Declared with reason: this chapter carries `live-unverified`
  rows (9), so the "gate 4 only if zero `live-unverified`" proviso does not apply; the source-verified
  majority (78 rows) is checkable at gate 4, and the parity table's derivation sites are re-derivable
  from source alone at the blind gate. The **`live evidence` column never changes this declaration**: a
  live PASS is additive evidence and retires no row, and the live failures (`F-8`, `F-9`, and the
  group/panes divergence `F-6` whose reading sits on `07`/`08`) are findings against the build, not
  green readings for this page.

**The `live evidence` column, and how it is counted.** The evidence table's fifth column records what
the **gate-6 live battery** (2026-09-28) added to this page. It is **additive evidence only**: a live
PASS never changes a row's `source-verified` / `live-unverified` status and never retires another row,
and no page of this set is app-green or live-green. Its values are a closed set, in the form §5.2(3a)
requires — `PASS (<row id>)` · `FAIL (<finding id>)` · `not driven (<row id>)` · `n/a`. Of the 87 rows,
**6** carry a live **PASS** — `C10-011` (the security status line read live as
`token: (none) · enabled: [read, dispatch, code] · journal: ∞`), `C10-044` (`corrupt: false ·
quarantined: [] · loaded: []`), `C10-048` (`error: no tool selected`), `C10-054` (the store listing
line), `C10-056` (the rename confirmation with `Confirm`/`Cancel`) and `C10-085` (the modal's
`is-open`/`is-closed` classes with `Esc` and the scrim) — **2** carry a live **FAIL** (`C10-042` for
`F-8` and `C10-069` for `F-9`), **1** carries `not driven` (`C10-086`, read live only with no token
set), and the remaining **78** are `n/a`: a source reading with **no live surface of its own**. 6 + 2 + 1 + 78 = 87. **⟨AMENDED 2026-09-28 — gate-5 bookkeeping
rulings⟩** the cells carry the closed value only (`R-1`) — the observations (the masked-token reading,
the module line, the runner string, the confirm strip, the modal classes) are carried here and in the
body, not inside a cell — and the rows the ledger carries no verdict for read `n/a` (`R-2`/`R-3`);
this page's `C10-086` keeps `not driven` with its row id, as the ledger's own NOT-DRIVABLE list carries
it. **⟨RECONCILED 2026-09-28⟩** the tally above is re-read from this page's own cells after this pass and
is unchanged — **6 PASS · 2 FAIL · 1 not driven · 78 `n/a` over 87 rows** — and the ledger's extension
adds nothing to it and takes nothing from it: `C10-085`'s `PASS` (the modal's rendered
`is-open`/`is-closed` swap with `Esc` and the scrim) is now a **ledger row** as well as this page's cell,
so the page and the ledger agree on it; `C10-053` is **withdrawn from the ledger's PASS list** for want of
any page verdict, and this page's `C10-053` cell reads `n/a`, so the page needed no change for it. The
census (`87` / `9`), the nine `live-unverified` rows and their `status` cells are unchanged, and the
marker set remains 1:1 (nine rows, nine claim-site markers in the body, no marker inside a table cell);
the sentence the gate-7 pass flagged in §2.1's neighbourhood — "the same **two names**" — is rewritten
to name the groups (`read`, `dispatch`) with `defaultSecurityConfig()` cited, per §5.3(4)/`AC-35`, and
the superseded wording stays visible there. **The convention, stated once for this page:** a
`FAIL` cell names a finding id that exists in the gate-6 report,
and **a single finding may annotate several dependent rows** — but it is recorded as `FAIL` on the row
the ledger attributes it to, and the rows that describe the same behaviour from another angle name that
row instead of repeating the verdict. Here `F-8` sits on `C10-042`, `F-9` on `C10-069`, and the
group/panes divergence `F-6` is recorded on the rows the ledger attributes it to (`07`'s and `08`'s
group/panes rows), not minted again on this page's group-gate rows. No cell carries prose. The gate-6 annotation
marker `⟨GATE-6 LIVE FIX 2026-09-28⟩` and the live finding ids `F-6`, `F-8` and `F-9` are internal ids
of this fix pass and are recorded here and in the cells they annotate rather than in the reader-facing
prose.

## Evidence footer

Sources cited by id and path: `S-1` (Astrographer `src/renderer/**`, `src/renderer/index.html`,
`src/main/**` — every label, panel header, hint, button and the settings-modal frame with its
re-parented mounts); `S-9` (the `userData` file set and the boot outcome chain, plus the module
registry/handler chain — `createModuleStore`/`status()`, `IPC_MODULE_GET`/`IPC_MODULE_SET_DISABLED`/
`IPC_MODULE_TOOL_LIST`/`IPC_MODULE_TOOL_INVOKE`, `transportFromArgs`/`portFromArgs`, `#module-pane`/
`#module-runner`/`Run tool`, `CapabilityRouter`); `S-12` (the parity table re-derived from
`ALL_TOOLS` + `TOOL_GROUPS`/`ToolGroup`, plus the endpoint's transport/port/auth seam —
`ProvidentMcpServer`, the `127.0.0.1` listen, the `401` gate, `transportFromArgs`/`portFromArgs`);
`S-13` (the risky-action seams, incl. the registry-write seam the store controls reach); `S-7` (the
engine's own specs and this repo's `docs/defects.md` `P-8`, and `docs/specs/engine-transport-auth-spec.md`
§7.2/§7.3/§7.4 for the engine's spawn-channel transport token); `S-16` (**this repository's**
`docs/specs/gnosis.md` — the canonical behaviour contract, admitted by §5.9's widening for its own
semantics; `S-7` stays the authority on the wire reading); `S-17` (**this repository's**
`docs/decisions.md` — the DECIDED rows, `SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS` included, **distinct**
from `S-5`'s Astrographer copy of that filename); `S-15` (this unit's own contract file and adoption
dossier — cited for the adopted identifiers, `A-6`'s engine-token distinction above all, and **never**
for app behaviour); `S-14` (the searched path set behind the parity table's
`none found` cells); `S-5` (what is PARKED and what is DECIDED — the parked Update control and the
parked interface surfaces). The tool list, the group map and every label cited are those of the pinned
Astrographer tree at `7df7571da78e8ae500b350c540a013a0e94e18dc`.

Cross-references to the owning pages: chapter 02 (window chrome, the pane census and the settings-modal
summary), chapter 04 (the store listing a person sees, the import path), chapter 05 (the `userData`
file set, what to back up, recovery of a corrupt or stranded file — including the registry that §5's
consequence warning points at), chapter 07 (the engine panes, the states and flags, the document
controls, the day-one explanation), chapter 08 (failure strings — this page does not key them),
chapter 09 (the single authoritative limits list, the boot-time status snapshot, the parked surfaces,
and the live-confirmed limits this page's `F-6`/`F-8`/`F-9` findings feed).

Internal ids that may not appear in this page's prose: claim ids `C10-001`…`C10-087`; the source-map
ids `S-1`, `S-5`, `S-7`, `S-9`, `S-12`, `S-13`, `S-14`, `S-15`, `S-16`, `S-17`; the defect id `P-8`; the decision id
`SUBSYSTEM-FLAG-CAPABILITY-SEMANTICS`; the parking row ids `A-P2-6`, `A-P2-7`, `W1-Q12`,
`U-PARITY-PARTIALS`; and the file paths and symbols named in the evidence table above. The gate-6
annotation marker `⟨GATE-6 LIVE FIX 2026-09-28⟩` and the live finding ids `F-6`, `F-8` and `F-9` are
internal ids of this fix pass: they appear in the body only as the annotations and `live:` markers on
the statements they correct, and are listed here. This page is the last page of the set, and the
store-management controls, the parity table and the MCP loopback token are described authoritatively
here and nowhere else.
