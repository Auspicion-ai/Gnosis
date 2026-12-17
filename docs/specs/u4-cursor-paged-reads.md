# §7.2 **U4** — the change cursor, the `GET /changes` feed and the paged wiki-scoped reads (the unit contract)

- **Unit:** **U4** — change cursor + paged reads + `GET /changes`, re-shaped from the inbound GR-4/GR-5 rows
  (roadmap §7.2). **L** size; it owns **five** surfaces (the accessor, the journal `kind`/ids extension, the
  feed route, the paged read routes, the register/route-count obligations).
- **Status:** **CONTRACT (AUTHORIZED-TO-AUTHOR; code OWED — no artifact of this unit exists in `src/` today).** ***(DOC-REVIEW gate, 2026-09-22 — the `code OWED` half of this status word is superseded: the unit was AUTHORIZED, its code is **LANDED-GREEN** in the tree, and all eight gates have run (blind-greens **40/40**; trio `cargo test` **760 / 0** serial · `cargo fmt --check` exit 0 · `cargo clippy --all-targets` 0 warnings · `cargo build` clean; property layer **400 executed / 400 caps ≤ 400**, 7/7 rows HELD; route table **17** rows). The `:6` status word above stands as the pre-landing record; the in-force status is stated in §0.1's own gate-8 marker and in §8D. Every §10 criterion stays **CONTRACT-ONLY / PARKED** — the park is now the durable/live-bin half only (§2.1's floor seam covers the in-process half).)***
  This file is the unit contract a **TestWriter derives its red set from** (AGENTS.md gate 2) and the
  **Implementer lands to green** (gate 3). **Nothing here authorizes code**: every row of the live battery
  (§10) is **contract-only / PARKED**, and §1's authorization boundary is exhaustive.
- **Authority:** the gate record **`docs/specs/gnosis-async-authority-review.md`** (stage 4,
  **PROCEED-WITH-AMENDMENTS**, 2026-09-22 — the verdict, the IMPACT MAP, the eight supersessions, the
  eleven engine obligations **E1–E11**, the refusals **R1–R6**, the eight preconditions **PC-1…PC-8**) and
  the user's ruling of **2026-09-22**. **This contract is PC-4's artifact**; PC-1/PC-2/PC-3/PC-5/PC-6/PC-7/PC-8
  are landed in the same pass (the supervisor's tracker half and this pass's spec half — §8).
- **Extends / cites, never restates:** `docs/specs/engine-wire-contract.md` (**F2**) §4.1, §4.2, §4.3, §4.4,
  **§4.6**, **§4.7**, §5, §7.1, §11, §13; `docs/specs/p2-gnosis-server.md` (**p2**) **§5.2**, §5.5,
  **§5.6**, **§5.7**, **§10**, §11, **§U1 item 6**; `docs/specs/durable-store-spec.md` (**D-D1**) **§2.15**,
  §3.1, §5.3, §6.2/§6.3 (`P-SM-9`, `V-11`/`V-12`, `F-11`). The D-D1 remands show what **restatement** costs —
  so every shape below is **cited by clause name first**, with the line number as convenience only.
- **Decisions cited (not re-derived):** `GNOSIS-ASYNC-CONSUMPTION-AUTHORITY` (**ACTIVE**, 2026-09-22 — this
  record's row; its source contract is the gate record), `ENGINE-CURSOR-RESTART-STABLE` (**ACTIVE**),
  `GNOSIS-CHANGE-CURSOR` (**ACTIVE**; its persistence clause already superseded in place),
  `GNOSIS-RBAC-EDIT-ENFORCEMENT` (**ACTIVE**, unchanged — §1), `WRITER-ACTOR-JOURNAL` (**in force**, re-cited
  — §1), `P2-GNOSIS-SERVER-LANDED` (its **14 endpoints / 14-row bijection** is the **pre-growth** count, §7),
  `PBT-GATE-MANDATORY` (§5), `SHARDED-RWLOCK-STORE` + `ENGINE-DURABLE-CORPUS-DIRECTION`
  (**DIRECTION ONLY / NOT ACTIVE**).
- **Date:** 2026-09-22. **Author-role:** spec_writer. **Docs-only pass:** no `src/`, no `tests/`,
  no `Cargo.toml`, no trackers (this file and the in-place spec amendments of §8 only).

---

## 0. Status block (status / what it asks / feasibility verdict / units + gaps / costs-benefits)

### 0.1 Status

**CONTRACT — the unit is authorizable (its spec gate is the precondition) and its code is OWED.** ***(DOC-REVIEW gate, 2026-09-22:** the `CONTRACT` framing and the §0.2–§0.5 obligations below **stand in force as the unit's contract**; the `code is OWED` clause is **superseded** — the unit was AUTHORIZED, its code is **LANDED-GREEN** (`src/store/mod.rs`'s `change_cursor`/`retention_floor`/`journal_entries_after`/the `#[doc(hidden)]` seam pair + `CursorRetention`/`classify_cursor`, the `src/lib.rs` re-exports, `src/wire/sse.rs`'s `ChangeEvent`/`decode_change_event`, `src/server.rs`'s **17**-row `route_bijection()` at `:71-93`, and the bin's three routes in `fn router` at `src/bin/gnosis_server.rs:753-755`), its **red set was 104 missing-symbol compile errors**, and its gates all ran (blind-greens **40/40**, report `docs/specs/u4-cursor-paged-reads-greens.md`; live-scenario's runnable half live, `R-L8` parked on the durable/live-bin half). §0.1's bullet below — *"No U4 artifact exists today"* — is the pre-landing record and is **superseded in fact** by that list; **§1's authorization boundary is unchanged and remains exhaustive** (the landed unit adds no consumer artifact, no new `StoreError` variant/§11 row/wire code, no writer actor and no env read).)***

- The **proposal-review gate PASSED with amendments** (`gnosis-async-authority-review.md`, stage 4): the
  engine is **the authority on engine design**; the consumer (**Astrographer**) **consumes async and adapts**.
- **What that changed for U4:** its old precondition — the consumer-side `SHELL-2` unit, a *consumer-repo*
  fact about the shell's `RagStore`-shaped wrapper (`gnosis-gr-inbound-review.md:286`, `:283`) — is
  **superseded as a precondition** (dependency conjunct **only**; the *value* claim **stands**,
  `gnosis-gr-inbound-review.md:314-321`, `:342`). **An engine unit no longer waits on a unit this repo
  cannot see, test or authorize** (`AGENTS.md`'s pure-backend rule; `engine-wire-contract.md:1942`, `:1968`
  — the engine **cannot adjudicate a consumer-runtime property** and adds no field for one).
- **What did NOT change:** the durable-store code and the GRQ-3 rider stay gated on the **consumer's
  O-8 / `SINGLE-WRITER-STORE` amendment** (`durable-store-spec.md:2220-2224`); the cursor accessor and
  `GET /changes` work on the **in-memory** store the bin actually builds (`Store::new()`,
  `src/bin/gnosis_server.rs:381`); **`GNOSIS_SERVER_STORE_PATH` appears nowhere in `src/`**.
- **No U4 artifact exists today** — there is no `cursor()` accessor, no `GET /changes` route, no paged read
  route, and `JournalEntry` carries neither ids nor a kind beyond `op`
  (`{seq, op, base_revision, timestamp}`, `src/store/mod.rs:944-953`). ***(DOC-REVIEW gate, 2026-09-22 — this bullet's *"No U4 artifact exists today"* half is superseded in fact and is kept as the pre-landing record: every artifact it names now exists — `Store::change_cursor` `src/store/mod.rs:2027`, `Store::retention_floor` `:2035`, `Store::journal_entries_after` `:2043`, the seam pair `:2070`/`:2095`, `CursorRetention` `:1041`, `classify_cursor` `:1071`, the bin's `GET /changes` / `GET /wikis/:id/nodes` / `GET /wikis/:id/edges` at `src/bin/gnosis_server.rs:753-755`, the **17**-row `route_bijection()` at `src/server.rs:71-93`, and `JournalEntry`'s `kind`/ids extension at `src/store/mod.rs:944-968` — the field name `op` is deliberately kept so the landed `JournalEntry.op` citations stay resolvable, `src/store/mod.rs:949-953`).)*** **This is therefore the cheapest
  possible moment to re-pin the unit before it is built** (`durable-store-spec.md:1281`).

### 0.2 What it asks

Nine things, each an obligation of the gate record (**E1–E9**), pinned here in the contract (§3):

1. the **cursor accessor** — its signature, its relation to `epoch()`/`journal_len()`, and its
   documentation of the retained window and the floor (**E1**, **E5**);
2. the **`GET /changes`** route row and its **cursor-first** frame (**E1**, **E7**);
3. the **journal `kind` + affected-ids extension** and the **`edgeIds` identity encoding** (**E2**);
4. the **paginated wiki-scoped node/edge read routes** — rows, page shape, bounds (**E3**);
5. the **per-page coherence watermark** and the **cursor/resume-token encodings** (**E4**);
6. the **case (ii) vs (iii) discriminator** — the trimmed-cursor refusal vs the uninterpretable/foreign
   token — as **engine-derivable state** (**E5**);
7. the **exact wire rendering** of the resync-required outcome, on both surfaces, and its placement
   against the cursor-first frame (**E6**);
8. the **safety bounds** of the feed and the paged surface, stated **in force** and binding on a **named**
   consumer, plus the reconnect/re-read amplification discipline (**E7**);
9. the **same-unit obligations**: `route_bijection()`, the live `router()`, `P-IM-3`'s rows, **the NINE
   count assertions** (U4 REMAND ROUND 3, 2026-09-22 — FINDING 1: the class is **NINE** sites, **FIVE** of which
   carry the CRUD-path assert, plus the equality guard; the superseded figures are kept as dated records below
   — *"the SEVEN count assertions"* per U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2, and *"the six count
   assertions"* before that round), the §5.x register and the live battery row
   (**E8–E10**), and the
   **no-new-`StoreError`/no-new-§11-row** discipline (**E11**).

### 0.3 Feasibility verdict

**FEASIBLE — and cheap.** Every term U4 needs already exists or is a pure addition:

| term | today | U4's change |
| --- | --- | --- |
| the cursor's value | `epoch()` **is** the journal `seq` (one `AtomicU64`; `src/store/mod.rs:1816-1823`, `:945`) | a **new accessor** whose *naming/documentation/scope* differ — **not a second counter** (`engine-wire-contract.md:628-641`) |
| the accessor's source | `MutationJournal` is an in-process `RwLock<Vec<JournalEntry>>` (`src/store/mod.rs:1568`, `:1699`) with `epoch()`/`journal_len()` (`:1816`, `:1821`) | U4 **reads** those; it **purchases no writer actor** (§1) |
| the floor | `retention_floor()` is **owed by D-D1** (`durable-store-spec.md:1315`), `0` on a fresh in-memory store | U4's **consumption** of it; the *number* stays format-internal (**PC-7**) — and §2.1's **test-only floor seam** (G1) lets an in-process test **advance** it on a store it owns, so the case (ii)/(§3.9) states are reachable without a durable store |
| the feed's framing | F2 §4.4's single-event framing is landed (`src/wire/sse.rs`) | **reused verbatim**, one new event family (F2 §4.7) |
| page shapes | `DocumentList {items,total,page,page_size}` is landed (`src/store/mod.rs:928-935`; `DocumentSummary` `:917-926`) | mirrored as `NodeList`/`EdgeList` — the **same four fields, the same discipline** |
| the bounds rule | pinned in `p2` §5.7 (`:1687-1696`) with a landed precedent (`ValidationError`, `src/store/mod.rs:2733-2735`, `:3628-3630`) | U4 renders it on the new routes |
| the edges' identity | **no edge-id type exists** (an edge is structural: `Edge {source,target,kind,state,cross_wiki,relation_type}`, `src/store/mod.rs:161-176`) | U4 **defines the encoding** (§3.7) |
| a node/edge read surface | **no `list_nodes`/`list_edges` on the trait**; `Store.shards` is private | U4's new read routes + their store accessor |

**No new dependency, no new wire code, no new `StoreError` variant, no new §11 row** (**E11**,
`gnosis-gr-inbound-review.md:300`). The refusal is a **transport/route outcome**, not a `StoreError`
(`p2:1553`) — exactly as the request-decode family already is (`engine-wire-contract.md` §7.1).

### 0.4 The units + gaps

**In scope (this unit's code):** the cursor accessor; the `JournalEntry` `kind`/ids extension; the
`GET /changes` route + `decode_change_event` round-trip; the paged wiki-scoped node/edge read routes + their
page shapes + their resume-token handling; the per-page watermark; the route-table / `P-IM-3` / nine-count-site
amendment; the §5.x register (§5); the live battery row (§10).

**Out of scope (explicit gaps — each keeps its own unit and its own spec gate):**

- **The consumer half — an upstream ask, never an engine artifact** (see §1's boundary and §4.2's exemption).
- **The durable-store code** while O-8 is unrecorded (`durable-store-spec.md:2220-2224`, `:1281`); the D-D1
  live rows `R-L5`/`R-L6`/`R-L7` stay PARKED with that reason.
- **The retention number.** The contract is pinned; the numeric bound is the **format's**
  (`durable-store-spec.md:2313`, `:1475`) and is **not a bin read form** (**PC-7**).
- **The writer actor / a retained replay log / `?since=` backfill / a READY gate** — **refused** (§1).
- **A consumer-visible store-wide revision, a point-in-time read, `stale_revision`** — **refused**
  (`decisions.md:121`, `:101`; `p2:1543-1548`; the GR-4 park `docs/pending.md:99` stands).
- **U6's freshness work and the golden-moving `U5-ADV-3` unit** (`p2:4012-4019`'s rule stands; its *status
  word* is the supervisor's, PC-1's pass).
- **Any route growth beyond U4** (`p2` §5.2's amendment rule, unchanged).

### 0.5 Costs-benefits

**Cost.** One docs pass (this file + the in-place amendments of §8, annotated and dated, nothing deleted);
one L-sized unit's code; the **NINE count sites + the equality guard** edited **in the same unit** (§7;
**U4 REMAND ROUND 3, 2026-09-22 — FINDING 1: the class is NINE sites and FIVE of them carry the CRUD-path
assert, over sites 5–9 and the guard; the superseded figures are kept as the dated records — *"the six count
sites"* (pre-remand, before U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2) and *"the seven count sites"* of that
round itself); one
live battery row that stays parked (§10); one upstream ask in the consumer repo (**C1–C6** — the shell's
bounded cache, its cursor-resync consumer, its `RagStore`-shaped wrapper adaptation, the tolerance of
`cursor`/`change` frames `decode_event` rejects).

**Benefit.** (a) the engine's async consumption surface becomes **authoritative and contract-complete**
before it is built, so the consumer adapts to a pinned shape instead of the engine chasing a consumer
wrapper; (b) U4 stops queueing behind a unit outside this repo, which is what made it a **false** blocker;
(c) the honesty term the critique demanded — a torn page walk becomes a **stated, priced** property (a
per-page watermark + a cursor the consumer can compare) instead of a **silent 200 with a complete-looking
`total`**; (d) the trimmed-cursor refusal becomes **decidable from engine-derivable state**, so the
consumer's resync decision needs no engine guesswork; (e) the register row that has been **owed and
id-less** since U1 (`p2:4589-4590`) is **authored here** with an observable and a cap.

---

## 1. The authorization boundary (exhaustive — what this file does and does not authorize)

**Authorized to author (this pass):** the **contract** below, the **typed register** (§5), the **live
battery row**'s **park** (§10), and the **in-place dated cross-references** of §8. That is all.

**NOT authorized by this file — in terms** (PC-5):

1. **Not the durable-store code.** The D-D1 code and the GRQ-3 rider stay gated on the consumer's
   **O-8 / `SINGLE-WRITER-STORE` amendment** (`durable-store-spec.md:2220-2224`, `:1281`). This pass
   **does not discharge** O-8 and **does not** make D-D1's live rows runnable.
2. **Not any consumer-side change.** The bounded local cache behind the six `RagStore`-shaped members, the
   cursor-resync consumer, the shell's engine client and any consumer-tree decision are **the consumer's**
   (**C1–C6**; `engine-wire-contract.md:1942`, `:1968`). **No consumer obligation may become an engine test
   row** (`gnosis-async-authority-review.md` §OUT OF SCOPE).
3. **Not a new `StoreError` variant, a new §11 row or a new wire code** (**E11**; the map is **22** rows
   after the durability Q2 fold). The refusal is a **transport/route** outcome.
4. **Not the writer actor.** The feed reads the **existing** `MutationJournal`/`epoch()` accessors and
   **does not** purchase `WRITER-ACTOR-JOURNAL`'s actor. If U4's implementation reaches for a
   broadcast/writer actor, that is a **re-open of that decision row and of GR-3's parked trigger**
   (`docs/pending.md:98`) and must be **asked for, not absorbed** (`gnosis-async-authority-review.md`
   §SUPERSESSIONS row 5).
5. **Not an RBAC/authority-boundary change.** The async surface adds **no `caller` semantics**; the
   shell-side deny and the decode-layer presence check are untouched
   (`GNOSIS-RBAC-EDIT-ENFORCEMENT`, `decisions.md:119`).
6. **Not a retention-window knob** (and **no new env var**): the bound is **format-internal** with a
   **test-only override at the store seam** — the same shape the battery already requires
   (`p2-gnosis-server-live-pending-battery.md:204`; `durable-store-spec.md:1475`) — and the bin's read set
   stays **four** (the closed set `P-TP-6` asserts). ***(REMAND ROUND 12, 2026-09-22 — SCOPED, NOT WEAKENED: the four is the closure **after U6 lands and before D-D1 lands**; the `four ⇒ five` widening is a **named obligation of the D-D1 unit**, `docs/specs/durable-store-spec.md` §5.2 item 1 and its `Closed-set consequence` clause (`:692`), so this cell is correct for the world it speaks about and is **not** in conflict with that cell.***)***
7. **Not the routes' or the cursor's semantics being re-decided here.** The **outcome** is pinned by
   `durable-store-spec.md` §2.15 clause 3 and F2 §4.6's three cases. **U4 owns the WIRE ENCODING ONLY** —
   the name/shape/status of the resync-required outcome, its placement against the cursor-first frame, and
   the `decode_change_event` round-trip — **not the choice of outcome** (F2 §4.6, `:700`).
8. **Not the consumer's trigger texts and not its §6(c) marker** (`gnosis-grq-inbound-review.md:273`
   stands; this pass writes no marker into a consumer tracker).

**The consumer's half, as an upstream obligation only (never an engine spec's content).**
**`SHELL-2` is cited here as an upstream obligation and nothing else.** The engine states the rule; the
consumer implements it: (C1) the bounded cache + cursor-resync consumer; (C2) resync-on-jump; (C3) the
`REPEAT` tolerance (a cursor **not greater** than the last seen after a recovery is *"resync from here"*,
never an error, never a gap — F2 §4.7's REPEAT rule); (C4) the O-8 amendment (**unchanged by this ruling**);
(C5) never treat a cursor as an authority/projection key (per-document `revision` stays the concurrency
token); (C6) tolerate `cursor`/`change` frames that F2's `decode_event` rejects as
`DecodeError::UnknownType` (`src/wire/decode.rs:114`). **This file does not author, cache, timer, facade or
conformance artifact of the consumer's** (`engine-wire-contract.md:1942`, `:1968`).

---

## 2. The contract — pinned API surface (signatures, return shapes, throw patterns)

**Naming discipline** (D-D1 §3's, reused): the identifiers below are **shapes, not a mandate on spelling** —
arity, inputs, outputs and error cases are pinned; the Implementer may rename an item **only** by updating
this section in the same pass (**no register row of §5 may become unsatisfiable by a rename**).

### 2.1 The cursor accessor (E1, E5)

| item | signature | semantics | failure |
| --- | --- | --- | --- |
| `Store::change_cursor(&self)` | `pub fn change_cursor(&self) -> String` | the **cursor value**: the **decimal rendering of the committed journal `seq`** — `"0"` on a fresh store, `+1` per committed entry, **restart-stable within the retained window `(floor, head]`** (D-D1 §2.15; `ENGINE-CURSOR-RESTART-STABLE`). Documented as the **wire cursor** (invalidation/resync/de-dup), **distinct in naming/documentation/scope** from `epoch()` (`:1816` — the journal/derived-index counter, also read by U6's freshness predicate) and `journal_len()` (`:1821`). **Value-equality caveat (pinned, not a contradiction):** today the accessor returns the **same value** `epoch()` does at the same instant — the distinction is *not* a second counter (`engine-wire-contract.md:628-641`) | — (total) |
| `Store::retention_floor(&self)` | `pub fn retention_floor(&self) -> u64` | **D-D1's floor** (`durable-store-spec.md:1315`), **consumed** here: `0` iff nothing has been trimmed (so `0` on every in-memory store), otherwise the **highest `seq` discarded** — the **boundary** of the retained window `(floor, head]` (D-D1 §2.15 clause 1a pin 2). **U4 owes the consumption, not the number** (PC-7) | — (total) |
| `Store::journal_entries_after(&self, seq: u64)` | `pub fn journal_entries_after(&self, seq: u64) -> Vec<JournalEntry>` (name is the unit's; **arity/shape pinned**) | the committed entries with **`entry.seq > seq`**, in **commit order** (ascending `seq`, strictly increasing). **Pure read of the existing in-memory journal** — no actor, no new lock shape, no second writer (§1 item 4). An empty vector for `seq >= head` | — (total) |
| `Store::retention_floor_advance(&self, floor: u64) -> u64` — **the FLOOR SEAM (test-only), G1** | `#[doc(hidden)] pub fn retention_floor_advance(&self, floor: u64) -> u64` (**always compiled, always test-visible**, `#[doc(hidden)]`, **never** feature-gated — see the seam block below) | **the test seam, and the ONLY way a test supplies a floor** (§9 item 5; §5.4's `P-IM-26` corpus; the battery's *"a **test-supplied bound/config value at the store seam — never an ambient env var**"*, `p2-gnosis-server-live-pending-battery.md` §3.6's `R-L8` action cell): **raises `retention_floor()` monotonically toward `floor`, CLAMPED TO THE HEAD** — the effective floor is exactly `max(current_floor, min(floor, head))` with `head == epoch()` (so the raise is bounded by the head and never lowers the floor) — and **returns the effective floor** (so a caller can observe both the clamp and the monotonicity). The seam **moves no journal entry, appends nothing and removes nothing**: `epoch()` and `journal_len()` are unchanged by the call, so on the in-memory store the seam advances the **floor** alone (no trim: `journal_len() == head` still holds, and **no** `epoch() == journal_len()` site of D-D1's §6.2 item (16) is reddened). A `floor` **at or below** the current floor is a **no-op** returning the current floor (**monotonic, never lowered** — D-D1 §2.15 clause 1a pin 3). **The head is never trimmed away**: the `min(·, epoch())` clamp is what makes `floor <= head` hold after any sequence of calls | — (total; **no error case**, and **no** new `StoreError` variant) |
| `Store::cursor_retention(&self, token: &str) -> CursorRetention` — **the case observable (test-only), G1** | `#[doc(hidden)] pub fn cursor_retention(&self, token: &str) -> CursorRetention` (**always compiled, always test-visible**, `#[doc(hidden)]`, **never** feature-gated) | **the §3.2 discriminator, made observable in-process** on **this** store's `retention_floor()`: `classify_cursor(token, self.retention_floor())`. This is the accessor that lets a §5.2 register row **quantify over a seam-supplied floor** and lets §3.9's pre-head feed refusal be asserted **as engine state** without a booted bin. It is a **pure read** of two store values (the floor and the token's parse under §3.2's pinned rule) — it appends nothing, locks nothing new, and reaches **no** route | — (total; `token` is **never** an error, and an unparseable token is **case (iii)**, not a failure) |
| `CursorRetention` (the classification enum) — **G1** | `pub enum CursorRetention { Ahead { cursor: u64 }, Refused { cursor: u64, floor: u64 }, FirstPage }` — **three variants, closed**; re-exported at the crate root as `gnosis::CursorRetention` (the `src/lib.rs:119-134` / `boot_wiring` **F11 lib-visible-seam precedent**) | the **only** classification of a resume token that exists: `Ahead` = **case (i)** (a valid resume position — `parsed > floor`, `parsed == floor + 1` included); `Refused` = **case (ii)** (the pinned resync-required outcome of §3.9 — `parsed <= floor`, **at the floor included**); `FirstPage` = **case (iii)** (the token yields **no decimal `seq`** ⇒ the first page). **The carve-out is inside the classification and is not a fourth outcome:** `"0"` with `floor == 0` ⇒ `Ahead { cursor: 0 }` (**ANSWERED**), while `"0"` with `floor > 0` ⇒ `Refused { cursor: 0, floor }` | — (total) |
| `classify_cursor(token, floor)` (the pure discriminator) — **G1** | `pub fn classify_cursor(token: &str, floor: u64) -> CursorRetention` (crate-root re-exported, **same precedent**) | **§3.2's discriminator as a pure function of its two arguments** — no store, no lock, no route, no ambient read: `parse(token)` under §3.2's **pinned parse rule** yields **no decimal `seq`** ⇒ `FirstPage` (case (iii)); else `parsed > floor` (or `parsed == 0 ∧ floor == 0`, the carve-out) ⇒ `Ahead { cursor: parsed }` (case (i)); else `parsed <= floor` ⇒ `Refused { cursor: parsed, floor }` (case (ii)). **The routes' refusal predicate and the seam's observable read this one function**, so the classification a test asserts is the classification the engine serves | — (total) |

**The FLOOR SEAM, pinned in full (G1 — the load-bearing gap of this round; the user's ruling: pin the seam now so the trimmed-cursor case (ii) stays engine-testable).** *(**U4 RED-STAGE AMENDMENT, 2026-09-22** — the items above are **new**; the four items `change_cursor`/`retention_floor`/`journal_entries_after`/`JournalEntry`'s extension are **unchanged** by them.)*

- **What was missing, stated exactly (the Red-Stage finding, kept as a dated record, never deleted).** §9 item 5 and §5.4's `P-IM-26` corpus require the trimmed-cursor cases to be asserted *"against a **test-supplied** floor at the store seam (never an ambient env var)"*, and the battery's `R-L8` action cell allows *"a **test-supplied bound/config value at the store seam"* — but **no §2 signature pinned how a test supplies it**. On the bin's in-memory store `floor == 0` always (§2.1's `retention_floor` row), so **case (ii) (`cursor <= floor` with `floor > 0`) and §3.9's pre-head feed refusal were not executable**; the RED stage printed `U4_SKIPPED_FLOOR_STATE` for those instances (`tests/props_u4.rs`; `tests/u4_cursor_paged_reads_conformance.rs`'s C6 row). **The pin below closes that gap.**
- **The shape (the Implementer builds to this).** The floor is **store-carried state**: `Store` gains a private `retention_floor` value (read by §2.1's `retention_floor()` accessor) plus the two `#[doc(hidden)] pub` items above. **No `StoreConfig` type is introduced** (a config struct would be a new public configuration surface by construction), and **no new lock shape** is introduced (§1 item 4).
- **Visibility and gating (stated, since the RED stage introduced an opt-in feature).** Both seam items are **`#[doc(hidden)] pub`**: an integration test is a *separate crate*, so `#[cfg(test)]` items in `src/` are **not visible** to `tests/` — `#[doc(hidden)]` + `pub` is what makes them test-visible while they stay **out of the documented API surface**. They are **always compiled** and **NOT gated behind the `u4-pending-impl` cargo feature** (that feature is the **RED-stage opt-in that gates the two test targets**, `Cargo.toml:73-74`, and is **deleted when U4's code lands**; gating the seam with it would delete the seam's only consumer, and gating it the other way would put a test-only item behind a production feature). **The seam therefore survives that feature's deletion, and the two test targets still run by default once the gate is removed.**
- **The negative rule (verifiable, and the reason the seam is not a production API).** The seam is **NEVER**: an **env var** (§1 item 6; the read set stays **four**, `P-TP-6`); a **route**, a query param or any other wire input; a wire value or a `StoreError`/§11 code (**no** new variant, §11 row or wire code — E11); a **bin read form** (PC-7; `src/bin/gnosis_server.rs` **sets** no floor, adds **no** floor source and calls **neither** seam item); or an accessor the **routes** call to *set* anything. **Call-site census (the pinned way to verify it): the two seam items have exactly ONE class of caller — an in-repo test target under `tests/`.** *(Corrected in place by the **U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22**; the superseded sentence is kept verbatim as its dated record below.)* A sweep for `classify_cursor(` over `src/` finds the definition (`src/store/mod.rs:1071`) **plus exactly THREE call expressions**: **(a) the routes' refusal predicate** (`src/bin/gnosis_server.rs:542`) and **(b) the seam's observable read** (`src/store/mod.rs:2096`) — **the two §2.1's `classify_cursor` row requires** — **plus (c) the paged route's page-position read** (`src/bin/gnosis_server.rs:389`, inside `effective_page`; **required by §3.2's in-force rule, not by this table's row**) — *"the routes' refusal predicate and the seam both read one function"* is the row's own requirement, so these call sites are **required**, not merely permitted. A sweep for `retention_floor_advance(` over `src/` finds **the definition only — no `src/` call site**, and `cursor_retention(` is called by **no** production path: **the floor-SETTING seam has no production caller**, and it remains **unreachable from any production path, env var (the read set stays four, `P-TP-6`), route, query param or wire value** (the bin sets no floor and calls neither seam item — it only *reads* the store's landed `retention_floor()`, `src/bin/gnosis_server.rs:539` for the refusal predicate and `:679` for the feed's `journal_entries_after(floor)`). *(Superseded sentence, kept verbatim as its dated record — **U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22**: "No `src/` call site exists (the two `fn` definitions are the only occurrences), so a single sweep for `retention_floor_advance(` / `cursor_retention(` / `classify_cursor(` over `src/` finds **the definitions only**." — its `classify_cursor(` half is **falsified by the landed bin**, which carries the two call sites the table above requires, and it was already false against that table.)*
- **Why the seam is not a weakening.** It cannot alter a served outcome: the seam **produces** the floor the pre-pinned discriminator (§3.2) already compares against, and the routes' predicate reads the same `classify_cursor`. A production run (bin, `Store::new()`, no seam call) therefore behaves **exactly** as before this round — the seam only makes the **already-pinned** states reachable.
- **The durable-path boundary (recorded, not absorbed).** The **real trim advancing the floor after a boot** (the durable half) remains **D-D1's**: its trigger is the **durable store's own code** (`durable-store-spec.md` §2.15 clause 1a pin 2/3, §5.3's `P-SM-9`) **plus the consumer's O-8 / `SINGLE-WRITER-STORE` amendment**, which is unrecorded (§0.1, §1 item 1). The battery's live row **`R-L8` stays contract-only / PARKED**, with its reason **narrowed** to the durable/live-bin halves — **the seam covers the in-process half** (`p2-gnosis-server-live-pending-battery.md` §3.6).
- **What the seam makes executable IN-PROCESS (the four consequences, each pinned).** With `let mut s = Store::new();` commits driven through the ordinary API and `s.retention_floor_advance(f)`:
  1. **`cursor == floor`, `floor > 0` ⇒ `Refused`** — the pinned explicit resync-required outcome (§3.2 case (ii), §3.9): `s.retention_floor_advance(c)` then `s.cursor_retention(&c.to_string()) == CursorRetention::Refused { cursor: c, floor: c }`, where `c == s.retention_floor() > 0` (the store must therefore be **advanced to exactly its head**, which is the boundary instance).
  2. **`cursor < floor` ⇒ `Refused`** — `advance(f)` with `f > 0`, then `s.cursor_retention(&(f - 1).to_string()) == CursorRetention::Refused { cursor: f - 1, floor: f }`.
  3. **`"0"` with `floor == 0` ⇒ ANSWERED** — `Store::new().cursor_retention("0") == CursorRetention::Ahead { cursor: 0 }` (the §3.2 carve-out; the RED stage's reachable half, now pinned through the same seam item).
  4. **The pre-head feed refusal is engine state** — the same `Refused` classification is what §3.9's feed refusal renders **before any frame**; a `floor > 0` store's `Refused` token is therefore the refusal's in-process, engine-derivable witness, and **no `cursor` frame may be written for it** (§3.9's placement clause). The feed's **bytes** (400 / `application/json` / `{"code":"resync_required", …}`) stay pinned and asserted as rendered **wherever a refused cursor can be presented**.
  **Negative control (so the boundary is not vacuous):** with `floor == head == k`, `s.cursor_retention(&(k + 1).to_string()) == CursorRetention::Ahead { cursor: k + 1 }` — a cursor **strictly greater** than the floor is **never** refused (§3.2 case (i), §5.4's *"a token `head + 1` … never a refusal"*).
- **Disclosed residual of the seam (one line, so the next round does not re-find it).** The seam makes the **classification** in-process. The **paged-read route** can be driven in-process only where a caller-constructed `Arc<Store>` can be handed to the paged handler: the bin's `router(store: Arc<Store>)` is **`[[bin]]`-private** (`src/bin/gnosis_server.rs:739`, the bin's private `router` fn — **PROOFREADER gate, 2026-09-22: re-pointed; the pre-gate spelling `:291` was the pre-U4 anchor**) and `spawn_server()` boots the bin, which builds its **own** `Store::new()`. So a refused cursor's **HTTP bytes** are asserted on a `floor == 0` store only where a refused token exists (**none** — `"0"` is answered there), and the case (ii) **HTTP** instance needs a caller-supplied store at the route seam. **This file pins the store-side seam and names that residue rather than inventing a route-owned seam** (a route-level injection point is a `[[bin]]`/`src/server.rs` decision, not U4's: §4.4 item 11 forbids the seam from becoming a wire/route surface). **Reported to the supervisor in §8C.**
- **The register consequence (this round's whole point).** The seam makes **previously-skipped case-(ii) instances executable**: §5.2's `P-IM-26` and `P-IM-29` now **quantify over a seam-supplied floor** (§5.2, §5.4), so the RED stage's `U4_SKIPPED_FLOOR_STATE` skips for those instances become **unnecessary** — the constant, the skip lines and the two Gaps notes in `tests/props_u4.rs` / `tests/u4_cursor_paged_reads_conformance.rs` are the **TestWriter's** same-unit edit, and **no cap moves** (§5.3; the register's shape, ids, kinds, `strat:` ids and caps are unchanged).

**`JournalEntry` extension (E2).** U4 extends `JournalEntry` (`src/store/mod.rs:944-953`) with the
wire-visible **`kind`** and the affected **ids**. Pinned shape (spelling is the Implementer's):

```
kind: &'static str          // the SAME literal the append site already passes as `op` — NOT a second vocabulary
wiki_id: Option<WikiId>     // null when the entry is not wiki-scoped (see §3.8's reachability note)
node_ids: Vec<NodeId>
edge_ids: Vec<EdgeIdRef>    // the structural edge identity — §3.7
```

**What U4 does NOT add:** no new `append_journal` call site is required by this contract, and **the closed
`kind` set is exactly the 20 tokens appended today** (§3.6). A **new** call site extends the wire-visible set
and **this file** in the same unit (F2 §4.7's rename/extension binding).

### 2.2 The paged wiki-scoped reads (E3, E4)

**The two route rows, in `p2` §5.2's amendment form `(verb, path, handler, response kind)`** — the form
`p2:841` requires a new route to enumerate **one row per new route**, in the same unit:

| verb | path | handler | response kind |
| --- | --- | --- | --- |
| `GET` | `/wikis/:id/nodes` | `list_wiki_nodes` | `NodeList` (JSON, `application/json`) |
| `GET` | `/wikis/:id/edges` | `list_wiki_edges` | `EdgeList` (JSON, `application/json`) |

**There is NO store-side paged-read accessor — the routes are the only surface (G2, pinned; **U4 RED-STAGE AMENDMENT, 2026-09-22**).** This is the explicit answer §0.3's *"U4's new read routes + their store accessor"* clause left open. **The pinned decision: no new `Store` method is added for the paged reads and none is named here.** The three U4 routes are declared, dispatched and driven **entirely** in the `[[bin]]`'s handler layer (`src/bin/gnosis_server.rs`; `route_bijection()` is the lib's table, `src/server.rs:71-94`), where the sharded store's own reads are already visible, so a **lib-visible** paged accessor would be a **new public read surface no route needs** — the same reason U5's boot index build kept its **body** in `src/store/` and re-exported only its **name** (`src/lib.rs:119-124`, the F11 lib-seam precedent). **Consequences, stated so the register cannot be read as missing an observable:** (a) the paged states of §6.2 are asserted **through the two route rows** and their page JSON, never by calling an invented lib symbol; (b) **no row of §5.2 gains a `Store::`-shaped observable** for paging (`P-IM-27`/`P-IM-28` stay route-observable, exactly as the RED stage authored them); (c) the **only** lib-visible items U4 adds to the store are §2.1's three accessors (the cursor, the floor, the tail) **plus §2.1's floor-seam pair, which exists for the test's sake and is called by no route** (§2.1's negative rule). **`list_documents`** stays the precedent for the *page shape*, **not** for a store-side paged accessor's existence.

**Both are added to `route_bijection()` (`src/server.rs:71-94`) AND the live axum `router()`
(`src/bin/gnosis_server.rs:739-757`) in the same unit, consistently** (`p2` §5.2's amendment rule (b)); the
table grows **14 ⇒ 17** and the count assertions are re-derived **in that unit** (§7). ***(U4 REMAND ROUND 1,
2026-09-22 — MUST-FIX 1: the pre-remand figure was the self-inconsistent **"14 ⇒ 16"**, kept here verbatim as
its dated record. The landed count is **`14 + 3 = 17`** — the two paged route rows above **plus** the
`GET /changes` row of §2.3 — and §4.3 sites 1–4 are re-worded to it. The contract's own rule applies
("print the landed number, not a remembered figure").)***

**Request.** Params are **path + query string** (no body): `:id` is the `wikiId`; the query string carries
`page` (optional `u64`), `page_size` (optional `u64`) and `cursor` (optional string, the **resume token** —
§3.5). **Wire treatment of a wrongly-typed or unknown query param** is the pin `p2:4411` already owes U4:
an unknown param is **ignored** (⇒ that value's default), never a 400.

**Page shape (the `DocumentList` discipline, mirrored exactly).** Field names are `snake_case` (the frozen
serde convention, `p1a-document-crud-wire.md:254`), and the four bounds/pagination fields are the **same
four** `DocumentList` carries (`items`, `total`, `page`, `page_size`, `src/store/mod.rs:928-935`):

```json
{"items":[…],"total":<u64>,"page":<u64>,"page_size":<u64>,"cursor":"<watermark>:<page>","watermark":"<decimal seq>"}
```

- `items` — the page's **`Node`** bodies (`src/store/mod.rs:147-159`) on the nodes route and **`Edge`**
  bodies (`:161-176`) on the edges route, in a **deterministic order** (§3.3); the item type is **not**
  re-cased and **not** wrapped in an `Envelope` (the paged reads are **plain JSON**, like `GET /engine/status`
  — they are not SSE and carry no `result`/`error` discriminator).
- `total` — the count **of the same snapshot the page was composed over** (`T(w)`, §3.3), i.e. the total
  **of the retained window's wiki-scoped set at that watermark**; a consumer can therefore tell whether it
  has paged to the end.
- `page` / `page_size` — the **effective** values (defaults resolved: `page = 1`, `page_size = 20`, mirroring
  `listDocuments`), each echoed so a consumer never guesses what the engine applied.
- `cursor` — the **resume token** to send as the next request's `cursor` (§3.5).
- `watermark` — the **per-page coherence watermark** (E4), the decimal `seq` the page was composed over
  (§3.3).

**The resume-position encoding (pinned).** The page response's `cursor` is
**`"<watermark>:<next_page>"`** — the decimal watermark, a **single ASCII colon `":"`** (the only separator;
it appears **nowhere** else in the encoding), and the **decimal, 1-based page number the consumer should
request next** (`page + 1` when the page is full-or-partial-and-not-last; the token is **still** returned on
the last page, where the consumer's walk simply stops because `page * page_size >= total`). **This is a page
position, never a snapshot selector**: it is **not** an as-of-N cursor, and the engine resolves it against
**the current store**, exactly as `p2:1697-1730` requires.

### 2.3 The `GET /changes` route row (E1, E7)

| verb | path | handler | response kind |
| --- | --- | --- | --- |
| `GET` | `/changes` | `changes_feed` | SSE (`text/event-stream`), event family `cursor`/`change` |

- **No request body, no required query params, no READY gate** (`p2:1549-1551`): the cursor is a property of
  the store's journal, so a **cold-start** consumer can always learn it. The feed is **not** a retrieval call
  and **MUST NOT** return `EngineUnavailable`.
- **Media type is the SSE one** — `Content-Type: text/event-stream`, **exactly**, no `charset`
  (F2 §4.4's F-2 pin, `engine-wire-contract.md:402-411`) — including for its **pre-stream refusal** (§3.9).
- **No `id:`/`retry:` fields, no multi-chunk/continuation lines, LF endings, terminal blank line** — F2 §4.4
  reused verbatim. The `event:` label **MUST equal** the data JSON's `"type"`.
- **The event-type family is a NEW family**: `decode_event` (a `RagChunk` decoder) **MUST reject** a
  `cursor`/`change` frame as `DecodeError::UnknownType` (reachable today via `decode_chunk_payload`'s
  catch-all, `src/wire/decode.rs:114`), and `done` **never terminates** this feed. U4's own
  `decode_change_event` owns the change family's round-trip (**§3.6**).
- **The `error` frame** (F2 §4.2's data shape) remains **available for a post-head stream failure**; with
  the one exception of §3.9's refusal, **none is reachable on the subscribe path** (no fallible store
  operation is performed, and there is **no READY gate**).
- **`decode_change_event` signature** (pinned shape): `pub fn decode_change_event(frame: &str) ->
  Result<ChangeEvent, DecodeError>` where `ChangeEvent` has a **closed** two-variant family —
  `Cursor { cursor: String }` | `Change { cursor: String, wiki_id: Option<String>, kind: String,
  node_ids: Vec<String>, edge_ids: Vec<String>, timestamp: String }`. It **never** accepts a
  `result`/`done`/`error` frame (⇒ `UnknownType`/`EventTypeMismatch`, the F2 §8 family rules), and the
  label/type equality is enforced (`EventTypeMismatch`).
- **`decode_change_event`'s MODULE PATH is pinned: `gnosis::wire::sse` — i.e. `src/wire/sse.rs` (G3,
  pinned; **U4 RED-STAGE AMENDMENT, 2026-09-22**).** One-line reason: **`src/wire/sse.rs` is the module that
  already owns the F2 §4.4/§4.7 single-event SSE frame codec** (`encode_event`/`decode_event`, `SseEventType`),
  so the change family is the **same frame codec's second family** and belongs beside it — a new module would
  split one codec's framing rules across two files. **The implementable consequence, stated precisely because
  neither symbol exists there today**: the Implementer declares `ChangeEvent` and
  `pub fn decode_change_event` **in `src/wire/sse.rs`** (beside `decode_event`, `src/wire/sse.rs:45`), and the
  **pinned import path a TestWriter may use is `gnosis::wire::sse::{decode_change_event, ChangeEvent}`** — the
  RED stage's import (`tests/u4_cursor_paged_reads_conformance.rs:159`). **Whether the crate root
  *additionally* re-exports the pair (`gnosis::wire::decode_change_event`) is the Implementer's choice and is
  NOT asserted by this file**; the module is already re-exported at `src/lib.rs:35`, so the pinned path resolves
  either way.

**`ChangeEvent`'s Rust field names vs the WIRE KEYS (pinned — the two DIFFER, and the wire keys are the
binding ones; ADDED by U4 REMAND ROUND 1, 2026-09-22, SHOULD-FIX 5).** **`ChangeEvent`'s Rust field names are
the Implementer's** (the names in the signature above are the **shape**, per this section's naming
discipline, §2's preamble); the **wire keys** are **`wikiId`/`nodeIds`/`edgeIds`** — camelCase, exactly as
§3.6's frame table, **F2 §4.7**'s field table (`engine-wire-contract.md` §4.7) and the **P1a camelCase wire
convention** pin them. **A TestWriter must therefore NOT read the struct's snake_case field names as the wire
keys**: `decode_change_event`'s **input** is the F2 frame text whose keys are the camelCase set, and
`decode(encode(x)) == x` (§3.6) is asserted over that **wire** key set — the Rust spelling of the decoded
struct's fields is free, the wire key set is **EXACT and camelCase** (`{type, cursor, wikiId, kind, nodeIds,
edgeIds, timestamp}`, §3.6). **The choice made here: the wire keys stay camelCase and are the pinned name;
the Rust field names are explicitly the Implementer's** (renaming a Rust field never amends this file; the
wire keys may be changed **only** by an F2 §4.7 amendment unit in the same pass).

---

## 3. Semantics (the parts U4 must pin, one clause each)

### 3.1 The cursor's value, step and restart stability — and nothing more

1. **Value:** the decimal rendering of the committed journal `seq` (§2.1); `"0"` on a fresh store; `+1` per
   committed journal entry.
2. **Step-1 scope:** **within the retained window `(floor, head]`** — F2 §4.6's monotonicity clause and
   §4.7's staleness item 3, per D-D1 CLOSURE ROUND 11. Across a recovery the pinned case is a **REPEAT,
   never a gap** (D-D1 §2.15 clause 4): the `+1` step is a property **inside** a retained range, **not** a
   cross-recovery guarantee, so **`"== +1 exactly"` is never the cross-restart rule**.
3. **Restart stability:** re-opening the same store path yields the **same** cursor value (never a reset to
   `"0"`). On the **in-memory** store the bin builds there is no restart to observe
   (`GNOSIS_SERVER_STORE_PATH` does not exist in `src/`), so on this surface the property is stated and
   **unobservable today** — its lib-level home is D-D1's `P-SM-9` and its live home is the battery's `R-L7`.
4. **Opaque, in F2's precise sense:** **not** a revision, **not** point-in-time, **not** a coherence/validation
   token, **not** a timestamp. The sanctioned consumer operations remain **(a) equality** and **(b) gap
   detection**, widened from `"within one process"` to **`"within the retained window"`**. Counting entries
   with it is arithmetically possible and **confers no store coherence** (F2 §4.6's F14 rewording).
5. **Refused:** a request-side **as-of-N / point-in-time** cursor, `GET /snapshot?revision=…`,
   `stale_revision`. **Permitted and owed:** a request-side **resume token** (§3.5) — the distinction F2 §4.6
   pins (F9).

### 3.2 The three cursor cases and the engine-derivable discriminator (E5)

The outcome set is **exactly three**, in force, and it is **D-D1 §2.15 clause 3 + F2 §4.6's cases (i)–(iii)**
— **U4 changes no outcome** (§1 item 7):

| case | input | outcome | engine-derivable discriminator |
| --- | --- | --- | --- |
| **(i)** inside the window | a cursor **strictly greater than `floor`** (a cursor persisted by a **previous process** included), and `≤ head` | **COMPARABLE and DEFINED** — a valid resume position (equality ⇒ caught up; `≥` ⇒ resync) | `cursor > retention_floor()` |
| **(ii)** trimmed | a cursor **not greater than** `floor` (`cursor <= floor`) — a cursor **AT** the floor included, because the floor is the **highest discarded `seq`** and the window is `(floor, head]` | the **pinned explicit resync-required refusal** (§3.9) — **one outcome, never an option list**; never rendered `"0"`, never answered with a delta that looks valid | `cursor <= retention_floor()` |
| **(iii)** uninterpretable / foreign | non-decimal, empty, absurdly large, **another engine version's rendering**, a value **from a different store path**, or a token **this engine cannot parse at all** — **including every parseable-but-non-decimal token** (`"1:2"`, `"1.5"`, `"007"`-class leading zeros, `"-1"`, `" 1"`, a page-token-shaped string on the cursor path **that fails §3.2's page-continuation predicate** — see the `U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22` clause below: a `"<watermark>:<page>"` token whose watermark segment **matches the freshly-read watermark** and whose page segment is the pinned canonical 1-based decimal **CONTINUES the walk at that page** (§2.2, §3.3 item 3, §3.5) and is **NOT** the `first page`; a **mismatched watermark** or a **non-canonical segment** (`"007"`, `" 1"`, `"0"`, `"-1"`, `u64::MAX + 1`, a non-decimal) **is case (iii) ⇒ the `first page`**, and per §3.5 that **MUST NOT be a request failure for that reason alone** — a `page < 1` segment is therefore page 1, **not** a 400) | **tolerated but DEFINED — it yields the `first page`** (a page-token-shaped token is exempted from this outcome **only** by the dated continuation clause below) | the token **cannot be parsed** ⇒ *no floor to compare against* |
| **(iii)-clause (the THIRD discriminator clause — ADDED by U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 3)** | **a token that does not yield a decimal `seq` under §3.2's pinned parse rule** — whether it fails to parse at all (`""`, `"abc"`, `" 1"`, `"-1"`, a delimiter-bearing value) **or parses into something that is not a `u64` decimal `seq`** (a `"1:2"` page token, a `"1.5"` fraction, `"007"`-class leading zeros, a `>` `u64::MAX` digit string). **This clause is exhaustive with (i)/(ii): a token reaches (i) or (ii) iff it yields a decimal `seq` under §3.2's parse rule; EVERY other token is (iii) — no token is undecidable** | **case (iii) — the `first page`** (for a **page-token-shaped** token this is its classification **as a cursor**; the **served page** of a `"<watermark>:<page>"` token is governed by the dated continuation clause below) | `parse(token)` yields **no decimal `seq`** (§3.2's parse rule) ⇒ **case (iii)** |

**The parse rule (PINNED — the third clause's engine-derivable half; **ADDED by U4 REMAND ROUND 1,
2026-09-22, SHOULD-FIX 4**).** A token is **parseable** — i.e. it yields a decimal `seq` and reaches case (i)
or (ii) — **iff it is exactly the decimal grammar of the cursor value: `"0"`, or a canonical `u64` decimal
rendering** — **no sign** (`"-1"`, `"+1"` ⇒ unparseable), **no leading zeros** (`"007"`, `"00"`, `"01"` ⇒
unparseable; a canonical rendering never carries one), **no surrounding whitespace** (`" 1"`, `"1 "` ⇒
unparseable), **no decimal point, no separator, no exponent, no non-ASCII digit**, and **no value above
`u64::MAX`** (a `>`-`u64::MAX` digit string — §3.2's *"absurdly large"* — ⇒ unparseable, **not** a
saturation, **not** a wrap). **Anything else ⇒ no decimal `seq` ⇒ case (iii).**

- **Consequences, stated per token so no TestWriter must guess (each token has exactly ONE outcome):**
  `"7"` on a floor `f < 7` ⇒ **case (i)**; `"007"` on **any** floor ⇒ **case (iii)** (`first page`) —
  **never** case (i) as a `"7"`-equivalent, because the grammar admits no leading zeros; `" 1"` and `"-1"` ⇒
  **case (iii)** (`first page`), never a parse-then-compare, never a refusal (`"-1"` is **not** `<= floor`'s
  integer case: it never becomes a number); a `>`-`u64::MAX` digit string ⇒ **case (iii)**. So **no generated
  case yields two outcomes for one token** — the row's own negative probe
  (`P-IM-29`, §5.2) is satisfied by construction, rather than broken by `"007".parse() == Ok(7)` under a
  reader that admits leading zeros.
- **This rule is binding on** §3.2's three-case table (and its third clause above), **`P-IM-29`** (§5.2), the
  **§6.2 case-(iii) row**, and `P-IM-29`'s corpus (§5.4's *"`"007"`-style leading zeros, `"-1"`, `""`,
  `"abc"`, `"1.5"`, `" 1"`, a 30-digit value, `"1:2"`"* items — each is an **explicit case (iii)** item, and
  the *"30-digit value"* is absurdly large **in the grammar's sense**: unparseable).

**U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22 — the page-token-shaped resume token CONTINUES the walk (adjudicated reading; the superseded unconditional wording is kept verbatim below).** §3.2's case (iii) input cell used to place *"a page-token-shaped string on the cursor path"* under case (iii) **unconditionally** ⇒ the `first page`.
**The in-force reading:** on a **paged read**, where §2.2 pins the response's `cursor` as *"the **resume token** to send as the next request's `cursor`"*, a token of the pinned shape **`"<watermark>:<page>"`** (§2.2's resume-position encoding; §3.5) **CONTINUES the walk at that page** — the request is served at the token's page, i.e. *"continued at the same watermark"* (**§3.3 item 3**) — **iff BOTH hold**: (a) its **watermark segment** is the **canonical decimal rendering of the freshly-read watermark** (the watermark the page is composed over, §3.3 items 1–3); and (b) its **page segment** is the **pinned canonical 1-based decimal** per **§3.4's page predicate** (`page >= 1`; canonical `u64` decimal — no leading zeros, no sign, no whitespace, no non-ASCII digit, nothing above `u64::MAX`).
**Otherwise** — a **mismatched watermark**, or a **non-canonical segment** (`"007"`, `" 1"`, `"0"`, `"-1"`, `u64::MAX + 1`, a non-decimal) — the token **is case (iii) ⇒ the `first page`**, and per **§3.5** it **MUST NOT be a request failure for that reason alone**: a `page < 1` segment is therefore **case (iii) ⇒ page 1, NOT a 400** (the §3.4 bounds `400` belongs to the **query-param** `page`/`page_size`, never to a resume token's own segments).
**Coherence with the pure predicate, stated so no register row can be read as broken:** `classify_cursor(token, floor)` (§2.1) takes **no watermark argument**, so for a page-token-shaped token it still returns `FirstPage` — the classification **as a cursor** stays total and unchanged, and is never a failure; the **continuation predicate above is the paged route's own page-position read of the same string** (§2.2's *"This is a page position, never a snapshot selector"*), evaluated **before** the `first page` outcome is applied.
So a page-token-shaped token still has exactly **ONE** served outcome per request, decided by (a) ∧ (b) — never two.
**Superseded wording, kept verbatim as its dated record (never deleted) — U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22:** §3.2's case (iii) input cell read *"… a page-token-shaped string on the cursor path"* with the outcome cell *"**tolerated but DEFINED — it yields the `first page`**"* — i.e. **unconditionally** case (iii) ⇒ the first page. That *unconditional* half is superseded for a watermark-matching, canonical-page token, exactly as the adjudication of 2026-09-22 records; the cell now carries the qualified form above and **this clause is the single statement of the in-force rule**.

**The single carve-out (pinned, one exclusion, never folded into the refused set):** **`"0"` when
`floor == 0` is ANSWERED** — a fresh, never-synced store's cursor; refusing it would make a first sync
impossible (D-D1 §2.15 clause 3's first bullet; `V-11`; `F-11`'s exclusion). `"0"` on a store whose floor is
`f > 0` is **case (ii)** and is **refused** (it names a discarded `seq`).

**The discriminator is engine-derivable state, and this is the clause the critique (i) demanded:** the
engine compares a **parsed** token against `retention_floor()` — **never** against a guess, never against
the consumer's intent, and it **never** maps an unplaceable token to the refusal. **The parse rule above is
the predicate's only input on the token side** (U4 REMAND ROUND 1, 2026-09-22, SHOULD-FIX 4): a token that
yields **no decimal `seq`** is case **(iii)** **whatever else it is** — so the classification is **total**
(§5.2's `P-IM-29`), and a token is never split between two outcomes. **The `first page` outcome
belongs to case (iii) only** — a merely **stale/too-old** cursor is case **(ii)**, not (iii)
(F2 §4.6, `:700-705`; `p2:1715-1716`).

### 3.3 The page-walk guarantee (E4) — the watermark, and the residual this file PRICES

**Pinned (the honest substitute for the refused point-in-time read):**

1. **Every page response carries a per-page coherence watermark `w`** = the store's committed journal
   `seq` (`epoch()`) **read once, at the page's composition**, and `total` is the count **of that same
   snapshot `T(w)`**.
2. **`w` is per page, not per walk.** There is **no** point-in-time read and **no** global lock
   (`SHARDED-RWLOCK-STORE`; `decisions.md:101`, `:102`), so **two pages of one walk may carry different
   watermarks**.
3. **The walk's cross-page guarantee is BEST-EFFORT and is PINNED AS SUCH, with its residual named in
   terms** — never silently implied by a complete-looking `total`:
   - **what IS guaranteed:** each page is **internally coherent** (its `items` all come from `T(w)`), its
     `total` is `|T(w)|` for **that** snapshot, `page`/`page_size` are the effective values,
     `0 ≤ len(items) ≤ page_size`, and a page whose index is beyond the end returns an **empty `items`
     with the correct `total`** (never an error);
   - **what is NOT guaranteed:** that a multi-page walk is a snapshot. A commit between two pages makes the
     walk **torn**, and the honest statement of that is: *"`page_size` 100 + a missed frame ⇒ the consumer
     re-reads `ceil(N/100)` requests per missed interval, and a walk that spans a commit is a mixed view"*
     (the gate record's residual 3);
   - **the consumer-detectable signal (pinned so the torn case is not silent):** the engine returns the
     watermark **on every page**, and a page whose **requested** resume token's watermark differs from the
     **served** watermark is a page the engine composed over a **different** snapshot — i.e. **a page that
     does not continue the walk it was asked to continue**, with one pinned consequence: the response for
     such a request is **the first page of the token's target snapshot** (`page = 1`), with
     `watermark == cursor`'s watermark iff the store has not moved (and the **new** watermark otherwise).
     **A walk is therefore never silently mixed — it is either continued at the same watermark or restarted
     at a fresh one, and the field that says which is printed on every response.**
4. **`total` is never a promise across pages.** It is a promise **about one snapshot**; the guarantee that a
   walk of one quiescent store is **lossless and exhaustive** (each entity exactly once, no omission, no
   duplicate) is a **conditional** one — it holds **only when the store is quiescent between pages**, and its
   landed precedent is the same conditional claim `listDocuments` carries
   (`docs/specs/4-1-store-property-register.md:50`, `:65`).
5. **Deterministic order (the precondition of any no-duplicate claim):** within the retained window's
   wiki-scoped set, the page order is **deterministic and stable for a quiescent store** — an
   **insertion-stable** order over the wiki's node/edge set (the store's own enumeration order for a
   quiescent store; the exact comparator is the unit's, but it **MUST be stable across two reads of an
   unchanged store**), so `page 2` never repeats `page 1`'s entity while the walk's watermark holds.

**The residual, priced (residual 2 of the gate record).** The torn page walk is an **accepted, stated,
priced** property: one `docs/pending.md` row with the trigger *"a consumer reports a silently mixed read"*,
whose consequence is that **E4's watermark must then be revisited** — a per-page watermark is honest but
weak. **This file pins the weakness; it does not hide it.** *A torn walk is never a silent `200` with a
complete-looking `total`.*

### 3.4 Page bounds (E3)

- **`page_size` cap 100, `page >= 1`:** `page_size` outside `1..=100` or `page < 1` ⇒
  **`StoreError::ValidationError("page must be >= 1 and page_size must be in 1..=100")`** ⇒ **400
  `validation_error`** — the **same** outcome and the **same** message the CRUD `listDocuments` route
  already renders (`p2:1687-1691`; `src/store/mod.rs:2733-2735`, `:3628-3630`).
- **Over-cap is a fail-state, never a silent truncation**: returning the first 100 rows for a `page_size` of
  1000 — or an unbounded response — is a **contract violation** ("shipping U4 without caps is a **defect, not
  a residual**", `gnosis-gr-inbound-review.md:333`).
- **Defaults:** `page` absent ⇒ `1`; `page_size` absent ⇒ `20`; both are echoed in the response.
- **Bounds metadata is mandatory** on every page (§2.2) — that is what lets a consumer tell whether it
  paged to the end.
- **An unknown wiki is not a new outcome:** `WikiNotFound` ⇒ **404 `wiki_not_found`** (FS-2), the existing
  §11 row; a valid wiki with no nodes/edges ⇒ **200** with `items: []`, `total: 0`.

### 3.5 The cursor/resume-token encodings (E1, E4)

| encoding | where | value | discipline |
| --- | --- | --- | --- |
| **the cursor value** | `Store::change_cursor()`; the cursor-first frame's `cursor`; the `cursor` field of **every** change frame; the `watermark` of a page | the **decimal rendering of the committed journal `seq`**, as a JSON **string** | the **only** cursor type on the wire — F2 §4.6's "no second cursor type" |
| **the cursor-first frame** | `GET /changes`, **frame 1** | `{"type":"cursor","cursor":"<opaque>"}` | emitted on **every** connection, **cold start included**, **before any change frame**; authoritative for what the current process is serving |
| **the page/resume position** | a page response's `cursor`; a paged read's request-side `cursor` | **`"<watermark>:<page>"`** — decimal watermark, one `":"`, decimal 1-based page (**§2.2**) | a **resume token**, **never** a snapshot selector; **never** an as-of-N cursor; **a token whose watermark segment matches the freshly-read watermark and whose page segment is the pinned canonical 1-based decimal CONTINUES the walk at that page** (§2.2's resume-position encoding; §3.2's **U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22** clause; §3.3 item 3); otherwise it must be **tolerated but DEFINED** when the engine cannot place it (that MUST NOT be a silent ignore-as-absent and MUST NOT be a request failure *for that reason alone* — a `page < 1` segment is case (iii) ⇒ page 1, **not** a 400) |

**Where a cursor may appear on the wire is exhaustive** (F2 §4.6): **(1)** the `GET /changes` cursor-first
frame; **(2)** the `cursor` field of **every** change frame; **(3)** **any** read payload that carries a
cursor — U4's pages, which **MUST** use this field name and this encoding. **There is no second cursor type.**

### 3.6 The change-frame fields, the `kind` closed set and `decode_change_event` (E1, E2)

**Frames (F2 §4.7's table, unchanged):**

| # | `event:` | `data:` JSON | notes |
| --- | --- | --- | --- |
| 1 | `cursor` | `{"type":"cursor","cursor":"<opaque>"}` | cursor-first, on **every** connection |
| 2..n | `change` | `{"type":"change","cursor":"<opaque>","wikiId":<string\|null>,"kind":"<token>","nodeIds":[…],"edgeIds":[…],"timestamp":"<iso8601>"}` | **exactly one frame per committed journal entry**, in **commit order**, `cursor` **strictly increasing within the retained window** |
| fail | `error` | `{"type":"error","code":"…","message":"…"}` | F2 §4.2's shape; **unreachable on the subscribe path** except §3.9's refusal |

**Field discipline:** `type` (string, non-null, equals the `event:` label); `cursor` (string, non-null);
`wikiId` (**nullable** — `null` when the entry is not wiki-scoped); `kind` (string, non-null, **closed set
below**); `nodeIds` (array of strings, possibly empty); `edgeIds` (array of strings, possibly empty — the
**identity encoding is §3.7**); `timestamp` (string, non-null, the committed entry's ISO-8601 UTC timestamp,
`iso_now()`, `src/store/mod.rs:1829`, format pinned at `:5616`).
**Field sets are EXACT**: a frame carries these **and only these** keys — no additive key, no missing key.

**The `kind` closed set = the 20 `op` literals appended today** (F2 §4.7; every one is wiki-scoped — §3.8):
`create_document`, `update_document`, `delete_document`, `publish_document`, `unpublish_document`,
`archive_document`, `create_wiki`, `add_triple`, `declare_community`, `update_community_summary`,
`set_reference_state`, `resolve_entities`, `merge_facts`, `create_fact`, `update_fact`,
`propose_candidate_fact`, `re_sync_embed`, `re_derive_community`, `propagate_fact_staleness`,
`propagate_archived_target`.

***(ER-02 W4 CLOSED-SET AMENDMENT, 2026-12-17 — `20 ⇒ 21`.)*** The fact lifecycle's retire half
appends one token, **`delete_fact`**: `POST /graph/facts/:fact_key/delete` commits the retired
`:Fact` row's removal and this `:Change` row in **one** transaction (wiki-scoped, `nodeIds` = the
retired home node, no edges, `seq` = that route's `commitToken`). The "20" above is that
sentence's own dated record; in force the set carries **21** tokens. The consumer tolerance below (an
unknown `kind` is an opaque change, never an error) makes the growth additive for an older
consumer, and `engine-wire-contract.md` §11's closed set carries the same dated amendment in the
same unit (`docs/specs/er-02-fact-lifecycle-review.md` §9.5). No other token, no frame field and no
§11 code row moves.***

- **`kind` is `JournalEntry.op`** — the **same** `&'static str` the append site passes. **No second
  vocabulary, no re-casing, no prefix.**
- **A consumer MUST tolerate an unknown `kind`** (F11): an unrecognized token does **not** invalidate the
  frame — the consumer treats it as an **opaque change** (invalidate/resync on `wikiId` + ids; it MUST NOT
  drop the frame, fail the stream, or treat the token as an error), so the engine may add a kind without
  breaking an older consumer.
- **The engine MAY rename an `op` literal ONLY through an amendment unit that updates this closed set,
  `p2` §5.6's table and U4's conformance rows in the same unit** (F11's rename binding). Today the
  vocabulary is engine-internal and **no `tests/` assertion binds the literals**, so without this rule a
  rename would silently change the consumer-visible vocabulary. **The conformance assertion over the `op`
  set is owed here** (§7).
- **`decode_change_event` round-trip (owed by U4):** for **every** well-formed frame, decode(encode(x)) == x
  element-wise; a label/type mismatch ⇒ `EventTypeMismatch`; a `result`/`done`/`error` frame ⇒
  `UnknownType`; a malformed JSON line ⇒ `InvalidJson`; **never** a panic, and **never** an `Ok` for a frame
  that violates the exact field set.

### 3.7 The `edgeIds` identity encoding (owed to U4 — F2 §4.7, `:769`)

**Authority to define it:** F2 pins the **field** (present, array of strings, possibly empty) and the store
has **no** edge-id type (an edge is identified **structurally**: `Edge {source, target, kind, state,
cross_wiki, relation_type}`, `src/store/mod.rs:161-176`); **U4 defines the identity string and its
uniqueness** (`engine-wire-contract.md:769`, `p2:1606-1612`).

**The encoding (pinned).** An edge's identity is **the canonical JSON array** of its structural terms,
rendered as a **single-line, non-pretty JSON string** — the element of the `edgeIds` array **is** that
array-encoded string, so an `edgeIds` entry is always parseable **by `serde_json`** and **never** ambiguous:

```
["<source.documentId>","<source.nodeId>","<target.documentId>","<target.nodeId>","<EdgeKind>","<relationType>"|null]
```

- **Term order is fixed**: source document id, source node id, target document id, target node id, edge
  kind, relation type.
- **Ids are the opaque inner strings** (`"opaque-string-v1"`, F2 §4.1) — `DocumentId`/`NodeId` serialized as
  their inner strings.
- **`EdgeKind` is the serde token** of the pinned enum (`Link`, `Embed`, `Crosslink`, `DocHead`,
  `NextSection`, `DocEnd`, `DocChild`, `Relation`, `Member` — `src/store/mod.rs:110-132`) — **PascalCase, the
  enum's own rendering**; it is **not** re-cased and **not** a new token set.
- **`relationType` is `null`** for every kind except `Relation` (`Edge.relation_type` is `None` for all
  others, `src/store/mod.rs:171-175`) — the **only** nullable term.
- **Length-prefix alternative REFUSED.** A colon/comma-delimited flat string
  (`"<srcDoc>:<srcNode>:…"`) is **rejected as the encoding** because an opaque id may contain the delimiter,
  making the identity ambiguous; JSON encoding removes the ambiguity **without inventing a new id type** and
  is the same codec the rest of the wire already uses.

**Uniqueness (pinned).** Two edges are **the same edge** iff their six terms are equal, and **two distinct
edges of one snapshot never yield the same identity string** — because the six terms *are* the structural
identity (the store's own edge lookup is term-based: `edges_from`/`edges_to`/`edges_by_kind`,
`src/store/mod.rs:2847-2919`). **The `state` and `cross_wiki` fields are deliberately NOT terms**
(`state` is mutable reference state, not identity; `cross_wiki` is derivable) — the identity is stable
across a reference-state transition, and **U4 must not add them** (an identity that moves when a reference
state changes is not an identity).

### 3.8 `wikiId` nullability — permitted, must not be fabricated

`wikiId` is **nullable** (F2 §4.7; `p2:1583-1588`). **Reachability (no invention):** **all 20** `op` values
appended today are wiki-scoped (a document, a wiki, or a wiki-owned fact/community/triple change), so `null`
is a **U4-time possibility the contract permits, not a live state**. **U4 MUST NOT invent a
non-wiki-scoped entry merely to exercise `null`**; if no such kind exists when U4 lands, the `null` case is
**documented-but-unreachable** and **must not be asserted as a live state** — it is a **negative/shape**
assertion (`Option`-shaped, `null`-preserving round-trip), never a generated live case.

### 3.9 The refusal's exact wire rendering (E6) — the outcome is pinned, the bytes are U4's

**The refusal is `durable-store-spec.md` §2.15 clause 3's pinned explicit resync-required outcome.** Its
**outcome** is pinned there and in F2 §4.6; **U4 owns the WIRE ENCODING ONLY** — the name/shape/status, its
placement against the cursor-first frame, and the round-trip (§1 item 7).

**Pinning (in terms), on both surfaces, using only existing machinery** (**no new `StoreError` variant, no
new §11 row, no new wire code** — E11):

| surface | status | header | body | placement / discriminator |
| --- | --- | --- | --- | --- |
| **`GET /changes`** (and each paged read) | **400** | `application/json`, **exactly** (no `charset`) | **F2 §7.1's transport body shape** — `{"code":"<c>","message":"<m>"}` — **non-envelope-wrapped** | the refusal's `code` is the **single, new, transport-level** code **`resync_required`**: **not** a `StoreError::wire_code()`, **not** a §11 row, **not** one of the five request-decode transport codes, and **absent from the §11 map** (`StoreError::from_wire("resync_required", _) == None`) |
| **a paged read** (same outcome) | **400** | as above | as above | a page request is a **plain JSON** route, so its refusal is the same `{"code","message"}` pair; **it is never the `first page`** (§3.2) |
| **the feed's refusal is PRE-HEAD** | **400** | — | — | the refusal happens **before** any frame is written, so **no SSE framing is involved at all**: the cursor-first frame's placement rule is untouched — on any connection that is **not** refused, frame 1 is **always** the `cursor` frame, and a refused connection emits **no** `cursor` frame. *(This is the placement clause E6 asks for.)* |

- **`message` is the renderer's own detail text** (the F2 §7.1 rule): the **code**, the **status**, the
  **header** and the **key set/order** (`code`, `message`) are the byte-binding pins.
- **G4 — the `message`'s status is pinned explicitly (ADDED by the U4 RED-STAGE AMENDMENT, 2026-09-22): it is
  FREE RENDERER DETAIL TEXT — not derivable from this contract, and NOT asserted verbatim.** A TestWriter
  **MUST NOT** assert the `message`'s text, its emptiness, its length or its wording; it **MAY** assert only
  that the key is **present** and its value is a **JSON string** (the body's key set/order is pinned above).
  The **pinned and asserted** half of the refusal is exactly four things: the **status** (`400`), the
  **header** (`application/json`, exactly, no `charset`), the **key set/order** (`code` then `message`, both
  present, non-envelope-wrapped), and the **`code`** (`"resync_required"`). **Nothing else about the bytes is
  pinned** — so an Implementer may change the sentence without amending this file, and a red set that pins the
  sentence is **over-specified**, not conformance.
- **The consumer-facing discriminator is the `code`**, not a prose message: `resync_required` ⇒ re-read the
  affected entities through the ordinary read routes, then resume de-dup (C2). **`"0"` on `floor == 0` is
  answered, never refused** (§3.2), so the refusal is never the first sync's outcome.
- **Refused alternatives (recorded so they cannot be re-filed as oversights):** a dedicated
  `StoreError`/§11 row for the refusal (E11); a `409`/`410`/`503` status (no such outcome exists for this
  class in the pinned map, and the request-decode family's own discipline is `400`/`422`, **never 502**); a
  **degraded** rendering (D-D1 §2.15 clause 3 REFUSES the degraded alternative **as a choice**); rendering the
  refusal as `"0"` (which would falsely mean *"you are fully caught up"*); and a `first page` substitution
  for a trimmed cursor (the silently-wrong class the fold forbids).

### 3.10 The safety bounds — stated IN FORCE, binding on a NAMED consumer (E7)

These are **engine-side safety bounds**, not omissions, and they now bind a **named consumer** (**C1–C6**):

1. **No READY gate — with its justification.** The cursor is a journal property, so a **cold-start**
   consumer can always learn the current cursor; a gate would make a **cold-start cursor unlearnable**. The
   feed therefore **MUST NOT** return `EngineUnavailable` (`p2:1549-1551`).
2. **No retained replay log** and **no `?since=<cursor>` backfill** (`p2:1662-1663`, F2 §4.7): a consumer
   that missed frames **cannot ask for them**.
3. **Frames may be lost** (slow consumer, dropped connection) — the feed is **not a durable log**
   (F2 §4.7's staleness item 4).
4. **No coalescing, no gap:** exactly one frame per committed journal entry, delivered in **commit order**,
   with `cursor` advancing by exactly `1` between consecutive change frames **within the retained window**.
   Propagation/state-annotation appends (`propagate_fact_staleness`, `propagate_archived_target`,
   `set_reference_state`) are **ordinary entries in the sequence**, exactly as the ruling states.
5. **`REPEAT`, never a gap:** a recovery that rewinds to a checkpoint **re-presents already-served `seq`
   values**, so a repeated cursor is a **REPEAT** — *"resync from here"*, **never** an error, **never** a gap
   (C3).
6. **Reconnect's obligation is the consumer's**, and the engine states it: on reconnect — or when the
   cursor-first frame is **ahead** of the last cursor the consumer saw, or a change frame **jumps by more
   than 1** — the consumer **MUST re-read** the affected state from the read routes and then resume de-dup
   from the cursor-first frame.
7. **The amplification discipline — BOUNDED, on both sides (pinned):**
   - **The engine bounds nothing ambiently:** it exposes **no** concurrency limit knob, **no** per-subscriber
     feed budget and **no** new read form; its only pinned bound is `page_size ≤ 100`.
   - **The reconnect/re-read cost is `ceil(N/100)` requests per missed interval, per consumer** (residual 3),
     and the engine's discipline toward it is: **the cap is a page-size decision, not a retention one** — a
     larger cap is a **later, separate** decision (a `page_size` amendment), never a silent relaxation.
   - **A subscriber MAY hold N concurrent feeds** (the feed is a subscription and no engine-side limit is
     pinned), and **the consumer backs off**: the engine performs **no** automatic retry, **no** push
     throttling and **no** coalescing, so the *re-read load* is the consumer's to bound. **Stated in terms,
     so neither side's silence can be read as a promise:** *the engine bounds nothing beyond
     `page_size ≤ 100`; the consumer backs off.* This residual is **priced** (one `docs/pending.md` row;
     trigger: a consumer reports resync read-load or latency).
8. **No consumer-visible store-wide revision, no point-in-time read, no `stale_revision`, no
   `/snapshot?revision=`** — refused (`decisions.md:121`, `:101`; `p2:1543-1548`). A consumer that wants
   point-in-time state **must re-read the affected entities through the ordinary read routes**.
9. **RBAC is untouched.** The async surface adds no `caller` semantics and moves no authority boundary
   (`decisions.md:119`).

### 3.11 The cursor's documented scope (unchanged, restated so the inversion cannot reopen it)

**Cache invalidation, resync and de-dup ONLY.** Explicitly **not** point-in-time, and **not** valid for
cache **validation**, **optimistic concurrency**, or **state reconstruction**. **Per-document `revision`
remains the concurrency token** (`gnosis.md` §4.1.4/FS-4; `decisions.md:121`). **A consumer MUST NOT derive
store semantics from the cursor**; its only sanctioned operations are equality and gap detection within the
retained window (§3.1 item 4).

---

## 4. Same-unit obligations (what must move together)

### 4.1 The obligation set (each is lib- or wire-observable from inside this repo)

| # | obligation | the same-unit edit |
| --- | --- | --- |
| **S1** | the cursor accessor + the journal `kind`/ids extension (§2.1) | `src/store/mod.rs` — `JournalEntry` (`:944-953`) and the new accessors; **no new `append_journal` call site** |
| **S2** | the paged read routes + their page shapes (§2.2) and the store's wiki-scoped node/edge read path | `src/server.rs` + `src/bin/gnosis_server.rs` + `src/wire/` (the `NodeList`/`EdgeList` shapes) |
| **S3** | the `GET /changes` route + `decode_change_event` (§2.3, §3.6) | `src/server.rs`, the live `router()`, `src/wire/` |
| **S4** | `route_bijection()` **AND** the live `router()` extended consistently — **14 ⇒ 17 rows** (`14 + 3`; `p2` §5.2's amendment rule (b)) | `src/server.rs:71-94`; `src/bin/gnosis_server.rs:739-757` |
| **S5** | `P-IM-3`'s conformance/property assertions extended (`p2` §11 / §9.5) | `tests/gnosis_server_conformance.rs`, `tests/props_gnosis_server.rs` |
| **S6** | **the NINE count assertions re-derived** and the verbatim-equality guard honoured (§4.3 — **five** of the nine carry the CRUD-path assert, over sites 5–9 and the guard; the superseded figures are kept as dated records: *"the SEVEN count assertions"* — U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2 — and, before that round, *"the six count assertions"*; **U4 REMAND ROUND 3, 2026-09-22, FINDING 1**) | the **nine** sites + the guard, **in this unit** |
| **S7** | the conformance assertion over the **`op` closed set** (F11's rename binding) and the `edgeIds` encoding (§3.7) | the CRUD/route conformance suite |
| **S8** | the typed §5.x register's rows executed under `cargo test` with the pinned seed | `tests/props_gnosis_server.rs` (the register's execution plan) |
| **S9** | the live battery row's park (§10) and the §3.6 recount | `docs/specs/p2-gnosis-server-live-pending-battery.md` (landed **here**) |
| **S10** | **no new `StoreError` variant, no new §11 row, no new wire code** (E11) | a **negative** obligation — the refusal is transport-level (§3.9) |
| **S11** | **the floor seam + its two companions** — `Store::retention_floor_advance`/`Store::cursor_retention` (`#[doc(hidden)] pub`), `CursorRetention`, and the pure `classify_cursor` (§2.1, G1; **ADDED by the U4 RED-STAGE AMENDMENT, 2026-09-22**) | `src/store/mod.rs` (the store-carried floor value + the two seam items) and `src/lib.rs` (the re-export, the `boot_wiring` **F11 lib-visible-seam precedent**, `src/lib.rs:119-124`); **no** `src/bin/gnosis_server.rs` call site, **no** env read, **no** route row, **no** new lock shape |
| **S12** | **the floor seam's registration in the register's two rows** — `P-IM-26`/`P-IM-29` quantify over a **seam-supplied** floor and their previously-skipped case-(ii) instances become executable (§5.2, §5.4; **ADDED by the U4 RED-STAGE AMENDMENT, 2026-09-22**) | the **two rows' observable/coverage cells only** — **no id, kind, `strat:` id, tag or cap moves** (§5.3); the TestWriter's skip removal is the same-unit `tests/` edit (§2.1's register-consequence bullet) |

### 4.2 The typed §5.x register is OWED, and the consumer half's exemption is recorded

**Owed, with no engine-side exemption.** U4 is **code-bearing in both halves** (E1–E11 are lib/wire-observable),
so `PBT-GATE-MANDATORY` (`decisions.md:110`) is engaged and **the register row is owed** —
`p2:4589-4590`'s "owed and id-less" row. **The register is authored at §5 of this file.**

**The consumer half alone takes the zero-row exemption, with its justification recorded here.** The
consumer-side obligations **C1–C6** (**§1**) have no engine-observable and no engine test row: **the engine
cannot author or test a consumer cache** (`engine-wire-contract.md:1942`, `:1968` — cross-repo and
unverifiable from this role). That is a **justified exception in the sense `PBT-GATE-MANDATORY` requires**
(a documented exception with a **named owner** — the Astrographer shell — and a **named trigger** — the
upstream asks in `docs/HANDOFF.md`), **not a waiver**. **And it is authored in NO `docs/specs/` file of this
repo: it is an upstream ask, and the shell's cache, timer, `RagStore` facade and conformance artifacts are
never this repo's artifacts.**

### 4.3 The NINE count assertions U4's route growth reddens (re-anchored from the tree — PC-3)

**U4's route growth reddens NINE landed engine count assertions.** Each is a **count** assertion over the
route/endpoint surface; **five** of them carry the CRUD-path assert inside them
(sites 5, 6, 7, 8 and 9 — **U4 REMAND ROUND 3, 2026-09-22, FINDING 1**: the superseded figures are kept as the
dated records, *"four of them … (sites 2, 5, 6 and 7)"* — U4 REMAND ROUND 2, 2026-09-22 — and, before the
first remand round, the figure read **three** and is kept as the dated record; **U4 REMAND ROUND 1,
2026-09-22, MUST-FIX 2**):

| # | site | assertion |
| --- | --- | --- |
| 1 | `tests/gnosis_server_conformance.rs:305-307` (`route_bijection_has_14_rows`) | `assert_eq!(table.len(), 14)` |
| 2 | `tests/props_gnosis_server.rs:868-876` (`p_im_3_route_bijection`) | `if table.len() != 14 { … }` — the **property** row U4 must extend |
| 3 | `tests/blind_p2_gnosis_server_greens.rs:273-280` (`s2_route_bijection_14_rows`) | `assert_eq!(table.len(), 14)` |
| 4 | `tests/blind_u5_boot_vector_index_greens.rs:1993-2000` (`u5_25_no_route_error_map_or_frozen_type_moved`) | `assert_eq!(table.len(), 14)` — U5's isolation claim, written against 14 rows |
| 5 | `tests/crud_wire_conformance.rs:394-395` (`endpoint_paths_are_bijective`) — **a CRUD-path assert inside a route-count site** | `assert_eq!(ENGINE_ENDPOINTS.len(), 11)` |
| 6 | `tests/blind_p1a_crud_wire_greens.rs:538-543` (`s8_endpoint_paths_bijective`) — **the same class** | `assert_eq!(ENGINE_ENDPOINTS.len(), 11)` |
| **7** | `tests/props_crud_wire.rs:841` (`if ENGINE_ENDPOINTS.len() != 11 {`) inside the live property row `p_sm_3_crud_endpoint_unique` (`tests/props_crud_wire.rs:836`; the **P1a executed layer**, green — `docs/decisions.md:117`, 8 rows in `tests/props_crud_wire.rs`) — **the seventh site of NINE** (ADDED by U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2; **U4 REMAND ROUND 3, 2026-09-22, FINDING 1** re-labels it as the seventh of nine rather than the census's last member, and keeps round 1's *"the seventh site"* wording as the dated record) **— the same class as site 2** (an `if … != N` **property-row** count guard, not a bare `assert_eq!`) | `if ENGINE_ENDPOINTS.len() != 11 { … }` — **re-cited, unchanged** by U4 | ***(SUPERVISOR (U4 REMAND ROUND 2), 2026-09-22 — the class is NINE sites: the seven above plus `tests/blind_p2_gnosis_server_greens.rs:310` and `tests/blind_u5_boot_vector_index_greens.rs:2021` (both `== 11` CRUD-path guards, both stay green under U4); FIVE of the nine carry the CRUD-path assert. The SEVEN above is round 2's count and no longer the class's whole census: the class in force is **NINE** sites (rows **1–9** above plus the guard), **FIVE** of which carry the CRUD-path assert (rows 5–9) — the figures this file's live cells now print everywhere (**U4 REMAND ROUND 3, 2026-09-22, FINDING 1**). The earlier SEVEN/SIX counts are kept as dated records.)*** | ***(GRANULARITY RULE (SUPERVISOR, U4 ROUND 4, 2026-09-22) — the census unit is the NAMED CITATION, not the test fn and not the assertion: the nine sites above are nine cited locations (two of them — sites 4 and 9 — are assertions inside one test fn, `u5_25_no_route_error_map_or_frozen_type_moved`), and one further `!= 11` guard of site 7's class sits INSIDE site 2 (`tests/props_gnosis_server.rs:909`, `if crud_paths.len() != 11`), so the per-test reading is EIGHT and the per-assertion reading is TEN; the citation unit is what a TestWriter edits, and the count is unaffected by which reading is stated.***)*** |
| **8** | `tests/blind_p2_gnosis_server_greens.rs:310` (`assert_eq!(crud_paths.len(), 11, "S3: exactly 11 CRUD paths")`) | same class (`== 11` CRUD-path guard), **re-cited, stays green under U4** | *(SUPERVISOR (U4 REMAND ROUND 2), 2026-09-22 — **the eighth of the NINE sites, and one of the FIVE carrying the CRUD-path assert**; **U4 REMAND ROUND 3, 2026-09-22, FINDING 1** re-derived this cell into the file's live census.)* |
| **9** | `tests/blind_u5_boot_vector_index_greens.rs:2021` (`assert_eq!(engine_paths.len(), 11, "the 11 CRUD rows are unchanged")`) | same class (`== 11` CRUD-path guard), **re-cited, stays green under U4** | *(SUPERVISOR (U4 REMAND ROUND 2), 2026-09-22 — **the ninth of the NINE sites, and the fifth carrying the CRUD-path assert**; **U4 REMAND ROUND 3, 2026-09-22, FINDING 1** re-derived this cell into the file's live census. **This site is in a BLIND file**: its re-scope is never the Implementer's unilateral act — §4.3's bullet below.)* |

**POST-LANDING RE-ANCHOR (PROOFREADER gate, 2026-09-22 — additive; the table above keeps its dated pre-U4 anchors and every figure in it is unchanged: **NINE** sites, **FIVE** carrying the CRUD-path assert, the granularity unit = the **named citation**, per-test **EIGHT**, per-assertion **TEN**).** U4's own same-unit edits moved the anchors, so the NINE sites as they stand in the tree are: **1** `tests/gnosis_server_conformance.rs:310`/`:312` (`route_bijection_has_17_rows` — **renamed** from `…_has_14_rows`; `assert_eq!(table.len(), 17)`); **2** `tests/props_gnosis_server.rs:872`/`:878` (`p_im_3_route_bijection`, `if table.len() != 17`), with the granularity rule's further `!= 11` guard at `:909`; **3** `tests/blind_p2_gnosis_server_greens.rs:274`/`:285-290` (`s2_route_bijection_17_rows`); **4** `tests/blind_u5_boot_vector_index_greens.rs:1994`/`:2008-2013` (`u5_25_no_route_error_map_or_frozen_type_moved`); **5** `tests/crud_wire_conformance.rs:395`; **6** `tests/blind_p1a_crud_wire_greens.rs:543`; **7** `tests/props_crud_wire.rs:841` (unmoved); **8** `tests/blind_p2_gnosis_server_greens.rs:320`; **9** `tests/blind_u5_boot_vector_index_greens.rs:2034`. Sites 1–4 are the superseded fixed-count asserts and now read **`17`**; sites 5–9 are the `== 11` CRUD-path guards and are **green**, exactly as the bullets below state. ***(SUPERVISOR, 2026-09-22 — the DOC-REVIEW gate's residual **R4**, disclosed here so this census cannot be read as the whole population: the **NINE** above are the **PRE-EXISTING** count assertions U4's route growth **reddened**. U4's own **three new test files add FIVE further count assertions of the same two classes** — `tests/u4_cursor_paged_reads_conformance.rs:2438` (`assert_eq!(table.len(), 17, …)`), `tests/u4_cursor_paged_reads_conformance.rs:2471` (`assert_eq!(engine_paths.len(), 11, "U4 adds no CRUD method")`), `tests/props_u4.rs:2976` (`if table.len() != 17 { … }`, inside the live row `p_im_32_feed_loss_bound_discipline`), `tests/blind_u4_cursor_paged_reads_greens.rs:1813` (`assert_eq!(rows.len(), 14 + 3, "14 + 3 = 17 — the arithmetic printed once at §7")`) and `tests/blind_u4_cursor_paged_reads_greens.rs:1818` (`assert_eq!(gnosis::wire::crud::ENGINE_ENDPOINTS.len(), 11, …)`) — so a reader counting **every** route-table/`ENGINE_ENDPOINTS` count assertion in `tests/` finds **NINE + FIVE**, all green. They are NOT census members: the nine are sites U4 had to **re-scope** (found), these five are sites U4 **introduced** (its own red set); no rule, count, guard or obligation changes because of them. The other `table.len() == 21` asserts in `tests/` are the §11-map tables — a different class, untouched by U4.***

**Plus the verbatim-equality guard — `tests/gnosis_server_conformance.rs:346-347`
(`route_bijection_crud_paths_equal_engine_endpoints`):** it asserts **verbatim equality** of the 11 CRUD
rows, which is why **growth is tolerated but a reordering is not** — U4 **MUST NOT** reorder an existing row,
and it **MUST NOT** grow `ENGINE_ENDPOINTS` (U4 adds **no CRUD method**, so sites 5–9 stay green; they
redden **only** if U4 touches `ENGINE_ENDPOINTS`).

**How each is discharged in this unit (pinned):**

- **Sites 1–4** are **count** assertions and are **superseded in this unit**: the fixed-count reading becomes
  the **landed `17`** rows — the derivation is **`14 + 3 = 17`**, where the three rows are
  `GET /changes` + `GET /wikis/:id/nodes` + `GET /wikis/:id/edges`, **all three landed by this unit** — and
  **the Implementer MUST print the landed number from the table, not a remembered figure**; the arithmetic is
  stated **once** at §7's count paragraph.
  ***(U4 REMAND ROUND 1, 2026-09-22 — MUST-FIX 1: the pre-remand wording is kept here as its dated record,
  never deleted: it read "the fixed-count reading becomes `16` rows (`14 + GET /changes + GET
  /wikis/:id/nodes + GET /wikis/:id/edges` = **17** if both paged routes and the feed are all added …",
  which printed `16` and `17` in one clause and contradicted §7's `14 + 3 = 17`. The `16` reading is WRONG
  and this file cites `17` only.)***
- **`tests/blind_u5_boot_vector_index_greens.rs:1993-2000` is a BLIND file**: its re-scope is a
  **supervisor/TestWriter edit under the blind-set convention**, **never** the Implementer's unilateral act
  (`gnosis-async-authority-review.md` IMPACT MAP, `:85`).
- **Sites 5–9** are **unchanged by U4** (re-cited only): the 11 CRUD paths are untouched. **Site 7 is the
  same class as site 2** — an engine count guard inside a live **property** row — and it is **green today**
  (`tests/props_crud_wire.rs` is the P1a executed layer; U4 does not move `ENGINE_ENDPOINTS`), so it is
  re-cited **unchanged**, exactly as sites 5, 6, 8 and 9 are (**U4 REMAND ROUND 3, 2026-09-22, FINDING 1**:
  the superseded scope clause read *"Sites 5–7 … exactly as sites 5–6 are"* and is kept as the dated record).
- **The guard** is **unchanged** and **must stay green**: no reordering (§4.3's paragraph above).

**`p2:4483`'s "three-site" claim is WRONG and is NOT this file's citation.** `p2:4483-4485` names **three**
sites (`tests/gnosis_server_conformance.rs:305`, `tests/props_gnosis_server.rs:702`,
`tests/blind_p2_gnosis_server_greens.rs:218`) as the set U4 supersedes. Measured in the tree it is **NINE**,
and **two of the three cited numbers no longer resolve to a route-count assertion at all** (`:702` is
`gen_result`'s `GetDocument` arm; `:218` is `Command::new(SERVER_BIN)`) — the citation-hygiene finding
**PC-3**, whose defect row the **supervisor** files in `docs/defects.md` (a `RBAC-DOC-DRIFT`-class
docs-layer row). **The four superseded sites (1–4) plus the five re-cited CRUD-path guards (5–9) are the
NINE-site set; a reader must cite the NINE, not the seven, not the six and not the three.** ***(U4 REMAND
ROUND 1, 2026-09-22 — MUST-FIX 2: the pre-remand census read "Measured in
the tree it is **six** … a reader must cite the six, not the three", kept as the dated record; the tree
carries **seven** engine count assertions of this class — site 7, `tests/props_crud_wire.rs:841`, was
missing. ***(U4 REMAND ROUND 3, 2026-09-22 — FINDING 1: round 1's `seven` and its "a reader must cite the NINE,
not the six and not the three" clause are the dated record of that round; the tree carries **NINE** sites, the
two round-2 additions being `tests/blind_p2_gnosis_server_greens.rs:310` and
`tests/blind_u5_boot_vector_index_greens.rs:2021` (both `== 11` CRUD-path guards, sites 8–9, re-cited and
**green** under U4). The defect row `ASYNC-AUTH-CITATION-DRIFT` (`docs/defects.md:83`) now prints **NINE** count
sites (with **five** carrying the CRUD-path assert) — corrected by the supervisor in the same pass, so the
`still prints "SIX" / must be updated to "seven"` clause inside this dated record is superseded, not
in force.)***

### 4.4 What U4 must NOT do (a same-unit negative list, so scope cannot creep)

1. **No reordering** of any existing `route_bijection()` row and **no growth** of `ENGINE_ENDPOINTS`.
2. **No new `StoreError` variant, §11 row or wire code** (§3.9; E11).
3. **No writer actor, no broadcast channel, no second journal lock shape** (§1 item 4).
4. **No `?since=` backfill, no replay log, no READY gate** (§3.10).
5. **No `edgeIds` term added or removed**: the six terms of §3.7, and **not** `state`/`cross_wiki`.
6. **No fabricated non-wiki-scoped journal entry** to exercise `wikiId: null` (§3.8).
7. **No `page_size` cap other than 100**, no unbounded response, no silent truncation (§3.4).
8. **No point-in-time read, no global lock, no store-wide revision** (§3.10 item 8).
9. **No consumer artifact** in this repo (§1 item 2, §4.2).
10. **No retirement of a superseded claim** anywhere this pass touches — dated records only (§8).
11. **No production surface for the floor seam** (**G1**; §2.1's negative rule): the seam is **not** an env var,
    **not** a route/query param, **not** a wire value, **not** a `StoreError`/§11 code, **not** a bin read form,
    and **no** `src/` call site exists for it — so **no route may set or read a floor for production** and
    **no consumer may learn its value**. It exists to make the already-pinned cases (ii)/(§3.9) reachable
    in-process and for nothing else.
12. **No store-side paged-read accessor** (**G2**; §2.2): the paged reads are **route-only**, and no new
    `Store` read method is added for them.

---

## 5. The U4 typed §5.x Property register (MANDATORY — PBT gate)

**Authority:** `PBT-GATE-MANDATORY` (`docs/decisions.md:110`); `p2:4589-4590` (the row **owed and id-less**);
`p2` §11's authoring rule (`P-<CLASS>-<N>`, `CLASS ∈ {IM, SM, TP}`, **≤ 8 rows**, invariants only, **no
`F-`/`FS-` rows**, each **TRUE of the green implementation**); the D-D1 register's column set (this file's
sixth column is the **authority** cell, which is D-D1's `Code site / contract clause` under `p2`'s name).

### 5.1 Id allocation (this unit's own block; no reuse)

**U4's ids are newly claimed here and collide with no existing id in either register:**

- `P-IM-26`, `P-IM-27`, `P-IM-28`, `P-IM-29`, `P-IM-30`, `P-IM-31`, `P-IM-32` — **seven IM rows**.

**Explicitly NOT reused:** `P-IM-16`/`P-IM-17`/`P-IM-18`/`P-IM-19`, `P-SM-8`, `P-TP-6` (U6's block, `p2`
§9.5.6) and **the D-D1 ids** `P-IM-20`…`P-IM-25`, `P-SM-9`, **`P-TP-7`** (`durable-store-spec.md` §6).
`P-IM-26`…`P-IM-32` are a **newly claimed block within this file's per-file sequence**, and the claim is
**stated with its verification** because a first pass at this register **got it wrong and the error is
recorded so it cannot recur**: `P-TP-7` **looked free** (it is not claimed in `p2`'s §11/§9.5 or §9.5.6)
and is in fact **already allocated by the D-D1 register** (`docs/specs/durable-store-spec.md` §6.2 — the
open/commit totality row, `strat:hostile-open-total`), which is the **cross-file look-alike class** this
repo's convention warns about (`p2:4529-4537`: ids are allocated from a **single per-file** sequence, so a
cross-file look-alike is legitimate **only** when the file is named — and a `P-TP-7` in *this* file would
have read as D-D1's row in any citation that named only the id). **The remedy taken: the seventh row is
`P-IM-32` (IM), no `P-TP-*` id is claimed, and no id in the `P-IM-2x`/`P-IM-3x` range is claimed by any
other file** — verified by a workspace-wide sweep for `P-IM-26`…`P-IM-32`, which finds **no** claim
(D-D1 §6.1's own id-discipline statement names `P-IM-26`/`P-IM-27`/`P-SM-10`-class candidates and records
that **none is taken**: `durable-store-spec.md:2124`).

**The allocation is 7 IM + 0 TP + 0 SM rows, and the class choice is stated so it cannot be read as an
omission:** this unit's invariants are all of **one shape** — **a total function of engine-derivable state**
(the cursor, the watermark, the page bounds, the resume-token classification, the frame fields, the feed's
bounds discipline) — and the unit adds **no new status/query-read surface** (the `P-SM-*` class's home: a
read of the cursor is a read of an **existing** counter, and the status surface is untouched, U6's). The
`P-TP-*` class's round-trip/consistency shape is **not needed as a separate id** because the round-trip it
would carry is pinned **inside** `P-IM-31` (the `decode_change_event` element-wise round-trip is that row's
observable) — a split is **allowed but not taken**, so the register's shape is **7 rows, ≤ 8** ✔. *If a
reviewer prefers the TP split, `P-TP-8` may be claimed at the next round for `P-IM-31`'s round-trip half
(the id is unclaimed); it is **not** claimed now, and **no claim is left dangling**.*

**`strat:` ids are new and unique** (the file's `strat:` namespace, checked against the authored strategies
of `p2` §11/§9.5 and D-D1 §6).

**Tags (the seed convention, `p2` §9.5.3's unit-discriminated form).** One tag per row, injectively derived
from the id's ASCII as a `u64` under the landed rule (≤ 6-byte names zero-extended on the left; a 7-byte name
written as an 8-byte pattern whose final byte repeats the name's final byte — the rule `p2` §9.5.6's
REMAND-1 fixed): `U4PIM26`…`U4PIM32` — **7 tags, 7 rows, one stream each**, mixed through
`row_seed(tag) = splitmix64(SEED ^ tag)` with the file's master seed. *(The Implementer/TestWriter lands the
seven `u64` constants in the execution plan in the same unit; the derivation rule above is what makes them
derivable, exactly as `p2` §9.5.6 required of U6.)*

### 5.2 The register

| Property-id | Class | Invariant | `strat:` id | Observable-as-property | Authority (code site / contract clause) | Cap |
|---|---|---|---|---|---|---|
| `P-IM-26` | IM | **The cursor is a pure, step-1, restart-stable rendering of the committed journal `seq` INSIDE the retained window `(floor, head]`, and it is never a second counter.** For **any** generated store state and commit sequence: `change_cursor()` is the decimal rendering of the committed `seq`; it is `"0"` on a fresh store; it advances by **exactly `+1`** per committed journal entry **within the retained range**; it **never decreases** within that range; re-deriving it from the same store state yields the **same** value (no clock, no process identity, no hidden generation counter); and it returns the **same value** `epoch()` reports at the same instant (the distinction is naming/documentation/scope, **not** a second counter) | `strat:cursor-retained-window` | ∀ generated state/commit sequence `S`: `let c0 = s.change_cursor();` `commit(k entries)` ⇒ `s.change_cursor() == (c0.parse::<u64>()? + k).to_string()` **while** `c0.parse()? > s.retention_floor()`, and `s.change_cursor() == s.epoch().to_string()` **and** `== s.journal_len().to_string()` on a store whose floor is `0`; `c0` repeats exactly on a re-read; a fresh store ⇒ `"0"`; **negative probe:** no generated path yields a cursor whose parse-and-compare reports a **decrease** without a recovery, and none yields `"0"` on a **non-empty** store. **Seam-supplied floor (U4 RED-STAGE AMENDMENT, 2026-09-22 — G1): the same observable is evaluated on `let mut s = Store::new();` stores whose floor a test RAISES in-process — `let f = s.retention_floor_advance(input);` (always `f <= s.epoch()`) — so `c0.parse()? > f` is evaluated against a **supplied** floor in every generated instance, and the `+1` step / never-decrease halves are asserted **inside** the supplied window rather than only at `floor == 0`.** **Scoping (honest):** the restart half is **stated and unobservable on the in-memory store** the bin builds — its lib-level home is D-D1's `P-SM-9`, its live home is the battery's `R-L7`; this row asserts the **within-process** instance plus the invariant's shape. **The floor half is now EXECUTABLE (U4 RED-STAGE AMENDMENT, 2026-09-22 — G1):** the row's generated states **quantify over a SEAM-SUPPLIED floor** — `let mut s = Store::new();` … `let f = s.retention_floor_advance(f_input);` **with `f <= s.epoch()` guaranteed by the seam's own `min(·, head)` clamp** — so `floor > 0` instances are live cases: the `+1`-step assertion is evaluated **only while `c0.parse()? > f`** (the retained window `(f, head]`), a **`floor == 0`** instance still asserts `change_cursor() == epoch().to_string() == journal_len().to_string()`, and a **seam-advanced** instance asserts **only** `change_cursor() == epoch().to_string()` — **never** the `journal_len()` equality, which is stated for a `floor == 0` store only (the seam advances the floor without trimming, so that equality would be vacuous there and is deliberately **not** asserted). *(Superseded record, kept: before this amendment the row's `floor > 0` half was skipped by the RED stage's `U4_SKIPPED_FLOOR_STATE` because no §2 signature supplied a floor.)* | `src/store/mod.rs:1816` (`epoch`), `:1821` (`journal_len`), `:1568`/`:1699` (the in-memory `MutationJournal`), `:1828-1839` (the append site, `seq` per entry), `:944-953` (`JournalEntry.seq`); **F2 §4.6** (monotonicity, the retained window, the `+1` step); D-D1 §2.15 clauses 1a/2/4; `durable-store-spec.md:1315` (`retention_floor`) | **60** |
| `P-IM-27` | IM | **A page is internally coherent over ONE watermark, and the walk's cross-page behaviour is the PINNED BEST-EFFORT form — never a silent mixed view.** For **any** paged read: the response carries a **defined** `watermark` (the committed `seq` read once at composition) and a `total` that is the count **of that same snapshot**; every returned item belongs to that snapshot; `0 ≤ len(items) ≤ page_size`; a page index beyond the end returns **empty `items` with the correct `total`** (never an error); and a request carrying a resume token whose watermark differs from the freshly-read watermark is **served as the first page of the fresh snapshot** (`page == 1`) — i.e. the walk is **either continued at the same watermark or restarted at a fresh one, and the engine says which on every response**. The **cross-page** claim is conditional: over a **quiescent** store a full walk is lossless and exhaustive (each entity exactly once, no omission, no duplicate) | `strat:page-composition-coherence` | ∀ generated wiki corpus and page params: `r.watermark` parses; `r.total == |T(r.watermark)|` for the wiki-scoped set; every `r.items[i]` ∈ `T(r.watermark)`; `r.items.len() <= r.page_size`; `page > last` ⇒ `items == [] && total` unchanged; **quiescent walk:** folding `items` over `page = 1..` at fixed `page_size` yields each entity exactly once and the union equals the wiki-scoped set; **mutation-interleaved walk (the pinned weak half):** committing between two pages ⇒ no response ever **mixes two watermarks inside one page**, and the page following the commit is either **continued** (same watermark) or **the first page of the fresh snapshot** — never a `page 2` claim about a fresh snapshot; **negative probe:** no generated path returns a page whose `total` disagrees with its own `watermark`'s snapshot | `p2` §5.7 (`:1692-1696`); `engine-wire-contract.md:697-699` (a resume position must be *defined*); `decisions.md:101`/`:102` (**no** global lock, **no** point-in-time read — the reason the walk is best-effort); `src/store/mod.rs:1552` (`shards` private), `:928-935` (`DocumentList`'s four fields); the conditional precedent `docs/specs/4-1-store-property-register.md:50`, `:65` | **60** |
| `P-IM-28` | IM | **The page bounds are TOTAL and over-cap is a fail-state, never a truncation.** For **any** generated page parameters: `page_size` outside `1..=100` **or** `page < 1` ⇒ the **single** pinned error `ValidationError("page must be >= 1 and page_size must be in 1..=100")`; absent `page`/`page_size` ⇒ the pinned defaults `1`/`20` and the response echoes the **effective** values; **no** response ever carries more than `page_size` items **or** more than `100`; the response always carries `items`/`total`/`page`/`page_size` (`+ cursor`/`watermark`); an unknown wiki ⇒ `WikiNotFound` (404); a valid-but-empty wiki ⇒ `Ok` with `total == 0`, `items == []` | `strat:page-bounds-total` | ∀ generated `(page, page_size)` incl. `0`, `101`, `1000`, `u64::MAX`, `None`: over-cap/under-1 ⇒ `Err(StoreError::ValidationError(m))` with `m == "page must be >= 1 and page_size must be in 1..=100"`; in-range ⇒ `Ok(page)` with `page.page == (given || 1)`, `page.page_size == (given || 20)`, `page.items.len() <= page.page_size <= 100`, and all four bounds fields present; unknown wiki ⇒ `Err(WikiNotFound)`; empty wiki ⇒ `Ok` + `total == 0` + `items == []`; **negative probe:** no generated in-range request yields an item count above its own `page_size` (the truncation class) | `p2` §5.7 (`:1687-1696`); `src/store/mod.rs:2733-2735`, `:3628-3630` (`listDocuments`'s landed bounds + message), `:928-935`; `docs/specs/gnosis-gr-inbound-review.md:333` (over-cap = defect, not residual) | **60** |
| `P-IM-29` | IM | **The three cursor cases are total, mutually exclusive, engine-derivable, and the refusal is the PINNED explicit resync-required outcome.** For **any** resume token presented to a paged read (and, for the parse/classification half, to the cursor-placement predicate): a token **strictly greater than `floor`** ⇒ **case (i)**, a valid resume position; a token **not greater than `floor`** (`<= floor`, **at the floor included**) ⇒ **case (ii)**, the **explicit resync-required refusal** (one outcome, never an option list, never a degraded rendering, never rendered `"0"`, never answered with a valid-looking delta); a token the engine **cannot parse** (non-decimal, empty, absurdly large, a foreign/other-version rendering, a value from a **different store path**) ⇒ **case (iii)**, which **yields the first page** and is **never** the refusal. **The single carve-out:** `"0"` **when `floor == 0`** is **ANSWERED** (a fresh store's never-synced cursor), while `"0"` on a store with `floor > 0` is **case (ii)**. The classification depends on `retention_floor()` and the token's **parseability** only — never on the consumer's intent. **The floor is SEAM-SUPPLIED and this row is fully executable (U4 RED-STAGE AMENDMENT, 2026-09-22 — G1):** the `(token, floor)` pairs are generated over floors the test supplies **in-process** — `let mut s = Store::new();` … `let f = s.retention_floor_advance(f_input);` … `s.cursor_retention(token) == classify_cursor(token, f)` — so the corpus' `floor ∈ {0, 1, mid, head}` dimension is **live in every instance it names**, and the case (ii) instances (`parsed <= floor` with `floor > 0`, at the floor included) are asserted **as cases**, not skipped. **`"0"` with `floor == 0` (the carve-out ⇒ `Ahead { cursor: 0 }`) and `"0"` with `floor > 0` (case (ii) ⇒ `Refused { cursor: 0, floor }`) are the two mandatory boundary instances and both are executable under the seam.** *(Superseded record, kept: before this amendment the `floor > 0` half was skipped by the RED stage's `U4_SKIPPED_FLOOR_STATE`, and the genuine case (ii) had no live instance.)* **The parse rule is PINNED (U4 REMAND ROUND 1, 2026-09-22, SHOULD-FIX 4; §3.2): a token yields a decimal `seq` iff it is exactly the cursor value's decimal grammar — `"0"` or a canonical `u64` decimal, no sign, no leading zeros, no surrounding whitespace, no decimal point/separator/exponent, and no value above `u64::MAX`; EVERY other token yields no decimal `seq` ⇒ case (iii), so the classification is TOTAL and no token is undecidable.** | `strat:resume-token-classification` | ∀ generated `(token, floor)` pairs: `floor == 0 ∧ token == "0"` ⇒ **answered** (never refused); `parse(token).is_some() ∧ parsed > floor` ⇒ **case (i)** (a defined resume position); `parse(token).is_some() ∧ parsed <= floor` ⇒ **case (ii)** with the pinned wire rendering (§3.9) and **never** an `Ok` page; `parse(token).is_none()` ⇒ **case (iii)** ⇒ **`page == 1`** and **never** the refusal — **`parse` here is §3.2's PINNED grammar** (`"0"` or a canonical `u64` decimal: no sign, no leading zeros, no surrounding whitespace, no value above `u64::MAX`), so `"007"`, `" 1"`, `"-1"` and a `>`-`u64::MAX` digit string are **each `is_none()` ⇒ one outcome each**, and an implementation whose `"007".parse::<u64>()` yields `Ok(7)` is reading a **different** grammar (the row's negative probe holds only under the pinned one); **boundary pair, both explicit:** `parsed == floor ∧ floor > 0` ⇒ **refused**, `token == "0" ∧ floor == 0` ⇒ **answered**; **negative probes:** no generated case yields two outcomes for one token, and no case (iii) token yields the refusal | **F2 §4.6** cases (i)/(ii)/(iii) + its request-side resume-token bullet; `p2` §5.7 (`:1699-1730`); **D-D1 §2.15 clause 3** (the outcome + the one carve-out), `durable-store-spec.md:1315`; `V-11`, `F-11` | **65** |
| `P-IM-30` | IM | **The change feed's frames are ordered, step-1 within the retained window, cursor-first, and `REPEAT`-never-gap — with no gap, no coalescing and no reordering.** For **any** generated commit sequence: the **first** frame of **every** connection (**cold start included**) is the `cursor` frame; then **exactly one** `change` frame per committed journal entry, delivered in **commit order**, with the change frames' `cursor` values **strictly increasing within the retained window** and stepping by **exactly `1`** between consecutive frames of that range; **no two distinct `seq` values are coalesced into one frame**; the frame set's `cursor` values map **bijectively** onto the committed entries in the range; and across a recovery that re-presents already-served `seq` values the pinned case is a **REPEAT** (a `cursor` **not greater** than the last seen is *"resync from here"*) — **never** an error and **never** a gap | `strat:change-frame-order` | ∀ generated commit sequence of `n` entries with `floor` known: `frames[0].type == "cursor"` and `frames[0]` carries a cursor; `frames.len() == 1 + n` **within the window**; `frames[i+1].cursor.parse() == frames[i].cursor.parse() + 1` for consecutive change frames inside `(floor, head]`; change-frame cursors are **strictly increasing** in commit order; the multiset of change-frame cursors equals the committed `seq` set in the range (bijection, no coalescing); **REPEAT instance:** a re-presented `seq` ⇒ that frame's cursor is **not greater** than the previously seen one and is classified *"resync from here"*, not an error; **negative probe:** no generated path emits a `change` frame **before** the `cursor` frame, or a frame set with a hole inside the window | **F2 §4.7** (frames table, ordering contract, staleness items 3–6, the reconnect/resync rule); `p2` §5.6 items 3–6 + reconnect rule (`:1625-1673`); D-D1 §2.15 clause 4 | **65** |
| `P-IM-31` | IM | **Every change frame carries the EXACT field set with the pinned types, the `kind` token comes from the closed 20-token set (the append sites' own literals), `wikiId` is nullable and never fabricated, and the `edgeIds` identity encoding is the pinned six-term canonical JSON array — with a total `decode_change_event` round-trip.** For **any** generated committed entry: the frame's key set is **exactly** `{type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp}`; `kind` ∈ the 20 literals appended today (the **same** `&'static str` as `JournalEntry.op`, no re-casing); `wikiId` is a string or `null` and `null` is **only** permitted, never fabricated (`Option`-shaped, `null`-preserving); every `edgeIds` element parses as the canonical six-term JSON array `[srcDoc, srcNode, targetDoc, targetNode, EdgeKind, relationType|null]` and two distinct edges of one snapshot never share an identity; and `decode_change_event(encode(frame)) == frame` **element-wise** for every well-formed frame | `strat:change-frame-fields` | ∀ generated well-formed frame `f`: `f.keys() == {type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp}` (exact set, no additive/missing key); `f.kind ∈ KIND_SET` (20 literals); `f.wikiId.is_none() ∨ f.wikiId.is_some()` with the `None` case **only** asserted as shape/round-trip (**never** as a generated live case — §3.8); ∀ `e ∈ f.edgeIds`: `serde_json::from_str::<Vec<Value>>(e)` is a 6-element array whose last element is `null` for every kind except `Relation`; `edgeId(a) != edgeId(b)` for distinct edges; `decode_change_event(&encode(f)) == Ok(f)`; **negative probes:** a `result`/`done`/`error` frame ⇒ `UnknownType` (never `Ok`); a label/type mismatch ⇒ `EventTypeMismatch`; malformed JSON ⇒ `InvalidJson`; `decode_event` (the `RagChunk` decoder) rejects every `cursor`/`change` frame as `UnknownType` | **F2 §4.7**'s field table (`:760-780`) + the `kind` closed set (`:772-780`) + the `op` rename binding; F2 §4.4/§8 (framing + the family separation), `src/wire/decode.rs:114` (the reachable catch-all); `src/store/mod.rs:944-953`, `:110-132` (`EdgeKind`), `:161-176` (`Edge`'s six structural terms), `:2847-2919` (term-based edge lookup); `p2` §5.6 (`:1583-1614`) | **70** |
| `P-IM-32` | IM | **The feed's safety bounds hold as stated, and the reconnect/re-read amplification is BOUNDED on the engine side EXACTLY where the contract bounds it — nowhere else.** For **any** generated state: the feed is servable **without** a READY gate (a cold-start subscription yields the `cursor` frame on a not-READY store and **never** `EngineUnavailable`); **no** frame is produced for a replayed/backfilled request (there is no `?since=` and no replay log — such a param is **ignored**, never honoured); an over-`page_size` re-read is refused by the pinned bounds rather than silently truncated; and the engine's **only** pinned amplification bound is `page_size ≤ 100` — it exposes **no** per-subscriber feed budget, **no** concurrency limit and **no** automatic retry/throttle/coalescing, so the consumer's re-read cost is `ceil(N/100)` requests per missed interval and the consumer backs off | `strat:feed-loss-bound-discipline` | ∀ generated (store state, request): a subscription on a **not-READY** store ⇒ frame 1 is the `cursor` frame and the status is **not** 503/`engine_unavailable`; a request bearing `?since=` (or any unknown param) ⇒ the response is **unaffected** by the param (never a backfilled frame set, never a 400 for the param itself); a re-read at `page_size > 100` ⇒ the pinned `ValidationError` (never a truncated page); and **negative probes:** no generated path yields a **new** route, a **new** §11 row, a **new** `StoreError` variant or a **new** wire code for any bound/refusal/feed outcome (the transport code `resync_required` is **not** a §11 code: `StoreError::from_wire("resync_required", _) == None`); the feed's ordering/step-1 obligations are **not** asserted here (they are `P-IM-30`'s) | `p2` §5.6 (`:1549-1554` — no READY gate, *with its justification*, and no §11-mapped fail-state on the subscribe path), `:1662-1666` (no replay log, no `?since=`, the consumer's re-read); **F2 §4.7** staleness item 4 (**frames may be lost** — not a durable log) + the reconnect/resync rule; `p2` §5.7 (`:1687` — the cap); §3.10 items 1/2/3/7 of this file | **20** |

### 5.3 The cap sum, stated with its terms

`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400` ≤ **400** ✔ — **and** each row's cap is **≤ 100** ✔
(`60 ≤ 100`, `60 ≤ 100`, `60 ≤ 100`, `65 ≤ 100`, `65 ≤ 100`, `70 ≤ 100`, `20 ≤ 100`).

**The sum reproduces from its own terms:** the seven caps are `60, 60, 60, 65, 65, 70, 20`; grouping them as
`(60 × 3) + (65 × 2) + 70 + 20` gives `180 + 130 + 90 = 400`. **A cap is a MAXIMUM, not an expected count**
(the U5/U6 precedent): a row executing fewer cases than its cap is compliant, and the layer is therefore
`≤ 400`.

**The G1 re-cut moves no cap and no count (U4 RED-STAGE AMENDMENT, 2026-09-22).** The floor seam (§2.1) makes
`P-IM-26`'s and `P-IM-29`'s previously-**skipped** `floor > 0` instances **executable**, and the re-cut is
stated **inside** each row's existing cap rather than above it: the two corpora keep their dimensions and their
**executed** counts (`P-IM-26` `60`, `P-IM-29` `65`), so **no case is added** and the seven caps and their sum
are exactly as printed above — **`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`**, `(60 × 3) + (65 × 2) + 70 +
20 = 180 + 130 + 90 = 400`, each row `≤ 100` ✔. **The register's shape is therefore unchanged by this round:**
7 rows, `IM ×7 / TP ×0 / SM ×0`, the same ids (`P-IM-26`…`P-IM-32`), kinds, `strat:` ids and tags — only
`P-IM-26`'s and `P-IM-29`'s **observable/coverage cells** moved (§5.2, §5.4). **No `F-`/`FS-`/§6 row**, and **no
row of §5 is reported as executed** by this amendment (the register remains the TestWriter's to run).

**Class tally:** IM ×7 (`P-IM-26`…`P-IM-32`), TP ×0, SM ×0 = **7 rows ≤ 8** ✔.

**Per-unit, not per-binary (the §9.5.3 scope pin, reused):** U4's layer is **one unit's register = one
layer**, so its `400` is **≤ 400 on its own**; the binary's total is the **sum** of the layers and is **not
itself capped**. *Arithmetic note (stated so no reader mis-adds): the `p2`-side figures in force are the
pinned per-layer caps (`310` for §11's layer, `400` U2, `127` U3, `355` U5, `310` U6) whose p2-side total is
`400 + 127 + 355 + 310 = 1192` and whose five-unit total is `400 + 400 + 127 + 355 + 310 = 1592`
(`p2:4556`); **U4's `400` is a sixth layer and is NOT added into either printed total by this file** — the
supervisor's same-unit pass owns the ledger, and this file asserts only its own layer's sum.*

### 5.4 Generator-coverage note (per row — boundary + adversarial shapes)

- **`P-IM-26 — strat:cursor-retained-window`.** Corpus: 0, 1, 2, a boundary count, and a long commit
  sequence; boundary `floor = 0` (the in-memory store) and a **test-supplied** advance of the floor at the
  store seam (**never** an ambient env var — `p2-gnosis-server-live-pending-battery.md:204`'s rule) — **and
  that seam is now PINNED as §2.1's `Store::retention_floor_advance`/`Store::cursor_retention` + the pure
  `classify_cursor` (`#[doc(hidden)] pub`, always test-visible, never feature-gated; U4 RED-STAGE AMENDMENT,
  2026-09-22 — G1)**, so *how* a test supplies the floor is no longer a reader's guess: `let mut s =
  Store::new();` … `let f = s.retention_floor_advance(input);` gives a live `floor > 0` store in-process, and
  **the RED stage's `U4_SKIPPED_FLOOR_STATE` skip for this row's `floor > 0` instances is retired by this
  amendment (the skip line is kept only as its dated record in `tests/props_u4.rs`)**. **The re-cut is INSIDE
  the row's own cap of `60` and adds no case count:** the corpus' `floor` dimension re-points from
  *"`0` only — the rest skipped"* to *"`{0, 1, mid, head}` supplied by the seam"*, and the row's **executed**
  count is unchanged at `60` (`B_U4_IM26 == U4_EXECUTED_IM26 == 60`), so §5.3's arithmetic reproduces
  **unchanged** (`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`). *(Superseded record, kept: before this
  amendment the corpus named a test-supplied floor with **no** pinned way to supply it, which is the gap the
  RED stage reported.)*
  adversarial: a re-read between commits, and a cursor read **immediately after** the mutation critical
  section. **Do NOT** generate a durable/restart path on the in-memory bin (§5.2's scoping clause) and
  **do NOT** assert a restart claim on this surface. **Do NOT** assert the `journal_len()` equality on a
  seam-advanced store (the seam trims nothing — §5.2's amended scoping clause).
- **`P-IM-27 — strat:page-composition-coherence`.** Corpus: empty wiki, 1 entity, exactly `page_size`,
  `page_size + 1`, many; `page_size ∈ {1, 2, 20, 100}`; boundary `page == last`, `page == last + 1`; the
  **quiescent** walk and the **mutation-interleaved** walk are **two separate instances** (the second one
  asserting only the pinned weak half); adversarial: a commit **between** the watermark read and the page
  materialization, and a wiki whose set is emptied by a delete between pages. **Never** assert a
  point-in-time claim.
- **`P-IM-28 — strat:page-bounds-total`.** Corpus: `page ∈ {None, 0, 1, 2, large}`, `page_size ∈
  {None, 0, 1, 20, 100, 101, 1000, u64::MAX}`; boundary `page_size` exactly `100` and exactly `1`;
  adversarial: an empty wiki with `page = 1`, an unknown `wikiId`, an unknown query param (ignored, **not**
  a 400), and a `page` far beyond the end.
- **`P-IM-29 — strat:resume-token-classification`.** Corpus: `"0"`, `"1"`, a large **canonical** `u64` decimal
  (`=` `u64::MAX` included), `"007"`-style leading zeros, `"-1"`, `""`, `"abc"`, `"1.5"`, `" 1"`, a 30-digit
  value, `"1:2"` (a
  **page-token**-shaped string on the cursor path — parseable as **neither** case, so it is case (iii) **on the CLASSIFICATION half**; the **route** half is §3.2's dated `U4 ADVERSARIAL-GATE CLARIFICATION` (record **§8D/A15**): a *watermark-matching, canonical-page* such token **CONTINUES the walk at that page**, and only a mismatched watermark or a non-canonical segment is case (iii) ⇒ the first page), a
  token from a **different store path**; `floor ∈ {0, 1, mid, head}`; **the two boundary pairs are
  mandatory and explicit** — `parsed == floor ∧ floor > 0` ⇒ **refused**, `"0" ∧ floor == 0` ⇒ **answered**.
  Adversarial: a token exactly `head`, a token `head + 1` (the *"not yet"* value — case (i)'s comparable
  class, never a refusal), and an over-large token. **All of these are classified by §3.2's PINNED parse
  rule (U4 REMAND ROUND 1, 2026-09-22, SHOULD-FIX 4), each with exactly one outcome: `"007"`, `"-1"`, `" 1"`,
  `"1.5"`, `""`, `"abc"`, the 30-digit value and `"1:2"` all yield **no decimal `seq`** ⇒ **case (iii)**
  (`first page`); only a canonical `u64` decimal (`"0"` included) reaches case (i)/(ii), and the *"over-large
  token"* is case (iii) **because it is unparseable in the grammar's sense**, not because a saturation is
  compared.** **The corpus is exhaustive with the grammar: every generated token has one outcome — no case
  (iii) item is left to a reader that would parse `"007"` as `7`.** **The floor dimension is SEAM-SUPPLIED
  (U4 RED-STAGE AMENDMENT, 2026-09-22 — G1): `floor ∈ {0, 1, mid, head}` is supplied in-process by
  `s.retention_floor_advance(input)` on a `Store` the test owns, so BOTH mandatory boundary pairs are live —
  `parsed == floor ∧ floor > 0` ⇒ `Refused` (case (ii)), and `"0" ∧ floor == 0` ⇒ `Ahead { cursor: 0 }`
  (ANSWERED) — as is the negative control `parsed == floor + 1 ∧ floor > 0` ⇒ `Ahead` (`P-IM-29`'s
  observable, §5.2). The RED stage's `U4_SKIPPED_FLOOR_STATE` skip for the `floor > 0` half is therefore
  retired (kept only as its dated record in `tests/props_u4.rs`), and **the re-cut is INSIDE the row's own cap
  of `65`, adding no case count**: `CORPUS_IM29`'s tokens are unchanged and the row's **executed** count stays
  `65` (`B_U4_IM29 == U4_EXECUTED_IM29 == 65`), so §5.3's arithmetic reproduces unchanged
  (`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`).**
- **`P-IM-30 — strat:change-frame-order`.** Corpus: 0 entries (cursor frame only), 1, 2, a boundary count;
  a sequence containing propagation/state-annotation appends (ordinary entries); a recovery that
  **re-presents** a served `seq`; `floor = 0` and an advanced floor. Adversarial: two connections racing
  (each must still open cursor-first), and a re-read of the feed on a **not-READY** store (still cursor-first,
  never 503).
- **`P-IM-31 — strat:change-frame-fields`.** Corpus: one frame per each of the **20** `kind` literals;
  `wikiId` `Some` for all of them and `None` **as a shape/round-trip instance only**; `nodeIds`/`edgeIds`
  empty, one, many; every `EdgeKind` variant and `relationType` `None` **and** `Some` (the `Relation` case);
  ids over {empty-shaped, UUID-shaped, multi-codepoint UTF-8, a string containing `:`/`,`/`"`/backslash —
  the **delimiter-collision adversarial input that the JSON encoding must survive**}. **Do NOT** generate a
  non-wiki-scoped journal entry (§3.8).
- **`P-IM-32 — strat:feed-loss-bound-discipline`.** Corpus: a not-READY store subscription, a READY store
  subscription, a request carrying `?since=`, an unknown param, a re-read at `page_size` `100`/`101`/`1000`;
  adversarial: two concurrent feeds, a dropped-then-reconnected subscription, and a re-read loop. **Do NOT**
  assert a throttling/coalescing behaviour (the engine pins none) and **do NOT** assert the feed's ordering
  (that is `P-IM-30`'s).

---

## 6. Valid/happy + fail states per surface (the TestWriter's assertion guide)

### 6.1 `GET /changes`

| | state |
| --- | --- |
| **valid / happy** | **200** + `text/event-stream` (exactly, no `charset`); frame 1 = `{"type":"cursor","cursor":"<decimal>"}` on **every** connection (**cold start included**, and on a **not-READY** store); then exactly one `change` frame per committed journal entry, in commit order, `cursor` strictly increasing **within the retained window**, each frame carrying the **exact** field set (§3.6); the connection stays open (a subscription — `done` never terminates it) |
| **valid, cold-start special** | a subscription opened with **no** prior cursor ⇒ the cursor-first frame alone is the whole response's first frame; the consumer learns the current cursor without a READY gate and without a prior state |
| **fail-state — the refusal** | a **presented** cursor `<= floor` (`floor > 0`) ⇒ **400** + `application/json` + `{"code":"resync_required","message":"<detail>"}`, **pre-head** (no `cursor` frame, no SSE framing); the `"0"`-on-`floor == 0` cursor is **answered**, never refused. **The refusal's `message` is FREE renderer detail text — not derivable and NOT asserted verbatim (G4, §3.9); the status, the header, the key set and the `code` are pinned and asserted.** **The refusal's engine-side state is testable in-process under the floor seam (G1, §2.1):** on a store whose floor a test raised, the presented cursor's `Refused` classification is the in-process witness of this state, and **no `cursor` frame may be written for it** — the placement clause above. |
| **fail-state — post-head stream failure** | the §4.2 `error` frame remains **available** for a post-head failure; **none is reachable on the subscribe path** (no fallible store operation), and the READY-gate refusal (`EngineUnavailable`) is **explicitly not** an outcome here |
| **not a fail-state** | an unknown **`kind`** token (a consumer tolerates it — engine-side this cannot occur, since the set is closed); an uninterpretable token **is not** a feed input |

### 6.2 `GET /wikis/:id/nodes` and `GET /wikis/:id/edges`

| | state |
| --- | --- |
| **valid / happy** | **200** + `application/json`; `{"items":[…],"total":u64,"page":u64,"page_size":u64,"cursor":"<w>:<p>","watermark":"<w>"}`; `0 ≤ len(items) ≤ page_size ≤ 100`; `page`/`page_size` are the **effective** values; `total` is the count of the **same** snapshot the page was composed over; deterministic order for a quiescent store |
| **valid — empty wiki** | **200**, `items: []`, `total: 0` |
| **valid — beyond the last page** | **200**, `items: []`, correct `total` (never an error) |
| **valid — case (i) resume** | a cursor **strictly greater than `floor`** resumes from that position (equality ⇒ caught up; `≥` ⇒ resync) |
| **valid — case (iii) token** | a token that yields **no decimal `seq`** under §3.2's **pinned parse rule** — non-decimal, empty, over-large (a `>`-`u64::MAX` digit string), leading-zero (`"007"`), signed (`"-1"`), whitespace-bearing (`" 1"`), or a foreign/different-store token ⇒ **the first page** (`page == 1`), **never** the refusal and **never** a request failure *for that reason alone*; a **page-token-shaped** token reaches that case (iii) outcome **only when it fails the continuation predicate** — a `"<watermark>:<page>"` token whose watermark segment **matches the freshly-read watermark** and whose page segment is the pinned canonical 1-based decimal **CONTINUES the walk at that page** (§3.2's `U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22` clause; §3.3 item 3; §3.5; §2.2's resume-position encoding), so such a token is **neither the first page nor a failure**. **Every such token has exactly ONE outcome** (U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 3 + SHOULD-FIX 4): the classification is **total**, and a token that parses into a non-`seq` shape is **case (iii)**, not an undefined third thing |
| **fail-state — case (ii) refusal** | `cursor <= floor` (`floor > 0`) ⇒ **400** + `{"code":"resync_required","message":"<detail>"}`; **never** `"0"`, **never** a valid-looking delta, **never** a degraded rendering, **never** the first page. **This state is now REACHABLE and engine-testable in-process (U4 RED-STAGE AMENDMENT, 2026-09-22 — G1):** `let mut s = Store::new();` … `s.retention_floor_advance(c)` (with `c > 0` after commits) makes the case (ii) tokens live — the **classification** half is asserted through §2.1's `cursor_retention`/`classify_cursor` (`Refused { cursor, floor }`, in both the `cursor == floor` and `cursor < floor` forms), and the **bytes** (`400`, `application/json`, `code == "resync_required"`, `message` **free detail text** — G4, §3.9) are asserted wherever a refused cursor can be presented to the route. **The `message` MUST NOT be asserted verbatim (G4).** |
| **fail-state — bounds** | `page < 1` or `page_size` outside `1..=100` ⇒ **400** `validation_error` with the **pinned** message `"page must be >= 1 and page_size must be in 1..=100"` |
| **fail-state — unknown wiki** | `WikiNotFound` ⇒ **404** `wiki_not_found` (FS-2, the existing §11 row) |
| **fail-state — over-cap truncation (forbidden)** | a `page_size` of `1000` answered by the first 100 rows, or an unbounded response ⇒ **contract violation** ("a defect, not a residual") |
| **unknown query params** | ignored ⇒ that value's default; **never** a 400 for the param itself (the `p2:4411` pin U4 owes) |

### 6.3 The accessor + the journal extension (lib level)

| | state |
| --- | --- |
| **valid** | `change_cursor()` on a fresh store ⇒ `"0"`; after `k` commits ⇒ `"k"`; equals `epoch()`'s rendering at the same instant; repeated calls equal |
| **valid** | `retention_floor()` ⇒ `0` on every in-memory store and on a fresh durable path (`V-12 (i)`) |
| **valid** | `journal_entries_after(seq)` returns exactly the entries with `seq > seq`, ascending; empty for `seq >= head` |
| **documented-but-unreachable** | a change frame with `wikiId: null` — permitted by the contract, **not** a live state today (§3.8); asserted as shape/round-trip only |
| **not a fail-state** | an out-of-window cursor is **not** an accessor error: the accessor is total; **the refusal belongs to the route surfaces** (§3.9) |
| **valid — the floor seam (test-only, in-process; G1, U4 RED-STAGE AMENDMENT, 2026-09-22)** | `Store::retention_floor_advance(input)` ⇒ the effective floor is exactly `max(current_floor, min(input, s.epoch()))` — never below the previous floor, never above the head — and the call **returns the effective floor**; `epoch()`/`journal_len()` are unchanged by the call; a raise at or below the current floor is a **no-op**; `Store::new()`/`Store::default()` start at floor `0` (so the pre-amendment RED assertions over a floor-0 store are **unchanged**) |
| **valid — the case observable (test-only, in-process; G1)** | `s.cursor_retention(token) == classify_cursor(token, s.retention_floor())` at every token and floor: `Ahead { cursor }` for case (i) (the carve-out `"0"` at floor `0` included), `Refused { cursor, floor }` for case (ii) (`cursor == floor > 0` and `cursor < floor` included), `FirstPage` for case (iii) |
| **no fail-state in the seam** | the seam is **total**: a raise below the current floor is a no-op, an unparseable token is case (iii), and **no seam call yields an error type** — the seam adds **no** `StoreError` variant (§4.4 item 2, E11) |

### 6.4 Cross-cutting (what may NOT appear)

- **No new `StoreError` variant, no new §11 row, no new wire code** for any U4 outcome (E11): the refusal is
  transport-level (`resync_required`), and `StoreError::from_wire("resync_required", _) == None`.
- **No new `HealthReport`/`EngineSubsystems` field**, no new route beyond the three U4 adds, no
  `DefaultBodyLimit` change, no new dependency.
- **No `stale_revision`, no `/snapshot?revision=`, no `?since=`, no READY gate** on the feed.

---

## 7. The U4 same-unit count paragraph (one arithmetic, printed once)

**Pre-growth (landed, recorded):** `route_bijection()` is **14** rows (`src/server.rs:71-94`): 11 CRUD +
3 retrieval. **U4 lands three rows:** `GET /changes`, `GET /wikis/:id/nodes`, `GET /wikis/:id/edges`, so the
in-force count is **`14 + 3 = 17`** rows. **`ENGINE_ENDPOINTS` stays 11** — U4 adds no CRUD method — so sites
**5–9** of §4.3 stay green (the superseded wording read *"sites 5, 6 and 7"* — **U4 REMAND ROUND 3,
2026-09-22, FINDING 1** — and, before the first remand round, *"sites 5 and 6"*, both kept as the dated
records — **U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2**), and the **verbatim-equality guard** stays green
because **no existing row is reordered**.

**The NINE count assertions (§4.3) are edited in that same unit** (sites **1–4** superseded, sites **5–9**
plus the guard re-cited), each superseding its fixed-count reading
**in place, with a dated note** (never deleted): sites 1–4 move from `14` to the landed `17` — **the same
landed number §7's `14 + 3 = 17` derives**; sites 5–9 are
**re-cited, unchanged** (each asserts `ENGINE_ENDPOINTS.len() == 11`, so they redden only if
`ENGINE_ENDPOINTS` moves, which U4 forbids; **five of the nine carry the CRUD-path assert** — sites 5–9 —
per **U4 REMAND ROUND 3, 2026-09-22, FINDING 1**). ***(U4 REMAND ROUND 1, 2026-09-22 — MUST-FIX 1 + MUST-FIX 2:
the pre-remand wording "**The six count assertions (§4.3) are edited …**; sites 1–4 move from `14` to the
landed `17`; sites 5–6 are **re-cited, unchanged**" is kept as the dated record — the landed figures were
already `17` there while §2.2/§4.3 printed `16`; that round's census is **seven** sites, its seventh being
`tests/props_crud_wire.rs:841`, and both readings are kept as the dated record by round 3.)***

**The citation that must NOT be reused:** `p2:4483`'s **three-site** claim (wrong — the tree has **NINE**,
and two of the three cited numbers do not resolve; **PC-3**, filed by the supervisor in `docs/defects.md`).
**Cite the NINE.** (**U4 REMAND ROUND 3, 2026-09-22 — FINDING 1**: the superseded instruction read *"the tree
has **SEVEN** … Cite the SEVEN"* — U4 REMAND ROUND 2's figure — and, before that, *"cite the six"*; both are
kept as the dated record, and the NINE-site census with its **five** CRUD-path guards is what §4.3's table
rows 1–9 plus the guard enumerate.)

**The register's own arithmetic** is stated at §5.3 and reproduces from its own terms
(`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400`; `(60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400`).

---

## 8. The in-place amendments landed with this contract (each dated, none deleting a superseded claim)

Every item below is an **annotation in place** at a **live** site, each naming this file and the review
record, and each keeping the superseded wording **verbatim** as its dated record:

| # | artifact | what the note says |
| --- | --- | --- |
| **A1** | `docs/specs/engine-wire-contract.md` **§4.6** (`:583`, authority block) | the **dependency-conjunct supersession**: U4's *"code lands in U4 / still HELD"* and the *"its spec owes the refusal's exact wire rendering"* readings are annotated as the **pre-ruling** record; the **value/outcome claims stay in force**; the encoding-only split is the live reading |
| **A2** | `docs/specs/engine-wire-contract.md` **§4.6** (the request-side resume-token bullet) | the same dated cross-reference at the clause that **first states** the U4 encoding duty |
| **A3** | `docs/specs/engine-wire-contract.md` **§4.7** (`:711`, authority block) | the same cross-reference; the frames, the field table and the ordering contract are **unchanged** |
| **A4** | `docs/specs/engine-wire-contract.md` **§4.7** (the reconnect/resync rule) | the feed's numbered staleness contract is stated as **engine-side safety bounds IN FORCE** (no replay log, no `?since=`, no READY gate, frames may be lost) that now **bind a named consumer** |
| **A5** | `docs/specs/p2-gnosis-server.md` **§5.2** (the amendment rule) | the same-unit **count-assertion obligation** plus the **re-anchored nine-site citation** and the note that `p2:4483`'s three-site claim is wrong (the **nine**, not the seven, not the six and not the three; **five** of the nine carry the CRUD-path assert — **U4 REMAND ROUND 3, 2026-09-22, FINDING 1**; the superseded figures *"the seven"* — U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2 — and *"the six"* are kept as the dated record) |
| **A6** | `docs/specs/p2-gnosis-server.md` **§5.6** (authority block + route) | the same cross-reference; the **consumer** obligation is stated as the consumer's (**`SHELL-2`'s bounded cache** stays cited as an upstream obligation, never as U4's precondition), and the **no-READY-gate justification** is restated as in force |
| **A7** | `docs/specs/p2-gnosis-server.md` **§5.6** (staleness items + reconnect rule) | the **consumer-facing** obligations (resync-on-jump, REPEAT tolerance, re-read after a detected jump) are stated as the consumer's; the engine's guarantees (order + step-1 within the retained window) are unchanged |
| **A8** | `docs/specs/p2-gnosis-server.md` **§5.7** | the **per-page coherence watermark** + the **case (ii)/(iii) discriminator** + the **resume-token encoding** are pinned to this file; the bounds discipline itself is unchanged |
| **A9** | `docs/specs/p2-gnosis-server.md` **§10** (`GET /changes` row) | the route row gains the pinned refusal rendering and the U4 cross-reference; the happy-path cell is unchanged |
| **A10** | `docs/specs/p2-gnosis-server.md` **§11 register note** (`:4585-4590`) | *"only U4's row remains owed and id-less"* stays true; the note adds that U4's register is now **owed by an authorized spec pass** and that **only the consumer half** may take the `PBT-GATE-MANDATORY` **zero-row exemption** (with its recorded justification, §4.2); **and that the register is now authored at §5 of this file** |
| **A11** | `docs/specs/p2-gnosis-server.md` **§12 item 6 (the U4 obligation cell**, `:4963-4966`) | the cell's *"plus `SHELL-2`'s bounded consumer cache"* moves **out of the engine unit's scope** into the consumer-obligation row, and its **HELD** marker is annotated as **authorizable on this review** (the cross-reference to this file) |
| **A12** | `docs/specs/p2-gnosis-server.md` **§12 item 6 (the U6 note)**, `:4967` | the *"U4 is still HELD"* status word is annotated with this contract's cross-reference (the **rule** the note states — U6 touches no route/cursor — **stands**) |
| **A13** | `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6** | U4's **new row `R-L8`** + the heading/preamble/row-count recount (**4 ⇒ 5**), each superseded count kept as the dated record |
| **A14** | this file — the **U4 RED-STAGE AMENDMENT, 2026-09-22** (G1–G4): §2.1 (**the floor seam**, four new items + its block), §2.2 (**no store-side paged accessor** + the reason), §2.3 (**`decode_change_event`'s module path = `gnosis::wire::sse`**), §3.9 (**the refusal's `message` is free detail text**), §0.3, §4.1 (**S11/S12**), §4.4 (**items 11/12**), §5.2 (`P-IM-26`/`P-IM-29`), §5.3, §5.4 (both corpora), §6.1/§6.2/§6.3 (**the states**), §9 item 5, and the audit record **§8C** — plus the **reported** tracker edit of `docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6's `R-L8` park reason (see §8C; **this pass writes no tracker**) | the four gaps the TestWriter found at the RED stage are **pinned**: the floor seam exists and is test-only (§2.1), there is **no** store-side paged-read accessor (§2.2), the change-family codec's module is `gnosis::wire::sse` (§2.3), and the refusal's `message` is **not** asserted verbatim while status/header/keys/`code` are (§3.9). **No register row, cap, id, kind, `strat:` id or tag moves** (`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`); **no new `StoreError` variant, §11 row, wire code, route or env read**; **no `F-`/`FS-`/§6 row**; `docs/specs/gnosis.md` untouched |
| **A15** | this file — the **U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22**: §2.1 (**the call-site census corrected in place** — `classify_cursor(` carries the two call sites §2.1's table requires; `retention_floor_advance(` has none), §3.2 (**the page-token continuation** — the case-(iii) input/outcome cells re-qualified + the dated clause), §3.5 (**the page/resume-position row**), §6.2 (**the case-(iii) state row**), and the audit record **§8D** (with §5.4's `P-IM-29` corpus item and §8B's MUST-FIX 3 row **reported, not edited**) | the **resume token's page continuation** is in force: a `"<watermark>:<page>"` token whose watermark matches the freshly-read watermark and whose page segment is the pinned canonical 1-based decimal **continues the walk at that page**; a mismatched watermark or a non-canonical segment is **case (iii) ⇒ the first page** and **MUST NOT be a request failure for that reason alone** (a `page < 1` segment is page 1, **not** a 400). The **census** is stated accurately: **two `classify_cursor(` call sites**, `retention_floor_advance(` with **none**, and the seam unreachable from every production path, env var, route and wire value. **No register row, cap, id, kind, `strat:` id or tag moves** (`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`); **no new `StoreError` variant, §11 row, wire code or route**; `docs/specs/gnosis.md` untouched |

**Not this pass's artifacts (named so no reader assumes otherwise; the supervisor lands them in parallel):**
`docs/specs/gnosis-async-authority-review.md` (the gate record), `docs/decisions.md` (PC-1's new ACTIVE row),
`docs/HANDOFF.md` (the upstream ask), `docs/next-steps.md`, `docs/pending.md` (the three residual rows),
`docs/defects.md` (the PC-3 citation-drift row), `docs/specs/gnosis.md`, and the **five `SHELL-2`-as-precondition
supersessions inside `docs/specs/gnosis-gr-inbound-review.md`** (PC-2). **This pass writes no tracker row.**

---

## 8A. Audit record — U4 spec-gate REMAND ROUND 1 (landed 2026-09-22)

**Scope of this record.** The U4 spec gate returned **5 findings — 3 MUST-FIX, 2 SHOULD-FIX** — all of them
**inside this contract and its cross-references** (no `src/`, no `tests/`, no `Cargo.toml`, no tracker row,
`docs/specs/gnosis.md` untouched). Each finding is dispositioned below with its **landing sites**, each
superseded figure/wording is **kept in place as a dated record** (never deleted), and **no register row was
added, removed or re-capped**: the register is still **7 rows ≤ 8**, the class tally is still
**IM ×7 / TP ×0 / SM ×0**, and the cap sum still reproduces
(`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`; per-row caps all `≤ 100` — §5.3). **No new `StoreError`
variant, no new §11 row and no new wire code is introduced** by this record (E11); §1's authorization
boundary is unchanged and **U4's code remains NOT authorized** — every criterion of §5 and §10 stays **contract-only / PARKED**. ***(DOC-REVIEW gate, 2026-09-22 — the `U4's code remains NOT authorized` clause of this round-1 record is superseded in fact and is kept as the record: U4 was AUTHORIZED after this round and its code is LANDED-GREEN, and the register's rows are EXECUTED (7/7 HELD, 400 executed / 400 caps). What survives in force is the note's *form*: the §10 criteria stay contract-only / PARKED — now for the durable/live-bin half only (§10's gate-8 marker). See §0.1's gate-8 marker.)***

| # | finding | verdict | landing sites (this pass) | what is now in force |
| --- | --- | --- | --- | --- |
| **1** | **MUST-FIX — live-vs-live route count (`14 ⇒ 16` vs `14 + 3 = 17`)** | **LANDED** | §2.2 (the paged-reads table paragraph); §4.1 **S4**; §4.3's *"How each is discharged"* **sites 1–4** bullet; §7's count paragraph (already `17`, now the single printed figure the other sites agree with) | the landed count is **`14 + 3 = 17`** — `GET /changes` + `GET /wikis/:id/nodes` + `GET /wikis/:id/edges` — **everywhere**; the `16` readings are marked **SUPERSEDED (U4 REMAND ROUND 1, 2026-09-22)** in place, and §4.3 sites 1–4 are re-worded to the landed `17` (the contract's own rule: print the landed number, not a remembered figure). `ENGINE_ENDPOINTS` stays **11** |
| **2** | **MUST-FIX — the census is SEVEN sites, not six** | **LANDED** | §4.3 (heading, table **site 7**, the discharge bullets, the `p2:4483` paragraph, §7's closing paragraph); §0.2 item 9; §0.4; §0.5; **S6**; §8 row **A5**; and the cross-references — `docs/specs/gnosis-async-authority-review.md` **IMPACT MAP** (new row + the citation-hygiene paragraph) and **PC-3** (+ SEQUENCE), `docs/specs/p2-gnosis-server.md` **§5.2** (the amendment note) and **§11** (`P-IM-3`'s note) | the measured set is **SEVEN** engine count assertions: sites 1–4 (`route_bijection().len() == 14`) **plus** the `ENGINE_ENDPOINTS.len() == 11` guards at `tests/crud_wire_conformance.rs:394-395`, `tests/blind_p1a_crud_wire_greens.rs:538-543` **and `tests/props_crud_wire.rs:841`** (the seventh — `if ENGINE_ENDPOINTS.len() != 11 {` inside the live property row `p_sm_3_crud_endpoint_unique`, `:836`; the P1a executed layer, green per `docs/decisions.md:117`; **same class as site 2**), with `tests/gnosis_server_conformance.rs:346-347` as the guard. Sites 5–7 are **re-cited, unchanged**; the `defects.md` row edit is **the supervisor's** (below) |
| **3** | **MUST-FIX — underdetermined case (ii)/(iii) discriminator (a parseable-but-non-decimal token)** | **LANDED** | §3.2's three-case table (**the third discriminator clause**, a new row) + its three-case input/outcome cells; §3.2's *"discriminator is engine-derivable state"* paragraph; **`P-IM-29`** (§5.2); §5.4's `P-IM-29` corpus; §6.2's case-(iii) row | an **exhaustive** discriminator: a token reaches case **(i)/(ii)** **iff it yields a decimal `seq`**; **every other token is case (iii)** — so `"1:2"` (and every parseable-but-non-`seq` token) is **case (iii) ⇒ the `first page`**, never the refusal, and **no token is undecidable**. The single carve-out is untouched (`"0"` at `floor == 0` **ANSWERED**) |
| **4** | **SHOULD-FIX — `P-IM-29`'s parse grammar unpinned** | **LANDED** | §3.2 (**the parse rule** paragraph + its per-token consequence bullet), §3.2's closing paragraph, **`P-IM-29`** (§5.2), §5.4's corpus | the parse rule is **pinned**: *exactly the decimal grammar of the cursor value — `"0"` or a canonical `u64` decimal; no sign, no leading zeros, no surrounding whitespace, no decimal point/separator/exponent, no value above `u64::MAX`*. Consequence, stated per token: `"007"`, `" 1"`, `"-1"`, `"1.5"`, `""` and a `>`-`u64::MAX` digit string are **each case (iii), one outcome each** — `"007"` and `"7"` **never** collide, so the row's negative probe survives |
| **5** | **SHOULD-FIX — `ChangeEvent`'s field names vs the wire keys** | **LANDED** | §2.3 (a new paragraph immediately after the `decode_change_event` signature) | the choice made, stated in terms: **the Rust field names are the Implementer's; the WIRE KEYS are `wikiId`/`nodeIds`/`edgeIds`** (camelCase — §3.6, F2 §4.7, the P1a camelCase convention). A TestWriter must not read the snake_case struct fields as wire keys; the wire key set is **EXACT and camelCase** |

**What this round did NOT do (so the next round can verify completeness in one read).**

1. **No code, no test, no `Cargo.toml`** — this pass writes `docs/specs/*.md` only, and **no row of §5/§10 is
   reported as executed** (all still **contract-only / PARKED**; `R-L8` executed **ZERO** times).
2. **No tracker edit.** `docs/defects.md`, `docs/next-steps.md`, `docs/decisions.md`, `docs/pending.md` and
   `docs/HANDOFF.md` are untouched; the one **needed tracker edit** is reported below and named in §4.3, §7
   and the two cross-referenced spec files.
3. **No register/`§11`/wire change**: 7 rows, IM ×7, caps `60/60/60/65/65/70/20` summing to `400 ≤ 400`,
   `strat:` ids and tags unchanged, **no `F-`/`FS-`/§6 row**, no new `StoreError` variant, **no new §11 row**,
   **no new wire code** (the refusal's `resync_required` remains a single transport-level code absent from the
   §11 map).
4. **No re-open of the in-force rulings**: the cursor is restart-stable inside the pinned retention window;
   **`cursor <= floor` ⇒ refused/resync-required (AT the floor included)** with the single carve-out
   **`"0"` when `floor == 0` ANSWERED**; **`first page` belongs to an uninterpretable/foreign token only**;
   **U4 owns the wire encoding only, never the choice of outcome**. This round **only made the existing
   rulings derivable** (finding 3/4's exhausted discriminator) and consistent (findings 1/2/5).

**The one tracker edit the supervisor must make (this pass may not).** `docs/defects.md:83`'s row
**`ASYNC-AUTH-CITATION-DRIFT`** states *"the set is SIX count sites, not three"* and enumerates the six; it
must be re-worded to the **NINE**-site census — **four** `route_bijection().len() == 14` asserts (sites 1–4)
**plus five** `ENGINE_ENDPOINTS.len() == 11` CRUD-path guards
(`tests/crud_wire_conformance.rs:394-395`, `tests/blind_p1a_crud_wire_greens.rs:538-543`,
`tests/props_crud_wire.rs:841` — *"the SEVENTH site"* per **U4 REMAND ROUND 1, 2026-09-22, MUST-FIX 2** —,
`tests/blind_p2_gnosis_server_greens.rs:310` and `tests/blind_u5_boot_vector_index_greens.rs:2021`), with
`tests/gnosis_server_conformance.rs:346-347` as the guard — and correcting *"three of the count sites already
carry the CRUD-path assert inside them"* to **five** (sites 5–9: `tests/crud_wire_conformance.rs`,
`tests/blind_p1a_crud_wire_greens.rs`, `tests/props_crud_wire.rs`,
`tests/blind_p2_gnosis_server_greens.rs:310`, `tests/blind_u5_boot_vector_index_greens.rs:2021`). Its
**status, owner and trigger are unchanged**; only its **census wording** moves.
***(U4 REMAND ROUND 3, 2026-09-22 — FINDING 1: the two superseded tracker instructions are kept as the dated
record — the pre-remand *"must be re-worded to SIX"* and round 1's *"must be re-worded to **SEVEN**, adding
`tests/props_crud_wire.rs:841` … correcting "three …" to **four**"*. **This round's landing corrects the row
itself**: `docs/defects.md:83`'s body now matches its lead and prints the **NINE**-site census with **five**
CRUD-path asserts, so the clause *"the defect row still prints SIX and must be updated"* is superseded and in
force nowhere. Round 1's sentence *"the same `SIX ⇒ SEVEN ⇒ NINE` wording is required in
`docs/next-steps.md:784` … if the supervisor re-cites it"* is unchanged and still conditional.)***

---

## 8B. Audit record — U4 spec-gate REMAND ROUND 3 (landed 2026-09-22)

**Scope of this record.** The U4 spec gate returned **2 findings — both from the round-2 landing's
incompleteness** — and both are **inside this contract and its cross-references** (no `src/`, no `tests/`, no
`Cargo.toml`, no new tracker row; the **only** tracker cell touched is `docs/defects.md`'s
`ASYNC-AUTH-CITATION-DRIFT` row, as the round-2 record itself instructed; `docs/specs/gnosis.md` untouched).
Each finding is dispositioned below with its **landing sites**, and every superseded figure/wording is **kept
in place as a dated record** (never deleted). **No register row was added, removed or re-capped**: the register
is still **7 rows** (`P-IM-26`…`P-IM-32`), the class tally is still **IM ×7 / TP ×0 / SM ×0**, and the cap sum
still reproduces (`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`; per-row caps all `≤ 100` — §5.3). **No new
`StoreError` variant, no new §11 row and no new wire code is introduced** by this record (**E11**); §1's
authorization boundary is unchanged and **U4's code remains NOT authorized** ***(DOC-REVIEW gate, 2026-09-22 — superseded in fact, kept as the round-3 record: U4 was AUTHORIZED after this round and its code is LANDED-GREEN; the register is EXECUTED (7/7 HELD, 400 executed / 400 caps); the §10 criteria stay contract-only / PARKED only for the durable/live-bin half, and `R-L8` has still been executed ZERO times — see §0.1's and §10's gate-8 markers.)*** — every criterion of §5 and §10
stays **contract-only / PARKED**, and `R-L8` is still executed **ZERO** times. The **boundary rule** is
unchanged: **no consumer internals are bound** anywhere by this record.

| # | finding | verdict | landing sites (this pass) | what is now in force |
| --- | --- | --- | --- | --- |
| **1** | **MUST-FIX — the NINE/FIVE census existed only in supervisor notes: the live cells still printed SEVEN / SIX / FOUR** | **LANDED** | this file — §0.2 item 9; §0.4 (the in-scope clause); §0.5 (the cost clause); **S6** (§4.1); §4.3 (**heading**, preamble, the *"How each is discharged"* **sites 5–9** bullet, the `p2:4483` paragraph); §7 (all three paragraphs, *"Cite the NINE"*); §9 (the tracker-edit paragraph); §8 row **A5**. Cross-references — `docs/specs/gnosis-async-authority-review.md` (IMPACT MAP, citation hygiene, PC-3, E8, SEQUENCE); `docs/specs/p2-gnosis-server.md` **§5.2** and **§11**; `docs/defects.md:83` | the measured set is **NINE** engine count assertions = **four** `route_bijection().len() == 14` asserts (`tests/gnosis_server_conformance.rs:305-307`, `tests/props_gnosis_server.rs:868-876`, `tests/blind_p2_gnosis_server_greens.rs:273-280`, `tests/blind_u5_boot_vector_index_greens.rs:1993-2000` — sites **1–4**, superseded in this unit to the landed `17`) **plus five** `ENGINE_ENDPOINTS.len() == 11` CRUD-path guards (`tests/crud_wire_conformance.rs:394-395`, `tests/blind_p1a_crud_wire_greens.rs:538-543`, `tests/props_crud_wire.rs:841`, `tests/blind_p2_gnosis_server_greens.rs:310`, `tests/blind_u5_boot_vector_index_greens.rs:2021` — sites **5–9**, **re-cited, unchanged, green**), with `tests/gnosis_server_conformance.rs:346-347` as the verbatim-equality **guard**. **FIVE** of the nine carry the CRUD-path assert (sites 5–9). §4.3's table (rows 1–9) is the single enumeration and every live cell now agrees with it; the superseded **SEVEN** (U4 REMAND ROUND 1), **SIX** (pre-remand) and **FOUR** (the CRUD-path count of round 1) readings are kept, dated, in place |
| **2** | **MUST-FIX — `R-L4` rendered as literal text, not a table row** | **LANDED** | `docs/specs/p2-gnosis-server-live-pending-battery.md` — §3.6: a new dated round-3 clause + a **header + separator directly above the in-force `R-L4` row** (option **(b)**: its own one-row table; its bytes untouched), and the **ROW-COUNT RECONCILIATION** paragraph's first sentence | §3.6's rows all render: the main table holds **FOUR** rows (`R-L5`/`R-L6`/`R-L7`/`R-L8`) and `R-L4` holds its own **one-row table** above it — **FIVE rows total**, the count the heading and the reconciliation paragraph both state. Option **(a)** (moving `R-L4` into the main table) was **rejected and the reason is stated in place**: the row is a single physical line beyond this role's ~2000-character read cap, so moving it would have required re-typing bytes this role cannot read end-to-end. The §3.6 prose block, the §3.5 pointer rows and their dated fragment, and every dated **FOUR** record are unchanged |

**What this round did NOT do (so the next round can verify completeness in one read).**

1. **No code, no test, no `Cargo.toml`** — this pass writes `docs/specs/*.md` plus the one instructed
   `docs/defects.md` row; **no row of §5/§10 is reported as executed** (all still **contract-only / PARKED**;
   `R-L8` executed **ZERO** times).
2. **No register/`§11`/wire change**: 7 rows, IM ×7, caps `60/60/60/65/65/70/20` summing to `400 ≤ 400`,
   `strat:` ids and tags unchanged, **no `F-`/`FS-`/§6 row**, no new `StoreError` variant, **no new §11 row**,
   **no new wire code**.
3. **No re-open of the in-force rulings**: the count arithmetic (`14 ⇒ 17`), the case (ii)/(iii) discriminator,
   the refusal's pre-head placement and the cursor's documented scope are **unchanged**; this round only made
   the **census** agree with the tree it was measured from.
4. **No reach claim beyond the read.** **Cells read end-to-end (this role's ~2000-character line cap):** every
   cell of **this file** that round 3 edited; `docs/specs/gnosis-async-authority-review.md`'s IMPACT MAP rows
   and prose; `docs/specs/p2-gnosis-server.md` **§5.2**'s amendment note and **§11**'s `P-IM-3` note; and
   `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6**'s heading, clause block and recount
   paragraph.
   **Cells NOT read end-to-end (disclosed, not asserted).** **`docs/defects.md:83`'s body is a single physical
   line beyond the ~2000-character read cap**, so its tail (past roughly the middle of its census prose) was
   **not readable by this role**. What was done there, stated exactly, so a reviewer can re-verify:
   **(a)** the round-1-style replacement was made by **unique-substring replacement** on the fragments this
   role could read — the census lead, the four `== 14` sites, the CRUD-path guards, the *"two dead anchors"*
   finding, the lead's **`**Why it matters:**`** clause and the *"status, owner and trigger are unchanged"*
   clause are all present as the row's body now stands; **(b)** the body was therefore **re-derived in full**
   rather than patched in place, and **any superseded tail wording that stood past the readable prefix is not
   reproduced** (no archive copy of the pre-round-3 row exists in `archive/`); **(c)** the row keeps its
   **status (`OPEN — docs-layer`), owner and trigger**; only its **census wording** moved, exactly as the
   round-2 record required. **A reviewer with a shell may re-read the row's tail with
   `sed -n '83p' docs/defects.md | fold` — a *character-safe* fold, never `fold -w`, which splits multi-byte
   characters** (the same caveat this repo's own `archive/reviews/2026-09-22-rl4-and-p2-sameunit-wider-reads.md`
   records). **Nothing elsewhere in this file's round-3 landing depends on the unread tail**: the census it
   prints is the one measured in the tree and enumerated at §4.3's table.
   **The battery file's reach limit (round-7/8/9/10 disclose it in place).** The in-force `R-L4` row's own
   bytes are beyond this role's cap too; round 3 **did not retype, move or edit them** — it added a header +
   separator above the row and edited the recount paragraph, both of which were read end-to-end.

---

## 8C. Audit record — U4 RED-STAGE AMENDMENT (landed 2026-09-22): the four gaps the TestWriter found at RED

**Scope of this record.** ***(DOC-REVIEW gate, 2026-09-22 — reconciliations inside this dated record, kept as the record with its own figures intact: (a) the `38 missing-symbol compile errors` count below is the **RED-stage** count of this round, superseded in the unit's own sequence by the red set the TestWriter reported over `Store::{change_cursor, retention_floor, retention_floor_advance, cursor_retention, journal_entries_after}`, `gnosis::{classify_cursor, CursorRetention}`, `gnosis::wire::sse::{decode_change_event, ChangeEvent}` plus the two count-site edits (`14 ⇒ 17`) = **104 missing-symbol compile errors** (the figure `docs/next-steps.md`'s handover block and the U4 DONE row carry); both are dated records of different stages, not a contradiction; (b) `the U4 spec gate was OPEN` was true **at this round's date** and is superseded — the loop was driven to EMPTY, the unit was AUTHORIZED, and its code is **LANDED-GREEN** (see §0.1's gate-8 marker).)*** The U4 spec gate was **OPEN** and the RED stage had **landed**
(`tests/u4_cursor_paged_reads_conformance.rs`, `tests/props_u4.rs`, plus the two `14 ⇒ 17` count-site edits; the
red set is the **38 missing-symbol compile errors** for `Store::change_cursor`, `Store::retention_floor`,
`Store::journal_entries_after`, `wire::sse::{decode_change_event, ChangeEvent}`). The TestWriter's RED stage
**reported four gaps** where the contract pinned a requirement without pinning the **shape** a test must build
against — so the states could not be derived from the spec alone. **This record dispositions all four.** It is
**docs-only**: no `src/`, no `tests/`, no `Cargo.toml`, no tracker (the tracker cell this pass *needs* is
**reported**, below), `docs/specs/gnosis.md` untouched. Every superseded claim is **kept as its dated record**
(`U4 RED-STAGE AMENDMENT, 2026-09-22`) — **nothing is deleted**, and every count/expression this file printed
before this round still prints what it printed (`14 ⇒ 17`; `NINE` count sites with `FIVE` CRUD-path guards;
`60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`; `(60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400`).

| # | gap (as the RED stage reported it) | verdict | landing sites (this pass) | what is now in force |
| --- | --- | --- | --- | --- |
| **G1** | **the FLOOR SEAM was not pinned** — §9 item 5 and §5.4 required a *"test-supplied floor at the store seam (never an ambient env var)"*, but **no §2 signature** pinned how a test supplies it; on the bin's in-memory store `floor == 0` always, so **case (ii) (`cursor <= floor`, `floor > 0`) and §3.9's pre-head feed refusal were not executable** | **LANDED — the load-bearing fix** (the user's ruling: *pin the floor seam now so the trimmed-cursor case (ii) stays engine-testable*) | §2.1 (**four new items** — `Store::retention_floor_advance`, `Store::cursor_retention`, `CursorRetention`, `classify_cursor` — **plus the full seam block**: shape, visibility, gating, the negative rule, the durable-path boundary, the four in-process consequences, the residual); §0.3 (the floor row); §4.1 (**S11/S12**); §4.4 (**item 11**); §5.2 (**`P-IM-26`** and **`P-IM-29`** observables/scoping); §5.3 (the re-cut paragraph); §5.4 (**both corpora**); §6.1/§6.2/§6.3 (the states); §9 item 5 (the answer in place) | the seam's **exact shape**: a **store-carried private floor value** on `Store` (no `StoreConfig` type), read by the unchanged §2.1 `retention_floor()` accessor, plus **two `#[doc(hidden)] pub` items** — `retention_floor_advance(&self, floor: u64) -> u64` (the effective floor is `max(current_floor, min(floor, head))` — monotonic **and** clamped to the head — and the call returns it; **moves no journal entry**, `epoch()`/`journal_len()` unchanged) and `cursor_retention(&self, token: &str) -> CursorRetention` — plus the **pure** `classify_cursor(token, floor) -> CursorRetention` and the **closed three-variant** `CursorRetention { Ahead { cursor }, Refused { cursor, floor }, FirstPage }`, re-exported at the crate root (the `boot_wiring` **F11 lib-visible-seam precedent**). **Visibility/gating:** `#[doc(hidden)] pub` (**`#[cfg(test)]` is invisible to the separate `tests/` crate**), **always compiled, NOT gated behind `u4-pending-impl`** (that feature gates the two test targets only and is deleted when U4's code lands). **The negative rule:** never an env var (the read set stays **four**), never a route/param/wire value, never a `StoreError`/§11 code, never a bin read form, **no `src/` call site** — **one caller class: an in-repo test target**. **The four consequences the tests can now assert in-process (all four pinned at §2.1):** (1) `cursor == floor` with `floor > 0` ⇒ `Refused` (the pinned resync-required outcome); (2) `cursor < floor` ⇒ `Refused`; (3) `"0"` with `floor == 0` ⇒ `Ahead { cursor: 0 }` (**ANSWERED**, the carve-out); (4) the **pre-head feed refusal** is the same `Refused` engine state and **no `cursor` frame may be written** for it — with the negative control `cursor == floor + 1` ⇒ `Ahead`. **`P-IM-26`/`P-IM-29` amended** (observables/scoping/coverage only): both now **quantify over a seam-supplied floor**, their previously-**skipped** case-(ii) instances (the RED stage's `U4_SKIPPED_FLOOR_STATE`) become **executable**, the skip is kept only as a dated record, and the re-cut is **inside** each existing cap — **no row id, kind, `strat:` id, tag or cap moves** (`P-IM-26` 60, `P-IM-29` 65; `60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`). **Boundary recorded:** the **durable-path** half (a real trim advancing the floor after a boot) remains **D-D1's**, with its trigger (the durable store's code + the consumer's **O-8**) |
| **G2** | **no store-side paged-read signature was pinned** (§2.2 pinned the route rows, the page JSON and the params; the RED stage asserts the paged states through the routes only) | **LANDED — the "there is no accessor" arm was chosen, explicitly** | §2.2 (the new paragraph after the two route rows); §4.4 (**item 12**) | **There is NO store-side paged-read accessor and the routes are the only surface.** No new `Store` read method is added for paging; the three U4 routes are declared/dispatched in the `[[bin]]`'s handler layer where the sharded store's reads are already visible, so a **lib-visible** paged accessor would be a new public read surface **no route needs** (the U5 `build_boot_vector_index` precedent, `src/lib.rs:119-124`). **Consequences stated:** the §6.2 states stay **route-observable**; **no §5.2 row gains a `Store::`-shaped paging observable** (`P-IM-27`/`P-IM-28` unchanged); the only lib-visible store items U4 adds are §2.1's three accessors **plus the test-only seam pair**, which no route calls |
| **G3** | **`decode_change_event`'s module location was not pinned** (§2.3 pinned the signature only; the RED stage imported from `gnosis::wire::sse`) | **LANDED** | §2.3 (the new bullet immediately after the signature) | **The path is pinned: `gnosis::wire::sse` (`src/wire/sse.rs`)** — the module that already owns the F2 §4.4/§4.7 single-event SSE frame codec (`encode_event`/`decode_event`, `SseEventType`), so the change family is the **same codec's second family**. The pinned import is `use gnosis::wire::sse::{decode_change_event, ChangeEvent};` (the RED stage's own import). **A crate-root re-export is the Implementer's choice and is NOT asserted** |
| **G4** | **the refusal's `message` was not explicitly classified** (the table said *"`message` is the renderer's own detail text"* without saying a test must not assert it) | **LANDED** | §3.9 (the new **G4** bullet); §6.1 and §6.2 (both refusal states) | **The `message` is FREE RENDERER DETAIL TEXT: not derivable from this contract and NOT asserted verbatim** — no assertion of its text, emptiness, length or wording; at most its **presence** and its being a **JSON string**. The **pinned and asserted** half is exactly four things: **status `400`**, **header `application/json` exactly (no `charset`)**, the **key set/order** (`code`, then `message`, non-envelope-wrapped), and the **`code` `"resync_required"`**. An Implementer may re-word the sentence **without amending this file**; a red set that pins the sentence is **over-specified** |

**What this round did NOT do (so the next round can verify completeness in one read).**

1. **No code, no test, no `Cargo.toml`** — this pass writes **`docs/specs/u4-cursor-paged-reads.md` only**, and
   **no row of §5/§10 is reported as executed** (every criterion still **contract-only / PARKED**; `R-L8`
   executed **ZERO** times). **No new `StoreError` variant, no new §11 row, no new wire code, no new route, no
   env read and no new dependency** is introduced by the seam or by this record (E11; §2.1's negative rule).
2. **No register change beyond two coverage cells**: 7 rows (`P-IM-26`…`P-IM-32`), `IM ×7 / TP ×0 / SM ×0`,
   caps `60/60/60/65/65/70/20` summing to `400 ≤ 400` with each `≤ 100`, the same `strat:` ids
   (`strat:cursor-retained-window`, `strat:resume-token-classification`), the same tags
   (`U4PIM26`…`U4PIM32`), **no `F-`/`FS-`/§6 row**, and the cap sum re-printed from its own terms
   (`180 + 130 + 90 = 400`).
3. **No disturbance of the untouched pins**: the route count **`14 ⇒ 17`** (`14 + 3`), the **NINE-site census**
   with its **FIVE** CRUD-path guards and the **granularity rule**, the three-case discriminator with its
   **pinned parse rule**, the page shapes/watermark/`edgeIds` encoding, the `resync_required` transport-code
   discipline, the **boundary rule** (**no consumer internals bound** — §1's C1–C6 stay an upstream ask), and
   `docs/specs/gnosis.md` — all stand **verbatim**.
4. **No reach claim beyond the read (the ~2000-character per-line cap this role works under).** **Read
   end-to-end this pass:** the four lines this record's edits landed on (§2.1's seam block, §2.2's paragraph,
   §2.3's bullet, §3.9's bullets, §5.3's and §5.4's paragraphs, §6.1–§6.3's rows, §9 item 5, §4.1/§4.4's
   rows, §0.3's floor row, §8's A13/A14 rows) and the §2.1/§2.2 table rows they sit beside.
   **Cells touched but NOT read end-to-end (disclosed, not asserted):** the §5.2 register rows for **`P-IM-26`**
   and **`P-IM-29`** (and, untouched, `P-IM-27`/`P-IM-31`/`P-IM-32`) are single physical lines **beyond the
   ~2000-character cap** — their **readable prefixes** were read, and **every edit to them was made by
   unique-substring replacement on a fragment verified unique within this file** (`grep` before each edit), so
   **no unread tail was re-typed, moved or deleted**. The same is true of §4.3's **site-7** row and the
   battery's `R-L8` action cell (`docs/specs/p2-gnosis-server-live-pending-battery.md:221`) and
   `docs/specs/p2-gnosis-server.md:3938`'s same-unit cell: **their tails past ~2000 characters of a physical
   line were not readable by this role**, and **this pass edits no cell whose tail it could not read**.
   *(The battery's `R-L8` park reason is therefore reported, not edited — below.)*
5. **No re-open of an in-force ruling.** The cursor's restart-stability inside the retained window, the
   `cursor <= floor` ⇒ refused/resync-required rule with its single `"0"`-at-`floor == 0` carve-out, the
   `first page`-belongs-to-case-(iii) rule, *"U4 owns the wire encoding only, never the choice of outcome"*,
   and the refusal's `400`/`application/json`/`resync_required` rendering are **unchanged**; this round pinned
   **how a test reaches** them and **what a test may assert**, nothing about what the engine answers.

**The tracker edit the supervisor must make (this pass may not write a tracker).** Exactly **one** tracker/
spec-side cell needs an edit, and it is a **narrowing**, not a status change:

- **`docs/specs/p2-gnosis-server-live-pending-battery.md` §3.6 — row `R-L8`'s park reason and precondition
  cell** (the file's `:221`; its in-force bytes are beyond this role's read cap, which is why this is a
  **report**): its **park reason** should now say that the row is parked on its **durable/live-bin** halves —
  **a booted bin serving the three new routes** (U4's code, still OWED) and the **durable-store** half (the
  consumer's **O-8**) — and that **the in-process half is covered by §2.1's floor seam** in the unit's typed
  register (`P-IM-26`/`P-IM-29`), so *"nothing on this row is executable in-repo today"* is narrowed to the
  live-bin instance. **The row's status (CONTRACT-ONLY / PARKED), owner and trigger are unchanged**; the
  §3.6 row count (**FIVE**) does not move, and **no criterion of `R-L4`/`R-L5`/`R-L6`/`R-L7` is touched**.
- **No other tracker edit is required.** `docs/defects.md:83` (`ASYNC-AUTH-CITATION-DRIFT`, the NINE-site census)
  is **unaffected** by G1–G4; `docs/decisions.md` needs **no** new row (the seam is a §2 contract item, not a
  new decision — a decision row would imply a new authority the contract does not claim); `docs/pending.md`'s
  three U4 residual rows and `docs/next-steps.md`'s U4 row are unaffected **unless the supervisor chooses to
  record the seam there as a same-unit note**; `docs/HANDOFF.md`'s **C1–C6** upstream ask is unchanged (the
  seam adds no consumer obligation — §1's boundary stands).
- **If the supervisor prefers the `R-L8` cell edited in the same pass**, the character-safe read is
  `sed -n '221p' docs/specs/p2-gnosis-server-live-pending-battery.md | fold` (a **character-safe** fold, never
  `fold -w`, per this repo's own archive note) — the row is one physical line beyond this role's cap.

---

## 8D. Audit record — U4 ADVERSARIAL-GATE CLARIFICATION (landed 2026-09-22): the two adjudicated readings the landed behaviour requires

**Scope of this record.** U4 is **realized-green** (`cargo test` **720 passed / 0 failed**; ***(DOC-REVIEW gate, 2026-09-22 — the `720` figure is the in-crate red→green stage's own count and is **current as that stage's record**; the tree's figure after the blind-greens layer is **760** — `104` red → `720` in-crate green → `+ 40` blind scenarios = **760 passed / 0 failed**, `-- --test-threads=1`; blind set `tests/blind_u4_cursor_paged_reads_greens.rs` **40/40** (`12 #[tokio::test] + 28 #[test]`). Both are dated stage records; **neither this cell nor the unit's status is `OWED` any longer** — U4 is AUTHORIZED and LANDED-GREEN, and all eight gates have run.)*** the property layer HELD for all seven rows `P-IM-26`…`P-IM-32`, **400 caps / 400 executed**) and its **adversarial gate has run**. Two landed behaviours need this contract's text to match the **adjudicated** reading, so the supervisor landed **two one-line clarifications**. **This record is docs-only** — it writes **`docs/specs/u4-cursor-paged-reads.md` only**: no `src/`, no `tests/`, no `Cargo.toml`, no other spec, no tracker. Every superseded claim is **kept verbatim as its dated record** (`U4 ADVERSARIAL-GATE CLARIFICATION, 2026-09-22`); **nothing is deleted**, and every count/expression this file printed before this round still prints what it printed (`14 ⇒ 17`; `NINE` sites with `FIVE` CRUD-path guards; `60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`; `(60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400`).

| # | clarification (as adjudicated) | verdict | landing sites (this pass) | what is now in force |
| --- | --- | --- | --- | --- |
| **C1** | **the resume token's PAGE CONTINUATION** — §3.2's literal list made a page-token-shaped string (`"<watermark>:<page>"`) on the cursor path ⇒ case (iii) ⇒ `first page` **unconditionally** | **LANDED — the CONTINUATION arm** (the adjudication of 2026-09-22; the superseded unconditional wording kept verbatim in §3.2 and in **A15**) | §3.2 (**the case-(iii) input cell re-qualified + its outcome cell pointer + the dated clause that states the rule once**); §3.5 (**the page/resume-position row**); §6.2 (**the case-(iii) state row**); §5.2's `P-IM-29` **read, NOT edited** (below) | a `"<watermark>:<page>"` token **CONTINUES the walk at that page** iff (a) its watermark segment is the **canonical decimal rendering of the freshly-read watermark** (§3.3 item 3's *"continued at the same watermark"*) **and** (b) its page segment is the **pinned canonical 1-based decimal** per §3.4's page predicate. **Otherwise** — a **mismatched watermark**, or a **non-canonical segment** (`"007"`, `" 1"`, `"0"`, `"-1"`, `u64::MAX + 1`, a non-decimal) — it is **case (iii) ⇒ the `first page`**, and per **§3.5** it **MUST NOT be a request failure for that reason alone**: a `page < 1` segment is **page 1, never a 400** (the §3.4 bounds 400 belongs to the **query params**, not to a token's segments). §2.2 is the citation that makes the token the *same string* the response hands back (*"the **resume token** to send as the next request's `cursor`"*). **The pure `classify_cursor(token, floor)` is unchanged and still total** — it takes **no** watermark argument, so such a token still classifies `FirstPage` **as a cursor**; the continuation predicate is the **paged route's page-position read** of the same string, applied before the `first page` outcome. **No new outcome, no new `StoreError` variant, §11 row or wire code** |
| **C2** | **§2.1's call-site census sentence** — it read that a sweep for `classify_cursor(` over `src/` finds *"the definitions only"*, which the landed bin **falsifies**: there are **two** call sites, and §2.1's own table **requires** them (*"the routes' refusal predicate and the seam both read one function"*) | **LANDED — the census stated accurately** (the adjudication of 2026-09-22) | §2.1 (**the negative-rule bullet's census sentence**, corrected in place with the superseded sentence kept verbatim beside it) | the census is: **`classify_cursor(` — the definition PLUS exactly the two call sites the table requires** (the routes' refusal predicate and the seam's observable read); **`retention_floor_advance(` — the definition only, NO `src/` call site**; **`cursor_retention(` — no production caller**; and the **substantive rule stands intact**: the floor-**setting** seam has no production caller and remains **unreachable from any production path, env var, route, query param or wire value** (the bin **sets** no floor and calls neither seam item — **PROOFREADER gate, 2026-09-22: the wording this row landed read *"the bin reads no floor"*, which the landed bin falsifies — `src/bin/gnosis_server.rs:539`/`:679` read `store.retention_floor()`; the substantive rule (no floor source, no seam caller, no production surface) is unchanged**) |

**What this round did NOT disturb (verifiable in one read).**

1. **The register's shape** — **7 rows `P-IM-26`…`P-IM-32` ≤ 8**, `IM ×7 / TP ×0 / SM ×0`, one `strat:` id and one authority cell per row, **no `F-`/`FS-`/§6 row**, the same ids/kinds/`strat:` ids/tags and the same caps, whose sum **reproduces from its own terms**: `60 + 60 + 60 + 65 + 65 + 70 + 20 = 400 ≤ 400`, `(60 × 3) + (65 × 2) + 70 + 20 = 180 + 130 + 90 = 400`, each `≤ 100` ✔. **No register row was edited** by this pass.
2. **The boundary rule** (no consumer internals bound; §1's C1–C6 stay an upstream ask), the **exhaustive (i)/(ii)/(iii) discriminator with its pinned parse rule** (unchanged — C1's continuation lives on the **route's page-position read**, not in the parse grammar), the **route count `14 ⇒ 17`** (`14 + 3`; `ENGINE_ENDPOINTS` stays `11`), and the **NINE-site census with its FIVE CRUD-path guards and its granularity rule** — all stand **verbatim**.
3. **No new `StoreError` variant, no new §11 row, no new wire code, no new route, no new env read, no new dependency** (E11).

**`P-IM-29` checked against C1 (read, NOT edited).** The row's **id, kind, `strat:` id (`strat:resume-token-classification`), tag and cap (`65`) are untouched** — **no cell of any register row was edited** by this pass. Its readable prefix asserts exactly what C1 preserves: the case (iii) arm is *"a token the engine **cannot parse** … ⇒ case (iii), which **yields the first page**"*, and its classification halves run `cursor_retention(token) == classify_cursor(token, f)` — **no watermark argument**, so **unchanged**. The route-served page for a watermark-matching page token is **§3.3's walk continuation**, not this row's classification.

**Items REPORTED to the supervisor, not edited here** (each is correct on its own half; a TestWriter must not read any of them as the **route** rule).

- **§5.4's `P-IM-29` corpus item `"1:2"`** (*"a **page-token**-shaped string on the cursor path — parseable as **neither** case, so it is case (iii)"*) is asserted on the **classification half** (`classify_cursor("1:2", f) == FirstPage`, unchanged and total) and is **left verbatim**. If the supervisor wants the **route** half stated there too, it is a one-line pointer to §3.2's dated clause.
- **§8B's MUST-FIX 3 row** (*"`"1:2"` … is **case (iii) ⇒ the `first page`**"*) is a **dated round record** and is **left verbatim**; C1 qualifies the **served page** for a **watermark-matching** page token only, so that row's classification claim stays true.
- **No tracker edit is required by this record**: no status, criterion, cap or route count moves, so `docs/pending.md`, `docs/next-steps.md`, `docs/defects.md`, `docs/decisions.md`, `docs/HANDOFF.md` and the live battery's `R-L8` are **unaffected**; §8C's **reported** `R-L8` park-reason narrowing **still stands** as the supervisor's own edit.

**No reach claim beyond the read (the ~2000-character per-line cap this role works under).** **Read end-to-end this pass:** §2.1's seam block (the negative-rule bullet included), §2.2 (both route rows, the page JSON, the resume-position encoding), §3.1–§3.6, §5.3, §5.4 (all seven coverage notes), §6.1–§6.4, §8's A-table (the short rows; the long rows' readable prefixes), §8A (its table, rows 1–5, complete) and §8C in full, §9 and §10. **Cells touched but NOT readable end-to-end (disclosed, not asserted):** §5.2's register rows — **`P-IM-29`** included (and, untouched, `P-IM-26`/`P-IM-27`/`P-IM-31`/`P-IM-32`) — are single physical lines **beyond ~2000 characters**, so **`P-IM-29`'s observable cell's tail was NOT read**; its readable prefix, its `strat:` id, its tag and its cap (`65`) were verified, and **no register cell was edited**. §8's **A14** row, §8B's and §8C's longest rows are under the same cap (their readable prefixes were read; **§8B was NOT read end-to-end**, and this pass edits no cell in it). **No cell whose tail this pass could not read was edited**: every edit above is a **unique-substring replacement** on a fragment verified unique in this file (`grep` before each edit).

---

## 9. Open questions

1. **The `page_size` default and the effective-value echo.** This file pins `20` (mirroring `listDocuments`)
   and the echo. **If the consumer wants a different default, it is a one-line amendment** — but the
   **cap** is not negotiable here (`p2:1687`).
2. **The order comparator.** §3.3 pins *stability* and *determinism for a quiescent store*, not a specific
   comparator. **A consumer that caches positions across a restart would need the comparator pinned** —
   that is a **new consumer ask**, not silently assumed.
3. **The page token's shape.** §3.5 pins `"<watermark>:<page>"`. **A consumer that prefers an opaque
   single-segment token** must ask and re-pin; the **cursor-first frame's** value encoding is **not**
   negotiable (F2 §4.6).
4. **Whether the refusal's `resync_required` code should be echoed on the feed at all.** This file pins it
   **pre-head** on both surfaces (a presented cursor is the only way to reach it, and the feed has no
   request-side cursor today). **If a future feed grows a request-side resume token**, its refusal placement
   must be re-pinned here.
5. **`retention_floor()`'s observability.** The refusal's classification is **engine-derivable** only once
   D-D1's accessor exists (`durable-store-spec.md:1315`). **Until it lands, the case (ii) branch of `P-IM-29`
   is asserted against a test-supplied floor at the store seam** (never an ambient env var) — **the honest
   boundary of this unit's red set**.
   ***(ANSWERED IN PLACE by the U4 RED-STAGE AMENDMENT, 2026-09-22 — G1: the *"test-supplied floor at the
   store seam"* now has a pinned shape, §2.1's `Store::retention_floor_advance`/`Store::cursor_retention` +
   the pure `classify_cursor` (`#[doc(hidden)] pub`, always compiled, never gated behind `u4-pending-impl`).
   With the seam, a test owns a `floor > 0` store **in-process**, so case (ii) — `cursor == floor ⇒ REFUSED`
   and `cursor < floor ⇒ REFUSED` — and §3.9's pre-head feed refusal are engine-testable, the `"0"` with
   `floor == 0 ⇒ ANSWERED` carve-out is asserted on the same item, and `P-IM-26`/`P-IM-29` quantify over the
   supplied floor (§5.2, §5.4). The question is therefore **closed as a contract gap**; what remains open is
   only the **route-level** drive of a refused cursor's HTTP bytes (disclosed at §2.1's residual and reported
   in §8C), and the **durable** half — a real trim advancing the floor after a boot — which is D-D1's (§2.1's
   boundary bullet).)***
6. **The register's id shape, disclosed for the reviewer's adjudication.** §5's seven rows are **`P-IM-26`…`P-IM-32`** — the block **free in both registers** — and **no `P-TP-*`/`P-SM-*` id is claimed**. The reason is recorded at §5.1: this unit's first drafting pass read **`P-TP-7` as free**, which was **wrong** (the D-D1 register already allocates it — `durable-store-spec.md` §6.2, `strat:hostile-open-total`), and the remedy was to move the seventh row to `P-IM-32` (IM) rather than to re-use a cross-file look-alike id. **If the reviewer prefers the `P-TP-*` shape for the seventh concern, `P-TP-8` is unclaimed** and the split may be taken at the next round; **it is not taken now.**
7. **Whether U4 should also pin the SSE surface's remaining unrecognized params** (`p2:4411`'s pin owes U4
   the wire treatment of an unknown **SSE** param). **This file pins it for the paged reads only**; the SSE
   surface's list is `N1`'s (`p2` §5.4) and **U4 does not widen it** — a widening would be a separate pin.
8. **The consumer's feed-concurrency budget.** §3.10 item 7 pins *"the engine bounds nothing beyond
   `page_size ≤ 100`; the consumer backs off"*. **If the consumer reports that N concurrent feeds are a
   problem engine-side, the remedy is a named, priced engine bound** — not a silent threshold.

---

## 10. The live-scenario battery row (contract-only / PARKED — the row is landed in the battery file)

***(DOC-REVIEW gate, 2026-09-22 — status of the row's precondition, reconciled to the landed build: the sentence below reads *"U4's code, which is not authorized"* — that clause is **superseded**: U4 was AUTHORIZED and its code is **LANDED**, and the three routes are mounted and servable (`fn router`, `src/bin/gnosis_server.rs:753-755`; the **17**-row `route_bijection()`, `src/server.rs:71-93`). The **park itself stands**, narrowed to the halves the tree still cannot run: (a) the **durable/live-bin** half (D-D1's code, held on the consumer's **O-8** / `SINGLE-WRITER-STORE` amendment) and (b) the **refused-cursor HTTP bytes** through the bin, whose floor is `0` forever on the in-memory store (the residue §2.1 names and §9 item 5 / §8C report). The **in-process half is covered by §2.1's floor seam** in the unit's typed register (`P-IM-26`/`P-IM-29`, both executable). `R-L8`'s status is therefore **CONTRACT-ONLY / PARKED for the durable/live-bin half**, not for the unit's code; it has still been **executed ZERO times**. The clause below stands as the pre-landing record.)*** The live row is landed as **`R-L8`** in `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6**,
following **`R-L4`'s contract-only precedent** (`:169`) and **`R-L7`'s park form** (`:204`), with its park
reason stated in the row and §3.6's recount updated (**4 ⇒ 5**). **Its precondition is a running
`gnosis-server` bin that serves the three new routes — i.e. U4's code, which is not authorized**; its
durable-store half additionally waits on the consumer's O-8 amendment. **The row is CONTRACT-ONLY and has
been executed ZERO times**; **"the cursor is restart-stable" must not be read as "U4 landed"**
(`durable-store-spec.md:1290-1292`).
