# Astrographer — Gnosis's front-end (the proxy seam)

**Edge:** Astrographer (shell) ↔ Gnosis (engine) — the **proxy seam** (`docs/specs/gnosis.md` §5.1).

## Nature

Astrographer is Gnosis's **front-end**. Gnosis is a **pure backend**: it has
**no MCP surface and no GUI surface** (§4.6.2). The Astrographer Electron shell
provides the GUI + MCP surfaces that proxy Gnosis's API.

## Mechanism

The shell proxies engine calls to Gnosis over the **`RagStore` interface**
(`docs/specs/gnosis.md` §4.1.5, persistence) + the **query/stream/engine-status
API** (§4.6.1, retrieval). This is the natural IPC/process boundary: Gnosis
runs as a separate process (the multithread-capable Rust engine); the shell
talks to it over IPC/HTTP. A future engine swap is isolated to this seam.

## The contract the shell proxies

- **Document store (§4.1):** `createDocument`/`getDocument`/`updateDocument`/
  `deleteDocument`/`publishDocument`/`unpublishDocument`/`archiveDocument`/
  `listDocuments`/`createWiki`/`getWiki`/`listWikis`.
- **Knowledge graph (§4.2):** adjacency methods, topological resolution, the
  triple operations, entity resolution, manual overrides.
- **Fact/citation (§4.3):** `getFact`/`listFacts`/`getProfileSummary`,
  `getQueryAuditLog` (the audit-log recording is engine-side; the MCP tool + GUI
  panel are shell-side).
- **Consistency (§4.4):** `getConsistencyReport`.
- **RAG (§4.6.1):** `ragQuery`/`ragStream`/`getEngineStatus`.
- **Atomic batched writes (§14.10 of the wire contract, landed 2026-12-19):**
  `POST /batch` — an ordered, atomic batch of the eight allowlisted mutations
  (documents, facts, annotations, `approveFact`) with per-op tokens, a cursor,
  preconditions, `dryRun`, and the additive `attestation` block. The shell's
  implementation guide is **`docs/consumer-batch-guide.md`**; the approval
  authority stays shell-side (the engine records).

## Ontology (custom node types, properties, constraints)

The registry surface (`GET /ontology`, `POST /ontology/types|properties|constraints`,
`GET|POST /ontology/instances`) landed as rows 23–28: **one global registry per
engine store**, custom types as annotations rather than `kind` values, and a
**capital-first** type grammar (`Block` yes, `block` no). The shell's guide is
**`docs/consumer-ontology-guide.md`** — the naming answer up front, the three
grammars side by side, the declare→property→constraint→instance sequence, and
the refusals to map.

## Soft requirements (`should have`)

Landed 2026-12-19 (`ONTOLOGY-SHOULD-HAVE` units 1–2) on top of the batch surface.
A wiki may declare **soft** requirements — `should`, never `must` — over typed
nodes and facts, and read a derived, globally ranked list of the subjects that
fall short (`docs/specs/gnosis.md` §4.9).

- **Routes (wire rows 35–41):** the six record routes — `POST|GET
  /wikis/:id/rules`, `POST /wikis/:id/rules/:rule_key/retire`, `POST|GET
  /wikis/:id/waivers`, `POST /wikis/:id/waivers/retire` — and the view,
  `GET /wikis/:id/incomplete` (`docs/specs/engine-wire-contract.md` §14.11,
  §14.11.1).
- **The invariant the shell must honour:** a `should` **never** refuses, delays
  or annotates a write, never enters the batch post-state validator, and is
  never an invalid state. Incompleteness is a **derived observation on a read**,
  ordered by an interconnectedness score (`C + 0.5·R + 0.5·P + 0.25·M`, quarter
  units, non-citation terms capped at `C`). Render it as **advisory**: an
  incomplete subject is not an error, and a fiat approval does **not** clear it.
- **The waiver model:** the per-subject manual declaration of the computed
  result (§4.2.8) — identity `(wiki, ruleKey, subject)`, authored
  (`caller` + `authorship`), justified (`reason`), auditable (the list),
  tombstone-retirable and re-declarable. It moves a subject from `total` to
  `waived`; a waiver on a satisfied subject counts nothing; `approveFact` can
  never produce one.
- **The measured cost:** the view evaluates the whole candidate set per request
  (no cap, no cursor) — **median 85.5 ms**, and 91.7 / 99.0 / 92.7 ms on three
  re-runs, at **500 candidates / 50 live waivers** on the target box
  (≈0.17–0.20 ms per candidate; SH-47). Budget the call; it grows with the
  candidate set, never with `limit`.
- **Guide:** `docs/consumer-should-have-guide.md` — the model in one screen, the
  six routes with request/response examples, the item and aggregate shapes, the
  score as the UI must explain it, the fiat worked example, the two worked
  sequences, the shell checklist and the open items.

## Value

The shell gains the full engine work-package (document store, knowledge graph,
fact/citation tracking, consistency enforcement, RAG/agent-memory retrieval)
**without owning the graph/vector data or math** (`docs/specs/gnosis.md` §5.1).

## D4 parity

D4 MCP-GUI parity **applies at the shell**, not at Gnosis (§4.6.2): the shell
provides the MCP tools + GUI screens that proxy Gnosis's API. The
security-configuration carve-out (engine credentials, Astral push creds,
TLS/secret mgmt, Firmament bridge auth) is GUI-only at the shell.

## Fail-states

The engine is **optional** (D2): the shell's document store and cross-link
features work fully without the engine; only RAG query features require it.
`EngineUnavailable`/`EngineError` are surfaced when the engine is unreachable or
returns a malformed result.
