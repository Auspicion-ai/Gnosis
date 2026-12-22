# Consumer guide — soft requirements (`should have`): rules, waivers and the incomplete view

- **Audience:** the Astrographer shell team (the consumer), not engine
  maintainers. This is the standalone companion to the wire contract, written
  because soft requirements are the one place where the engine **deliberately
  does not refuse anything**: it records what a wiki declares and derives what is
  missing on a read.
- **Status:** **LANDED, UNMERGED, 2026-12-19.** The surface landed in two stacked
  units on `feat/should-have-rules` (unit 1, the six record routes, rows 35–40)
  and `feat/should-have-view` (unit 2, the view, row 41). Authority:
  `docs/specs/engine-wire-contract.md` **§14.11** (records) and **§14.11.1**
  (the view), `docs/specs/ontology-should-have-review.md` **§3–§5** with errata
  **E1–E5**, and `docs/specs/gnosis.md` **§4.9** (the canonical clause set).
  This guide adds no route and no clause; it is a reading order over those.
- **Cites are clause-first.** Every normative statement names the `SH-n`, `E-n`
  or contract clause it comes from. Where the contract is silent, this guide
  says so instead of inventing a rule; those cases are collected in §9.
- **`[shell choice]` marks behaviour the shell must decide, not behaviour the
  engine guarantees.** It is used deliberately: the engine records authorship
  and applies no policy, so several questions a consumer will ask have a
  *correct answer that is yours to pick*, and the guide says so each time.
- **Scope:** no `must` vocabulary, no hard requirement is weakened, no write is
  ever refused by a `should`, no batch op (the `BATCH_METHODS` allowlist stays
  **8**), and no new wire code (§11's table stays **24**).

---

## 1. The model in one screen

**Soft requirements are wiki-scoped records the consumer authors.** A rule is a
first-class record in the graph, scoped to exactly one wiki and identified by
`(wikiId, ruleKey)`; there is no global registry and no cross-wiki rule
(SH-1, §4.1). The engine records it and evaluates it; it never arbitrates who
may declare one (SH-33).

**They never refuse a write, never appear in an error path, and never make a
fact invalid.** No single-write route, batch or post-state validator may refuse,
delay, downgrade or annotate a write because of a `should`; a waiver is never
consulted on a write; `dryRun` never reports one as a blocker (SH-5, SH-6,
`gnosis.md` §4.9.1). The only observable effect of the whole feature is a
**read**.

**Incompleteness is a derived observation, ordered by interconnectedness — not
a state the engine stores.** A subject is incomplete iff at least one **live**
rule applies to it, is violated by it, and is not waived for it (SH-17). Nothing
is authored, cached or persisted as truth: a retired rule or waiver takes effect
on the next read with no invalidation op and no rebuild (SH-18), and the view
itself writes nothing and emits no `/changes` row (SH-26).

**Therefore: render it as advisory, never as a validation failure.** This is the
single most important sentence in this guide for the shell's UI. A subject in
this view is **not invalid**, its document is not un-publishable, its fact is not
unusable, and no retry will "fix" it. It is a triage list: *here is what is
thinly grounded, worst first*. Wording that says "failed", "blocked",
"violation error" or "invalid" will mislead a user about the engine's actual
state — the engine accepted every one of those writes (SH-5, `gnosis.md`
§4.9.1). The word the contract itself uses for the per-item list is
`violations`; treat it as "requirements this subject does not meet", not as
"errors".

The two vocabularies are never conflated: the same property may be a hard
`required:true` **and** a soft `required_property`. The hard declaration governs
writes; the soft rule governs the view; the outcomes are independent (SH-7).

---

## 2. The six record routes

### 2.1 The two framings

| Route | Row | Framing |
| --- | --- | --- |
| `POST /wikis/:id/rules` | 35 | F2 envelope in, F2 envelope out |
| `GET /wikis/:id/rules?includeRetired=&limit=&offset=` | 36 | plain JSON page |
| `POST /wikis/:id/rules/:rule_key/retire` | 37 | F2 envelope in, F2 envelope out |
| `POST /wikis/:id/waivers` | 38 | F2 envelope in, F2 envelope out |
| `GET /wikis/:id/waivers?ruleKey=&includeRetired=&limit=&offset=` | 39 | plain JSON page |
| `POST /wikis/:id/waivers/retire` | 40 | F2 envelope in, F2 envelope out |

(§14.11 clause 1; row numbering per erratum **E1-11** — unit 1 landed rules at
35/36/37 and waivers at 38/39/40, and unit 2 appended the view at 41.)

- All six require the boot's Bearer token; only `GET /engine/status` is exempt
  (§14.11 clause 7; §14.5). A missing/wrong token is **401 `unauthenticated`**.
- **On the four write routes `args.wikiId` is authoritative and the path `:id` is
  decorative** (the `POST /documents` precedent), so a path/args mismatch is
  **not** a refusal — the record goes to the wiki the args name (§14.11
  clause 7). `[shell choice]` Still send them equal; the engine's tolerance is
  not a licence to route a declaration to a wiki the user is not looking at.
- `caller` is a decode-layer presence check and `authorship` the A1 record; a
  missing/ill-formed one is **400 `invalid_envelope`** (SH-37, SH-40).
- Writes serialize with the ontology declarations and with `apply_batch`
  (`docs/defects.md` `SHOULD-P2`) — a throughput coupling, not a semantics
  change. Do not build a UI that assumes a rule declare is free while a batch
  is in flight.

### 2.2 Declare a rule

```json
POST /wikis/wiki-1/rules
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "method": "declareRule",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "ruleKey": "fact-grounded-by-3",
              "appliesTo": { "subjectKind": "fact" },
              "kind": "grounded_by",
              "params": { "minDistinctDocuments": 3 },
              "severity": "should",
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }
```

A committed declare answers inside the envelope (`§14.11`, `review §5.2`):

```json
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "method": "declareRule", "resultVersion": 2,
               "result": <RuleView>, "commitToken": "57" } }
```

- **`ruleKey` grammar is its own, third grammar:** `^[a-z][a-z0-9_-]{0,63}$` —
  a lowercase letter, then lowercase letters/digits/`_`/`-`, at most 64
  characters (**E1-1**). It is deliberately *not* the type grammar
  (`^[A-Z][A-Za-z0-9]{0,63}$`) nor the property grammar
  (`^[a-z][a-z0-9_]{0,62}$`): a rule key must carry **hyphens**, and it is the
  consumer's stable handle — the one identifier a waiver is addressed by
  (SH-42/SH-43). Validate it client-side; a bad key is **400
  `validation_error` naming `ruleKey`**, and on a waiver declare the grammar
  runs **before any rule lookup** (E2-3) so it is never a 404.
- `severity` has **exactly one** admissible value, `"should"`; any other is 400
  and is never coerced or defaulted (SH-2).
- `appliesTo` is exactly one arm: `{"subjectKind":"node","type":T}` or
  `{"subjectKind":"fact"}`. `T` is a declared custom node type or a built-in
  **node** token `Content` / `Fact` / `Reference`. There is **no** `type` on the
  fact arm (SH-3, E2-1). The grammar a custom `T` must already satisfy — and the
  rule that `required_property` is custom-only while `grounded_by` /
  `reference_state` may name a built-in token — are the ontology surface's, not
  this guide's: see **`docs/consumer-ontology-guide.md`** (§3 the three naming
  grammars side by side, §6 the custom-vs-built-in distinction).
- Declare is **idempotent by content**: same live `(wiki, key)` + same
  `contentHash` ⇒ **200 `applied:false`** with the same view; different content
  under a live key ⇒ **409 `conflict`**; a **retired** key stays retired ⇒
  **409** (a rule key is terminal — SH-34).
- The no-op payload is exactly `{method, result, applied:false}` — **no
  `commitToken` and no `resultVersion`** (E2-8). If your client reads
  `payload.commitToken` unconditionally it will NPE on a re-declare.

### 2.3 `RuleView` — the twelve keys

`{wikiId, ruleKey, appliesTo, kind, params, severity, authorship, caller,
createdAt, retiredAt, retiredBy, contentHash}` (§14.11 clause 2; §4.1).

- `appliesTo` is the served, derived shape: node arm `{subjectKind, type,
  resolvable}`; **fact arm `{subjectKind, resolvable}` with `type` absent** —
  never present-and-`null` (E2-1).
- `resolvable` (SH-45, E1-2): **`true`** for a built-in kind token, `true`/`false`
  for a custom type (**`false`** iff absent from the registry or
  `deprecated:true`), **`null`** on the fact arm. The `false` case has **no v1
  route** — the hard-remove and rename migrations are store-level (E1-8) — so
  do not build UI that depends on producing it.
- `retiredAt`/`retiredBy` are present-and-`null` before retirement (SH-40's
  null-vs-absent rule; the record says "none").
- `params` echoes **only the keys the caller authored** — defaults are
  evaluation defaults and are never materialised (E1-3). `params` is an
  **object**, never `null`: an omitted `params` and an explicit `params: null`
  both decode to `{}` and are one authored form for the idempotency branch
  (§14.11 clause 4, M4).
- `contentHash` hashes `(appliesTo, kind, params, severity)`; it drives the
  idempotency branch and is never authoritative over the fields it hashes (§4.1).

### 2.4 List rules

```
GET /wikis/wiki-1/rules?includeRetired=true&limit=50&offset=0

→ 200 { "wikiId": "wiki-1",
        "rules": [ <RuleView>, … ],
        "counts": { "live": 2, "retired": 1, "cap": 32, "total": 3 },
        "limit": 50, "offset": 0,
        "integrity": { "duplicateKeys": 0 } }
```

- `rules` is ordered `ruleKey` ascending; there is **no per-key read route** —
  the list is the read (§5.3).
- **`limit` 1..=100, default 50** on both lists; `offset` is a non-negative
  integer, default 0; `offset + limit` past the end is a **200 with an empty
  array** and `counts` + `integrity` present — never 404/416/400 (SH-28, N-26).
- **`includeRetired` is exactly `true` or `false`, case-insensitive;** any other
  value is **400 `validation_error` naming the parameter**, never a silent
  coerce (L-5). Default `false`.
- **`includeRetired` filters the `rules` array only — it changes no count**
  (E1-4). `counts.total` and `counts.retired` count **all rows for the wiki**;
  `counts.live` and `counts.cap` are always present. `cap` is served so you need
  not hard-code 32.
- **`integrity.duplicateKeys`** counts rule keys with **more than one row** —
  corruption, never a normal retirement (SH-34/N-19). A wiki with any number of
  retired rules reads `0`.

### 2.5 The three kinds and their `params`

`kind` is closed at **three** values; any other is 400 naming the closed set
(SH-11, D3-8). Unknown keys **inside** `params` are 400 (§4.2, unlike an unknown
envelope key).

| kind | `params` | Domain |
| --- | --- | --- |
| `required_property` | `{ "property": string, "nonEmpty"?: bool = false }` | **node arm, declared custom type only** (SH-12) |
| `grounded_by` | `{ "minDistinctDocuments": integer 1..=1000, "citingFilter"?: { "documentTag"?: string } }` | both arms (SH-13) |
| `reference_state` | `{ "edgeKinds"?: ["link"\|"crosslink"\|"embed"] }`, default all three | node arm; on the fact arm the edges are its home coordinate's, else vacuous (SH-16) |

- `required_property` is **validated at declare time** against the type's
  declarations: an undeclared `property` is **400 naming the property and the
  type**; `nonEmpty:true` on a declaration whose value type is not `string` or a
  list type is **400** (SH-12). It reads the instance map of the **rule's own
  arm type**, not the subject's reported type (E4-2).
- `grounded_by` counts **distinct citing documents**, not edges and not nodes;
  a document citing at ten nodes counts once and a duplicated pair counts once
  (SH-14). `citingFilter.documentTag` applies to the rule's own
  `measuredDocuments` count, not to the score's citation term (§4.4 item 4).
- **`citingFilter.citingNodeType` is deferred** (D3-9): a declare carrying it is
  **400 naming it as deferred** — a distinct message so it reads as *planned*,
  not as a typo (§14.11 clause 4). Do not present it as available.
- `reference_state`'s predicate is stated over the four edge states directly: an
  outgoing selected edge violates iff its state is `Stale`, `Broken` or `null`
  (unknown). `Resolved` and `Fresh` satisfy; no selected edge is satisfied
  vacuously (SH-16, E5-3).

### 2.6 Retire a rule

```
POST /wikis/wiki-1/rules/fact-grounded-by-3/retire
{ … "payload": { "method": "retireRule",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }

→ 200 { … "payload": { "method": "retireRule", "resultVersion": 2,
                       "result": <RuleView with retiredAt/retiredBy>, "commitToken": "58" } }
→ 200 { … "payload": { "result": <RuleView>, "applied": false } }   (already retired)
→ 404 { "code": "not_found", … }                                    (unknown key)
```

- Retire is a **tombstone, never a delete**: the row keeps `createdAt` and
  authorship and gains `retiredAt`/`retiredBy`; retiring twice is 200
  `applied:false`; there is no un-retire and no update (SH-35, E2-8).
- A retired **rule** takes effect on the next read (SH-18) and **frees a cap
  slot** (SH-30). Its key never becomes live again.
- Retiring an already-retired rule is the no-op shape — again, no `commitToken`
  (E2-8).

### 2.7 Waivers — declare, list, retire

```json
POST /wikis/wiki-1/waivers
{ … "payload": { "method": "declareWaiver",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "ruleKey": "fact-grounded-by-3",
              "subject": { "subjectKind": "fact", "wikiId": "wiki-1", "factKey": "license" },
              "reason": "accepted: the clause is quoted in a scanned annex",
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }
```

`WaiverView` is ten keys: `{wikiId, ruleKey, subject, reason, authorship,
caller, createdAt, retiredAt, retiredBy, contentHash}` (§4.6) — note it carries
**no `severity`, no `params` and no `kind`**; the rule it names is the lookup.

- Identity is `(wikiId, ruleKey, subjectKey)`; `reason` must be non-empty (a
  blank reason is 400); `caller` + `authorship` are required (SH-42).
- A live row with identical content ⇒ **200 `applied:false`**; a live row with
  different content ⇒ **409 `conflict`**; **only retired rows ⇒ a new live row**
  with a new `createdAt` and a real token, the tombstones kept (SH-43).
- **No subject-domain validation** (E1-5): a waiver for a non-live node, a
  deleted fact or a mismatched arm is **accepted and inert**, never a 400 —
  because an acceptance must be declarable **ahead of** the thing it accepts.
  `[shell choice]` Do not "helpfully" pre-validate a waiver's subject in the
  engine's name; if your UI refuses to declare a waiver for a not-yet-authored
  node, that is your rule, and it is stricter than the contract.
- **Waiver retire carries its identity in `args`** (`ruleKey` + `subject`), not
  in a path segment — a subject is a two-arm value that must not be encoded into
  a path (A2 rule, §5.1). Retire with no live row but existing history ⇒ **200
  `applied:false`**; with no row at all ⇒ **404 `not_found`** (SH-38).
- The list is newest-first by `createdAt`, ties broken by `retiredAt` DESC (the
  live row first), then row identity (E2-5), so a retire→re-declare reads as a
  history. `counts` is `{live, retired, total}` — **no `cap`** (there is no
  waiver cap, SH-43) — and describes the wiki (and the `ruleKey` filter), never
  the page (E1-4). `integrity.duplicateKeys` counts identities with more than
  one **live** row; re-declare history stays 0 (N-19).
- `GET /wikis/:id/waivers` accepts **`ruleKey`** as a filter; there is no
  per-subject waiver read route.

### 2.8 The declare-time refusals a shell must map

All are **400 `validation_error`** naming the field or value, carried at
`payload.error` inside the envelope on the write routes (E1-6). Transport decode
failures (malformed JSON/envelope, a missing `caller`/`authorship`, the two
schema/id codes) are the **top-level** shape instead (see §7.1). The **wording
around the name is non-normative**; the field/value is normative, and the **sole
exact sentence** on this surface is the cap message (E2-7):

| Cause | What the engine answers | Cites |
| --- | --- | --- |
| unenumerable subject set (`Community`, or an absent/typo'd type) | 400 naming the token/type — `type 'Community' has no enumerable subject set: a declared community is a :Community row, not an :N node` is the landed sentence's **shape**; the token is the normative part | SH-3, SH-44, D3-8 |
| unknown/typo'd type on a node arm | 400 naming it — the *enumerate-or-400* rule, never a silently inert rule | SH-3, SH-44 |
| undeclared `property` for the type | 400 naming the `property` and the type | SH-12, SH-39 |
| `nonEmpty:true` on a non-string/non-list declaration | 400 naming the field | SH-12 |
| `citingFilter.citingNodeType` | 400 naming it **as deferred** | SH-15, D3-9 |
| `required_property` on the fact arm or a built-in token | 400 — `required_property requires a node arm with a declared custom type` | SH-12 |
| `severity` ≠ `"should"` / unknown `kind` / bad `params` | 400 naming the closed set or the field | SH-2, SH-11, §4.2 |
| bad `ruleKey` grammar | 400 naming `ruleKey`, **before any rule lookup** | E1-1, E2-3 |
| blank waiver `reason` | 400 naming the field | SH-39 |
| **33rd live rule** | 400 `validation_error` with the pinned sentence: `a wiki may hold at most 32 live rules; this wiki has 32 — retire one before declaring another` | SH-30, E1-9, D3-7 |

- **The 32-live-rule cap is a cap on live rules only.** A retire frees its slot;
  retired rows do not occupy one (SH-30). Show the cap from `counts.cap` and the
  active count from `counts.live` rather than hard-coding 32 — the two figures in
  the message diverge only if the cap is configured lower, which v1 does not do
  (E1-9).
- **A waiver has no cap** (SH-43).
- Nothing is written on any of these refusals and **no token is returned**
  (SH-39).

---

## 3. The incomplete view (`GET /wikis/:id/incomplete`, row 41)

```
GET /wikis/wiki-1/incomplete?order=interconnectedness&limit=20&offset=0&type=Claim&subjectKind=node

→ 200 { "wikiId": "wiki-1",
        "order": "interconnectedness",
        "watermark": "42",
        "limit": 20, "offset": 0,
        "candidates": 118,
        "total": 37,
        "waived": 4,
        "byType": { "Claim": 37 },
        "bySubjectKind": { "node": 37, "fact": 0 },
        "items": [ <EvaluationItem>, … ] }
```

### 3.1 The item

Exactly **six keys** (E3-2 — the objects are exact; an extra key is a
field-set violation, not a tolerated spelling):

```json
{
  "subject": { "subjectKind": "fact", "wikiId": "wiki-1", "factKey": "license" },
  "type": null,
  "typeResolvable": null,
  "score": 0.0,
  "components": { "citationDocuments": 0, "referenceDocuments": 0,
                  "relationPeers": 0, "communityMemberships": 0 },
  "violations": [
    { "ruleKey": "fact-grounded-by-3", "kind": "grounded_by",
      "measuredDocuments": 1,
      "reason": "cited by 1 documents; rule requires >= 3" }
  ]
}
```

- `subject` is SH-4's arm: `{subjectKind, documentId, nodeId}` or
  `{subjectKind, wikiId, factKey}`. A fact is addressed by its **canonical
  identity** `factKey`, not by its derived `fact-<factKey>` handle, and needs no
  live graph node (SH-4, `docs/pending.md:251`).
- `type` is the type string for a node subject and **`null`** for a fact;
  `typeResolvable` is `true` (built-in token), `true`/`false` (custom type) or
  **`null`** (fact) — present on every item (SH-20, E1-2).
- **A node that instantiates two rule types is ONE subject** (E4-3): it reports
  the **lexicographically first of the rule-enumerated types**, is counted once,
  `?type=` selects on that reported value, and `byType` buckets it once. The
  type set is filled from the **live rules'** node arms only, not from every
  annotation the node carries (E5-5).
- `components` carries all four terms, **zeros included**, and they are the
  **capped** values (see §4).
- `violations` is `ruleKey`-ascending, each exactly `{ruleKey, kind,
  measuredDocuments, reason}` (SH-20). `measuredDocuments` is **the rule's own**
  count — the citation term **with the rule's `citingFilter` applied** — which is
  a *different quantity* from `components.citationDocuments`; on
  `required_property` and `reference_state` it is **`0`** and the kind-specific
  number lives in `reason` (E3-1). The `reason` for `grounded_by` is rendered
  from both numbers, e.g. `"cited by 2 documents; rule requires >= 3"`.

### 3.2 The aggregates

Every response carries all of these, over the **whole filtered evaluation**,
never the page (SH-46; §14.11.1 clause 5):

| Key | Meaning |
| --- | --- |
| `candidates` | subjects enumerated and evaluated (post-filter). **Rules-derived**: with no live rule it is `0`, never the wiki's entity count (E5-2) |
| `total` | subjects incomplete after waiver suppression |
| `waived` | subjects that **would** be incomplete but for a live waiver (every one of their violations waived) |
| `byType` | `{type: count}` over the **incomplete node subjects**; a type with zero such subjects is **absent**; facts never appear; bounded by the live rules' node types (≤ 32 keys); no top-K and no `other` bucket |
| `bySubjectKind` | `{"node": n, "fact": f}` — **both keys always present**, summing to `total` |

- **Contract invariants:** `total = sum(byType) + bySubjectKind.fact`, and
  `candidates ≥ total + waived` (SH-46, §14.11.1 clause 5). A subject is in
  exactly one of `total`/`waived`, never both (that follows from their
  definitions: `total` is *after* suppression, `waived` is *suppressed*).
- **With no live rule** the whole answer is `200` with `items: []`, `total: 0`,
  `waived: 0`, `candidates: 0`, `byType: {}`, `bySubjectKind: {node:0,fact:0}`
  — an empty result, never an error (SH-19, E5-2). `[shell choice]` Render that
  as "no soft requirements are declared in this wiki", not as "nothing is
  incomplete": the two states are indistinguishable from the body.
- **`byType` with no incomplete node subject is `{}`** — never `null`, never a
  zero-valued key. Iterate the object; do not probe a type for a zero (E5-6).
- **`candidates = total + waived + complete`** is a useful way to read the page,
  but only its first two terms are served. `complete = candidates − total −
  waived` is a **`[shell choice]` / client-side derivation**, not a contract
  field and not a count the engine names; it lumps complete subjects together
  with subjects carrying an **inert** waiver (a waiver on a satisfied subject
  counts nothing — SH-42), so do not label the residual "no waiver". If you show
  it, show it as your own arithmetic.

### 3.3 Paging, filters and the absent cursor

- `order` is a **closed one-value set**: `interconnectedness` (the default when
  absent). Any other value is **400 `validation_error`** (SH-27).
- `limit` is **1..=100, default 20**; `offset` is an integer ≥ 0, default 0. An
  unparseable `limit` is the **same 400** as an out-of-range one (E3-4).
  `offset + limit` past the end is a **200 with `items: []`** and every
  aggregate present — never 416, never an error (SH-28).
- **There is no cursor.** A stray `cursor` query parameter is **ignored** like
  any other unknown query param, and a change of `order`/`type`/`subjectKind`
  simply re-pages with `200` — never a refusal and never `resync_required`
  (E3-3, SH-29).
- Filters are AND: `subjectKind` is `node`|`fact`; `type` is node-arm only and
  **implies `subjectKind=node`**, so `type` + `subjectKind=fact` is **400**; an
  **unknown/typo'd `type` is 400 naming it** — never a silent `candidates: 0`
  (SH-29, N-21). The one known-but-unaddressable token (`Community`) answers the
  declare path's own sentence (L-4, §14.11.1 clause 1).
- Every query-param refusal here is **top-level** `{code, message}` — a plain
  JSON read has no envelope to nest in (E2-2).

### 3.4 What a request costs

**Each request enumerates, evaluates and ranks the entire candidate set.** There
is no cap, no truncation and no refusal (SH-31); the `offset`/`limit` window is
cut *after* the full ranking. That is the accepted price of a globally ranked,
always-complete triage view (D3-2).

The reads are bounded and batched — they grow with the candidate set and the
waiver count, **never with `limit`** (SH-32): four whole-wiki statements (nodes,
edges, facts and one merged `:Doc` scan), plus one deduped instance read per
declared custom type, plus the rule/waiver reads. No per-candidate
`edgesFrom`/`edgesTo` loop exists (`docs/defects.md` `SHOULD-P6`).

**SH-47's measured cost** (`tests/should_have_view_bench.rs`, `#[ignore]`d;
recorded in the U2 DONE row and §14.11.1): **500 `Claim` candidates, 50 live
waivers** (450 incomplete after suppression), ten `limit=20` requests over one
unchanged store on the target box (AMD Ryzen 5 4500U) — **median 85.5 ms** at
landing, **median 91.7 / 99.0 / 92.7 ms** over three post-U2b re-runs (min
83.5–95.3, max 95.0–137.3), i.e. **≈0.17–0.20 ms per candidate**. Run-to-run
spread is wider than the deltas; do not treat 90 ms as a precision guarantee.

`[shell choice]` Budget accordingly: ~0.2 ms per candidate on this box means a
6 000-candidate wiki is ≈1.2 s per page *and per page turn*. Do not put this
call on a keystroke path, do not re-fetch it on every scroll without showing
staleness, and cache the page with its `watermark` visible. The engine's number
is the contract's; the interaction budget is yours.

---

## 4. The score, as the shell must explain it

```
score = C + 0.5·R + 0.5·P + 0.25·M        (computed as 4C + 2R + 2P + M quarter-units)
```

(SH-21, SH-41; §14.11.1 clause 3.)

| Term | Meaning |
| --- | --- |
| `C` = `citationDocuments` | distinct **citing** documents, the subject's own document excluded — a fact's **home** is its own |
| `R` = `referenceDocuments` | distinct document ids the subject's **outgoing** `link`/`embed`/`crosslink` edges target (for a fact: from its home coordinate when that is a live node, else 0) |
| `P` = `relationPeers` | distinct `Relation` peers in either direction, same-document peers excluded |
| `M` = `communityMemberships` | incoming `Member` edges from a `Community` node |

- **Quarter-units, rendered as a decimal with at most two fraction digits**
  (SH-21). Quarter-units are exactly representable in IEEE-754, so no float tie
  is introduced — but render with two decimals (`9.0`, `2.25`) rather than
  echoing a raw float.
- **`R`, `P` and `M` are each capped at `C`** — `min(R,C)`, `min(P,C)`,
  `min(M,C)` — so `score ≤ 2.25·C` and **`C = 0` ⇒ `score = 0.0`** whatever the
  other degree (SH-41). A subject with no citations cannot rank at all.
- **`components` echoes the capped terms**, so `score` is always exactly their
  weighted sum and **no consumer has to re-apply the cap** (SH-20/E5-1). The
  corollary a shell must know: **a raw degree above the cap is not observable
  anywhere in the item.** A subject with 30 references and 10 peers but zero
  citations reports `score 0.0` with four **zero** components — the fixture may
  have supplied 30/10, but no field reveals it (E5-1). Do not build a "top
  referenced" badge out of `components`; it cannot see that number.
- **The order is citation-*dominant*, not citation-*determined*.** A less-cited
  but more-connected subject **can** outrank a better-cited one: `(C=4, R=4,
  P=4, M=4) ⇒ 4 + 2 + 2 + 1 = 9.0` beats `(C=8, R=0, P=0, M=0) ⇒ 8.0` (SH-23,
  SH-41, D3-4). This is the accepted trade-off, not a defect — the ranking is a
  triage order over *interconnection*, not a citation count with tie-breakers.
  **Explain it that way in the UI**, or a user will read a 9.0/8.0 pair as a
  grounding-count bug.
- **Tie-break is total and deterministic:** `score` descending, then the
  **field-wise** tuple `(subjectKind, documentId, nodeId, factKey)` ascending
  with absent fields as the empty string; `subjectKind` orders `"fact" <
  "node"` — so a **fact sorts before a node at equal score** (SH-25). Never a
  concatenated key. Two identical reads over an unchanged store return the
  identical page in the identical order.
- A document that both cites the subject and is targeted by it appears in both
  `C` and `R` (double-counting, bounded by the caps) — SH-41 consequence (iii).

---

## 5. The fiat invariant, as a consumer-facing rule

**A fiat approval clears the hard block only. It credits neither the fact nor
its home node.** (SH-8, SH-9, SH-10, E4-1; `gnosis.md` §4.9.5; §14.11.1
clause 4.)

Mechanically: every document whose stored `(attests_wiki, attests_fact)` equals
the subject's `(wikiId, factKey)` is removed from **both** the score's citation
term and the rule's `measuredDocuments` — the exclusion is set-valued over the
stored binding, never one projection and never the cosmetic `attestation` tag
(SH-9, E4-4). For a **node** subject the bound set is the **union over the facts
homed on it** (E4-1), so approving a fact does not credit the node that hosts
it either.

### Worked example

Wiki `wiki-1`; rule `fact-grounded-by-3` (`grounded_by`,
`minDistinctDocuments: 3`, fact arm). Fact `license` is homed in `doc-dec-0`
and cites `{doc-dec-0, doc-d1}` — the home is an **authored** pair, the engine
does not append it (E5-4).

| Step | `citingDocs` | `measuredDocuments` | `C` / `score` |
| --- | --- | --- | --- |
| before | `{doc-dec-0, doc-d1}` | 2 | `C = 1` ⇒ **1.0** |
| `doc-d1` is deleted, then `approveFact` re-points that citation to attestation `doc-att` | `{doc-dec-0, doc-att}` | **1** (attestation removed; the home stays) | `C = 0` ⇒ **0.0** |

- The item **stays in the view** and still lists `fact-grounded-by-3`, with
  `measuredDocuments: 1` and the reason `"cited by 1 documents; rule requires
  >= 3"`. The approval made the coordinate valid and auditable; it did not add
  grounding.
- **This is the one place a shell could mislead a user.** An "approved" badge
  next to a fact that the same screen lists as incomplete looks like a bug
  unless the copy separates the two: *approved = the old citation is invalid and
  an operator assertion was recorded*; *incomplete = the fact still has fewer
  than three distinct citing documents*. The approval is **not** a waiver — no
  waiver row exists, `waived` does not move, and the fact does not leave
  `total` (SH-42).
- Deleting the record is **not** how you withdraw the credit. While the
  attestation coordinate is the fact's live cited pair, the usual
  `DocumentInUse` gate protects the document; once a later re-point supersedes
  it, deleting it destroys that part of the audit trail and the citation it
  accounted for is already gone
  (`docs/consumer-batch-guide.md` §7.5). To un-accept a gap you retire a
  **waiver**; to un-approve a fact you re-point it.
- A fiat approval also refuses a still-resolving coordinate (400
  `validation_error`), so a fixture or a demo that wants one must invalidate the
  coordinate first, in the **same batch** (E5-8).

---

## 6. Waivers

A waiver is the **§4.2.8 manual declaration of the computed result** for one
subject: "this requirement is accepted as unmet here" (SH-36, `gnosis.md`
§4.9.3). It is the only manual override the soft layer has besides the rule
lifecycle itself — declaring or retiring a rule changes the requirement for
**every** subject, which is why it cannot express one accepted gap.

- **Per-subject, authored, justified, auditable:** identity
  `(wikiId, ruleKey, subjectKey)`, with `caller`, the A1 `authorship` and a
  non-empty `reason`; the list is the audit trail (SH-42).
- **Retirable and re-declarable:** at most **one live row** per identity; a
  declare after retirement **creates a new live row** and keeps the tombstones
  (SH-43). Retire a waiver to withdraw an acceptance, then declare again to
  re-accept — the history reads newest-first with the live row first (E2-5).
- **A live waiver moves a subject from `total` to `waived`.** It excludes its
  violation from that subject's `violations` and from the incompleteness
  decision; if every violation is waived the subject leaves `total` and is
  counted in `waived` (SH-42, SH-46). A subject with **one waived and one live**
  violation stays in `total`, not in `waived`.
- **A waiver on a satisfied subject counts nothing.** It is accepted, has a live
  row, and is **inert** — it suppresses no violation and is not counted in
  `waived` until it suppresses something (SH-42, E2-4).
- **A waiver is never producible by `approveFact`.** No batch method declares,
  retires or waives a rule (`BATCH_METHODS` stays **8**), `approveFact` writes no
  waiver row and consults none, and there is no path from an attestation (or its
  stored reason) to a waiver — `sh42_no_batch_path_produces_a_waiver` is a
  **permanent invariant** (SH-42, E1-10). A waiver always takes its own declare
  with `caller`, `authorship` and a reason.
- A waiver whose rule is retired, or whose subject is gone, is **inert, never an
  error** (SH-42). A `factKey`-keyed waiver is **inherited** by a re-created fact
  — the key *is* the identity; to get a fresh acceptance, retire and re-declare
  (SH-42, SH-43).
- **`[shell choice]` Who may waive.** The engine records `caller`/`authorship`
  and performs no policy check (SH-33). If a wiki's waiver needs a senior human,
  that is a rule your shell enforces and records; the engine will accept the
  same row from anyone with the token.

---

## 7. Shell obligations — the checklist

### 7.1 Map the two (really three) refusal placements

The place a `code` lives is decided by the **route family**, not by the error's
origin (E1-6, E2-2, SH-40):

| Where | Shape | Routes |
| --- | --- | --- |
| **transport / decode** | **top-level** `{code, message}` | all seven (malformed JSON, `invalid_envelope`, the two schema/id codes; unknown method is the closed **422 `unknown_method`**; a missing/wrong Bearer is **401 `unauthenticated`**) |
| **engine refusal on a write** | `payload.error = {code, message}` **inside the F2 envelope** | rows 35, 37, 38, 40 (`validation_error`, `conflict`, `not_found`, `wiki_not_found`, `persistence_unavailable`, …) |
| **query-param refusal on a read** | **top-level** `{code, message}` | rows 36, 39, 41 (the plain-JSON lists and the view) |

- The batch's root `{failedOp, error, applied}` shape is **not** used here, and
  `applied`/`failedOp` are batch-only (SH-40).
- Unknown wiki on any of the seven is **404 `wiki_not_found`** (SH-37; the
  view's own `wiki_not_found` is asserted in unit 2).
- `[shell choice]` One client helper that reads `status` **and** the code from
  the family's place is worth writing once; guessing one nesting is the most
  likely integration bug on this surface.

### 7.2 Treat `watermark` as the change-feed cursor at evaluation start

- `watermark` is **exactly the `/changes` cursor's own opaque decimal string**,
  read **once before any candidate, rule or waiver is read** (SH-29, E5-7). It
  is a **snapshot token, never a paging cursor** — do not send it back.
- **It does not move on a rule or waiver write:** those routes emit no
  `/changes` row and advance no cursor (SH-26, E2-6), so a record write cannot
  change the watermark. A shell that re-reads after a declare and sees the same
  watermark must still **re-page from offset 0** to see the new rule's or
  waiver's effect (E5-7).
- A changed watermark between two pages means the ranking **may have shifted**:
  restart at offset 0 (SH-29's churn rule). This is *not* a `resync_required`;
  it is not an error at all.
- The watermark does **not** promise a single-snapshot page: there is no global
  read lock, so a concurrent write during the evaluation is not excluded and one
  page can straddle two commits — **residual RR-2**, and this view is more
  exposed than the fact page because one write can shift the whole ranking
  (SH-29, §8.3). If the UI shows a page as a consistent ranked list, say which
  commit it is "as of".

### 7.3 Never compare a record's `commitToken` to a `/changes` cursor

A rule/waiver write's `commitToken` is the **relate commit bookmark**; a
document/fact write's token is the **change counter / journal `seq`**. Both are
present decimal strings, so they are indistinguishable on the wire, but they
index **different sequences** — a token from one space cannot be passed to a
reader of the other, and comparing them is meaningless (**`SHOULD-P1`**,
`docs/defects.md`; §14.11 residual (b)).

`[shell choice]` Store record tokens opaque, per-family, and never in the same
column as a change cursor. The record routes have no preconditions and no feed
row, so there is nothing to chain a rule token into anyway.

### 7.4 Page with `limit`/`offset` and never send a `cursor`

- The lists (default 50) and the view (default 20) all use the same idiom:
  `limit` 1..=100, `offset` ≥ 0, past-the-end is an empty page (SH-28, D3-5).
- **No cursor exists on any of these routes** (E3-3). A `cursor` parameter is
  ignored, which means a client bug that sends one will silently get page 1
  forever — that is the failure mode to guard against in tests.
- This is a deliberate divergence from the landed fact page's `page`/`pageSize`;
  do not reuse that pager (D3-5, §5.1).

### 7.5 Render `waived` distinctly from `complete`

`total` and `waived` are different outcomes and the aggregate exists precisely
so a consumer can tell "complete" from "accepted gap" (N-9/SH-46). A subject in
`waived` **was** incomplete and an acceptance was declared; a subject not in
either list is complete (or carries an inert waiver). Show the acceptance — its
`reason`, `caller` and `authorship` from `GET /waivers?ruleKey=…` — because the
waiver is the auditable record of a human decision.

### 7.6 Decide and own who may declare rules and waivers

The engine records, never arbitrates (SH-33): `caller` is a decode-layer
presence check, `authorship` the A1 record, and authorization is transport-only
(the Bearer token). **`[shell choice]`** Which users/agents may declare a rule,
retire one, or waive a gap is your policy — build it where your other authority
checks live, and let the recorded `caller`/`authorship` be the audit trail. There
is no engine-side permission model to hang it on, and no route that would refuse
a declaration on authority grounds.

---

## 8. Worked sequences

### 8.1 Declare a rule → read the view → waive one subject → retire the waiver

Assume `wiki-1` exists, fact `license` is cited by `doc-dec-0` (its home) and
`doc-d1`, and no rules are declared. All values illustrative.

**1. Declare the rule.**

```json
POST /wikis/wiki-1/rules
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "method": "declareRule",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "ruleKey": "fact-grounded-by-3",
              "appliesTo": { "subjectKind": "fact" },
              "kind": "grounded_by",
              "params": { "minDistinctDocuments": 3 },
              "severity": "should",
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }
```

200, `payload.result` is the `RuleView` with `params` echoing **only**
`{"minDistinctDocuments":3}` (no materialised defaults), `retiredAt: null`,
`retiredBy: null`, and `payload.commitToken` a decimal string. **The record
token does not move the change cursor** (§7.3).

**2. Read the view.**

```
GET /wikis/wiki-1/incomplete?limit=20&offset=0
→ 200 { "watermark": "42", "candidates": 1, "total": 1, "waived": 0,
        "byType": {}, "bySubjectKind": {"node": 0, "fact": 1},
        "items": [ { "subject": {"subjectKind":"fact","wikiId":"wiki-1","factKey":"license"},
                     "type": null, "typeResolvable": null,
                     "score": 1.0,
                     "components": {"citationDocuments":1,"referenceDocuments":0,
                                    "relationPeers":0,"communityMemberships":0},
                     "violations": [ {"ruleKey":"fact-grounded-by-3","kind":"grounded_by",
                                      "measuredDocuments":2,
                                      "reason":"cited by 2 documents; rule requires >= 3"} ] } ] }
```

`byType` is `{}` because there is no incomplete **node** subject (E5-6), and
`bySubjectKind` carries both keys. `candidates: 1` is the rules-derived set
(E5-2), not the wiki's fact count.

**3. Waive that subject.**

```json
POST /wikis/wiki-1/waivers
{ … "payload": { "method": "declareWaiver",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "ruleKey": "fact-grounded-by-3",
              "subject": { "subjectKind": "fact", "wikiId": "wiki-1", "factKey": "license" },
              "reason": "accepted: the clause is quoted in a scanned annex",
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }
```

**4. Re-read the view.** Same `watermark` (**"42"** — a waiver write emits no
feed row, E5-7), and the subject has moved:

```
→ 200 { "watermark": "42", "candidates": 1, "total": 0, "waived": 1,
        "byType": {}, "bySubjectKind": {"node": 0, "fact": 0}, "items": [] }
```

The aggregate invariants hold: `total = 0 + 0`, `candidates (1) ≥ total (0) +
waived (1)`. The residual `complete` is 0 — the subject is *waived*, not
complete. This is the distinction §7.5 asks you to render.

**5. Retire the waiver.**

```json
POST /wikis/wiki-1/waivers/retire
{ … "payload": { "method": "retireWaiver",
    "args": { "caller": "alice", "wikiId": "wiki-1",
              "ruleKey": "fact-grounded-by-3",
              "subject": { "subjectKind": "fact", "wikiId": "wiki-1", "factKey": "license" },
              "authorship": { "source": "Human", "authority": "HumanSenior" } } } }
```

**6. Re-read the view.** The subject is back in `total` with the same violation;
`waived` is 0 again. The waiver row is **not gone** — it is a tombstone with
`retiredAt`/`retiredBy`, visible in `GET /wikis/wiki-1/waivers?ruleKey=
fact-grounded-by-3&includeRetired=true`, newest-first with the tombstone last
(SH-43, E2-5). Declaring the same waiver again creates a **new live row** with a
new `createdAt`.

**Failure paths worth wiring:** re-declaring the rule unchanged answers
`200` with `payload.applied:false` and **no `commitToken`** (E2-8); declaring it
with a different `params` answers `409 conflict`; retiring it and re-declaring
answers `409 conflict` (a rule key is terminal — SH-34).

### 8.2 A fiat approval on an invalidated coordinate

`wiki-1`; rule `fact-grounded-by-3` as above; fact `license` homed in
`doc-dec-0` with citations `{doc-dec-0, doc-d1}`; node `c1` in `doc-d1` is the
cited coordinate.

**1. Invalidate the coordinate and approve it in one batch.** `approveFact`
refuses a still-resolving citation, so the deletion and the approval must be one
batch (C4's rule; E5-8):

```json
POST /batch
{ "schemaVersion": 1, "idFormat": "opaque-string-v1",
  "payload": { "atomic": true, "operations": [
    { "method": "deleteDocument", "args": { "caller": "operator:alice", "documentId": "doc-d1" } },
    { "method": "approveFact", "args": {
        "caller": "operator:alice",
        "authorship": { "source": "Agent", "authority": "HumanSenior" },
        "wikiId": "wiki-1", "factKey": "license",
        "reason": "the cited annex was withdrawn",
        "replaces": { "citation": { "documentId": "doc-d1", "nodeId": "c1" } } } } ] } }
```

The committed fact's `citations` pair now targets the attestation document (call
it `doc-att`), the fact read serves the additive seven-key `attestation` block,
and the **hard** block is cleared. (`docs/consumer-batch-guide.md` §7 has the
full block and the supersession rules.)

**2. Read the view.** The fact is **still listed**, still incomplete:

```
→ 200 { "watermark": "51", "candidates": 1, "total": 1, "waived": 0,
        "byType": {}, "bySubjectKind": {"node": 0, "fact": 1},
        "items": [ { "subject": {"subjectKind":"fact","wikiId":"wiki-1","factKey":"license"},
                     "type": null, "typeResolvable": null,
                     "score": 0.0,
                     "components": {"citationDocuments":0,"referenceDocuments":0,
                                    "relationPeers":0,"communityMemberships":0},
                     "violations": [ {"ruleKey":"fact-grounded-by-3","kind":"grounded_by",
                                      "measuredDocuments":1,
                                      "reason":"cited by 1 documents; rule requires >= 3"} ] } ] }
```

Why: `citingDocs = {doc-dec-0, doc-att}`; the attestation-bound document is
removed from **both** quantities, so `measuredDocuments = 1` (the home — a
fact's measured count includes its home) and `C = 0` (the home is the fact's
**own** document, excluded from the score), hence `score 0.0` (SH-8, SH-10,
SH-22, E5-4). Note the `watermark` **did** move — a batch is a control write,
unlike a rule/waiver write (§7.2).

**3. The home node is uncredited too.** A node subject's citing set is built
from the facts homed on it, so after the approval the home node `doc-dec-0/n0`
loses `doc-att` as well: its own citing set shrinks by the bound document
(E4-1). If a node rule measured that node complete before the batch, it measures
it incomplete afterwards. **This was a real bug** (`SHOULD-P4`, fixed in the
U2b pass) — if you ever see an approved fact credit its host node, you are
looking at a pre-fix engine.

**4. What the user sees.** Two independent sentences, never merged: *"Approved —
operator assertion recorded, the withdrawn citation is accounted for"* and
*"Still thin: cited by 1 document; the rule asks for 3"*. Offering "waive this
gap" next to it is the correct affordance, and it is a **different** record with
its own reason, caller and authorship (§6).

---

## 9. Known limits and open items

Stated as the batch guide states its own: these are real, and none is hidden in
prose.

1. **The evaluation is per-request and uncapped** (SH-31, SH-47). Every request
   pays the whole candidate set — ≈0.17–0.20 ms per candidate at 500/50 on the
   target box. A large wiki is slow *by contract*, and slow per page turn, not
   just on the first page. The mitigation is **client-side**: bound the call,
   show the watermark, do not put it on a hot path.
2. **`byType` is bounded by the live rules' node types** (≤ 32 keys, SH-46,
   N-25). It is not a full type histogram and there is no `other` bucket; a type
   with no incomplete subject is **absent**, and an empty map is `{}` (E5-6).
   Do not display it as "types in this wiki".
3. **Refusals name a field, but the sentence is non-normative** — except the cap
   sentence (SH-39, E2-7, E1-9). Parse nothing from the message text: read
   `status` + `code`, and use the named field/value only for a human hint. The
   one string you may match exactly is the 32-live-rule sentence, and even that
   is better read from `counts` (SH-30).
4. **The three `should` kinds are closed in v1** (SH-11, D3-8), and
   `citingFilter.citingNodeType` is **deferred, not missing** (SH-15, D3-9) —
   a declare carrying it is refused on purpose. Adding a kind or that param is a
   contract change, not a config toggled on the engine.
5. **The score-on-write index is a future config with a measured trigger, not a
   promise** (D3-10, `review §4.9`). v1 is read-side. A write-maintained index
   is specified as the exit *if* SH-47's number exceeds an interactive budget
   the bench states **and** a differential property test plus a rebuild path
   exist; without those, an incremental index must not land, because a missed
   mutation path is a silently wrong ranking. Nothing about the wire response
   would change if it did — `score` and the shape are identical under either
   strategy, so **do not infer the strategy from the response**.
6. **A page is not a snapshot** — residual **RR-2** (SH-29). One page can span
   two commits while reporting one watermark. There is no `resync_required` and
   no error; the correct response is a re-page from offset 0.
7. **A record's `commitToken` and the `/changes` cursor are two value spaces**
   (`SHOULD-P1`, open, recorded). Do not compare, mix or persist them in one
   column.
8. **Record writes contend with batches** on the ontology declaration lock
   (`SHOULD-P2`, open, throughput-only). A rule declare issued during a long
   batch waits; that is correctness-preserving, not a lost write.
9. **`params` is stored as serialised JSON text** (`SHOULD-P3`, open): no
   query can filter on it, so there is no "rules whose `minDistinctDocuments`
   is 5" read. Filter client-side over the list.
10. **The instance read behind a custom-type rule scans store-wide** annotations
    for that type and filters the wiki in Rust (`SHOULD-P6`, open). Cost
    therefore grows with the **store-wide** instance count for that type, not
    the wiki's. SH-47's number was measured at 500 candidates on one box; it
    does not project to a multi-wiki store where another wiki dominates a
    type's instance count.
11. **The engine performs no authority check** (SH-33). Every "who may" question
    in §7.6 is the shell's, by design, and the engine will not help you enforce
    it.
12. **`typeResolvable:false` is unreachable through any v1 route** (SH-45,
    E1-8) — do not build UI for it; it arrives with the store-level
    hard-remove/rename path.

---

## 10. Sources

- `docs/specs/engine-wire-contract.md` **§14.11** clauses 1–7 (the six record
  routes: framing, identity, arms/enumerability, params, lifecycle and the cap,
  the lists/counts/`integrity`, the refusal nesting) and **§14.11.1** clauses 1–6
  (the view: route/window/filters, item shape, score, citation set and fiat
  exclusion, order and aggregates, waivers/derivation/read-only), plus the
  SH-47 measured-cost paragraph. §11 (the code/status map), §14.5 (the transport
  token and `401`), §14.10 (the batch surface, for `approveFact`).
- `docs/specs/ontology-should-have-review.md` **§3** (the 47 clauses SH-1…SH-47),
  **§4.1/§4.2/§4.3/§4.4/§4.5/§4.6** (records, params, the item, the citation
  term, the score, the waiver), **§4.8** (storage and uniqueness), **§4.9**
  (read-side now, score-on-write as a future config), **§5.1–§5.7** (the wire
  surface), **§9** (the decisions D3-1…D3-10), **§12** (L-1…L-8), **§13–§17**
  (errata **E1**–**E5**).
- `docs/specs/gnosis.md` **§4.9.1–§4.9.7** — the canonical clause set: hard vs
  soft, wiki-scoped records, the manual override, the derived set and its score,
  the fiat invariant, the wire pointer, and the reconciliation with §4.4.1 /
  §4.2.8.
- `docs/defects.md` **`SHOULD-P1`** (two token value spaces), **`P2`** (the
  ontology-lock coupling), **`P3`** (`params` as JSON text), **`P4`** (the fixed
  node-arm fiat bug), **`P5`** (harness debt), **`P6`** (the view's read census).
- `docs/consumer-batch-guide.md` — the companion for `POST /batch` and
  `approveFact` (§7 the approval model and its `attestation` block, §7.5 the
  supersession/deletability rules, §11 the checklist). Its §7.5 answer to "does
  approving satisfy the rule?" is **no**; this guide is the "why" and the "where
  you see it".
- Tests: `tests/should_have_rules.rs` (unit 1, 70 cells),
  `tests/blind_should_have_rules_greens.rs` (the 28 blind cells, source of
  E2), `tests/should_have_view.rs` (unit 2, 37 cells),
  `tests/blind_should_have_view_greens.rs` (the 24 blind cells, source of E5),
  `tests/should_have_view_bench.rs` (the `#[ignore]`d SH-47 bench).
